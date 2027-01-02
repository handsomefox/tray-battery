//! `HyperX` Cloud Alpha 2 Wireless, through its USB receiver. The Pulsefire
//! Haste 2 mice answer the same requests.

use super::{COMMANDS, VENDOR};
use crate::drivers::request::{Protocol, ask, charging, exact};
use crate::drivers::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::Status;

pub(super) const DEVICE: Device = Device::hid(
    Kind::Headset,
    "cloud-alpha-2-wireless",
    "HyperX Cloud Alpha 2 Wireless",
    &[HardwareId::receiver(VENDOR, 0x08be)],
    &Protocol {
        access: Access::ReadWrite,
        supports: |collection| {
            collection.usage.page == COMMANDS.page && collection.output_size >= LINK.len()
        },
        read: |_, handle| query(handle),
    },
);

/// Asks whether the device is on. The answer is the byte after
/// [`LINK_REPLY`].
pub(super) const LINK: [u8; 2] = [0x52, 0x01];
pub(super) const LINK_REPLY: [u8; 2] = [0x53, 0x01];
pub(super) const BATTERY: [u8; 2] = [0x50, 0x02];
pub(super) const BATTERY_REPLY: [u8; 2] = [0x51, 0x02];

fn query(handle: &mut dyn Handle) -> Option<Status> {
    if ask(handle, &LINK, &LINK_REPLY)?[2] == 0 {
        return Some(Status::Off);
    }
    let [_, _, percent, power, ..] = ask(handle, &BATTERY, &BATTERY_REPLY)?;
    exact(percent, charging(power == 1))
}

#[cfg(test)]
mod tests {
    use crate::drivers::request::tests::{collection, read};

    fn headset(link: u8, power: u8) -> String {
        let receiver = collection(0xff13, 0xff00, 64);
        read("cloud-alpha-2-wireless", 0, receiver, move |request| {
            vec![match request[..2] {
                [0x52, 1] => vec![0x53, 1, link],
                [0x50, 2] => vec![0x51, 2, 48, power],
                _ => panic!("unknown request {request:x?}"),
            }]
        })
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        assert_eq!(headset(1, 0), "48% · Not charging");
        assert_eq!(headset(1, 1), "48% · Charging");
        assert_eq!(headset(0, 0), "Off");
    }
}
