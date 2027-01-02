//! A Razer receiver that a mouse and a keyboard share.
//!
//! The receiver of either one can take the other as well, and then Windows
//! lists only the one that it came with. The receiver knows the product IDs of
//! both, so each finds its model in the catalog.

use super::protocol::{self, Request, Transaction};
use super::{KEYBOARDS, MICE};
use crate::drivers::{Device, Driver, Source, by_receiver};
use crate::hid::{Access, Handle, HardwareId, Interface, PathIds};
use crate::reading::{Connection, Status, Unit};

/// Asks which devices the receiver knows.
const PAIRED_DEVICES: Request = Request {
    class: 0x00,
    command: 0xbf,
    size: 0x31,
    argument: 0x10,
};

/// The mouse comes first, and then the keyboard.
const SLOTS: [Transaction; 2] = [Transaction::MOUSE, Transaction::KEYBOARD];

/// A device that a receiver knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Slot {
    is_awake: bool,
    product: u16,
    transaction: Transaction,
}

/// Reads the devices that Windows does not list, because they are on the
/// receiver of another device.
pub(in crate::drivers) fn scan(
    interfaces: &[impl Interface],
    is_off: &dyn Fn(&Device) -> bool,
) -> Vec<(&'static Device, Unit)> {
    let mut found = Vec::new();
    let mut asked = Vec::new();
    for interface in interfaces {
        let Some((owner, driver)) = receiver(interface.ids()) else {
            continue;
        };
        // Several collections of a receiver can take the request.
        let container = interface.container();
        if container.is_some() && asked.contains(&container) {
            continue;
        }
        let Ok(mut handle) = interface.open(Access::FeatureReports) else {
            continue;
        };
        if !driver.supports(handle.capabilities()) {
            continue;
        }
        asked.push(container);
        for slot in slots(&mut *handle) {
            let Some(device) = by_receiver(&[MICE, KEYBOARDS], slot.product) else {
                continue;
            };
            // The catalog finds the owner without help.
            if device == owner || is_off(device) {
                continue;
            }
            let status = if slot.is_awake {
                protocol::read(slot.transaction, Connection::Wireless, &mut *handle)
            } else {
                Status::Off
            };
            let unit = Unit {
                player: None,
                connection: Connection::Wireless,
                status,
            };
            found.push((device, unit));
        }
    }
    found
}

/// The model whose receiver has these IDs.
fn receiver(ids: PathIds) -> Option<(&'static Device, &'static dyn Driver)> {
    MICE.iter().chain(KEYBOARDS).find_map(|device| {
        let Source::Hid(driver) = device.source else {
            return None;
        };
        let is_receiver = |hardware: &HardwareId| {
            hardware.connection == Connection::Wireless && hardware.matches(ids)
        };
        device
            .hardware
            .iter()
            .any(is_receiver)
            .then_some((device, driver))
    })
}

/// Returns nothing for a receiver that only takes one device.
fn slots(handle: &mut dyn Handle) -> Vec<Slot> {
    const COUNT: usize = SLOTS.len();
    let reply = protocol::send(handle, Transaction::MOUSE, &PAIRED_DEVICES, |_| true);
    let Ok(reply) = reply else {
        return Vec::new();
    };
    let [count, slots @ ..] = reply;
    if usize::from(count) != COUNT {
        return Vec::new();
    }
    slots
        .as_chunks()
        .0
        .iter()
        .zip(SLOTS)
        .map(|(&[state, high, low], transaction)| Slot {
            is_awake: state == 1,
            product: u16::from_be_bytes([high, low]),
            transaction,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hid::fake::Fake;
    use crate::hid::{Capabilities, Usage};

    /// The receiver of a `BlackWidow` V4 Tenkeyless `HyperSpeed`.
    const KEYBOARD: &str = "hid#vid_1532&pid_02d5&mi_00";

    /// A receiver that answers with `slots`, and a mouse at 128 of 255.
    fn receiver(slots: [u8; 7]) -> Fake {
        let capabilities = Capabilities {
            usage: Usage { page: 1, id: 6 },
            feature_size: 91,
            ..Capabilities::default()
        };
        Fake::new(KEYBOARD, capabilities)
            .in_container(1)
            .responding(move |report, _| {
                report[1] = 2;
                match (report[2], report[7], report[8]) {
                    (0x1f, 0x00, 0xbf) => {
                        assert_eq!((report[6], report[9]), (0x31, 0x10));
                        report[9..16].copy_from_slice(&slots);
                    }
                    (0x1f, 0x07, 0x80) => report[10] = 128,
                    (0x1f, 0x07, 0x84) => report[10] = 0,
                    other => panic!("unexpected request {other:x?}"),
                }
                Ok(())
            })
    }

    fn texts(interfaces: &[Fake], off: &str) -> Vec<String> {
        scan(interfaces, &|device| device.key == off)
            .into_iter()
            .map(|(device, unit)| match unit.status.battery() {
                Some(battery) => format!("{}: {battery}", device.name),
                None => format!("{}: {:?}", device.name, unit.status),
            })
            .collect()
    }

    #[test]
    fn finds_the_mouse_on_the_receiver_of_a_keyboard() {
        // The reply from a real receiver, with a Viper V3 Pro SE and a sleeping
        // keyboard. Another collection of the receiver does not count twice.
        let slots = [2, 1, 0x00, 0xdf, 0, 0x02, 0xd5];
        let interfaces = [receiver(slots), receiver(slots)];
        let mouse = "Razer Viper V3 Pro SE: 50% · Not charging";
        assert_eq!(texts(&interfaces, ""), [mouse]);
        assert_eq!(texts(&interfaces, "viper-v3-pro-se"), [""; 0]);
        let asleep = [2, 0, 0x00, 0xdf, 1, 0x02, 0xd5];
        assert_eq!(
            texts(&[receiver(asleep)], ""),
            ["Razer Viper V3 Pro SE: Off"]
        );
    }

    #[test]
    fn a_receiver_for_one_device_adds_nothing() {
        for slots in [
            [0; 7],
            [1, 1, 0x00, 0xdf, 0, 0x02, 0xd5],
            [2, 0, 0xff, 0xff, 1, 0x02, 0xd5],
        ] {
            assert_eq!(texts(&[receiver(slots)], ""), [""; 0]);
        }
    }
}
