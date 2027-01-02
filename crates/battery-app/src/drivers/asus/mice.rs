//! ASUS ROG, TUF, and TX wireless mice.

use super::VENDOR;
use super::protocol::{NUMBERED_INTERFACE, Rog, Scale, Topic};
use crate::drivers::{Device, Kind, Source};
use crate::hid::HardwareId;

const MOUSE: Rog = Rog {
    topic: Topic::Mouse,
    charge: 5,
    charging: 10,
    scale: Scale::Percent,
};
/// An older gauge with five steps.
const MOUSE_IN_QUARTERS: Rog = Rog {
    scale: Scale::Quarters,
    ..MOUSE
};
const STRIX_CARRY: Rog = Rog {
    charge: 7,
    ..MOUSE_IN_QUARTERS
};

const fn mouse(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
    driver: &'static Rog,
) -> Device {
    Device {
        key,
        name,
        kind: Kind::Mouse,
        hardware,
        source: Source::Hid(driver),
    }
}

const INTERFACE: u8 = 0;
/// The collection of a mouse on a receiver that numbers its reports.
pub(super) const COLLECTION: u8 = 3;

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

pub(in crate::drivers) const MICE: &[Device] = &[
    mouse(
        "rog-chakram",
        "ASUS ROG Chakram",
        &[cable(0x18e3), receiver(0x18e5)],
        &MOUSE_IN_QUARTERS,
    ),
    mouse(
        "rog-chakram-x",
        "ASUS ROG Chakram X",
        &[cable(0x1a18), receiver(0x1a1a)],
        &MOUSE,
    ),
    mouse(
        "rog-gladius-ii-wireless",
        "ASUS ROG Gladius II Wireless",
        &[HardwareId::receiver(VENDOR, 0x18a0).on_interface(2)],
        &MOUSE_IN_QUARTERS,
    ),
    mouse(
        "rog-gladius-iii-wireless",
        "ASUS ROG Gladius III Wireless",
        &[cable(0x197d), receiver(0x197f)],
        &MOUSE,
    ),
    mouse(
        "rog-gladius-iii-aimpoint",
        "ASUS ROG Gladius III Aimpoint",
        &[cable(0x1a70), numbered(0x1a72), receiver(0x1a72)],
        &MOUSE,
    ),
    mouse(
        "rog-gladius-iii-aimpoint-eva-02",
        "ASUS ROG Gladius III Aimpoint EVA-02",
        &[cable(0x1b0a), receiver(0x1b0c)],
        &MOUSE,
    ),
    mouse(
        "rog-harpe-ace",
        "ASUS ROG Harpe Ace Aim Lab Edition",
        &[cable(0x1a92), numbered(0x1a94), receiver(0x1a94)],
        &MOUSE,
    ),
    mouse(
        "rog-harpe-ace-extreme",
        "ASUS ROG Harpe Ace Extreme",
        &[cable(0x1b67), numbered(0x1b68), numbered(0x1b69)],
        &MOUSE,
    ),
    mouse(
        "rog-harpe-ace-mini",
        "ASUS ROG Harpe Ace Mini",
        &[cable(0x1b63), numbered(0x1b65)],
        &MOUSE,
    ),
    mouse(
        "rog-harpe-ii-ace",
        "ASUS ROG Harpe II Ace",
        &[cable(0x1c69), numbered(0x1ad0)],
        &MOUSE,
    ),
    mouse(
        "rog-keris-wireless",
        "ASUS ROG Keris Wireless",
        &[cable(0x195e), receiver(0x1960)],
        &MOUSE_IN_QUARTERS,
    ),
    mouse(
        "rog-keris-wireless-eva",
        "ASUS ROG Keris Wireless EVA Edition",
        &[cable(0x1a57), receiver(0x1a59)],
        &MOUSE_IN_QUARTERS,
    ),
    mouse(
        "rog-keris-wireless-aimpoint",
        "ASUS ROG Keris Wireless Aimpoint",
        &[
            cable(0x1a66),
            numbered(0x1a68),
            receiver(0x1a68),
            numbered(0x1a6a),
        ],
        &MOUSE,
    ),
    mouse(
        "rog-keris-ii-ace",
        "ASUS ROG Keris II Ace",
        &[cable(0x1b16), numbered(0x1b18), numbered(0x1b1a)],
        &MOUSE,
    ),
    mouse(
        "rog-keris-ii-origin",
        "ASUS ROG Keris II Origin",
        &[cable(0x1c0c), numbered(0x1c0e)],
        &MOUSE,
    ),
    mouse(
        "rog-keris-ii-origin-kjp",
        "ASUS ROG Keris II Origin KJP",
        &[cable(0x1d4c), numbered(0x1d4e)],
        &MOUSE,
    ),
    mouse(
        "rog-pugio-ii",
        "ASUS ROG Pugio II",
        &[cable(0x1906), receiver(0x1908)],
        &MOUSE_IN_QUARTERS,
    ),
    mouse(
        "rog-spatha-x",
        "ASUS ROG Spatha X",
        &[cable(0x1977), receiver(0x1979)],
        &MOUSE,
    ),
    mouse(
        "rog-strix-carry",
        "ASUS ROG Strix Carry",
        &[HardwareId::receiver(VENDOR, 0x18b4).on_interface(1)],
        &STRIX_CARRY,
    ),
    mouse(
        "rog-strix-impact-ii-wireless",
        "ASUS ROG Strix Impact II Wireless",
        &[cable(0x1947), receiver(0x1949)],
        &MOUSE_IN_QUARTERS,
    ),
    mouse(
        "rog-strix-impact-iii-wireless",
        "ASUS ROG Strix Impact III Wireless",
        &[numbered(0x1ad7)],
        &MOUSE,
    ),
    mouse(
        "tuf-gaming-m4-wireless",
        "ASUS TUF Gaming M4 Wireless",
        &[receiver(0x19f4)],
        &MOUSE,
    ),
    mouse(
        "tuf-gaming-mini-miku",
        "ASUS TUF Gaming Mini Miku Edition",
        &[cable(0x1c56), receiver(0x1c57)],
        &MOUSE,
    ),
    mouse(
        "tx-gaming-mouse",
        "ASUS TX Gaming Mouse",
        &[receiver(0x1a8d)],
        &MOUSE,
    ),
    mouse(
        "tx-gaming-mouse-mini",
        "ASUS TX Gaming Mouse Mini",
        &[cable(0x1af3), receiver(0x1af5)],
        &MOUSE,
    ),
];
