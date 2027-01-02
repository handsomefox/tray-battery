//! The Centurion protocol of newer Logitech headsets, such as the PRO X 2.
//!
//! The receiver has features with an index each, like an HID++ device. One of
//! them is a bridge, which passes requests on to the headset. The headset has
//! features of its own behind it.

use std::sync::atomic::AtomicBool;
use std::time::Duration;

use crate::battery::Power;
use crate::drivers::Driver;
use crate::drivers::request::{exact, send};
use crate::hid::{Access, Capabilities, Handle, HardwareId, wait_for};
use crate::reading::Status;

const REPORT_SIZE: usize = 64;
const REPLY_TIMEOUT: Duration = Duration::from_millis(1500);

/// The feature that finds the index of every other one.
const ROOT: u8 = 0;
/// The number that answers belong to, in the low half of the function byte.
const SOFTWARE: u8 = 0x01;
const BRIDGE: [u8; 2] = [0x00, 0x03];
const BATTERY: [u8; 2] = [0x01, 0x04];

/// A headset, by how its reports start.
pub(super) struct Centurion {
    prefix: &'static [u8],
    /// Whether a headset without the battery feature may get the request of
    /// [`older_firmware`].
    has_older_firmware: bool,
}

impl Centurion {
    pub(super) const PRO_X_2: Self = Self {
        prefix: &[0x51],
        has_older_firmware: true,
    };
    pub(super) const OTHERS: Self = Self {
        prefix: &[0x50, 0x23],
        has_older_firmware: false,
    };
}

impl Driver for Centurion {
    fn access(&self) -> Access {
        Access::ReadWrite
    }

    fn supports(&self, collection: Capabilities) -> bool {
        (collection.usage.page, collection.usage.id) == (0xffa0, 1)
            && collection.input_size >= REPORT_SIZE
            && collection.output_size >= REPORT_SIZE
    }

    fn read(&self, _: HardwareId, handle: &mut dyn Handle, _: &AtomicBool) -> Status {
        self.query(handle).unwrap_or(Status::Unavailable)
    }
}

impl Centurion {
    fn query(&self, handle: &mut dyn Handle) -> Option<Status> {
        let bridge = self.find_bridge(handle)?;
        let battery = match self.ask_headset(handle, bridge, ROOT, &BATTERY)? {
            Answer::Data([0, ..]) if self.has_older_firmware => return older_firmware(handle),
            Answer::Data([0, ..]) => return None,
            Answer::Data([index, ..]) => index,
            Answer::Off => return Some(Status::Off),
        };
        match self.ask_headset(handle, bridge, battery, &[])? {
            Answer::Data([percent, _, state]) => {
                let power = match state {
                    0 => Some(Power::NotCharging),
                    1 | 2 => Some(Power::Charging),
                    3 => Some(Power::Full),
                    _ => None,
                };
                exact(percent, power)
            }
            Answer::Off => Some(Status::Off),
        }
    }

    fn find_bridge(&self, handle: &mut dyn Handle) -> Option<u8> {
        send(handle, &self.frame(&[ROOT, SOFTWARE], &BRIDGE))?;
        wait_for(handle, REPLY_TIMEOUT, |report| {
            match self.payload(report)? {
                [ROOT, _, index, ..] => Some(*index),
                _ => None,
            }
        })
        .filter(|index| *index != 0)
    }

    /// Calls the first function of a feature of the headset.
    fn ask_headset(
        &self,
        handle: &mut dyn Handle,
        bridge: u8,
        feature: u8,
        parameters: &[u8],
    ) -> Option<Answer> {
        /// The bridge has one function, and the low half of the byte says who
        /// sent the message.
        const REQUEST: u8 = 0x11;
        const RESPONSE: u8 = 0x10;
        const DISCONNECTED: u8 = 0x00;
        const ERROR: u8 = 0xff;
        let size = u8::try_from(3 + parameters.len()).ok()?;
        let header = [bridge, REQUEST, 0, size, 0, feature, SOFTWARE];
        send(handle, &self.frame(&header, parameters))?;
        let mut is_accepted = false;
        let answer = wait_for(handle, REPLY_TIMEOUT, |report| {
            let payload = self.payload(report)?;
            if payload.starts_with(&[ERROR, bridge, REQUEST])
                || payload.starts_with(&[bridge, DISCONNECTED, 0, 0])
            {
                return Some(Answer::Off);
            }
            let (&[from, kind], rest) = payload.split_first_chunk()?;
            match (kind, rest) {
                _ if from != bridge => None,
                (REQUEST, _) => {
                    is_accepted = true;
                    None
                }
                (RESPONSE, &[_, _, 0, ERROR, refused, ..]) if refused == feature => {
                    Some(Answer::Off)
                }
                (RESPONSE, [_, _, 0, from, _, data @ ..]) if *from == feature => {
                    let mut start = [0; _];
                    for (to, from) in start.iter_mut().zip(data) {
                        *to = *from;
                    }
                    Some(Answer::Data(start))
                }
                _ => None,
            }
        });
        // The receiver took the request, and the headset never answered.
        answer.or_else(|| is_accepted.then_some(Answer::Off))
    }

    /// The size in a frame counts the zero after it.
    fn frame(&self, header: &[u8], parameters: &[u8]) -> Vec<u8> {
        let size = header.len() + parameters.len() + 1;
        let size = u8::try_from(size).expect("a request is short");
        [self.prefix, &[size, 0], header, parameters].concat()
    }

    fn payload<'a>(&self, report: &'a [u8]) -> Option<&'a [u8]> {
        let [size, _, payload @ ..] = report.strip_prefix(self.prefix)? else {
            return None;
        };
        payload.get(..usize::from(*size).checked_sub(1)?)
    }
}

enum Answer {
    /// The start of the data.
    Data([u8; 3]),
    /// The headset is off or out of reach.
    Off,
}

/// Reads a PRO X 2 that does not have the battery feature yet.
fn older_firmware(handle: &mut dyn Handle) -> Option<Status> {
    const REQUEST: [u8; 10] = [0x51, 0x08, 0x00, 0x03, 0x1a, 0x00, 0x03, 0x00, 0x04, 0x0a];
    const CHARGING: u8 = 2;
    send(handle, &REQUEST)?;
    wait_for(handle, REPLY_TIMEOUT, |report| match *report {
        [0x51, 0x05, _, _, _, _, 0, ..] => Some(Status::Off),
        [0x51, 0x0b, _, _, _, _, _, _, 0x04, _, percent, _, state, ..] => exact(
            percent,
            crate::drivers::request::charging(state == CHARGING),
        ),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::drivers::request::tests::{collection, read};

    /// Puts a payload in a frame of a G522.
    fn frame(payload: &[u8]) -> Vec<u8> {
        let size = u8::try_from(payload.len() + 1).unwrap();
        let mut report = [&[0x50, 0x23, size, 0], payload].concat();
        report.resize(64, 0);
        report
    }

    /// A receiver with its bridge at 5, and a headset with its battery at 9.
    fn headset(answer: &'static [u8]) -> String {
        read(
            "logitech-g522",
            0,
            collection(0xffa0, 1, 64),
            move |request| match request[..11] {
                [0x50, 0x23, 5, 0, 0, 1, 0, 3, ..] => vec![frame(&[0, 1, 5])],
                [0x50, 0x23, 10, 0, 5, 0x11, 0, 5, 0, 0, 1] => {
                    assert_eq!(request[11..13], [1, 4]);
                    vec![frame(&[5, 0x11]), frame(&[5, 0x10, 0, 6, 0, 0, 1, 9])]
                }
                [0x50, 0x23, 8, 0, 5, 0x11, 0, 3, 0, 9, 1] => {
                    vec![frame(&[5, 0x11]), frame(answer)]
                }
                _ => panic!("unknown request {request:x?}"),
            },
        )
    }

    #[test]
    fn reads_the_battery_through_the_bridge() {
        for (answer, expected) in [
            (
                &[5, 0x10, 0, 6, 0, 9, 1, 77, 0, 0][..],
                "77% · Not charging",
            ),
            (&[5, 0x10, 0, 6, 0, 9, 1, 77, 0, 2], "77% · Charging"),
            (&[5, 0x10, 0, 6, 0, 9, 1, 100, 0, 3], "100% · Full"),
            (&[5, 0x10, 0, 6, 0, 0xff, 9, 2], "Off"),
            (&[5, 0, 0, 0], "Off"),
            // Nothing after the receiver took the request.
            (&[7, 1], "Off"),
        ] {
            assert_eq!(headset(answer), expected);
        }
    }

    #[test]
    fn a_pro_x_2_with_older_firmware_has_another_request() {
        let text = read(
            "logitech-g-pro-x-2",
            0,
            collection(0xffa0, 1, 64),
            |request| {
                let mut reply = match request[..10] {
                    [0x51, 5, 0, 0, 1, 0, 3, ..] => vec![0x51, 4, 0, 0, 1, 5],
                    [0x51, 10, 0, 5, 0x11, ..] => vec![0x51, 9, 0, 5, 0x10, 0, 6, 0, 0, 1, 0],
                    [0x51, 8, 0, 3, 0x1a, 0, 3, 0, 4, 0x0a] => {
                        vec![0x51, 0x0b, 0, 0, 0, 0, 0, 0, 4, 0, 62, 0, 2]
                    }
                    _ => panic!("unknown request {request:x?}"),
                };
                reply.resize(64, 0);
                vec![reply]
            },
        );
        assert_eq!(text, "62% · Charging");
    }
}
