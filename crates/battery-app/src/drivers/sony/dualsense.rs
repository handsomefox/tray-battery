//! Sony `DualSense`, over USB or Bluetooth.

use super::VENDOR;
use super::controller::{CHARGED, Controller, tenths};
use crate::battery::{Battery, Power};
use crate::drivers::{Device, Kind, Source};
use crate::hid::HardwareId;

const PRODUCT: u16 = 0x0ce6;

pub(super) const DEVICE: Device = Device {
    key: "dualsense",
    name: "Sony DualSense",
    short_name: "DualSense",
    kind: Kind::Controller,
    source: Source::Hid(&Controller {
        can_request_enhanced: true,
        ..controller(&[
            HardwareId::usb(VENDOR, PRODUCT),
            HardwareId::bluetooth(VENDOR, PRODUCT),
        ])
    }),
};

/// A controller with these reports. The Edge has them too.
pub(super) const fn controller(hardware: &'static [HardwareId]) -> Controller {
    Controller {
        hardware,
        address_report: 0x09,
        enhanced_body: |report| match report {
            // The second byte is a sequence number.
            [0x31, _, body @ ..] => Some(body),
            _ => None,
        },
        battery_offset: 52,
        parse_battery,
        can_request_enhanced: false,
    }
}

/// The high half is the power state, and the low half is the charge in tenths.
fn parse_battery(byte: u8) -> Option<Battery> {
    let power = match byte >> 4 {
        0 => Power::OnBattery,
        1 => Power::Charging,
        2 => return Some(CHARGED),
        // The battery is too hot or cold to charge, or has failed.
        _ => return None,
    };
    Some(Battery {
        charge: tenths(byte & 0x0f)?,
        power: Some(power),
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use super::super::controller::tests::{GAMEPAD, basic, enhanced, text, usb};
    use super::*;
    use crate::drivers::Driver;
    use crate::hid::fake::{ANY, Fake};
    use crate::reading::{Connection, Status};

    const STANDARD: Controller = Controller {
        can_request_enhanced: true,
        ..controller(&[])
    };

    #[test]
    fn usb_reports_hold_the_battery_at_byte_53() {
        for (byte, expected) in [
            (0x00, Some("~5% · On battery")),
            (0x16, Some("~65% · Charging")),
            (0x1a, Some("100% · Charging")),
            (0x2a, Some("100% · Full")),
            (0x0b, None),
            (0x1f, None),
            (0xa1, None),
            (0xb0, None),
            (0xf0, None),
        ] {
            let actual = text(&STANDARD, Connection::Usb, &usb(53, byte));
            assert_eq!(actual.as_deref(), expected, "{byte:#04x}");
        }
        assert_eq!(text(&STANDARD, Connection::Usb, &usb(53, 0)[..10]), None);
        // The same ID over Bluetooth is a basic report.
        assert_eq!(text(&STANDARD, Connection::Bluetooth, &usb(53, 0)), None);
        assert_eq!(text(&STANDARD, Connection::Usb, &basic()), None);
    }

    #[test]
    fn enhanced_reports_need_a_valid_checksum() {
        let mut report = enhanced(&[0x31], 54, 0x08);
        assert_eq!(
            text(&STANDARD, Connection::Bluetooth, &report).as_deref(),
            Some("~85% · On battery")
        );
        report[1] ^= 1;
        assert_eq!(text(&STANDARD, Connection::Bluetooth, &report), None);
    }

    /// A controller that sends basic reports until its address is read.
    fn in_basic_mode() -> Fake {
        Fake::new(ANY, GAMEPAD)
            .sending([basic(), basic()])
            .responding(|report, input| {
                assert_eq!(report[0], 0x09);
                input.push_back(enhanced(&[0x31], 54, 0x09));
                Ok(())
            })
    }

    #[test]
    fn enhanced_reports_need_permission() {
        let read = |controller: &Controller, device: &Fake, allowed: bool| {
            let allowed = AtomicBool::new(allowed);
            controller.read(Connection::Bluetooth, &mut &*device, &allowed)
        };
        for (controller, allowed) in [(STANDARD, false), (controller(&[]), true)] {
            let device = in_basic_mode();
            assert_eq!(read(&controller, &device, allowed), Status::BasicReports);
            assert_eq!(device.state.borrow().feature_requests, 0);
        }
        let device = in_basic_mode();
        let battery = read(&STANDARD, &device, true).battery().unwrap();
        assert_eq!(battery.to_string(), "~95% · On battery");
        assert_eq!(device.state.borrow().feature_requests, 1);
    }

    #[test]
    fn a_controller_that_stays_in_basic_mode_says_so() {
        let device = Fake::new(ANY, GAMEPAD).sending([basic()]);
        let status = STANDARD.read(Connection::Bluetooth, &mut &device, &AtomicBool::new(true));
        assert_eq!(status, Status::BasicReports);
    }
}
