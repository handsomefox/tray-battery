//! ASUS ROG wireless keyboards.

use super::VENDOR;
use super::protocol::{NUMBERED_INTERFACE, Rog, Scale, Topic};
use crate::drivers::{Device, Kind, Source};
use crate::hid::HardwareId;

const KEYBOARD: Rog = Rog {
    topic: Topic::Keyboard,
    charge: 6,
    charging: 9,
    scale: Scale::Percent,
};
const FALCHION: Rog = Rog {
    charge: 11,
    ..KEYBOARD
};

const fn keyboard(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
    driver: &'static Rog,
) -> Device {
    Device {
        key,
        name,
        kind: Kind::Keyboard,
        hardware,
        source: Source::Hid(driver),
    }
}

const INTERFACE: u8 = 1;
/// The collection of a keyboard on a receiver that numbers its reports.
pub(super) const COLLECTION: u8 = 2;

const fn cable(product: u16) -> HardwareId {
    HardwareId::usb(VENDOR, product).on_interface(INTERFACE)
}

const fn receiver(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product).on_interface(INTERFACE)
}

/// A receiver that numbers its reports.
const fn numbered(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product)
        .on_interface(NUMBERED_INTERFACE)
        .in_collection(COLLECTION)
}

pub(in crate::drivers) const KEYBOARDS: &[Device] = &[
    keyboard(
        "rog-azoth",
        "ASUS ROG Azoth",
        &[cable(0x1a83), numbered(0x1a85), receiver(0x1a85)],
        &KEYBOARD,
    ),
    keyboard(
        "rog-azoth-96-he",
        "ASUS ROG Azoth 96 HE",
        &[cable(0x1c10)],
        &KEYBOARD,
    ),
    keyboard(
        "rog-azoth-extreme",
        "ASUS ROG Azoth Extreme",
        &[cable(0x1b3f), numbered(0x1b42)],
        &KEYBOARD,
    ),
    keyboard(
        "rog-azoth-extreme-se",
        "ASUS ROG Azoth Extreme SE",
        &[cable(0x1cef), numbered(0x1cf1)],
        &KEYBOARD,
    ),
    keyboard(
        "rog-azoth-x",
        "ASUS ROG Azoth X",
        &[cable(0x1c24), receiver(0x1c25)],
        &KEYBOARD,
    ),
    keyboard(
        "rog-falchion",
        "ASUS ROG Falchion",
        &[cable(0x193c), receiver(0x193e)],
        &FALCHION,
    ),
    keyboard(
        "rog-falchion-rx",
        "ASUS ROG Falchion RX",
        &[HardwareId::receiver(VENDOR, 0x1b04)],
        &FALCHION,
    ),
    keyboard(
        "rog-falchion-rx-low-profile",
        "ASUS ROG Falchion RX Low Profile",
        &[numbered(0x1b06)],
        &FALCHION,
    ),
    keyboard(
        "rog-strix-scope-ii-96",
        "ASUS ROG Strix Scope II 96",
        &[cable(0x1aae), numbered(0x1ab0)],
        &KEYBOARD,
    ),
    keyboard(
        "rog-strix-scope-ii-96-rx",
        "ASUS ROG Strix Scope II 96 RX",
        &[cable(0x1b78), numbered(0x1b7a)],
        &KEYBOARD,
    ),
    keyboard(
        "rog-strix-scope-rx-tkl",
        "ASUS ROG Strix Scope RX TKL",
        &[HardwareId::receiver(VENDOR, 0x1a07)],
        &KEYBOARD,
    ),
];
