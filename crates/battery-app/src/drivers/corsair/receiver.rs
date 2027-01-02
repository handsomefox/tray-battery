//! Corsair receivers. Up to seven devices can share one, and the receiver of a
//! headset can take a mouse as well.
//!
//! A receiver lists the devices that are on. Each one reports the product ID
//! that it has on a cable, which finds its model in the catalog.

use super::bragi::{self, Bragi, Property, Target};
use super::{HEADSETS, KEYBOARDS, MICE, VENDOR};
use crate::drivers::Device;
use crate::hid::{Access, Interface};
use crate::reading::{Connection, Status, Unit};

/// The product IDs come from `ckb-next`, `OpenLinkHub`, and Wireless Device
/// Battery Monitor.
const RECEIVERS: &[u16] = &[
    // Slipstream receivers.
    0x1b62, 0x1b65, 0x1b66, 0x1b7f, 0x1b81, 0x1ba6, 0x1bdc, 0x2b00, 0x2b07, 0x2b1b, 0x2b42,
    // Receivers of headsets.
    0x0a3e, 0x0a40, 0x0a42, 0x0a44, 0x0a64, 0x0a6b, 0x0a73, 0x0a97, 0x2a02, 0x2a03, 0x2a05, 0x2a08,
    0x2a0c, 0x2a0f, 0x2a12, 0x2a1a,
];

/// What to assume about a receiver that does not list its devices.
const FIRST_CHILD: u32 = 1 << 1;

/// Reads the devices on every receiver.
pub(in crate::drivers) fn scan(
    interfaces: &[impl Interface],
    is_off: &dyn Fn(&Device) -> bool,
) -> Vec<(&'static Device, Unit)> {
    let mut found = Vec::new();
    let mut answered = Vec::new();
    for interface in interfaces {
        let product = interface.ids().usb_product(VENDOR);
        if !product.is_some_and(|product| RECEIVERS.contains(&product)) {
            continue;
        }
        // Several collections of a receiver can take the requests.
        let container = interface.container();
        if container.is_some() && answered.contains(&container) {
            continue;
        }
        let Ok(mut handle) = interface.open(Access::ReadWrite) else {
            continue;
        };
        if !bragi::supports(handle.capabilities()) {
            continue;
        }
        let Some(mut receiver) = Bragi::connect(&mut *handle) else {
            continue;
        };
        answered.push(container);
        let children = receiver
            .get(Target::SELF, Property::Children)
            .filter(|mask| *mask != 0)
            .unwrap_or(FIRST_CHILD);
        for child in Target::children(children) {
            let product = receiver.get(child, Property::Product);
            let Some(device) = product
                .and_then(by_product)
                .filter(|device| !is_off(device))
            else {
                continue;
            };
            let unit = Unit {
                player: None,
                connection: Connection::Wireless,
                status: receiver.battery(child).unwrap_or(Status::Unavailable),
            };
            found.push((device, unit));
        }
    }
    found
}

fn by_product(product: u32) -> Option<&'static Device> {
    [HEADSETS, MICE, KEYBOARDS]
        .into_iter()
        .flatten()
        .find(|device| {
            device
                .hardware
                .iter()
                .any(|hardware| u32::from(hardware.product()) == product)
        })
}

#[cfg(test)]
mod tests {
    use super::super::bragi::tests::{COLLECTION, answer};
    use super::*;
    use crate::hid::fake::Fake;

    /// A receiver with a K65 Plus, a product that is not in the catalog, and a
    /// Scimitar Elite SE.
    fn receiver() -> Fake {
        Fake::new("hid#vid_1b1c&pid_2b00&mi_01", COLLECTION)
            .in_container(1)
            .responding(|request, input| {
                input.extend(answer(request, |sender, property| {
                    match (sender, property) {
                        (0, 0x36) => Some(0b1011),
                        (0, 0x12) => Some(0x2b00),
                        (1, 0x12) => Some(0x2b10),
                        (2, 0x12) => panic!("the receiver did not list this one"),
                        (3, 0x12) => Some(0x2b22),
                        (1, 0x0f) => Some(500),
                        (3, 0x0f) => Some(905),
                        (_, 0x10) => Some(2),
                        _ => None,
                    }
                }));
                Ok(())
            })
    }

    #[test]
    fn finds_every_device_on_a_receiver() {
        let texts = |off: &str| -> Vec<_> {
            // Another collection of the receiver does not count twice.
            scan(&[receiver(), receiver()], &|device| device.key == off)
                .into_iter()
                .map(|(device, unit)| {
                    let battery = unit.status.battery().map(|battery| battery.to_string());
                    (device.name, battery.unwrap_or_default())
                })
                .collect()
        };
        let mouse = (
            "Corsair Scimitar Elite Wireless SE",
            "91% · Not charging".to_owned(),
        );
        let keyboard = ("Corsair K65 Plus Wireless", "50% · Not charging".to_owned());
        assert_eq!(texts(""), [keyboard, mouse.clone()]);
        assert_eq!(texts("corsair-k65-plus-wireless"), [mouse]);
    }
}
