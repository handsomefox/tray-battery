//! Razer's wireless keyboards, which speak the same protocol as the mice.

use super::VENDOR;
use super::protocol::{Razer, Transaction};
use crate::drivers::{Device, Kind, Source};
use crate::hid::HardwareId;

const KEYBOARD: Razer = Razer {
    on_cable: Transaction(0x1f),
    on_receiver: Transaction::KEYBOARD,
    usage: None,
};
const OLDER_KEYBOARD: Razer = Razer {
    on_cable: Transaction(0x3f),
    ..KEYBOARD
};

const fn keyboard(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
    driver: &'static Razer,
) -> Device {
    Device {
        key,
        name,
        kind: Kind::Keyboard,
        hardware,
        source: Source::Hid(driver),
    }
}

const fn usb(product: u16) -> HardwareId {
    HardwareId::usb(VENDOR, product)
}

const fn receiver(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product)
}

pub(in crate::drivers) const KEYBOARDS: &[Device] = &[
    keyboard(
        "blackwidow-v3-mini-hyperspeed",
        "Razer BlackWidow V3 Mini HyperSpeed",
        &[usb(0x0258), receiver(0x0271)],
        &KEYBOARD,
    ),
    keyboard(
        "blackwidow-v3-pro",
        "Razer BlackWidow V3 Pro",
        &[usb(0x025a), receiver(0x025c)],
        &OLDER_KEYBOARD,
    ),
    keyboard(
        "blackwidow-v4-mini-hyperspeed",
        "Razer BlackWidow V4 Mini HyperSpeed",
        &[usb(0x02b9), receiver(0x02ba)],
        &KEYBOARD,
    ),
    keyboard(
        "blackwidow-v4-tenkeyless-hyperspeed",
        "Razer BlackWidow V4 Tenkeyless HyperSpeed",
        &[usb(0x02d7), receiver(0x02d5)],
        &KEYBOARD,
    ),
    keyboard(
        "blackwidow-v4-low-profile-tenkeyless-hyperspeed",
        "Razer BlackWidow V4 Low-profile Tenkeyless HyperSpeed",
        &[usb(0x02d4), receiver(0x02d2)],
        &KEYBOARD,
    ),
    keyboard(
        "deathstalker-v2-pro",
        "Razer DeathStalker V2 Pro",
        &[usb(0x0292), receiver(0x0290)],
        &KEYBOARD,
    ),
    keyboard(
        "deathstalker-v2-pro-tkl",
        "Razer DeathStalker V2 Pro TKL",
        &[usb(0x0298), receiver(0x0296)],
        &KEYBOARD,
    ),
    keyboard("joro", "Razer Joro", &[usb(0x02cd)], &KEYBOARD),
];
