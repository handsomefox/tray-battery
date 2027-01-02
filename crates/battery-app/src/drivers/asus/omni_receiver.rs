//! The ASUS ROG Omni Receiver, which a mouse and a keyboard can share.
//!
//! The receiver lists the product IDs of its devices on its first collection.
//! Each device then answers on the collection for its kind.

use std::sync::atomic::AtomicBool;

use super::protocol::{self, NUMBERED_INTERFACE, Reply};
use super::{KEYBOARDS, MICE, VENDOR, keyboards, mice};
use crate::drivers::{Device, Kind, Source, by_receiver};
use crate::hid::{Access, HardwareId, Interface};
use crate::reading::{Connection, Unit};

const RECEIVER: HardwareId = HardwareId::receiver(VENDOR, 0x1ace).on_interface(NUMBERED_INTERFACE);
const LIST_COLLECTION: u8 = 1;
const PAIRED_DEVICES: [u8; 2] = [0xa0, 0x00];
/// Where the list starts in the reply, and the size of an entry. An entry
/// starts with the product ID, its low byte first.
const LIST_START: usize = 5;
const ENTRY_SIZE: usize = 4;

/// Reads the devices on every Omni Receiver.
pub(in crate::drivers) fn scan(
    interfaces: &[impl Interface],
    is_off: &dyn Fn(&Device) -> bool,
) -> Vec<(&'static Device, Unit)> {
    let collection = |number| {
        interfaces
            .iter()
            .filter(move |interface| RECEIVER.in_collection(number).matches(interface.ids()))
    };
    let mut found = Vec::new();
    for list in collection(LIST_COLLECTION) {
        for device in paired_devices(list) {
            let Source::Hid(driver) = device.source else {
                continue;
            };
            if is_off(device) {
                continue;
            }
            let number = match device.kind {
                Kind::Keyboard => keyboards::COLLECTION,
                _ => mice::COLLECTION,
            };
            let container = list.container();
            let status = collection(number)
                .filter(|interface| interface.container() == container)
                .find_map(|interface| {
                    let mut handle = interface.open(driver.access()).ok()?;
                    let hardware = RECEIVER.in_collection(number);
                    driver
                        .supports(handle.capabilities())
                        .then(|| driver.read(hardware, &mut *handle, &AtomicBool::new(false)))
                });
            if let Some(status) = status {
                let unit = Unit {
                    player: None,
                    connection: Connection::Wireless,
                    status,
                };
                found.push((device, unit));
            }
        }
    }
    found
}

/// Skips devices that are not in the catalog.
fn paired_devices(list: &impl Interface) -> Vec<&'static Device> {
    let Ok(mut handle) = list.open(Access::ReadWrite) else {
        return Vec::new();
    };
    if !protocol::takes_requests(handle.capabilities()) {
        return Vec::new();
    }
    let [command, topic] = PAIRED_DEVICES;
    match protocol::ask(&mut *handle, [LIST_COLLECTION, command, topic]) {
        Some(Reply::Answer(report)) => report[LIST_START..]
            .as_chunks::<ENTRY_SIZE>()
            .0
            .iter()
            .map(|entry| u16::from_le_bytes([entry[0], entry[1]]))
            .take_while(|product| *product != 0)
            .filter_map(|product| by_receiver(&[MICE, KEYBOARDS], product))
            .collect(),
        Some(Reply::Asleep) | None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::protocol::tests::COLLECTION;
    use super::*;
    use crate::hid::fake::Fake;

    /// One collection of the receiver, which answers with these bytes set.
    fn collection(number: u8, values: &'static [(usize, u8)]) -> Fake {
        let path = format!("hid#vid_0b05&pid_1ace&mi_02&col0{number}#8&1");
        Fake::new(&path, COLLECTION)
            .in_container(1)
            .responding(move |request, input| {
                assert_eq!(request[0], number);
                let mut reply = request.to_vec();
                for (offset, value) in values {
                    reply[*offset] = *value;
                }
                input.push_back(reply);
                Ok(())
            })
    }

    #[test]
    fn reads_every_device_in_the_list() {
        // A Harpe Ace Mini, an Azoth, and a product that is not in the catalog.
        let list = &[(5, 0x65), (6, 0x1b), (9, 0x85), (10, 0x1a), (13, 1)];
        let interfaces = [
            collection(1, list),
            collection(2, &[(6, 40)]),
            collection(3, &[(1, 0xff), (2, 0xaa)]),
        ];
        let texts = |off: &str| -> Vec<_> {
            scan(&interfaces, &|device| device.key == off)
                .into_iter()
                .map(|(device, unit)| {
                    let charge = unit.status.battery().map(|battery| battery.charge);
                    (device.name, charge.map(|charge| charge.to_string()))
                })
                .collect()
        };
        let keyboard = ("ASUS ROG Azoth", Some("40%".to_owned()));
        assert_eq!(
            texts(""),
            [("ASUS ROG Harpe Ace Mini", None), keyboard.clone()]
        );
        assert_eq!(texts("rog-harpe-ace-mini"), [keyboard]);
    }
}
