//! Sony INZONE H5, which answers the same request as the H9 II.

use super::VENDOR;
use super::inzone_h9_ii::Inzone;
use crate::drivers::{Device, Kind, Source};
use crate::hid::HardwareId;

pub(super) const DEVICE: Device = Device {
    key: "inzone-h5",
    name: "Sony INZONE H5",
    kind: Kind::Headset,
    hardware: &[HardwareId::receiver(VENDOR, 0x0ebf)],
    source: Source::Hid(&Inzone),
};
