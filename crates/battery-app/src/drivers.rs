//! The supported models.
//!
//! Each vendor has a module that lists its [`Device`]s, with one file per model
//! in a folder next to it. Models that speak the same protocol share a file for
//! it, so another one of them needs only its IDs and its entry in the vendor's
//! list. Nothing outside the vendor's module has to change, except the tables
//! in `docs/devices.md` and `docs/protocols.md`, which a test compares with
//! this catalog.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::atomic::AtomicBool;

use crate::hid::{Access, Address, Capabilities, Handle, HardwareId};
use crate::reading::{Connection, Status};
use crate::settings::Visibility;

mod hyperx;
pub(crate) mod microsoft;
mod razer;
mod sony;

/// Every vendor's list, in the order in which a first scan finds them.
const VENDORS: [&[Device]; 4] = [
    sony::DEVICES,
    razer::DEVICES,
    hyperx::DEVICES,
    microsoft::DEVICES,
];

/// Every supported model.
pub(crate) fn catalog() -> impl Iterator<Item = &'static Device> {
    VENDORS.into_iter().flatten()
}
pub(crate) fn by_key(key: &str) -> Option<&'static Device> {
    catalog().find(|device| device.key == key)
}

/// A model as the user sees it, and where its readings come from. Two devices
/// are equal when their keys are.
pub(crate) struct Device {
    /// Names the model in the settings file. Never change it.
    pub(crate) key: &'static str,
    pub(crate) name: &'static str,
    /// Fits the tooltip, which Windows limits to 127 characters.
    pub(crate) short_name: &'static str,
    pub(crate) kind: Kind,
    pub(crate) source: Source,
}

impl Device {
    /// Where a newly found device shows up, until the user chooses.
    pub(crate) fn default_visibility(&self) -> Visibility {
        match self.kind {
            Kind::Headset | Kind::Mouse => Visibility::IconAndTooltip,
            // Controllers come and go, which would move the rows of the meter.
            Kind::Controller => Visibility::TooltipOnly,
        }
    }
}

impl PartialEq for Device {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for Device {}

impl Hash for Device {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

impl fmt::Debug for Device {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Headset,
    Mouse,
    Controller,
}

#[derive(Clone, Copy)]
pub(crate) enum Source {
    Hid(&'static dyn Driver),
    /// `XInput` player slots and the battery levels that Windows keeps for
    /// Bluetooth controllers.
    Xbox,
}

/// Reads the battery of one model over HID.
pub(crate) trait Driver: Sync {
    /// The products to look for. When one device matches twice, such as a mouse
    /// with a receiver and a cable, the earlier entry wins.
    fn hardware(&self) -> &'static [HardwareId];

    fn access(&self) -> Access;

    /// Whether a collection is the one that holds the battery report. A device
    /// usually has several.
    fn supports(&self, collection: Capabilities) -> bool;

    /// The controller's Bluetooth address, read over USB. The scan uses it to
    /// recognize a controller that is connected both ways.
    fn usb_address(&self, _handle: &mut dyn Handle) -> Option<Address> {
        None
    }

    /// Reads the battery. `enhanced_reports` is the user's permission to switch
    /// a controller to enhanced Bluetooth reports. Load it right before use,
    /// because the user can withdraw it during a scan.
    fn read(
        &self,
        connection: Connection,
        handle: &mut dyn Handle,
        enhanced_reports: &AtomicBool,
    ) -> Status;
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn keys_and_hardware_ids_are_unique() {
        let mut keys = HashSet::new();
        let mut products = HashSet::new();
        for device in catalog() {
            assert!(keys.insert(device.key), "{device:?}");
            if let Source::Hid(driver) = device.source {
                for hardware in driver.hardware() {
                    let product = (hardware.connection.to_string(), hardware.numbers());
                    assert!(products.insert(product), "{device:?}");
                }
            }
        }
    }

    #[test]
    fn released_keys_still_exist() {
        for key in [
            "inzone-h9-ii",
            "viper-v3-pro",
            "cloud-iii-wireless",
            "xinput",
            "dualsense",
            "dualsense-edge",
            "dualshock-4",
        ] {
            assert!(by_key(key).is_some(), "{key}");
        }
    }

    #[test]
    fn the_documentation_covers_every_model() {
        let devices = include_str!("../../../docs/devices.md");
        let protocols = include_str!("../../../docs/protocols.md");
        for device in catalog() {
            let name = format!("| {} |", device.name);
            assert!(devices.contains(&name), "{} in devices.md", device.name);
            assert!(protocols.contains(&name), "{} in protocols.md", device.name);
            let Source::Hid(driver) = device.source else {
                continue;
            };
            for hardware in driver.hardware() {
                let (vendor, product) = hardware.numbers();
                let row = protocols
                    .lines()
                    .find(|line| line.starts_with(&name))
                    .unwrap();
                for id in [vendor, product] {
                    assert!(row.contains(&format!("`{id:04X}`")), "{id:04X} in {row}");
                }
            }
        }
    }
}
