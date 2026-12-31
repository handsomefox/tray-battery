//! Viper V3 Pro vendor feature reports on the generic desktop mouse collection.
use super::{Battery, Power};
use std::time::Duration;

const FULL: u16 = u8::MAX as u16;
const REPORT_SIZE: usize = 91;
const TRANSACTION_ID: u8 = 0x1f;
const POWER_CLASS: u8 = 0x07;
const PAYLOAD_BYTES: u8 = 2;
const SUCCESS: u8 = 2;
const UNSUPPORTED: u8 = 5;
const RESPONSE_DELAYS_MS: [u64; 4] = [80, 150, 250, 500];

// The report ID precedes the vendor header. The XOR excludes the status,
// transaction ID, checksum itself and final reserved byte.
const STATUS: usize = 1;
const TRANSACTION: usize = 2;
const SIZE: usize = 6;
const CLASS: usize = 7;
const COMMAND: usize = 8;
const VALUE: usize = 10;
const CHECKSUM: usize = REPORT_SIZE - 2;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Query {
    Level = 0x80,
    Charging = 0x84,
}

impl Query {
    fn request(self, size: usize) -> Vec<u8> {
        let mut packet = vec![0; size];
        packet[TRANSACTION] = TRANSACTION_ID;
        packet[SIZE] = PAYLOAD_BYTES;
        packet[CLASS] = POWER_CLASS;
        packet[COMMAND] = self as u8;
        packet[CHECKSUM] = packet[TRANSACTION + 1..CHECKSUM]
            .iter()
            .fold(0, |sum, byte| sum ^ byte);
        packet
    }

    fn read(
        self,
        size: usize,
        exchange: &mut impl FnMut(&mut [u8], Duration) -> bool,
    ) -> Option<u8> {
        let mut last = None;
        for delay in RESPONSE_DELAYS_MS {
            let mut report = self.request(size);
            if !exchange(&mut report, Duration::from_millis(delay)) {
                continue;
            }
            if report[STATUS] == UNSUPPORTED {
                return None;
            }
            let matches = report[STATUS] == SUCCESS
                && report[CLASS] == POWER_CLASS
                && report[COMMAND] == self as u8;
            last = matches.then_some(report[VALUE]);
            match (self, last) {
                (Self::Level, Some(1..)) | (Self::Charging, Some(0 | 1)) => return last,
                _ => {}
            }
        }
        last
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Link {
    Cable,
    Receiver,
}

fn battery(
    size: usize,
    link: Link,
    mut exchange: impl FnMut(&mut [u8], Duration) -> bool,
) -> Option<Battery> {
    if size < REPORT_SIZE {
        return None;
    }
    let raw = Query::Level.read(size, &mut exchange)?;
    // A sleeping mouse may return zero. Only the cable makes zero reliable.
    if raw == 0 && link == Link::Receiver {
        return None;
    }
    let power = Query::Charging
        .read(size, &mut exchange)
        .and_then(Power::from_flag)
        .unwrap_or(Power::Unknown);
    let rounded = (u16::from(raw) * 100 + FULL / 2) / FULL;
    Battery::new(u8::try_from(rounded).ok()?, power)
}

#[cfg(windows)]
fn read(io: &crate::hid::Feature, link: Link) -> Option<Battery> {
    const GENERIC_DESKTOP: u16 = 1;
    const MOUSE: u16 = 2;
    if io.usage() != (GENERIC_DESKTOP, MOUSE) {
        return None;
    }
    battery(io.size(), link, |packet, delay| io.exchange(packet, delay))
}

#[cfg(windows)]
pub(super) const DEVICE: super::Device = super::Device {
    key: "viper-v3-pro",
    name: "Razer Viper V3 Pro",
    short: "Viper",

    targets: &[
        super::Target {
            id: "vid_1532&pid_00c0",

            connection: "USB · ",
            probe: super::Probe::Feature(|io| read(io, Link::Cable)),
        },
        super::Target {
            id: "vid_1532&pid_00c1",

            connection: "Wireless · ",
            probe: super::Probe::Feature(|io| read(io, Link::Receiver)),
        },
    ],
};
#[cfg(test)]
mod tests {
    use super::*;

    fn mouse(raw: u8, flag: u8, wired: bool) -> Option<Battery> {
        battery(
            93,
            if wired { Link::Cable } else { Link::Receiver },
            |packet, _| {
                assert_eq!(packet.len(), 93);
                assert_eq!(&packet[..8], &[0, 0, 31, 0, 0, 0, 2, 7]);
                assert_eq!(packet[89], if packet[8] == 128 { 0x85 } else { 0x81 });
                packet[1] = 2;
                packet[10] = match packet[8] {
                    128 => raw,
                    132 => flag,
                    _ => unreachable!(),
                };
                true
            },
        )
    }

    #[test]
    fn mouse_states() {
        assert_eq!(
            mouse(166, 0, false).unwrap().to_string(),
            "65% · Not charging"
        );
        assert_eq!(mouse(255, 1, true).unwrap().to_string(), "100% · Charging");
        assert_eq!(mouse(0, 1, true).unwrap().percent, 0);
        assert_eq!(mouse(0, 0, false), None);
        assert_eq!(
            mouse(128, 2, false),
            Some(Battery {
                percent: 50,
                power: Power::Unknown
            })
        );
        assert_eq!(battery(90, Link::Cable, |_, _| unreachable!()), None);
    }

    #[test]
    fn retries_stale_and_zero_reports_but_stops_on_failure() {
        let mut delays = vec![];
        let reading = battery(91, Link::Receiver, |packet, delay| {
            delays.push(delay.as_millis());
            packet[1] = 2;
            match delays.len() {
                1 => packet[8] = 132,
                2 => packet[10] = 0,
                3 => packet[10] = 200,
                _ => packet[1] = 5,
            }
            true
        });
        assert_eq!(delays, [80, 150, 250, 80]);
        assert_eq!(
            reading,
            Some(Battery {
                percent: 78,
                power: Power::Unknown
            })
        );
    }
}
