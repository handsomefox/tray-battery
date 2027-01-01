//! Sony `DualSense` Edge, which sends the same reports as the `DualSense`.

use super::{VENDOR, dualsense};
use crate::drivers::{Device, Kind, Source};
use crate::hid::HardwareId;

const PRODUCT: u16 = 0x0df2;

pub(super) const DEVICE: Device = Device {
    key: "dualsense-edge",
    name: "Sony DualSense Edge",
    short_name: "Edge",
    kind: Kind::Controller,
    source: Source::Hid(&dualsense::controller(&[
        HardwareId::usb(VENDOR, PRODUCT),
        HardwareId::bluetooth(VENDOR, PRODUCT),
    ])),
};
