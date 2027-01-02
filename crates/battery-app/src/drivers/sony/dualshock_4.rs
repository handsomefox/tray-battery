//! Sony `DualShock` 4, over USB, Bluetooth, or Sony's USB wireless adapter.

use super::VENDOR;
use super::controller::{CHARGED, Controller, tenths};
use crate::battery::{Battery, Power};
use crate::drivers::{Device, Kind, Source};
use crate::hid::HardwareId;

pub(super) const DEVICE: Device = Device {
    key: "dualshock-4",
    name: "Sony DualShock 4",
    kind: Kind::Controller,
    // CUH-ZCT1, and then the later CUH-ZCT2.
    hardware: &[
        HardwareId::usb(VENDOR, 0x05c4),
        HardwareId::usb(VENDOR, 0x09cc),
        HardwareId::bluetooth(VENDOR, 0x05c4),
        HardwareId::bluetooth(VENDOR, 0x09cc),
        HardwareId::receiver(VENDOR, 0x0ba0),
    ],
    source: Source::Hid(&DUALSHOCK),
};

const DUALSHOCK: Controller = Controller {
    address_report: 0x12,
    enhanced_body: |report| match report {
        // The top bit of the second byte says that the report holds input.
        [0x11..=0x19, flags, _, body @ ..] if flags & 0x80 != 0 => Some(body),
        _ => None,
    },
    battery_offset: 29,
    parse_battery,
    can_request_enhanced: false,
};

/// Bit 4 is the cable, and the low half is the charge in tenths.
fn parse_battery(byte: u8) -> Option<Battery> {
    const CABLE: u8 = 0x10;
    /// The charge value that means "finished charging".
    const DONE: u8 = 11;
    let charge = byte & 0x0f;
    let power = match (byte & CABLE != 0, charge) {
        (true, DONE) => return Some(CHARGED),
        (true, _) => Power::Charging,
        (false, _) => Power::OnBattery,
    };
    Some(Battery {
        charge: tenths(charge)?,
        power: Some(power),
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use super::super::controller::tests::{GAMEPAD, enhanced, text, usb};
    use super::*;
    use crate::drivers::Driver;
    use crate::hid::fake::{ANY, Fake};
    use crate::reading::{Connection, Status};

    #[test]
    fn usb_reports_hold_the_battery_at_byte_30() {
        for (byte, expected) in [
            (0x04, Some("~45% · On battery")),
            (0x13, Some("~35% · Charging")),
            (0x1b, Some("100% · Full")),
            (0x0b, None),
            (0x1f, None),
        ] {
            let actual = text(&DUALSHOCK, Connection::Usb, &usb(30, byte));
            assert_eq!(actual.as_deref(), expected, "{byte:#04x}");
        }
    }

    #[test]
    fn the_adapter_says_when_it_has_no_controller() {
        let read = |report: Vec<u8>| {
            let adapter = Fake::new(ANY, GAMEPAD).sending([report]);
            let hardware = HardwareId::receiver(VENDOR, 0x0ba0);
            DUALSHOCK.read(hardware, &mut &adapter, &AtomicBool::new(false))
        };
        let charge = read(usb(30, 0x04))
            .battery()
            .map(|battery| battery.to_string());
        assert_eq!(charge.as_deref(), Some("~45% · On battery"));
        assert_eq!(read(usb(31, 0x04)), Status::Off);
    }

    #[test]
    fn enhanced_reports_need_input_and_a_valid_checksum() {
        let battery = |report: &[u8]| text(&DUALSHOCK, Connection::Bluetooth, report);
        let mut report = enhanced(&[0x11, 0x80], 32, 0x08);
        assert_eq!(battery(&report).as_deref(), Some("~85% · On battery"));
        assert_eq!(battery(&enhanced(&[0x11, 0x00], 32, 0x08)), None);
        report.resize(547, 0);
        assert_eq!(battery(&report).as_deref(), Some("~85% · On battery"));
        report[32] ^= 1;
        assert_eq!(battery(&report), None);
    }
}
