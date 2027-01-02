//! `HyperX` Cloud Flight 2 Wireless, through its USB receiver.

use super::VENDOR;
use super::cloud_iii_wireless::Cloud;
use crate::drivers::{Device, Kind, Source};
use crate::hid::HardwareId;

pub(super) const DEVICE: Device = Device {
    key: "cloud-flight-2-wireless",
    name: "HyperX Cloud Flight 2 Wireless",
    kind: Kind::Headset,
    hardware: &[HardwareId::receiver(VENDOR, 0x0ac1)],
    source: Source::Hid(&Cloud {
        report_sizes: 62..=62,
    }),
};
