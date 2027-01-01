//! Xbox controllers.

use super::Device;

pub(crate) mod xbox;

pub(super) const DEVICES: &[Device] = &[xbox::DEVICE];
