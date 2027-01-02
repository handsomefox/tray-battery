//! Alienware headsets, through their USB receivers.

use std::time::Duration;

use super::request::{Protocol, charging, exact, fetch, xor};
use super::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::Status;

/// Dell's vendor ID.
const VENDOR: u16 = 0x413c;
const INTERFACE: u8 = 5;

const fn headset(key: &'static str, name: &'static str, hardware: &'static [HardwareId]) -> Device {
    Device::hid(
        Kind::Headset,
        key,
        name,
        hardware,
        &Protocol {
            access: Access::ReadWrite,
            supports: |collection| {
                (collection.usage.page, collection.usage.id) == (0xff13, 1)
                    && (collection.input_size, collection.output_size) == (REPORT_SIZE, REPORT_SIZE)
            },
            read: |_, handle| query(handle),
        },
    )
}

pub(super) const HEADSETS: &[Device] = &[
    headset(
        "alienware-aw920h",
        "Alienware AW920H",
        &[HardwareId::receiver(VENDOR, 0xa515).on_interface(INTERFACE)],
    ),
    headset(
        "alienware-pro-wireless-headset",
        "Alienware Pro Wireless Headset",
        &[HardwareId::receiver(VENDOR, 0xa529).on_interface(INTERFACE)],
    ),
];

const REPORT_SIZE: usize = 62;
const REQUEST_ID: u8 = 0x06;
const REPLY_ID: u8 = 0x07;
const BATTERY: [u8; 2] = [0xc0, 0x0a];

/// The receiver loses a request now and then.
const TRIES: usize = 3;
const READS: usize = 12;
const INTERVAL: Duration = Duration::from_millis(15);

fn query(handle: &mut dyn Handle) -> Option<Status> {
    let mut request = [0; REPORT_SIZE];
    request[0] = REQUEST_ID;
    request[1..3].copy_from_slice(&BATTERY);
    for _ in 0..TRIES {
        handle.set_output(&request).ok()?;
        if let Some(status) = fetch(handle, REPLY_ID, READS, INTERVAL, parse) {
            return Some(status);
        }
    }
    // The receiver took every request, and has nothing from the headset.
    Some(Status::Off)
}

fn parse(report: &[u8]) -> Option<Status> {
    let report: &[u8; 14] = report.first_chunk()?;
    let &[
        REPLY_ID,
        command @ ..,
        _size,
        _,
        _,
        percent,
        power,
        is_critical,
        _,
        _,
        critical_percent,
        _,
        checksum,
    ] = report
    else {
        return None;
    };
    if command != BATTERY || percent == 0 || checksum != xor(&report[3..13]) {
        return None;
    }
    let percent = if is_critical == 1 {
        critical_percent
    } else {
        percent
    };
    exact(percent, charging(power == 1))
}

#[cfg(test)]
mod tests {
    use super::super::request::tests::{collection, read};
    use super::REPORT_SIZE;

    fn headset(reply: [u8; 14]) -> String {
        let receiver = collection(0xff13, 1, REPORT_SIZE);
        read("alienware-aw920h", 0, receiver, move |request| {
            assert_eq!(request[..3], [6, 0xc0, 0x0a]);
            vec![vec![7, 0, 0x80], reply.to_vec()]
        })
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        // The reply of a real AW920H.
        let reply = [
            0x07, 0xc0, 0x0a, 0x09, 0x00, 0x01, 0x5f, 0x00, 0x00, 0x1c, 0x10, 0x5f, 0x02, 0x06,
        ];
        assert_eq!(headset(reply), "95% · Not charging");
        let mut broken = reply;
        broken[6] = 0x50;
        assert_eq!(headset(broken), "Off");
    }
}
