//! `HyperX` Cloud III S Wireless and Cloud Stinger 3 Wireless, through their USB
//! receivers.

use super::VENDOR;
use crate::battery::Power;
use crate::drivers::request::{Protocol, ask_for, exact};
use crate::drivers::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::Status;

pub(super) const DEVICE: Device = headset(
    "cloud-iii-s-wireless",
    "HyperX Cloud III S Wireless",
    &[
        HardwareId::receiver(VENDOR, 0x06be),
        HardwareId::receiver(VENDOR, 0x02cc),
    ],
);
pub(super) const STINGER_3: Device = headset(
    "cloud-stinger-3-wireless",
    "HyperX Cloud Stinger 3 Wireless",
    &[HardwareId::receiver(VENDOR, 0x03c6)],
);

const fn headset(key: &'static str, name: &'static str, hardware: &'static [HardwareId]) -> Device {
    Device::hid(
        Kind::Headset,
        key,
        name,
        hardware,
        &Protocol {
            access: Access::ReadWrite,
            supports: |collection| {
                (collection.input_size, collection.output_size) == (REPORT_SIZE, REPORT_SIZE)
            },
            read: |_, handle| query(handle),
        },
    )
}

const REPORT_SIZE: usize = 64;

/// 2 while the headset is on.
const LINK: u8 = 0x02;
const PERCENT: u8 = 0x06;
const CHARGER: u8 = 0x48;

fn query(handle: &mut dyn Handle) -> Option<Status> {
    let mut query = |query| {
        let request = [0x0c, 0x02, 0x03, 0x01, 0x00, query];
        // The bytes between the report ID and the query differ in the reply.
        ask_for(handle, &request, |reply| {
            reply[0] == request[0] && reply[5] == query && reply[6] != 0xff
        })
        .map(|reply| reply[6])
    };
    if query(LINK)? != 2 {
        return Some(Status::Off);
    }
    let percent = query(PERCENT)?;
    let power = match query(CHARGER) {
        Some(0) => Some(Power::NotCharging),
        Some(1) => Some(Power::Charging),
        Some(2) => Some(Power::Full),
        _ => None,
    };
    exact(percent, power)
}

#[cfg(test)]
mod tests {
    use crate::drivers::request::tests::{collection, read};

    fn headset(link: u8, charger: u8) -> String {
        let receiver = collection(0xff00, 1, super::REPORT_SIZE);
        read("cloud-iii-s-wireless", 0, receiver, move |request| {
            assert_eq!(request[..5], [12, 2, 3, 1, 0]);
            let value = match request[5] {
                0x02 => link,
                0x06 => 72,
                0x48 => charger,
                query => panic!("unknown query {query:#x}"),
            };
            vec![
                vec![12, 2, 3, 0, 0, request[5], 0xff],
                vec![12, 2, 3, 0, 0, request[5], value],
            ]
        })
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        assert_eq!(headset(2, 0), "72% · Not charging");
        assert_eq!(headset(2, 1), "72% · Charging");
        assert_eq!(headset(2, 2), "72% · Full");
        assert_eq!(headset(1, 0), "Off");
    }
}
