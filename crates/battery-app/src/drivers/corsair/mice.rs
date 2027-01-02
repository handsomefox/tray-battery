//! Corsair mice.
//!
//! The IDs here are those on a cable. The module `receiver` finds the same
//! devices through a receiver. They come from `ckb-next`, `OpenLinkHub`, and
//! [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

use super::VENDOR;
use super::bragi::BRAGI;
use crate::drivers::{Device, Kind};
use crate::hid::HardwareId;

const fn mouse(key: &'static str, name: &'static str, hardware: &'static [HardwareId]) -> Device {
    Device::hid(Kind::Mouse, key, name, hardware, &BRAGI)
}

const fn cable(product: u16) -> HardwareId {
    HardwareId::usb(VENDOR, product)
}

const fn receiver(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product)
}

pub(in crate::drivers) const MICE: &[Device] = &[
    mouse(
        "corsair-dark-core-rgb-pro",
        "Corsair Dark Core RGB Pro",
        &[cable(0x1b80)],
    ),
    mouse(
        "corsair-dark-core-rgb-pro-se",
        "Corsair Dark Core RGB Pro SE",
        &[cable(0x1b7e)],
    ),
    mouse(
        "corsair-darkstar-wireless",
        "Corsair Darkstar Wireless",
        &[cable(0x1bb2)],
    ),
    mouse(
        "corsair-harpoon-rgb-wireless",
        "Corsair Harpoon RGB Wireless",
        &[cable(0x1b5e)],
    ),
    mouse(
        "corsair-harpoon-v2-wireless",
        "Corsair Harpoon V2 Wireless",
        &[cable(0x2b2e)],
    ),
    mouse(
        "corsair-ironclaw-rgb-wireless",
        "Corsair Ironclaw RGB Wireless",
        &[cable(0x1b4c)],
    ),
    mouse(
        "corsair-ironclaw-wireless-se",
        "Corsair Ironclaw Wireless SE",
        &[cable(0x2b32)],
    ),
    mouse(
        "corsair-katar-pro-wireless",
        "Corsair Katar Pro Wireless",
        &[receiver(0x1b94)],
    ),
    mouse(
        "corsair-m55-wireless",
        "Corsair M55 Wireless",
        &[cable(0x1bfb)],
    ),
    mouse(
        "corsair-m65-rgb-ultra-wireless",
        "Corsair M65 RGB Ultra Wireless",
        &[cable(0x1bb5), cable(0x1bd6)],
    ),
    mouse(
        "corsair-m75-wireless",
        "Corsair M75 Wireless",
        &[cable(0x1bf1), cable(0x2b08)],
    ),
    mouse(
        "corsair-m75-air-wireless",
        "Corsair M75 Air Wireless",
        &[cable(0x1bf2)],
    ),
    mouse(
        "corsair-nightsabre-wireless",
        "Corsair Nightsabre Wireless",
        &[cable(0x1bb8)],
    ),
    mouse(
        "corsair-nightsword-v2-wireless",
        "Corsair Nightsword V2 Wireless",
        &[cable(0x2b1c)],
    ),
    mouse(
        "corsair-sabre-rgb-pro-wireless",
        "Corsair Sabre RGB Pro Wireless",
        &[cable(0x1b98)],
    ),
    mouse(
        "corsair-sabre-v3-pro-wireless",
        "Corsair Sabre v3 Pro Wireless",
        &[cable(0x2b43)],
    ),
    mouse(
        "corsair-scimitar-elite-wireless",
        "Corsair Scimitar Elite Wireless",
        &[cable(0x1bdb)],
    ),
    mouse(
        "corsair-scimitar-elite-wireless-se",
        "Corsair Scimitar Elite Wireless SE",
        &[cable(0x2b22)],
    ),
];
