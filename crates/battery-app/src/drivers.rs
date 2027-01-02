//! The supported devices.
//!
//! Each vendor has a module that lists its models as [`Device`]s. A model is a
//! name, its hardware IDs, and the [`Driver`] for the protocol that it speaks.
//! Nothing outside the vendor's module has to change for another model, except
//! the tables in `docs/devices.md` and `docs/protocols.md`, which a test
//! compares with this catalog.
//!
//! Some devices say what they are called only when a scan finds them. They are
//! not in the catalog, and the module `named` keeps them.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::atomic::AtomicBool;

use crate::hid::{Access, Address, Capabilities, Handle, HardwareId, Interface};
use crate::reading::{Connection, Status, Unit};
use crate::settings::Visibility;

mod alienware;
mod asus;
mod audeze;
pub(crate) mod bluetooth;
mod compx;
mod corsair;
mod eight_bitdo;
mod hyperx;
mod jbl;
mod logitech;
pub(crate) mod microsoft;
mod named;
mod razer;
mod request;
mod sonix;
mod sony;
mod steelseries;
mod turtle_beach;
mod valve;
mod xvi;
mod zowie;

/// Every model, in the order in which a first scan finds them.
const MODELS: [&[Device]; 25] = [
    sony::DEVICES,
    razer::MICE,
    razer::KEYBOARDS,
    razer::HEADSETS,
    logitech::HEADSETS,
    asus::MICE,
    asus::KEYBOARDS,
    asus::HEADSETS,
    hyperx::DEVICES,
    steelseries::HEADSETS,
    steelseries::MICE,
    corsair::HEADSETS,
    corsair::MICE,
    corsair::KEYBOARDS,
    audeze::HEADSETS,
    jbl::HEADSETS,
    turtle_beach::HEADSETS,
    alienware::HEADSETS,
    compx::MICE,
    xvi::MICE,
    zowie::MICE,
    eight_bitdo::DEVICES,
    valve::DEVICES,
    sonix::KEYBOARDS,
    microsoft::DEVICES,
];

/// What the page for devices says about each kind. The full list is too long
/// for it.
pub(crate) const SUPPORTED: [(Kind, &str, &str); 5] = [
    (
        Kind::Headset,
        "Headsets",
        "SteelSeries, Logitech, HyperX, Corsair, and others",
    ),
    (
        Kind::Mouse,
        "Mice",
        "Razer, Logitech, ASUS ROG, Corsair, and others",
    ),
    (
        Kind::Keyboard,
        "Keyboards",
        "Razer, Logitech, ASUS ROG, Corsair, and others",
    ),
    (
        Kind::Controller,
        "Controllers",
        "Xbox, PlayStation, 8BitDo, and Steam",
    ),
    (
        Kind::Other,
        "Bluetooth devices",
        "All that show a battery level in Windows",
    ),
];

/// Every model whose name is known in advance.
pub(crate) fn catalog() -> impl Iterator<Item = &'static Device> {
    MODELS.into_iter().flatten()
}

/// Returns the device with this key from the catalog, or one whose name an
/// earlier scan found.
pub(crate) fn by_key(key: &str) -> Option<&'static Device> {
    catalog()
        .find(|device| device.key == key)
        .or_else(|| named::by_key(key))
}

/// Finds the model whose own receiver has this product ID.
fn by_receiver(models: &[&'static [Device]], product: u16) -> Option<&'static Device> {
    models.iter().copied().flatten().find(|device| {
        device.hardware.iter().any(|hardware| {
            hardware.connection == Connection::Wireless && hardware.product() == product
        })
    })
}

/// Finds devices that have no interface of their own, because several of them
/// share a receiver, and those that need several interfaces at once. Skips those
/// that the user turned off.
pub(crate) fn on_receivers(
    interfaces: &[impl Interface],
    is_off: &dyn Fn(&Device) -> bool,
) -> Vec<(&'static Device, Unit)> {
    let mut found = razer::shared_receiver::scan(interfaces, is_off);
    found.extend(asus::omni_receiver::scan(interfaces, is_off));
    found.extend(logitech::receiver::scan(interfaces, is_off));
    found.extend(corsair::receiver::scan(interfaces, is_off));
    found.extend(zowie::scan(interfaces, is_off));
    found
}

/// A device as the user sees it, and where its readings come from. Two devices
/// are equal when their keys are.
pub(crate) struct Device {
    /// Names the model in the settings file. Never change it.
    pub(crate) key: &'static str,
    pub(crate) name: &'static str,
    pub(crate) kind: Kind,
    /// The products to look for. When one device matches twice, such as a mouse
    /// with a receiver and a cable, the earlier entry wins.
    pub(crate) hardware: &'static [HardwareId],
    pub(crate) source: Source,
}

impl Device {
    const fn hid(
        kind: Kind,
        key: &'static str,
        name: &'static str,
        hardware: &'static [HardwareId],
        driver: &'static dyn Driver,
    ) -> Self {
        Self {
            key,
            name,
            kind,
            hardware,
            source: Source::Hid(driver),
        }
    }

    /// Where a newly found device shows up, until the user chooses.
    pub(crate) fn default_visibility(&self) -> Visibility {
        match self.kind {
            Kind::Headset | Kind::Mouse | Kind::Keyboard => Visibility::Icon,
            // Controllers come and go, which would move the rows of the meter.
            Kind::Controller | Kind::Other => Visibility::Panel,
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
    Keyboard,
    Controller,
    /// A Bluetooth device that is none of these, such as a phone.
    Other,
}

#[derive(Clone, Copy)]
pub(crate) enum Source {
    Hid(&'static dyn Driver),
    /// `XInput` player slots and the battery levels that Windows keeps for
    /// Bluetooth controllers.
    Xbox,
    /// The battery levels that Windows keeps for every other Bluetooth device.
    Bluetooth,
    /// The function [`on_receivers`] reads it.
    Receiver,
}

/// Reads the battery of the models that speak one protocol over HID.
pub(crate) trait Driver: Sync {
    fn access(&self) -> Access;

    /// Whether a collection is the one that holds the battery report. A device
    /// usually has several.
    fn supports(&self, collection: Capabilities) -> bool;

    /// The controller's Bluetooth address, read over USB. The scan uses it to
    /// recognize a controller that is connected both ways.
    fn usb_address(&self, _handle: &mut dyn Handle) -> Option<Address> {
        None
    }

    /// Reads the battery. `hardware` is the entry that matched.
    /// `enhanced_reports` is the user's permission to switch a controller to
    /// enhanced Bluetooth reports. Load it right before use, because the user
    /// can withdraw it during a scan.
    fn read(
        &self,
        hardware: HardwareId,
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
            assert!(!device.key.contains([' ', ':']), "{device:?}");
            for hardware in device.hardware {
                assert!(products.insert(format!("{hardware:?}")), "{device:?}");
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
            let row = protocols
                .lines()
                .find(|line| line.starts_with(&name))
                .unwrap_or_else(|| panic!("{} in protocols.md", device.name));
            for hardware in device.hardware {
                let id = format!("`{:04X}`", hardware.product());
                assert!(row.contains(&id), "{id} in {row}");
            }
        }
    }
}
