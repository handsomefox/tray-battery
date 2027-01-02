//! Sony INZONE Buds, through their USB receiver.

use std::time::Duration;

use super::VENDOR;
use crate::drivers::request::{Protocol, exact, next, send};
use crate::drivers::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::Status;

pub(super) const DEVICE: Device = Device::hid(
    Kind::Headset,
    "inzone-buds",
    "Sony INZONE Buds",
    &[HardwareId::receiver(VENDOR, 0x0ec2)],
    &Protocol {
        access: Access::ReadWrite,
        supports: |collection| {
            collection.usage.page == 0xff04
                && collection.input_size >= REPORT_SIZE
                && collection.output_size >= REPORT_SIZE
        },
        read: |_, handle| query(handle),
    },
);

const REPORT_SIZE: usize = 64;
/// The buds answer over their radio link, like the headsets.
const REPLY_TIMEOUT: Duration = Duration::from_millis(1200);

/// Asks for the battery levels. The H9 II asks for another topic in the same
/// packet, and the last byte is the sum of those from the seventh on.
const REQUEST: [u8; 14] = [
    0x02, 0x0c, 0x01, 0x00, 0xfc, 0x08, 0x96, 0xc3, 0x41, BATTERY, 0x01, 0x01, 0x00, 0xa0,
];
const BATTERY: u8 = 0x04;

/// Offsets in the reply. Each bud has a state and then a percentage.
mod reply {
    pub(super) const PACKET: usize = 2;
    pub(super) const TOPIC: usize = 9;
    pub(super) const LEFT: usize = 14;
    pub(super) const RIGHT: usize = 16;
}

fn query(handle: &mut dyn Handle) -> Option<Status> {
    /// The bud is in the case.
    const IN_CASE: u8 = 0xff;
    send(handle, &REQUEST)?;
    let report = next(handle, REPLY_TIMEOUT, |report| {
        report[reply::PACKET..].starts_with(&[0x04, 0xff]) && report[reply::TOPIC] == BATTERY
    });
    // With both buds in the case, nothing answers.
    let Some(report) = report else {
        return Some(Status::Off);
    };
    let lowest = report[reply::LEFT].min(report[reply::RIGHT]);
    if lowest == IN_CASE {
        return Some(Status::Off);
    }
    exact(lowest, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::request::tests::{collection, read};

    fn buds(left: u8, right: u8) -> String {
        let receiver = collection(0xff04, 1, REPORT_SIZE);
        read("inzone-buds", 0, receiver, move |request| {
            let sum: u8 = request[6..13]
                .iter()
                .fold(0, |sum, byte| sum.wrapping_add(*byte));
            assert_eq!(request[13], sum);
            vec![vec![
                2, 18, 4, 0xff, 14, 0, 0x96, 0xc3, 0x14, 4, 0x10, 1, 0, 0, left, 0, right, 0, 90,
            ]]
        })
    }

    #[test]
    fn shows_the_lower_bud() {
        assert_eq!(buds(80, 65), "65%");
        assert_eq!(buds(0xff, 65), "65%");
        assert_eq!(buds(0xff, 0xff), "Off");
    }
}
