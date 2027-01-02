//! Corsair headsets. The older ones have a receiver of their own.
//!
//! The IDs here are those on a cable. The module `receiver` finds the same
//! devices through a receiver. They come from `ckb-next`, `OpenLinkHub`, and
//! [Wireless Device Battery Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor).

use super::VENDOR;
use super::bragi::BRAGI;
use super::void::VOID;
use crate::drivers::request::Protocol;
use crate::drivers::{Device, Kind};
use crate::hid::HardwareId;

const fn headset(
    key: &'static str,
    name: &'static str,
    hardware: &'static [HardwareId],
    driver: &'static Protocol,
) -> Device {
    Device::hid(Kind::Headset, key, name, hardware, driver)
}

const fn cable(product: u16) -> HardwareId {
    HardwareId::usb(VENDOR, product)
}

const fn receiver(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product)
}

pub(in crate::drivers) const HEADSETS: &[Device] = &[
    headset(
        "corsair-void-rgb-wireless",
        "Corsair Void RGB Wireless",
        &[
            receiver(0x0a2b),
            receiver(0x1b23),
            receiver(0x1b25),
            receiver(0x1b27),
            receiver(0x0a0c),
        ],
        &VOID,
    ),
    headset(
        "corsair-void-pro",
        "Corsair Void Pro",
        &[receiver(0x0a14), receiver(0x0a16), receiver(0x0a1a)],
        &VOID,
    ),
    headset(
        "corsair-void-elite",
        "Corsair Void Elite",
        &[receiver(0x0a51), receiver(0x0a55), receiver(0x0a75)],
        &VOID,
    ),
    headset("corsair-hs70", "Corsair HS70", &[receiver(0x0a38)], &VOID),
    headset(
        "corsair-hs70-pro",
        "Corsair HS70 Pro",
        &[receiver(0x0a4f)],
        &VOID,
    ),
    headset(
        "corsair-hs80-rgb-wireless",
        "Corsair HS80 RGB Wireless",
        &[cable(0x0a69), cable(0x0a71)],
        &BRAGI,
    ),
    headset(
        "corsair-hs80-max-wireless",
        "Corsair HS80 MAX Wireless",
        &[cable(0x0a96), cable(0x2a0e), cable(0x2a0b)],
        &BRAGI,
    ),
    headset(
        "corsair-hs80-max-wireless-v2",
        "Corsair HS80 MAX Wireless V2",
        &[cable(0x2a1b)],
        &BRAGI,
    ),
    headset(
        "corsair-virtuoso-rgb-wireless",
        "Corsair Virtuoso RGB Wireless",
        &[cable(0x0a41), cable(0x0a43)],
        &BRAGI,
    ),
    headset(
        "corsair-virtuoso-rgb-wireless-se",
        "Corsair Virtuoso RGB Wireless SE",
        &[cable(0x0a3d), cable(0x0a3f)],
        &BRAGI,
    ),
    headset(
        "corsair-virtuoso-rgb-wireless-xt",
        "Corsair Virtuoso RGB Wireless XT",
        &[cable(0x0a62)],
        &BRAGI,
    ),
    headset(
        "corsair-virtuoso-max-wireless",
        "Corsair Virtuoso MAX Wireless",
        &[cable(0x2a00), cable(0x2a01)],
        &BRAGI,
    ),
    headset(
        "corsair-void-wireless-v2",
        "Corsair Void Wireless V2",
        &[cable(0x2a07), cable(0x2a09), cable(0x2a10)],
        &BRAGI,
    ),
];
