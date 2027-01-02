//! `HyperX` Pulsefire Haste Wireless, through its USB receiver or its cable.

use super::VENDOR;
use crate::battery::Power;
use crate::drivers::request::{Protocol, ask, exact};
use crate::drivers::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::Status;

pub(super) const DEVICE: Device = Device::hid(
    Kind::Mouse,
    "pulsefire-haste-wireless",
    "HyperX Pulsefire Haste Wireless",
    &[
        HardwareId::usb(VENDOR, 0x048e),
        HardwareId::receiver(VENDOR, 0x028e),
    ],
    &Protocol {
        access: Access::ReadWrite,
        supports: |collection| {
            collection.usage.page == 0xff00
                && (collection.input_size, collection.output_size) == (REPORT_SIZE, REPORT_SIZE)
        },
        read: |_, handle| query(handle),
    },
);

/// Report ID zero, and then 64 bytes.
const REPORT_SIZE: usize = 65;
const BATTERY: [u8; 2] = [0x00, 0x51];

fn query(handle: &mut dyn Handle) -> Option<Status> {
    let [_, _, _, _, _, percent, power, ..] = ask(handle, &BATTERY, &BATTERY)?;
    let power = match power {
        0 => Some(Power::NotCharging),
        1 => Some(Power::Charging),
        2 => Some(Power::Full),
        _ => None,
    };
    // Zero means that the mouse does not know, as it can on its cable.
    exact(percent, power).filter(|_| percent > 0)
}

#[cfg(test)]
mod tests {
    use crate::drivers::request::tests::{collection, read};

    fn mouse(percent: u8, power: u8) -> String {
        let receiver = collection(0xff00, 1, super::REPORT_SIZE);
        read("pulsefire-haste-wireless", 1, receiver, move |request| {
            assert_eq!(request[..2], [0, 0x51]);
            vec![vec![0, 0x51, 0, 0, 3, percent, power]]
        })
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        assert_eq!(mouse(90, 0), "90% · Not charging");
        assert_eq!(mouse(90, 1), "90% · Charging");
        assert_eq!(mouse(100, 2), "100% · Full");
        assert_eq!(mouse(0, 0), "Unavailable");
        assert_eq!(mouse(0xff, 0), "Unavailable");
    }
}
