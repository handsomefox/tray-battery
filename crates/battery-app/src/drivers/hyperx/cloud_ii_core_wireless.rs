//! `HyperX` Cloud II Core Wireless, through its USB receiver.

use super::VENDOR;
use super::cloud_iii_wireless::Cloud;
use crate::drivers::{Device, Kind, Source};
use crate::hid::HardwareId;

pub(super) const DEVICE: Device = Device {
    key: "cloud-ii-core-wireless",
    name: "HyperX Cloud II Core Wireless",
    kind: Kind::Headset,
    hardware: &[
        HardwareId::receiver(VENDOR, 0x069f),
        HardwareId::receiver(VENDOR, 0x0995),
        HardwareId::receiver(VENDOR, 0x0795),
    ],
    source: Source::Hid(&Cloud {
        report_sizes: 62..=64,
    }),
};
