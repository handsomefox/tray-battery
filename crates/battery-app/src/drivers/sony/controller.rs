//! What the `PlayStation` controllers share: how their input reports are
//! framed, how they count charge, and how they say who they are.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::battery::{Battery, Charge, Percentage, Power};
use crate::drivers::Driver;
use crate::hid::{Access, Address, Capabilities, Handle, HardwareId, Usage, wait_for};
use crate::reading::{Connection, Status};

/// A controller sends input reports without being asked, hundreds a second.
const REPORT_TIMEOUT: Duration = Duration::from_millis(250);
/// How long a controller may take to switch to enhanced reports.
const SWITCH_TIMEOUT: Duration = Duration::from_secs(1);

const USB_REPORT_ID: u8 = 0x01;
const USB_REPORT_SIZE: usize = 64;

/// Over Bluetooth, this ID marks a basic report: buttons and sticks, without a
/// battery field. Windows pads it to the size of an enhanced report, so only
/// the connection tells it from a USB report.
const BASIC_REPORT_ID: u8 = 0x01;

const ENHANCED_REPORT_SIZE: usize = 78;
/// The checksum also covers this byte, the Bluetooth header of an input report,
/// which Windows removes.
const BLUETOOTH_INPUT_HEADER: u8 = 0xa1;

/// One controller model, by where its reports differ from the others.
pub(super) struct Controller {
    /// The feature report that holds the controller's Bluetooth address.
    /// Reading it over Bluetooth also switches a controller to enhanced
    /// reports, until it disconnects.
    pub(super) address_report: u8,
    /// Returns what follows the header of an enhanced Bluetooth report, which
    /// has the layout of a USB report after its ID. Returns `None` for any
    /// other report.
    pub(super) enhanced_body: fn(&[u8; ENHANCED_REPORT_SIZE]) -> Option<&[u8]>,
    /// The offset of the battery byte in that layout.
    pub(super) battery_offset: usize,
    pub(super) parse_battery: fn(u8) -> Option<Battery>,
    /// Whether the user's permission for enhanced reports covers this model.
    pub(super) can_request_enhanced: bool,
}

impl Controller {
    /// Extracts the battery from a report that has one.
    fn parse(&self, connection: Connection, report: &[u8]) -> Option<Battery> {
        let body = match connection {
            // The adapter of a `DualShock` 4 passes on the reports that the
            // controller sends over a cable.
            Connection::Usb | Connection::Wireless => usb_body(report)?,
            Connection::Bluetooth => (self.enhanced_body)(checked(report)?)?,
            Connection::Wired | Connection::Unknown => return None,
        };
        (self.parse_battery)(*body.get(self.battery_offset)?)
    }

    fn parse_status(&self, connection: Connection, report: &[u8]) -> Option<Status> {
        if connection == Connection::Bluetooth && report.first() == Some(&BASIC_REPORT_ID) {
            return Some(Status::BasicReports);
        }
        if connection == Connection::Wireless && is_adapter_empty(report) {
            return Some(Status::Off);
        }
        self.parse(connection, report).map(Status::Battery)
    }

    fn read_address(&self, handle: &mut dyn Handle) -> Option<Address> {
        let mut report = vec![0; handle.capabilities().feature_size];
        *report.first_mut()? = self.address_report;
        handle.get_feature(&mut report).ok()?;
        let [id, address @ ..] = report.first_chunk::<7>()?;
        if *id != self.address_report {
            return None;
        }
        // The report holds the address with its last byte first.
        let mut address = *address;
        address.reverse();
        Address::new(address)
    }
}

impl Driver for Controller {
    fn access(&self) -> Access {
        Access::Read
    }

    fn supports(&self, collection: Capabilities) -> bool {
        collection.usage == Usage::GAMEPAD
    }

    fn usb_address(&self, handle: &mut dyn Handle) -> Option<Address> {
        self.read_address(handle)
    }

    fn read(
        &self,
        hardware: HardwareId,
        handle: &mut dyn Handle,
        enhanced_reports: &AtomicBool,
    ) -> Status {
        let connection = hardware.connection;
        let status = wait_for(handle, REPORT_TIMEOUT, |report| {
            self.parse_status(connection, report)
        })
        .unwrap_or(Status::Unavailable);
        let may_switch = self.can_request_enhanced && enhanced_reports.load(Ordering::Relaxed);
        if status != Status::BasicReports || !may_switch {
            return status;
        }
        // The address does not matter here. Reading it is what switches the
        // controller. Basic reports can still be queued, so skip them.
        self.read_address(handle);
        wait_for(handle, SWITCH_TIMEOUT, |report| {
            self.parse(connection, report)
        })
        .map_or(Status::BasicReports, Status::Battery)
    }
}

fn usb_body(report: &[u8]) -> Option<&[u8]> {
    match report {
        [USB_REPORT_ID, body @ ..] if report.len() == USB_REPORT_SIZE => Some(body),
        _ => None,
    }
}

/// Whether the wireless adapter says that no controller is connected to it.
fn is_adapter_empty(report: &[u8]) -> bool {
    const STATE: usize = 30;
    const NO_CONTROLLER: u8 = 0x04;
    usb_body(report).is_some_and(|body| body[STATE] & NO_CONTROLLER != 0)
}

/// Returns the report if its checksum is right. Windows can pad a report to the
/// longest one in the collection, so the rest of a longer buffer is ignored.
fn checked(report: &[u8]) -> Option<&[u8; ENHANCED_REPORT_SIZE]> {
    let report: &[u8; ENHANCED_REPORT_SIZE] = report.first_chunk()?;
    let (body, checksum) = report.split_last_chunk()?;
    (crc(body) == u32::from_le_bytes(*checksum)).then_some(report)
}

fn crc(body: &[u8]) -> u32 {
    let mut hasher = crc32fast::Hasher::new();
    hasher.update(&[BLUETOOTH_INPUT_HEADER]);
    hasher.update(body);
    hasher.finalize()
}

/// Converts a charge that counts in tenths, where 6 means 60% to 69%.
pub(super) fn tenths(value: u8) -> Option<Charge> {
    match value {
        0..=9 => Percentage::new(value * 10 + 5).map(Charge::Estimate),
        10 => Some(Charge::Exact(Percentage::FULL)),
        _ => None,
    }
}

pub(super) const CHARGED: Battery = Battery {
    charge: Charge::Exact(Percentage::FULL),
    power: Some(Power::Full),
};

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::hid::fake::{ANY, Fake};

    pub(in crate::drivers::sony) const GAMEPAD: Capabilities = Capabilities {
        usage: Usage::GAMEPAD,
        input_size: ENHANCED_REPORT_SIZE,
        output_size: 0,
        feature_size: 64,
    };

    /// A USB report with one byte set, at its offset in the whole report.
    pub(in crate::drivers::sony) fn usb(offset: usize, value: u8) -> Vec<u8> {
        let mut report = vec![0; USB_REPORT_SIZE];
        report[0] = USB_REPORT_ID;
        report[offset] = value;
        report
    }

    /// An enhanced report with a valid checksum.
    pub(in crate::drivers::sony) fn enhanced(header: &[u8], offset: usize, value: u8) -> Vec<u8> {
        let mut report = vec![0; ENHANCED_REPORT_SIZE];
        report[..header.len()].copy_from_slice(header);
        report[offset] = value;
        let checksum = crc(&report[..ENHANCED_REPORT_SIZE - 4]);
        report[ENHANCED_REPORT_SIZE - 4..].copy_from_slice(&checksum.to_le_bytes());
        report
    }

    pub(in crate::drivers::sony) fn basic() -> Vec<u8> {
        let mut report = vec![0; ENHANCED_REPORT_SIZE];
        report[0] = BASIC_REPORT_ID;
        report
    }

    pub(in crate::drivers::sony) fn text(
        controller: &Controller,
        connection: Connection,
        report: &[u8],
    ) -> Option<String> {
        controller
            .parse(connection, report)
            .map(|battery| battery.to_string())
    }

    #[test]
    fn the_address_is_stored_backwards() {
        let controller = super::super::dualsense::REPORTS;
        let device = Fake::new(ANY, GAMEPAD).responding(|report, _| {
            assert_eq!(report[0], 0x09);
            report[1..7].copy_from_slice(&[6, 5, 4, 3, 2, 1]);
            Ok(())
        });
        assert_eq!(
            controller.usb_address(&mut &device),
            Address::parse("010203040506")
        );
        let blank = Fake::new(ANY, GAMEPAD).responding(|_, _| Ok(()));
        assert_eq!(controller.usb_address(&mut &blank), None);
    }

    #[test]
    fn tenths_show_the_middle_of_their_range() {
        assert_eq!(tenths(0).unwrap().to_string(), "~5%");
        assert_eq!(tenths(9).unwrap().to_string(), "~95%");
        assert_eq!(tenths(10).unwrap().to_string(), "100%");
        assert_eq!(tenths(11), None);
    }
}
