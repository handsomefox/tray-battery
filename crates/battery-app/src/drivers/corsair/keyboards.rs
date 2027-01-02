//! Corsair keyboards.
//!
//! The IDs here are those on a cable. The module `receiver` finds the same
//! devices through a receiver. They come from `ckb-next`, `OpenLinkHub`, and
//! [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

use super::VENDOR;
use super::bragi::BRAGI;
use crate::drivers::{Device, Kind};
use crate::hid::HardwareId;

const fn keyboard(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
) -> Device {
    Device::hid(Kind::Keyboard, key, name, hardware, &BRAGI)
}

const fn cable(product: u16) -> HardwareId {
    HardwareId::usb(VENDOR, product)
}

pub(in crate::drivers) const KEYBOARDS: &[Device] = &[
    keyboard(
        "corsair-k57-rgb-wireless",
        "Corsair K57 RGB Wireless",
        &[cable(0x1b6e)],
    ),
    keyboard(
        "corsair-k65-plus-wireless",
        "Corsair K65 Plus Wireless",
        &[cable(0x2b10), cable(0x2b11), cable(0x2b23)],
    ),
    keyboard(
        "corsair-k70-core-tkl-wireless",
        "Corsair K70 Core TKL Wireless",
        &[cable(0x2b02)],
    ),
    keyboard(
        "corsair-k70-pro-mini-wireless",
        "Corsair K70 Pro Mini Wireless",
        &[cable(0x1bb6)],
    ),
    keyboard(
        "corsair-k100-air-wireless",
        "Corsair K100 Air Wireless",
        &[cable(0x1bab)],
    ),
    keyboard("corsair-makr-75", "Corsair MAKR 75", &[cable(0x2b04)]),
    keyboard(
        "corsair-vanguard-96-wireless",
        "Corsair Vanguard 96 Wireless",
        &[cable(0x2b0f)],
    ),
    keyboard(
        "corsair-vanguard-99-air-wireless",
        "Corsair Vanguard 99 Air Wireless",
        &[cable(0x2b21)],
    ),
];
