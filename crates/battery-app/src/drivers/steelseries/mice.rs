//! `SteelSeries` mice, through their USB receivers or a cable.
//!
//! The product IDs come from
//! [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor)
//! and [rivalcfg](https://github.com/flozz/rivalcfg).

use std::time::Duration;

use super::VENDOR;
use crate::battery::Power;
use crate::drivers::request::{Protocol, Reply, charging, exact, next, send};
use crate::drivers::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::{Connection, Status};

const fn mouse(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
    driver: &'static Protocol,
) -> Device {
    Device::hid(Kind::Mouse, key, name, hardware, driver)
}

const INTERFACE: u8 = 3;

const fn cable(product: u16) -> HardwareId {
    HardwareId::usb(VENDOR, product).on_interface(INTERFACE)
}

const fn receiver(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product).on_interface(INTERFACE)
}

pub(in crate::drivers) const MICE: &[Device] = &[
    mouse(
        "aerox-3-wireless",
        "SteelSeries Aerox 3 Wireless",
        &[
            cable(0x183a),
            receiver(0x1838),
            // CS2 Dragon Lore Edition.
            cable(0x187a),
            receiver(0x1878),
        ],
        &STEPS,
    ),
    mouse(
        "aerox-3-wireless-gen-2",
        "SteelSeries Aerox 3 Wireless Gen 2",
        &[cable(0x1892), receiver(0x1890)],
        &PERCENT,
    ),
    mouse(
        "aerox-5-wireless",
        "SteelSeries Aerox 5 Wireless",
        &[
            cable(0x1854),
            receiver(0x1852),
            // Destiny 2: Lightfall Edition.
            cable(0x185e),
            receiver(0x185c),
            // Diablo IV Edition.
            receiver(0x1860),
        ],
        &STEPS,
    ),
    mouse(
        "aerox-9-wireless",
        "SteelSeries Aerox 9 Wireless",
        &[
            cable(0x185a),
            receiver(0x1858),
            // World of Warcraft Edition.
            receiver(0x1874),
        ],
        &STEPS,
    ),
    mouse(
        "prime-wireless",
        "SteelSeries Prime Wireless",
        &[cable(0x1842), receiver(0x1840)],
        &STEPS,
    ),
    mouse(
        "prime-mini-wireless",
        "SteelSeries Prime Mini Wireless",
        &[cable(0x184a), receiver(0x1848)],
        &STEPS,
    ),
    mouse(
        "rival-3-wireless",
        "SteelSeries Rival 3 Wireless",
        &[receiver(0x1830)],
        &RIVAL,
    ),
    mouse(
        "rival-3-wireless-gen-2",
        "SteelSeries Rival 3 Wireless Gen 2",
        &[receiver(0x1872)],
        &RIVAL,
    ),
];

const fn protocol(read: fn(HardwareId, &mut dyn Handle) -> Option<Status>) -> Protocol {
    Protocol {
        access: Access::ReadWrite,
        supports: |collection| collection.output_size > 0 && collection.input_size > 0,
        read,
    }
}

/// Reports the charge in steps of 5%. They count from 1, because 0 means that
/// the mouse is off.
const STEPS: Protocol = protocol(|hardware, handle| {
    const IS_CHARGING: u8 = 1 << 7;
    battery(hardware, handle, |reply| {
        let state = reply[2];
        match state & !IS_CHARGING {
            0 => Some(Status::Off),
            step => exact(
                (step - 1).checked_mul(5)?,
                charging(state & IS_CHARGING != 0),
            ),
        }
    })
});

/// Reports a percentage.
const PERCENT: Protocol = protocol(|hardware, handle| {
    battery(hardware, handle, |&[_, _, state, percent, ..]| {
        let power = match state {
            0 if percent == 0 && hardware.connection == Connection::Wireless => {
                return Some(Status::Off);
            }
            0 => Power::NotCharging,
            1 => Power::Charging,
            2 => Power::Full,
            _ => return None,
        };
        exact(percent, power)
    })
});

/// Asks an Aerox or a Prime for its battery, and reads the reply with `parse`.
///
/// The receiver answers only the last request that it got, and the software
/// from `SteelSeries` sends requests all the time. So this repeats the request.
fn battery(
    hardware: HardwareId,
    handle: &mut dyn Handle,
    parse: impl Fn(&Reply) -> Option<Status>,
) -> Option<Status> {
    const BATTERY: u8 = 0x92;
    /// Tells the receiver to pass a request on to the mouse.
    const TO_MOUSE: u8 = 0x40;
    const OUT_OF_REACH: [u8; 3] = [0x00, 0x40, 0xff];
    const TRIES: usize = 10;
    const INTERVAL: Duration = Duration::from_millis(100);
    let command = match hardware.connection {
        Connection::Wireless => BATTERY | TO_MOUSE,
        _ => BATTERY,
    };
    let request = [0x00, command];
    for _ in 0..TRIES {
        send(handle, &request)?;
        let reply = next(handle, INTERVAL, |reply| {
            reply.starts_with(&request) || reply.starts_with(&OUT_OF_REACH)
        });
        if let Some(reply) = reply {
            return if reply.starts_with(&request) {
                parse(&reply)
            } else {
                Some(Status::Off)
            };
        }
    }
    None
}

/// The reply to this request does not say what it answers.
const RIVAL: Protocol = protocol(|_, handle| {
    const BATTERY: [u8; 3] = [0x00, 0xaa, 0x01];
    const REPLY_TIMEOUT: Duration = Duration::from_millis(300);
    send(handle, &BATTERY)?;
    let [_, percent, _, power, ..] = next(handle, REPLY_TIMEOUT, |_| true)?;
    exact(percent, charging(power != 0))
});

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use crate::drivers::request::tests::{collection, read};

    fn answer(key: &str, entry: usize, reply: &[u8]) -> String {
        let reply = reply.to_vec();
        let asked = Cell::new(false);
        read(key, entry, collection(0xffc0, 1, 65), move |request| {
            assert_eq!(request[1], [0x92, 0xd2][entry]);
            // The first request gets lost.
            if asked.replace(true) {
                vec![reply.clone()]
            } else {
                vec![]
            }
        })
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        for (key, entry, reply, expected) in [
            (
                "aerox-3-wireless",
                1,
                &[0, 0xd2, 10][..],
                "45% · Not charging",
            ),
            ("aerox-3-wireless", 0, &[0, 0x92, 0x8b], "50% · Charging"),
            ("aerox-3-wireless", 1, &[0, 0xd2, 0], "Off"),
            ("aerox-3-wireless", 1, &[0, 0xd2, 22], "Unavailable"),
            ("aerox-3-wireless", 1, &[0, 0x40, 0xff], "Off"),
            (
                "aerox-3-wireless-gen-2",
                1,
                &[0, 0xd2, 0, 62],
                "62% · Not charging",
            ),
            (
                "aerox-3-wireless-gen-2",
                0,
                &[0, 0x92, 2, 100],
                "100% · Full",
            ),
            ("aerox-3-wireless-gen-2", 1, &[0, 0xd2, 0, 0], "Off"),
            (
                "aerox-3-wireless-gen-2",
                0,
                &[0, 0x92, 1, 0xff],
                "Unavailable",
            ),
        ] {
            assert_eq!(answer(key, entry, reply), expected, "{key} {reply:x?}");
        }
    }

    #[test]
    fn a_rival_answers_without_an_echo() {
        let text = read(
            "rival-3-wireless",
            0,
            collection(0xffc0, 1, 65),
            |request| {
                assert_eq!(request[..3], [0, 0xaa, 1]);
                vec![vec![0, 85, 0, 1]]
            },
        );
        assert_eq!(text, "85% · Charging");
    }
}
