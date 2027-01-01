//! Razer Viper V3 Pro, through its receiver or a USB cable.

use super::VENDOR;
use super::mouse::Mouse;
use crate::drivers::{Device, Kind, Source};
use crate::hid::HardwareId;

pub(super) const DEVICE: Device = Device {
    key: "viper-v3-pro",
    name: "Razer Viper V3 Pro",
    short_name: "Viper",
    kind: Kind::Mouse,
    source: Source::Hid(&Mouse {
        hardware: &[
            HardwareId::usb(VENDOR, 0x00c0),
            HardwareId::receiver(VENDOR, 0x00c1),
        ],
        transaction: 0x1f,
    }),
};
