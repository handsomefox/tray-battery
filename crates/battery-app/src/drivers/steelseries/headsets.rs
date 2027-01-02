//! `SteelSeries` Arctis headsets, through their USB receivers or base stations.
//!
//! Every generation has requests of its own. The product IDs and the replies
//! come from the Linux driver `hid-steelseries-arctis`,
//! [HeadsetControl](https://github.com/Sapd/HeadsetControl), and
//! [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).
//! A receiver that does not number its reports starts them with zero.

use std::thread;
use std::time::Duration;

use super::VENDOR;
use crate::battery::{Percentage, Power};
use crate::drivers::request::{Protocol, ask, ask_for, charging, exact, step};
use crate::drivers::{Device, Kind};
use crate::hid::{Access, Capabilities, Handle, HardwareId};
use crate::reading::Status;

const fn headset(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
    driver: &'static Protocol,
) -> Device {
    Device::hid(Kind::Headset, key, name, hardware, driver)
}

const fn receiver(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product)
}

pub(in crate::drivers) const HEADSETS: &[Device] = &[
    headset(
        "arctis-1-wireless",
        "SteelSeries Arctis 1 Wireless",
        &[receiver(0x12b3), receiver(0x12b6), receiver(0x12d7)],
        &ARCTIS_1,
    ),
    headset(
        "arctis-7",
        "SteelSeries Arctis 7",
        &[receiver(0x1260), receiver(0x12ad)],
        &ARCTIS_7,
    ),
    headset(
        "arctis-7-plus",
        "SteelSeries Arctis 7+",
        &[
            receiver(0x220e),
            receiver(0x2212),
            receiver(0x2216),
            receiver(0x2236),
        ],
        &ARCTIS_7_PLUS,
    ),
    headset(
        "arctis-9",
        "SteelSeries Arctis 9",
        &[receiver(0x12c2).on_interface(0)],
        &ARCTIS_9,
    ),
    headset(
        "arctis-pro",
        "SteelSeries Arctis Pro",
        &[receiver(0x1252)],
        &ARCTIS_7,
    ),
    headset(
        "arctis-pro-wireless",
        "SteelSeries Arctis Pro Wireless",
        &[receiver(0x1290).on_interface(0)],
        &ARCTIS_PRO_WIRELESS,
    ),
    headset(
        "arctis-nova-3p-wireless",
        "SteelSeries Arctis Nova 3P Wireless",
        &[receiver(0x2269), receiver(0x226d)],
        &NOVA_5,
    ),
    headset(
        "arctis-nova-5",
        "SteelSeries Arctis Nova 5",
        &[
            receiver(0x2232),
            // The model for Xbox.
            receiver(0x2253),
            receiver(0x2255),
            receiver(0x2264),
        ],
        &NOVA_5,
    ),
    headset(
        "arctis-nova-7",
        "SteelSeries Arctis Nova 7",
        &[
            receiver(0x2202),
            // The models for Xbox and for PlayStation.
            receiver(0x2206),
            receiver(0x22a4),
            receiver(0x220a),
            // Diablo IV and World of Warcraft.
            receiver(0x223a),
            receiver(0x227a),
        ],
        &NOVA_7,
    ),
    headset(
        "arctis-nova-7-gen-2",
        "SteelSeries Arctis Nova 7 Gen 2",
        &[
            receiver(0x22a1),
            receiver(0x227e),
            receiver(0x2258),
            receiver(0x229e),
            receiver(0x22ad),
            receiver(0x22a5),
            receiver(0x22a7),
            receiver(0x22a9),
            receiver(0x22ab),
        ],
        &NOVA_7_GEN_2,
    ),
    headset(
        "arctis-nova-pro-wireless",
        "SteelSeries Arctis Nova Pro Wireless",
        &[
            receiver(0x12e0).on_interface(4),
            receiver(0x12e5).on_interface(4),
            receiver(0x225d).on_interface(4),
        ],
        &NOVA_PRO_WIRELESS,
    ),
];

const fn protocol(
    supports: fn(Capabilities) -> bool,
    read: fn(HardwareId, &mut dyn Handle) -> Option<Status>,
) -> Protocol {
    Protocol {
        access: Access::ReadWrite,
        supports,
        read,
    }
}

const fn is_arctis(collection: Capabilities) -> bool {
    matches!(
        (collection.usage.page, collection.usage.id),
        (0xff43, 0x0202)
    )
}

const fn is_nova(collection: Capabilities) -> bool {
    matches!(
        (collection.usage.page, collection.usage.id),
        (0xffc0, 0x0001)
    )
}

/// For a receiver whose interface number finds the collection.
const fn takes_reports(collection: Capabilities) -> bool {
    collection.output_size > 0 && collection.input_size > 0
}

const ARCTIS_1: Protocol = protocol(is_arctis, |_, handle| {
    const BATTERY: [u8; 2] = [0x06, 0x12];
    const OFF: u8 = 1;
    match ask(handle, &BATTERY, &BATTERY)? {
        [_, _, OFF, ..] => Some(Status::Off),
        [_, _, _, percent, ..] => exact(percent, None),
    }
});

const ARCTIS_7: Protocol = protocol(is_arctis, |_, handle| {
    const LINK: [u8; 2] = [0x06, 0x14];
    const BATTERY: [u8; 2] = [0x06, 0x18];
    const ON: u8 = 3;
    if ask(handle, &LINK, &LINK)?[2] != ON {
        return Some(Status::Off);
    }
    // A full battery can read a little above 100.
    let percent = ask(handle, &BATTERY, &BATTERY)?[2];
    exact(percent.min(Percentage::FULL.get()), None)
});

const ARCTIS_9: Protocol = protocol(takes_reports, |_, handle| {
    const BATTERY: [u8; 2] = [0x00, 0x20];
    const EMPTY: u8 = 0x64;
    const FULL: u8 = 0x9a;
    let reply = ask_for(handle, &BATTERY, |reply| matches!(reply[1], 0xaa | 0x55))?;
    let [_, 0xaa, 0x01, _, raw, power, ..] = reply else {
        return Some(Status::Off);
    };
    let filled = raw.clamp(EMPTY, FULL) - EMPTY;
    step(filled, FULL - EMPTY, charging(power == 1))
});

const ARCTIS_PRO_WIRELESS: Protocol = protocol(takes_reports, |_, handle| {
    const LINK: [u8; 3] = [0x00, 0x41, 0xaa];
    const BATTERY: [u8; 3] = [0x00, 0x40, 0xaa];
    const ON: [u8; 2] = [0x04, 0x02];
    const LEVELS: u8 = 4;
    /// Without a pause, the base station can stop answering.
    const PAUSE: Duration = Duration::from_millis(100);
    let link = ask(handle, &LINK, &[0])?;
    if link[1..3] != ON {
        return Some(Status::Off);
    }
    thread::sleep(PAUSE);
    step(ask(handle, &BATTERY, &[0])?[1], LEVELS, None)
});

/// What the headsets with a Nova receiver, and the 7+, answer.
const NOVA_BATTERY: [u8; 2] = [0x00, 0xb0];
/// The levels of those that give no percentage.
const NOVA_LEVELS: u8 = 4;

const ARCTIS_7_PLUS: Protocol = protocol(is_nova, |_, handle| {
    const OFF: u8 = 1;
    match ask(handle, &NOVA_BATTERY, &NOVA_BATTERY)? {
        [_, _, OFF, ..] => Some(Status::Off),
        [_, _, _, level, power, ..] => step(level, NOVA_LEVELS, charging(power == 1)),
    }
});

const NOVA_5: Protocol = protocol(is_nova, |_, handle| {
    const OFF: u8 = 2;
    match ask(handle, &NOVA_BATTERY, &NOVA_BATTERY)? {
        [_, _, OFF, ..] => Some(Status::Off),
        [_, _, _, _, percent, power, ..] => exact(percent, charging(power == 1)),
    }
});

const NOVA_7: Protocol = protocol(is_nova, |_, handle| {
    nova_7(handle, |level, power| step(level, NOVA_LEVELS, power))
});

const NOVA_7_GEN_2: Protocol = protocol(is_nova, |_, handle| nova_7(handle, exact));

fn nova_7(handle: &mut dyn Handle, status: fn(u8, Power) -> Option<Status>) -> Option<Status> {
    const OFF: u8 = 0;
    match ask(handle, &NOVA_BATTERY, &NOVA_BATTERY)? {
        [_, _, _, _, OFF, ..] => Some(Status::Off),
        [_, _, _, level, power, ..] => status(level, charging(matches!(power, 1 | 2))),
    }
}

const NOVA_PRO_WIRELESS: Protocol = protocol(takes_reports, |_, handle| {
    const BATTERY: [u8; 2] = [0x06, 0xb0];
    const LEVELS: u8 = 8;
    const LEVEL: usize = 6;
    const STATE: usize = 15;
    const OFF: u8 = 1;
    const CHARGING: u8 = 2;
    let reply = ask(handle, &BATTERY, &BATTERY)?;
    match reply[STATE] {
        OFF => Some(Status::Off),
        state => step(reply[LEVEL], LEVELS, charging(state == CHARGING)),
    }
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::request::tests::{collection, read};

    const ARCTIS: Capabilities = collection(0xff43, 0x0202, 31);
    const NOVA: Capabilities = collection(0xffc0, 0x0001, 65);

    fn answer(key: &str, collection: Capabilities, reply: &[u8]) -> String {
        let reply = reply.to_vec();
        read(key, 0, collection, move |_| vec![reply.clone()])
    }

    #[test]
    fn one_reply_has_the_whole_answer() {
        for (key, collection, reply, expected) in [
            ("arctis-1-wireless", ARCTIS, &[6, 0x12, 0, 80][..], "80%"),
            ("arctis-1-wireless", ARCTIS, &[6, 0x12, 1, 0], "Off"),
            (
                "arctis-9",
                NOVA,
                &[0, 0xaa, 1, 0, 0x9a, 1],
                "~100% · Charging",
            ),
            (
                "arctis-9",
                NOVA,
                &[0, 0xaa, 1, 0, 127, 0],
                "~50% · Not charging",
            ),
            ("arctis-9", NOVA, &[0, 0x55, 3, 0, 0, 0], "Off"),
            (
                "arctis-7-plus",
                NOVA,
                &[0, 0xb0, 3, 2, 1],
                "~50% · Charging",
            ),
            ("arctis-7-plus", NOVA, &[0, 0xb0, 1, 2, 0], "Off"),
            (
                "arctis-nova-5",
                NOVA,
                &[0, 0xb0, 3, 0, 61, 0],
                "61% · Not charging",
            ),
            ("arctis-nova-5", NOVA, &[0, 0xb0, 2, 0, 61, 0], "Off"),
            (
                "arctis-nova-7",
                NOVA,
                &[0, 0xb0, 3, 3, 3],
                "~75% · Not charging",
            ),
            (
                "arctis-nova-7-gen-2",
                NOVA,
                &[0, 0xb0, 3, 88, 1],
                "88% · Charging",
            ),
            ("arctis-nova-7-gen-2", NOVA, &[0, 0xb0, 0, 88, 0], "Off"),
            (
                "arctis-nova-pro-wireless",
                NOVA,
                &[6, 0xb0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 8],
                "~50% · Not charging",
            ),
            (
                "arctis-nova-pro-wireless",
                NOVA,
                &[6, 0xb0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 1],
                "Off",
            ),
        ] {
            assert_eq!(answer(key, collection, reply), expected, "{key}");
        }
    }

    #[test]
    fn some_headsets_say_first_whether_they_are_on() {
        let arctis_7 = |link| {
            read("arctis-7", 0, ARCTIS, move |request| {
                vec![match request[..2] {
                    [6, 0x14] => vec![6, 0x14, link],
                    _ => vec![6, 0x18, 104],
                }]
            })
        };
        assert_eq!(arctis_7(3), "100%");
        assert_eq!(arctis_7(1), "Off");
        let pro = |link| {
            read("arctis-pro-wireless", 0, NOVA, move |request| {
                vec![match request[..3] {
                    [0, 0x41, 0xaa] => vec![0, link, 2],
                    _ => vec![0, 3, 0],
                }]
            })
        };
        assert_eq!(pro(4), "~75%");
        assert_eq!(pro(1), "Off");
    }
}
