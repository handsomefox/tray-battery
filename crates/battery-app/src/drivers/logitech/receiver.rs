//! Logitech mice and keyboards, on any of Logitech's USB receivers or on a
//! cable.
//!
//! A receiver remembers the name of each device that is paired with it, so the
//! app knows a mouse that is asleep. A mouse on its cable leaves its receiver
//! and becomes a USB device. Its serial number says that it is the same one.
//!
//! Over Bluetooth, Windows reads the battery of these devices.

use super::hidpp::{Channel, Failure, Feature, Register, Target};
use super::{HEADSETS, VENDOR, battery};
use crate::drivers::{Device, Kind, named};
use crate::hid::{Access, ContainerId, Interface};
use crate::reading::{Connection, Unit};

/// Logi Bolt receivers keep the pairings in other entries than the rest.
const BOLT: u16 = 0xc548;
/// The receiver of the PRO X2 SUPERSTRIKE has features of its own and keeps no
/// pairings. It passes requests for the first slot on to its mouse.
const SUPERSTRIKE: u16 = 0xc54f;

/// Identifies one physical device, on a receiver and on a cable. Use it only
/// for that, and never store it.
type Serial = [u8; 4];

/// A device that a receiver is paired with.
struct Paired {
    target: Target,
    serial: Option<Serial>,
    device: &'static Device,
}

/// Reads the devices on every receiver, and those on a cable.
pub(in crate::drivers) fn scan(
    interfaces: &[impl Interface],
    is_off: &dyn Fn(&Device) -> bool,
) -> Vec<(&'static Device, Unit)> {
    let mut found = Vec::new();
    let mut add = |device, connection, status| {
        let unit = Unit {
            player: None,
            connection,
            status,
        };
        found.push((device, unit));
    };
    let mut known = Vec::new();
    let mut cables = Vec::new();
    for product in products(interfaces) {
        with_channel(&product, |channel| {
            if product.id == SUPERSTRIKE {
                let mouse = Target::slot(1);
                if let Some(device) = name(channel, mouse).filter(|device| !is_off(device))
                    && let Some(status) = battery::read(channel, mouse)
                {
                    add(device, Connection::Wireless, status);
                }
                return;
            }
            match battery::read_direct(channel) {
                // Only receivers have no features.
                Err(Failure::NoFeatures) => {
                    let paired = paired(channel, product.id);
                    for device in &paired {
                        if is_off(device.device) {
                            continue;
                        }
                        if let Some(status) = battery::read(channel, device.target) {
                            add(device.device, Connection::Wireless, status);
                        }
                    }
                    known.extend(paired);
                }
                // A mouse without a battery has nothing to show.
                Ok(Some(status)) => {
                    let serial = serial(channel, Target::DIRECT);
                    let device = name(channel, Target::DIRECT);
                    cables.push((serial, device, status));
                }
                Ok(None) | Err(Failure::Refused | Failure::Silent) => {}
            }
        });
    }
    // The receiver can come after the cable in the list, so match them last.
    for (serial, device, status) in cables {
        let paired = known
            .iter()
            .find(|paired| serial.is_some() && paired.serial == serial);
        let Some(device) = paired.map(|paired| paired.device).or(device) else {
            continue;
        };
        if !is_off(device) {
            add(device, Connection::Usb, status);
        }
    }
    found
}

/// A USB product, with the interfaces that could take HID++ messages.
struct Product<'a, I> {
    id: u16,
    container: Option<ContainerId>,
    interfaces: Vec<&'a I>,
}

/// Groups the interfaces of each Logitech product. The catalog has the
/// headsets.
fn products<I: Interface>(interfaces: &[I]) -> Vec<Product<'_, I>> {
    let mut products: Vec<Product<I>> = Vec::new();
    for interface in interfaces {
        let ids = interface.ids();
        let Some(id) = ids.usb_product(VENDOR) else {
            continue;
        };
        let is_headset = HEADSETS
            .iter()
            .flat_map(|device| device.hardware)
            .any(|hardware| hardware.matches(ids));
        if is_headset {
            continue;
        }
        let container = interface.container();
        let known = products
            .iter_mut()
            .find(|product| product.id == id && product.container == container);
        match known {
            Some(product) => product.interfaces.push(interface),
            None => products.push(Product {
                id,
                container,
                interfaces: vec![interface],
            }),
        }
    }
    products
}

/// Opens the collections for HID++ messages and passes them to `run`. Does
/// nothing if the product has none.
fn with_channel(product: &Product<impl Interface>, run: impl FnOnce(&mut Channel)) {
    let mut handles: Vec<_> = product
        .interfaces
        .iter()
        .filter_map(|interface| interface.open(Access::ReadWrite).ok())
        .filter(|handle| Channel::supports(handle.capabilities()))
        .collect();
    if handles.is_empty() {
        return;
    }
    let handles = handles.iter_mut().map(|handle| &mut **handle as _);
    run(&mut Channel::new(handles.collect()));
}

/// Lists what the receiver is paired with.
fn paired(channel: &mut Channel, receiver: u16) -> Vec<Paired> {
    const SLOTS: u8 = 6;
    let read = if receiver == BOLT {
        paired_with_bolt
    } else {
        paired_with_receiver
    };
    let paired: Vec<_> = (1..=SLOTS).filter_map(|slot| read(channel, slot)).collect();
    if !paired.is_empty() {
        return paired;
    }
    // Some small receivers keep no names, so ask the devices.
    (1..=SLOTS)
        .map(Target::slot)
        .filter_map(|target| {
            Some(Paired {
                target,
                serial: None,
                device: name(channel, target)?,
            })
        })
        .collect()
}

/// What a receiver knows about its devices.
const PAIRINGS: Register = Register::long(0xb5);

fn paired_with_receiver(channel: &mut Channel, slot: u8) -> Option<Paired> {
    // These entries count the slots from zero.
    const DEVICE: u8 = 0x20 - 1;
    const SERIAL: u8 = 0x30 - 1;
    const NAME: u8 = 0x40 - 1;
    let mut read = |entry| channel.read(Target::DIRECT, PAIRINGS, &[entry + slot]).ok();
    let [_, _, _, _, _, _, _, kind, ..] = read(DEVICE)?;
    let serial = read(SERIAL).map(|[_, a, b, c, d, ..]| [a, b, c, d]);
    let [_, length, name @ ..] = read(NAME)?;
    Some(Paired {
        target: Target::slot(slot),
        serial,
        device: named::logitech(paired_kind(kind), &full_name(&name, length)?),
    })
}

fn paired_with_bolt(channel: &mut Channel, slot: u8) -> Option<Paired> {
    const DEVICE: u8 = 0x50;
    const NAME: u8 = 0x60;
    /// The first part of the name, which is all that fits in a reply.
    const FIRST: u8 = 1;
    let mut read = |parameters: &[u8]| channel.read(Target::DIRECT, PAIRINGS, parameters).ok();
    let [_, kind, _, _, a, b, c, d, ..] = read(&[DEVICE + slot])?;
    let [_, _, length, name @ ..] = read(&[NAME + slot, FIRST])?;
    Some(Paired {
        target: Target::slot(slot),
        serial: Some([a, b, c, d]),
        device: named::logitech(paired_kind(kind), &full_name(&name, length)?),
    })
}

fn paired_kind(value: u8) -> Kind {
    match value & 0x0f {
        // A keyboard, and a number pad.
        0x01 | 0x03 => Kind::Keyboard,
        // A mouse, a trackball, and a touchpad.
        0x02 | 0x08 | 0x09 => Kind::Mouse,
        0x0d => Kind::Headset,
        _ => Kind::Other,
    }
}

/// Asks a device for its name and kind.
fn name(channel: &mut Channel, target: Target) -> Option<&'static Device> {
    const LENGTH: u8 = 0;
    const TEXT: u8 = 1;
    const KIND: u8 = 2;
    let index = channel.find(target, Feature::NAME).ok()??;
    let [length, ..] = channel.call(target, index, LENGTH, &[]).ok()?;
    let mut text = Vec::new();
    while text.len() < usize::from(length) {
        let offset = u8::try_from(text.len()).ok()?;
        text.extend(channel.call(target, index, TEXT, &[offset]).ok()?);
    }
    let [kind, ..] = channel.call(target, index, KIND, &[]).ok()?;
    let kind = match kind {
        // A keyboard, and a number pad.
        0 | 2 => Kind::Keyboard,
        // A mouse, a touchpad, and a trackball.
        3..=5 => Kind::Mouse,
        8 => Kind::Headset,
        _ => Kind::Other,
    };
    Some(named::logitech(kind, &full_name(&text, length)?))
}

/// Returns the serial number that the receiver of the device knows as well.
fn serial(channel: &mut Channel, target: Target) -> Option<Serial> {
    const UNIT: u8 = 0;
    let index = channel.find(target, Feature::DEVICE_INFORMATION).ok()??;
    let [_, a, b, c, d, ..] = channel.call(target, index, UNIT, &[]).ok()?;
    Some([a, b, c, d])
}

/// Puts the maker in front of the name that a device reports. Returns `None`
/// for an empty one.
fn full_name(text: &[u8], length: u8) -> Option<String> {
    const MAKER: &str = "Logitech";
    let text = text.get(..length.into()).unwrap_or(text);
    let name: String = text
        .iter()
        .map(|byte| char::from(*byte))
        .filter(|character| *character == ' ' || character.is_ascii_graphic())
        .collect();
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    Some(if name.starts_with(MAKER) {
        name.to_owned()
    } else {
        format!("{MAKER} {name}")
    })
}

#[cfg(test)]
mod tests {
    use super::super::hidpp::tests::{LONG_COLLECTION, SHORT_COLLECTION};
    use super::*;
    use crate::hid::Capabilities;
    use crate::hid::fake::Fake;
    use crate::reading::Status;

    /// A receiver or a device that answers with what `answer` returns for the
    /// target, the two request bytes, and the first two parameters. `None` is
    /// an error.
    fn fake(
        path: &str,
        answer: impl Fn(u8, [u8; 2], [u8; 2]) -> Result<Vec<u8>, u8> + Clone + 'static,
    ) -> Vec<Fake> {
        // Each collection answers for itself, so the short one needs room for
        // long replies.
        [SHORT_COLLECTION, LONG_COLLECTION]
            .into_iter()
            .map(|collection| {
                let answer = answer.clone();
                let collection = Capabilities {
                    input_size: LONG_COLLECTION.input_size,
                    ..collection
                };
                Fake::new(path, collection).responding(move |request, input| {
                    let question = [request[2], request[3]];
                    let (id, body) = match answer(request[1], question, [request[4], request[5]]) {
                        Ok(body) => (0x11, [question.to_vec(), body].concat()),
                        Err(code) => (0x10, vec![0x8f, question[0], question[1], code, 0]),
                    };
                    input.push_back([vec![id, request[1]], body].concat());
                    Ok(())
                })
            })
            .collect()
    }

    /// The answers of a mouse or a keyboard, by feature: its serial number, its
    /// name, and its battery.
    fn device(question: [u8; 2], first: [u8; 2], charge: u8) -> Vec<u8> {
        const NAME: &[u8] = b"Wireless Mouse MX Master 3";
        match (question[0], question[1] >> 4) {
            (0, 0) => match first {
                [0x00, 0x03] => vec![1],
                [0x00, 0x05] => vec![2],
                [0x10, 0x04] => vec![3],
                _ => vec![0],
            },
            (1, 0) => vec![0, 1, 2, 3, 4],
            (2, 0) => vec![u8::try_from(NAME.len()).unwrap()],
            (2, 1) => NAME
                .iter()
                .copied()
                .skip(first[0].into())
                .take(16)
                .collect(),
            (2, 2) => vec![3],
            (3, 1) => vec![charge, 4, 0],
            _ => panic!("unknown request {question:x?}"),
        }
    }

    /// A Unifying receiver with a mouse that is awake and a keyboard that is
    /// asleep.
    fn unifying(target: u8, question: [u8; 2], first: [u8; 2]) -> Result<Vec<u8>, u8> {
        match (target, question, first[0]) {
            (0xff, [0x83, 0xb5], 0x20) => Ok(vec![0x20, 0, 0, 0x40, 0x82, 0, 0, 2]),
            (0xff, [0x83, 0xb5], 0x30) => Ok(vec![0x30, 1, 2, 3, 4]),
            (0xff, [0x83, 0xb5], 0x40) => Ok([&[0x40, 11][..], b"MX Master 3"].concat()),
            (0xff, [0x83, 0xb5], 0x21) => Ok(vec![0x21, 0, 0, 0x40, 0x8a, 0, 0, 1]),
            (0xff, [0x83, 0xb5], 0x31) => Ok(vec![0x31, 5, 6, 7, 8]),
            (0xff, [0x83, 0xb5], 0x41) => Ok([&[0x41, 7][..], b"MX Keys"].concat()),
            (0xff, [0x83, 0xb5], _) => Err(0x03),
            (0xff, ..) => Err(0x01),
            (1, ..) => Ok(device(question, first, 55)),
            _ => Err(0x09),
        }
    }

    fn texts(interfaces: &[Fake], off: &str) -> Vec<String> {
        scan(interfaces, &|device| device.name == off)
            .into_iter()
            .map(|(device, unit)| {
                let status = match unit.status {
                    Status::Battery(battery) => battery.to_string(),
                    status => format!("{status:?}"),
                };
                format!("{} ({}): {status}", device.name, unit.connection)
            })
            .collect()
    }

    #[test]
    fn a_receiver_knows_the_devices_that_sleep() {
        let receiver = fake("hid#vid_046d&pid_c52b&mi_02", unifying);
        let keyboard = "Logitech MX Keys (Wireless): Off";
        assert_eq!(
            texts(&receiver, ""),
            [
                "Logitech MX Master 3 (Wireless): 55% · Not charging",
                keyboard
            ]
        );
        assert_eq!(texts(&receiver, "Logitech MX Master 3"), [keyboard]);
    }

    #[test]
    fn a_bolt_receiver_has_other_entries() {
        let receiver = fake(
            "hid#vid_046d&pid_c548&mi_02",
            |target, question, first| match (target, question, first) {
                (0xff, [0x83, 0xb5], [0x53, _]) => Ok(vec![0x53, 2, 0, 0, 9, 9, 9, 9]),
                (0xff, [0x83, 0xb5], [0x63, 1]) => {
                    Ok([&[0x63, 1, 12][..], b"MX Master 3S"].concat())
                }
                (0xff, [0x83, 0xb5], _) => Err(0x03),
                (0xff, ..) => Err(0x01),
                (3, ..) => Ok(device(question, first, 80)),
                _ => panic!("slot {target} is empty"),
            },
        );
        assert_eq!(
            texts(&receiver, ""),
            ["Logitech MX Master 3S (Wireless): 80% · Not charging"]
        );
    }

    #[test]
    fn a_receiver_can_pass_requests_to_its_only_mouse() {
        let receiver = || {
            fake(
                "hid#vid_046d&pid_c54f&mi_02",
                |target, question, first| match target {
                    1 => Ok(device(question, first, 70)),
                    _ => panic!("the receiver was asked {question:x?}"),
                },
            )
        };
        let mouse = "Logitech Wireless Mouse MX Master 3";
        assert_eq!(
            texts(&receiver(), ""),
            [format!("{mouse} (Wireless): 70% · Not charging")]
        );
        assert_eq!(texts(&receiver(), mouse), [""; 0]);
    }

    #[test]
    fn a_mouse_on_its_cable_keeps_its_name() {
        let on_cable = |product| {
            let path = format!("hid#vid_046d&pid_{product}&mi_02");
            fake(&path, |target, question, first| {
                assert_eq!(target, 0xff);
                Ok(device(question, first, 90))
            })
        };
        // The G502 X PLUS, the G305 X, the SUPERSTRIKE, and the Alto Keys.
        for product in ["c095", "c0a4", "c0a9", "c36d"] {
            assert_eq!(
                texts(&on_cable(product), ""),
                ["Logitech Wireless Mouse MX Master 3 (USB): 90% · Not charging"]
            );
        }
        // The receiver knows the serial number. Its mouse has left.
        let receiver = fake(
            "hid#vid_046d&pid_c547&mi_02",
            |target, question, first| match target {
                1 => Err(0x09),
                _ => unifying(target, question, first),
            },
        );
        let interfaces: Vec<_> = on_cable("c095").into_iter().chain(receiver).collect();
        assert_eq!(
            texts(&interfaces, ""),
            [
                "Logitech MX Master 3 (Wireless): Off",
                "Logitech MX Keys (Wireless): Off",
                "Logitech MX Master 3 (USB): 90% · Not charging",
            ]
        );
    }

    #[test]
    fn other_products_take_no_part() {
        let silent = |_: u8, _: [u8; 2], _: [u8; 2]| -> Result<Vec<u8>, u8> { panic!("asked") };
        let mut interfaces = fake("hid#vid_046d&pid_0a66&mi_03", silent);
        interfaces.extend(fake("hid#vid_1532&pid_00c1&mi_00", silent));
        assert_eq!(texts(&interfaces, ""), [""; 0]);
        // A wired mouse has features and no battery.
        let wired = fake("hid#vid_046d&pid_c092&mi_01", |_, _, _| Ok(vec![0]));
        assert_eq!(texts(&wired, ""), [""; 0]);
    }
}
