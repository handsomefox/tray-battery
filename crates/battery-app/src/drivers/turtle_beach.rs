//! Turtle Beach Stealth 700 Gen 3, through its USB transmitter or a cable.
//!
//! The chip from Airoha answers web requests in the `CoAP` format. The headset
//! describes its state in a JSON document, where the key 240 is the battery.

use std::thread;
use std::time::Duration;

use super::request::{Protocol, exact, fetch, send};
use super::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::Status;

const VENDOR: u16 = 0x10f5;

pub(super) const HEADSETS: &[Device] = &[Device::hid(
    Kind::Headset,
    "stealth-700-gen-3",
    "Turtle Beach Stealth 700 Gen 3",
    &[
        HardwareId::usb(VENDOR, 0x2253),
        HardwareId::receiver(VENDOR, 0x2251),
        HardwareId::receiver(VENDOR, 0x2262),
        HardwareId::receiver(VENDOR, 0x2267),
        HardwareId::receiver(VENDOR, 0x226b),
    ],
    &Protocol {
        access: Access::ReadWrite,
        supports: |collection| {
            (collection.usage.page, collection.usage.id) == (0xff13, 1)
                && collection.input_size > 0
                && collection.output_size > GET_STATE.len()
        },
        read: |_, handle| query(handle),
    },
)];

/// Starts the part of the chip that answers web requests. The software from
/// Turtle Beach sends this each time as well.
const START: [u8; 9] = [0x06, 6, 0, 0x05, 0x5a, 0x02, 0x00, 0x42, 0x99];
/// `GET /GSI`.
const GET_STATE: [u8; 17] = [
    0x06, 14, 0, 0x05, 0x5a, 0x0a, 0x00, 0x02, 0x99, 0x40, 0x01, 0x00, 0x01, 0xb3, b'G', b'S', b'I',
];
const START_DELAY: Duration = Duration::from_millis(300);

const REPLY_ID: u8 = 0x07;
const TRIES: usize = 30;
const INTERVAL: Duration = Duration::from_millis(30);
/// Enough reports to empty the queue of older answers.
const OLD_REPORTS: usize = 5;

fn query(handle: &mut dyn Handle) -> Option<Status> {
    send(handle, &START)?;
    thread::sleep(START_DELAY);
    fetch(
        handle,
        REPLY_ID,
        OLD_REPORTS,
        Duration::ZERO,
        |_| None::<()>,
    );
    send(handle, &GET_STATE)?;
    // The document comes in pieces.
    let mut document = Vec::new();
    let percent = fetch(handle, REPLY_ID, TRIES, INTERVAL, |report| {
        let [REPLY_ID, size, _, piece @ ..] = report else {
            return None;
        };
        document.extend_from_slice(piece.get(..usize::from(*size))?);
        percent(&document)
    })?;
    exact(percent, None)
}

fn percent(document: &[u8]) -> Option<u8> {
    let document = String::from_utf8_lossy(document);
    let (_, state) = document.split_once("\"GSI\"")?;
    let (_, value) = state.split_once("\"240\":\"")?;
    let (value, _) = value.split_once('"')?;
    value.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::super::request::tests::{collection, read};

    #[test]
    fn puts_the_document_together() {
        let transmitter = collection(0xff13, 1, 62);
        let text = read("stealth-700-gen-3", 1, transmitter, |request| {
            if request[1] == 6 {
                return vec![];
            }
            assert_eq!(request[14..17], *b"GSI");
            let piece = |text: &str| {
                let size = u8::try_from(text.len()).unwrap();
                [&[7, size, 0], text.as_bytes(), b"left over"].concat()
            };
            vec![
                piece(r#"{"OR":"GSI","KVP":{"250":"0","24"#),
                vec![7, 0, 0],
                piece(r#"0":"87","3":"1"}}"#),
            ]
        });
        assert_eq!(text, "87%");
    }
}
