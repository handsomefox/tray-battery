//! `HyperX` Cloud Alpha Wireless, through its USB receiver.

use super::VENDOR;
use crate::drivers::request::{Protocol, ask, charging, exact};
use crate::drivers::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::Status;

pub(super) const DEVICE: Device = Device::hid(
    Kind::Headset,
    "cloud-alpha-wireless",
    "HyperX Cloud Alpha Wireless",
    &[HardwareId::receiver(VENDOR, 0x098d)],
    &Protocol {
        access: Access::ReadWrite,
        supports: |collection| {
            collection.usage.is_vendor_defined()
                && collection.output_size > REPORT_ID.len()
                && collection.input_size > 0
        },
        read: |_, handle| query(handle),
    },
);

const REPORT_ID: [u8; 2] = [0x21, 0xbb];
/// 1 while the headset is off.
const LINK: u8 = 0x03;
const PERCENT: u8 = 0x0b;
/// 1 while it charges.
const CHARGING: u8 = 0x0c;

fn query(handle: &mut dyn Handle) -> Option<Status> {
    let mut query = |query| {
        let request = [REPORT_ID[0], REPORT_ID[1], query];
        ask(handle, &request, &request).map(|reply| reply[3])
    };
    if query(LINK)? == 1 {
        return Some(Status::Off);
    }
    let percent = query(PERCENT)?;
    exact(percent, query(CHARGING).map(|value| charging(value == 1)))
}

#[cfg(test)]
mod tests {
    use crate::drivers::request::tests::{collection, read};

    fn headset(link: u8, power: u8) -> String {
        let receiver = collection(0xff00, 1, 31);
        read("cloud-alpha-wireless", 0, receiver, move |request| {
            let value = match request[..3] {
                [0x21, 0xbb, 3] => link,
                [0x21, 0xbb, 11] => 55,
                [0x21, 0xbb, 12] => power,
                _ => panic!("unknown request {request:x?}"),
            };
            vec![vec![0x21, 0xbb, request[2], value]]
        })
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        assert_eq!(headset(2, 0), "55% · Not charging");
        assert_eq!(headset(2, 1), "55% · Charging");
        assert_eq!(headset(1, 0), "Off");
    }
}
