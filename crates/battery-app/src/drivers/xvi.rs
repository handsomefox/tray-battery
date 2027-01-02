//! Wireless mice from Glorious, LAMZU, and `WLMouse`.
//!
//! They come from one supplier and answer the same battery request. G-Wolves,
//! which uses it too, calls the protocol XVI. The product IDs come from the web
//! drivers of LAMZU and `WLMouse`,
//! [glorious-indicator](https://github.com/ikajdan/glorious-indicator), and
//! [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

use std::thread;
use std::time::Duration;

use super::request::{Protocol, exact};
use super::{Device, Kind};
use crate::battery::Power;
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::{Connection, Status};

const GLORIOUS: u16 = 0x258a;
const LAMZU: u16 = 0x37b0;
/// The first receivers of the Maya X have an ID of their own.
const LAMZU_MAYA_X: u16 = 0x373e;
const WLMOUSE: u16 = 0x36a7;

const fn mouse(key: &'static str, name: &'static str, hardware: &'static [HardwareId]) -> Device {
    Device::hid(Kind::Mouse, key, name, hardware, &MOUSE)
}

pub(super) const MICE: &[Device] = &[
    mouse(
        "glorious-model-d-wireless",
        "Glorious Model D Wireless",
        &[
            HardwareId::usb(GLORIOUS, 0x2012),
            HardwareId::receiver(GLORIOUS, 0x2023),
        ],
    ),
    mouse(
        "glorious-model-d-minus-wireless",
        "Glorious Model D- Wireless",
        &[
            HardwareId::usb(GLORIOUS, 0x2014),
            HardwareId::receiver(GLORIOUS, 0x2025),
        ],
    ),
    mouse(
        "glorious-model-d-2-pro",
        "Glorious Model D 2 PRO",
        &[
            HardwareId::usb(GLORIOUS, 0x201a),
            HardwareId::receiver(GLORIOUS, 0x2034),
            HardwareId::receiver(GLORIOUS, 0x2036),
        ],
    ),
    mouse(
        "glorious-model-o-wireless",
        "Glorious Model O Wireless",
        &[
            HardwareId::usb(GLORIOUS, 0x2011),
            HardwareId::receiver(GLORIOUS, 0x2022),
        ],
    ),
    mouse(
        "glorious-model-o-minus-wireless",
        "Glorious Model O- Wireless",
        &[
            HardwareId::usb(GLORIOUS, 0x2013),
            HardwareId::receiver(GLORIOUS, 0x2024),
        ],
    ),
    mouse(
        "glorious-model-o-2-wireless",
        "Glorious Model O 2 Wireless",
        &[HardwareId::receiver(GLORIOUS, 0x2033)],
    ),
    mouse(
        "lamzu-atlantis-mini",
        "LAMZU Atlantis Mini",
        &[
            HardwareId::usb(LAMZU, 0x0028),
            HardwareId::usb(LAMZU, 0x003e),
            HardwareId::receiver(LAMZU, 0x002b),
            HardwareId::receiver(LAMZU, 0x002a),
            HardwareId::receiver(LAMZU, 0x003f),
        ],
    ),
    mouse(
        "lamzu-atlantis-og-champion",
        "LAMZU Atlantis OG Champion",
        &[
            HardwareId::usb(LAMZU, 0x0025),
            HardwareId::receiver(LAMZU, 0x0027),
        ],
    ),
    mouse(
        "lamzu-inca",
        "LAMZU Inca",
        &[
            HardwareId::usb(LAMZU, 0x0009),
            HardwareId::receiver(LAMZU, 0x000f),
            HardwareId::receiver(LAMZU, 0x0010),
        ],
    ),
    mouse(
        "lamzu-maya",
        "LAMZU Maya",
        &[
            HardwareId::usb(LAMZU, 0x0011),
            HardwareId::usb(LAMZU, 0x003c),
            HardwareId::usb(LAMZU, 0x0050),
            HardwareId::receiver(LAMZU, 0x0013),
            HardwareId::receiver(LAMZU, 0x0015),
        ],
    ),
    mouse(
        "lamzu-maya-m",
        "LAMZU Maya M",
        &[
            HardwareId::usb(LAMZU, 0x002c),
            HardwareId::usb(LAMZU, 0x0052),
        ],
    ),
    mouse(
        "lamzu-maya-x",
        "LAMZU Maya X",
        &[
            HardwareId::usb(LAMZU, 0x003a),
            HardwareId::usb(LAMZU, 0x0044),
            HardwareId::receiver(LAMZU, 0x003b),
            HardwareId::usb(LAMZU_MAYA_X, 0x001c),
            HardwareId::receiver(LAMZU_MAYA_X, 0x001d),
            HardwareId::receiver(LAMZU_MAYA_X, 0x001e),
        ],
    ),
    mouse(
        "lamzu-maya-x-v2",
        "LAMZU Maya X V2",
        &[
            HardwareId::usb(LAMZU, 0x001f),
            HardwareId::receiver(LAMZU_MAYA_X, 0x0016),
        ],
    ),
    mouse(
        "lamzu-mini",
        "LAMZU Mini",
        &[
            HardwareId::usb(LAMZU, 0x0046),
            HardwareId::receiver(LAMZU, 0x0054),
        ],
    ),
    mouse(
        "lamzu-orcus",
        "LAMZU Orcus",
        &[
            HardwareId::usb(LAMZU, 0x0042),
            HardwareId::usb(LAMZU, 0x0056),
        ],
    ),
    mouse(
        "lamzu-paro",
        "LAMZU Paro",
        &[
            HardwareId::usb(LAMZU, 0x0007),
            HardwareId::receiver(LAMZU, 0x000d),
            HardwareId::receiver(LAMZU, 0x000e),
        ],
    ),
    mouse(
        "lamzu-tachi",
        "LAMZU Tachi",
        &[
            HardwareId::usb(LAMZU, 0x0005),
            HardwareId::receiver(LAMZU, 0x000b),
            HardwareId::receiver(LAMZU, 0x000c),
        ],
    ),
    mouse(
        "lamzu-tachi-lite",
        "LAMZU Tachi Lite",
        &[
            HardwareId::usb(LAMZU, 0x001c),
            HardwareId::receiver(LAMZU, 0x001e),
        ],
    ),
    mouse(
        "lamzu-thorn",
        "LAMZU Thorn",
        &[
            HardwareId::usb(LAMZU, 0x0017),
            HardwareId::receiver(LAMZU, 0x0019),
            HardwareId::receiver(LAMZU, 0x001b),
        ],
    ),
    mouse(
        "lamzu-thorn-v2",
        "LAMZU Thorn V2",
        &[
            HardwareId::usb(LAMZU, 0x0021),
            HardwareId::usb(LAMZU, 0x0030),
            HardwareId::usb(LAMZU, 0x0040),
            HardwareId::receiver(LAMZU, 0x0003),
            HardwareId::receiver(LAMZU, 0x0023),
            HardwareId::receiver(LAMZU, 0x0032),
        ],
    ),
    mouse(
        "wlmouse-beast-g",
        "WLMouse Beast G",
        &[
            HardwareId::usb(WLMOUSE, 0xa861),
            HardwareId::receiver(WLMOUSE, 0xa860),
        ],
    ),
    mouse(
        "wlmouse-beast-max",
        "WLMouse Beast MAX",
        &[
            HardwareId::usb(WLMOUSE, 0xa881),
            HardwareId::receiver(WLMOUSE, 0xa880),
        ],
    ),
    mouse(
        "wlmouse-beast-x-8k",
        "WLMouse Beast X 8K",
        &[
            HardwareId::usb(WLMOUSE, 0xa884),
            HardwareId::receiver(WLMOUSE, 0xa883),
        ],
    ),
    mouse(
        "wlmouse-beast-x-mini",
        "WLMouse Beast X Mini",
        &[
            HardwareId::usb(WLMOUSE, 0xa886),
            HardwareId::receiver(WLMOUSE, 0xa885),
        ],
    ),
    mouse(
        "wlmouse-beast-x-mini-pro",
        "WLMouse Beast X Mini Pro",
        &[
            HardwareId::usb(WLMOUSE, 0xa869),
            HardwareId::receiver(WLMOUSE, 0xa868),
        ],
    ),
    mouse(
        "wlmouse-beast-x-pro",
        "WLMouse Beast X Pro",
        &[
            HardwareId::usb(WLMOUSE, 0xa871),
            HardwareId::receiver(WLMOUSE, 0xa870),
        ],
    ),
    mouse(
        "wlmouse-beast-x-v2",
        "WLMouse Beast X V2",
        &[HardwareId::receiver(WLMOUSE, 0xa856)],
    ),
    mouse(
        "wlmouse-huan",
        "WLMouse HUAN",
        &[
            HardwareId::usb(WLMOUSE, 0xa864),
            HardwareId::receiver(WLMOUSE, 0xa863),
        ],
    ),
    mouse(
        "wlmouse-huan-m",
        "WLMouse HUAN M",
        &[HardwareId::usb(WLMOUSE, 0xa859)],
    ),
    mouse(
        "wlmouse-strider",
        "WLMouse STRIDER",
        &[
            HardwareId::usb(WLMOUSE, 0xa873),
            HardwareId::receiver(WLMOUSE, 0xa872),
        ],
    ),
    mouse(
        "wlmouse-sword-x-8k",
        "WLMouse Sword X 8K",
        &[
            HardwareId::usb(WLMOUSE, 0xa879),
            HardwareId::receiver(WLMOUSE, 0xa878),
        ],
    ),
    mouse(
        "wlmouse-ying",
        "WLMouse YING",
        &[
            HardwareId::usb(WLMOUSE, 0xa875),
            HardwareId::receiver(WLMOUSE, 0xa874),
        ],
    ),
    // Several models come with this receiver, which does not say which one it
    // has.
    mouse(
        "wlmouse-1k-receiver",
        "WLMouse (1K receiver)",
        &[HardwareId::receiver(WLMOUSE, 0xa882)],
    ),
];

const MOUSE: Protocol = Protocol {
    access: Access::FeatureReports,
    supports: |collection| collection.feature_size == REPORT_SIZE,
    read: |hardware, handle| query(hardware, handle),
};

/// Report ID zero, and then 64 bytes.
const REPORT_SIZE: usize = 65;
const TRIES: usize = 3;
const REPLY_DELAY: Duration = Duration::from_millis(100);
const WAKING_DELAY: Duration = Duration::from_millis(400);

/// Offsets in the request and in the reply.
mod field {
    use std::ops::RangeInclusive;

    pub(super) const STATE: usize = 1;
    pub(super) const COMMAND: RangeInclusive<usize> = 4..=6;
    pub(super) const CHARGING: usize = 7;
    pub(super) const PERCENT: usize = 8;
}

const REQUEST: [u8; 7] = [0, 0, 0, 2, 2, 0, 0x83];

fn query(hardware: HardwareId, handle: &mut dyn Handle) -> Option<Status> {
    let is_cable = hardware.connection == Connection::Usb;
    let mut is_asleep = false;
    for _ in 0..TRIES {
        let mut report = [0; REPORT_SIZE];
        report[..REQUEST.len()].copy_from_slice(&REQUEST);
        handle.exchange_feature(&mut report, REPLY_DELAY).ok()?;
        if report[field::COMMAND] != REQUEST[field::COMMAND] {
            continue;
        }
        match report[field::STATE] {
            0xa1 | 0xa2 => {
                let percent = report[field::PERCENT];
                if percent == 0 && !is_cable {
                    return Some(Status::Off);
                }
                let power = match report[field::CHARGING] {
                    1 => Power::Charging,
                    _ if is_cable => Power::CableConnected,
                    _ => Power::NotCharging,
                };
                return exact(percent, power);
            }
            // Asleep, or just waking up.
            0xa0 | 0xa4 => {
                is_asleep = true;
                thread::sleep(WAKING_DELAY);
            }
            _ => {}
        }
    }
    is_asleep.then_some(Status::Off)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::super::request::tests::{collection, read_from};
    use super::*;
    use crate::hid::fake::{ANY, Fake};

    /// A mouse that gives one state after the other.
    fn mouse(entry: usize, states: &'static [u8], percent: u8) -> String {
        let states = Cell::new(states);
        let fake =
            Fake::new(ANY, collection(0xffff, 0, REPORT_SIZE)).responding(move |report, _| {
                assert_eq!(report[..7], REQUEST);
                let (state, rest) = states.get().split_first().expect("no more requests");
                states.set(rest);
                report[1] = *state;
                report[8] = percent;
                Ok(())
            });
        read_from("glorious-model-o-wireless", entry, &fake)
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        assert_eq!(mouse(1, &[0xa1], 70), "70% · Not charging");
        assert_eq!(mouse(0, &[0, 0xa1], 70), "70% · Cable connected");
        assert_eq!(mouse(1, &[0xa0, 0xa1], 70), "70% · Not charging");
        assert_eq!(mouse(1, &[0xa1], 0), "Off");
        assert_eq!(mouse(1, &[0xa4; 3], 70), "Off");
        assert_eq!(mouse(1, &[0xa3; 3], 70), "Unavailable");
    }
}
