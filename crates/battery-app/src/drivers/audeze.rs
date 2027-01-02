//! Audeze Maxwell headsets, through a USB receiver or a cable.
//!
//! The chip from Airoha wraps its messages in reports of 62 bytes. A receiver
//! can get stuck and answer with empty reports until it is plugged in again.

use std::time::Duration;

use super::request::{Protocol, exact, fetch, send};
use super::{Device, Kind};
use crate::battery::Power;
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::{Connection, Status};

const VENDOR: u16 = 0x3329;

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
                    && collection.input_size > 0
            },
            read: |hardware, handle| query(hardware, handle),
        },
    )
}

pub(super) const HEADSETS: &[Device] = &[
    headset(
        "audeze-maxwell",
        "Audeze Maxwell",
        &[
            HardwareId::usb(VENDOR, 0x4b1a),
            HardwareId::receiver(VENDOR, 0x4b19),
            // The model for Xbox.
            HardwareId::usb(VENDOR, 0x4b1e),
            HardwareId::receiver(VENDOR, 0x4b18),
        ],
    ),
    headset(
        "audeze-maxwell-2",
        "Audeze Maxwell 2",
        &[
            HardwareId::receiver(VENDOR, 0x4b29),
            HardwareId::receiver(VENDOR, 0x4b28),
            HardwareId::receiver(VENDOR, 0x4ba9),
            HardwareId::receiver(VENDOR, 0x4ba8),
        ],
    ),
];

fn query(hardware: HardwareId, handle: &mut dyn Handle) -> Option<Status> {
    /// Asks for the battery level.
    const REQUEST: [u8; 9] = [0x06, 0x07, 0x80, 0x05, 0x5a, 0x03, 0x00, 0xd6, 0x0c];
    const REPLY_ID: u8 = 0x07;
    const TRIES: usize = 10;
    const INTERVAL: Duration = Duration::from_millis(60);
    send(handle, &REQUEST)?;
    let percent = fetch(handle, REPLY_ID, TRIES, INTERVAL, parse)?;
    // The headset always charges on its cable.
    let power = (hardware.connection == Connection::Usb).then_some(Power::Charging);
    exact(percent, power)
}

/// The second byte of a report counts the new bytes in it. What follows them is
/// left over from older answers, and can be from before the headset was off.
fn parse(report: &[u8]) -> Option<u8> {
    const LEVEL: [u8; 7] = [0x5d, 0x05, 0x00, 0xd6, 0x0c, 0x00, 0x00];
    let [_, size, _, messages @ ..] = report else {
        return None;
    };
    messages
        .get(..usize::from(*size))?
        .windows(LEVEL.len() + 1)
        .filter_map(|window| window.strip_prefix(&LEVEL)?.first().copied())
        // The headset says 0% for a moment after it turns on.
        .rfind(|percent| *percent > 0)
}

#[cfg(test)]
mod tests {
    use super::super::request::tests::{collection, read};

    /// The bytes that a receiver sent for 68%, with an older 69% after them.
    const REPLY: [u8; 36] = [
        0x07, 0x10, 0x80, 0x05, 0x5b, 0x03, 0x00, 0xd6, 0x0c, 0x00, 0x05, 0x5d, 0x05, 0x00, 0xd6,
        0x0c, 0x00, 0x00, 0x44, 0x01, 0x4a, 0xae, 0x2b, 0xd3, 0x05, 0x5d, 0x05, 0x00, 0xd6, 0x0c,
        0x00, 0x00, 0x45, 0x00, 0x00, 0x00,
    ];

    fn headset(entry: usize, reply: [u8; 36]) -> String {
        let receiver = collection(0xff13, 1, 62);
        read("audeze-maxwell", entry, receiver, move |request| {
            assert_eq!(request[..9], [6, 7, 0x80, 5, 0x5a, 3, 0, 0xd6, 0x0c]);
            vec![vec![7, 0, 0x80], reply.to_vec()]
        })
    }

    #[test]
    fn reads_only_the_new_part_of_a_report() {
        assert_eq!(headset(1, REPLY), "68%");
        assert_eq!(headset(0, REPLY), "68% · Charging");
        let mut old = REPLY;
        old[1] = 0;
        assert_eq!(headset(1, old), "Unavailable");
    }
}
