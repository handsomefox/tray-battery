//! `HyperX` Cloud II Wireless, through its USB receiver. Kingston sold it first
//! and HP does now, each with a receiver of its own.

use super::{COMMANDS, VENDOR};
use crate::drivers::request::{Protocol, ask, charging, exact};
use crate::drivers::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::Status;

const KINGSTON: HardwareId = HardwareId::receiver(0x0951, 0x1718);

pub(super) const DEVICE: Device = Device::hid(
    Kind::Headset,
    "cloud-ii-wireless",
    "HyperX Cloud II Wireless",
    &[
        HardwareId::receiver(VENDOR, 0x0696),
        HardwareId::receiver(VENDOR, 0x018b),
        KINGSTON,
    ],
    &Protocol {
        access: Access::ReadWrite,
        supports: |collection| {
            (collection.usage.page, collection.usage.id) == (0xff90, 0x0303)
                || collection.usage == COMMANDS
        },
        read: |hardware, handle| {
            if hardware == KINGSTON {
                query_kingston(handle)
            } else {
                query(handle)
            }
        },
    },
);

/// Both receivers number their queries the same way, and answer the one for the
/// level at the same place.
const LEVEL: u8 = 0x02;
const CHARGING: u8 = 0x03;
const PERCENT: usize = 7;

fn query(handle: &mut dyn Handle) -> Option<Status> {
    let mut query = |query| {
        let request = [0x06, 0xff, 0xbb, query];
        ask(handle, &request, &request)
    };
    let percent = query(LEVEL)?[PERCENT];
    exact(
        percent,
        query(CHARGING).map(|reply| charging(reply[4] == 1)),
    )
}

/// This receiver ignores a request unless its input report was read first, and
/// takes one request each time it is opened. So there is no charging state.
fn query_kingston(handle: &mut dyn Handle) -> Option<Status> {
    const REQUEST: [u8; 16] = [
        0x06, 0x00, 0x02, 0x00, 0x9a, 0x00, 0x00, 0x68, 0x4a, 0x8e, 0x0a, 0x00, 0x00, 0x00, 0xbb,
        LEVEL,
    ];
    let mut report = vec![0; handle.capabilities().input_size];
    *report.first_mut()? = REQUEST[0];
    // Only the attempt matters.
    let _ = handle.get_input(&mut report);
    let reply = ask(handle, &REQUEST, &[0x0b, 0x00, 0xbb, LEVEL])?;
    exact(reply[PERCENT], None)
}

#[cfg(test)]
mod tests {
    use crate::drivers::request::tests::{collection, read};

    const KEY: &str = "cloud-ii-wireless";

    #[test]
    fn reads_the_level_and_the_power_state() {
        let respond = |charging| {
            move |request: &[u8]| {
                assert_eq!(request[..3], [6, 0xff, 0xbb]);
                vec![match request[3] {
                    2 => vec![6, 0xff, 0xbb, 2, 0, 0x0f, 0xa0, 81],
                    _ => vec![6, 0xff, 0xbb, 3, charging, 0, 0, 0],
                }]
            }
        };
        let headset = collection(0xff90, 0x0303, 52);
        assert_eq!(read(KEY, 0, headset, respond(1)), "81% · Charging");
        assert_eq!(read(KEY, 0, headset, respond(0)), "81% · Not charging");
    }

    #[test]
    fn the_receiver_from_kingston_has_its_own_request() {
        let text = read(KEY, 2, collection(0xff13, 1, 62), |request| {
            assert_eq!(request[14..16], [0xbb, 2]);
            vec![vec![11, 0, 0xbb, 2, 0, 0, 0, 64]]
        });
        assert_eq!(text, "64%");
    }
}
