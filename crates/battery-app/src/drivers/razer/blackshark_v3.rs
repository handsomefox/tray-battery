//! Razer `BlackShark` V3 and V3 Pro, through their USB receivers or a cable.
//!
//! The headset drops its radio link when it is asked every few seconds.

use super::VENDOR;
use crate::drivers::request::{Protocol, Rarely, Reply, ask_for, charging, exact, xor};
use crate::drivers::{Device, Kind};
use crate::hid::{Access, Handle, HardwareId};
use crate::reading::{Connection, Status};

pub(super) const DEVICE: Device = headset(
    "blackshark-v3",
    "Razer BlackShark V3",
    &[
        cable(0x0579),
        receiver(0x057a),
        // The models for Xbox and for PlayStation.
        cable(0x0a51),
        receiver(0x0a58),
        receiver(0x101e),
    ],
);
pub(super) const PRO: Device = headset(
    "blackshark-v3-pro",
    "Razer BlackShark V3 Pro",
    &[
        cable(0x0576),
        receiver(0x0577),
        cable(0x0a4e),
        receiver(0x0a55),
        cable(0x101c),
        receiver(0x101b),
    ],
);

const INTERFACE: u8 = 5;

const fn cable(product: u16) -> HardwareId {
    HardwareId::usb(VENDOR, product).on_interface(INTERFACE)
}

const fn receiver(product: u16) -> HardwareId {
    HardwareId::receiver(VENDOR, product).on_interface(INTERFACE)
}

const fn headset(key: &'static str, name: &'static str, hardware: &'static [HardwareId]) -> Device {
    Device::hid(
        Kind::Headset,
        key,
        name,
        hardware,
        &Rarely(Protocol {
            access: Access::ReadWrite,
            supports: |collection| {
                collection.output_size >= REPORT_SIZE && collection.input_size > field::VALUE + 1
            },
            read: |hardware, handle| query(hardware, handle),
        }),
    )
}

const REPORT_SIZE: usize = 64;

/// Offsets in a request and in its reply.
mod field {
    pub(super) const REPORT_ID: usize = 0;
    pub(super) const SIZE: usize = 2;
    pub(super) const KIND: usize = 6;
    pub(super) const ROUTE: usize = 9;
    pub(super) const TOPIC: usize = 10;
    /// Where the answer starts.
    pub(super) const VALUE: usize = 13;
    /// XOR of every byte before it.
    pub(super) const CHECKSUM: usize = 62;
}

const REPORT_ID: u8 = 0x02;
/// The size that the software from Razer puts in every packet.
const PACKET_SIZE: u8 = 0x60;
const READ: u8 = 0x04;
/// Sends a request on to the headset. Zero is for the USB device itself.
const OVER_RADIO: u8 = 0x80;

/// The percentage, and then whether the headset charges.
const BATTERY: u8 = 0x21;
/// 1 while a cable charges the headset.
const CHARGER: u8 = 0x2a;

fn query(hardware: HardwareId, handle: &mut dyn Handle) -> Option<Status> {
    let battery = ask(handle, BATTERY)?;
    let percent = battery[field::VALUE];
    let is_charging = battery[field::VALUE + 1] != 0
        || ask(handle, CHARGER).is_some_and(|reply| reply[field::VALUE] == 1);
    exact(percent, charging(is_charging)).or_else(|| {
        // The receiver has no percentage while the headset is off.
        (hardware.connection == Connection::Wireless).then_some(Status::Off)
    })
}

fn ask(handle: &mut dyn Handle, topic: u8) -> Option<Reply> {
    let mut request = [0; REPORT_SIZE];
    request[field::REPORT_ID] = REPORT_ID;
    request[field::SIZE] = PACKET_SIZE;
    request[field::KIND] = READ;
    request[field::ROUTE] = OVER_RADIO;
    request[field::TOPIC] = topic;
    request[field::CHECKSUM] = xor(&request[..field::CHECKSUM]);
    ask_for(handle, &request, |reply| {
        reply[field::REPORT_ID] == REPORT_ID
            && reply[field::SIZE] == PACKET_SIZE
            && reply[field::TOPIC] == topic
    })
}

#[cfg(test)]
mod tests {
    use crate::drivers::request::tests::{collection, read};

    fn headset(key: &str, entry: usize, percent: u8, charger: u8) -> String {
        read(key, entry, collection(0xff14, 1, 64), move |request| {
            assert_eq!(request[..3], [2, 0, 0x60]);
            assert_eq!((request[6], request[9]), (4, 0x80));
            assert_eq!(request[62], 0x66 ^ 0x80 ^ request[10]);
            let mut reply = vec![0; 64];
            reply[..3].copy_from_slice(&[2, 0, 0x60]);
            reply[10] = request[10];
            reply[13] = if request[10] == 0x21 {
                percent
            } else {
                charger
            };
            vec![vec![2, 0, 0x60, 0], reply]
        })
    }

    #[test]
    fn reads_the_level_and_the_power_state() {
        // Each entry keeps its answer, so every line uses another one.
        assert_eq!(headset("blackshark-v3-pro", 0, 64, 1), "64% · Charging");
        assert_eq!(headset("blackshark-v3-pro", 1, 64, 0), "64% · Not charging");
        assert_eq!(headset("blackshark-v3-pro", 1, 20, 0), "64% · Not charging");
        assert_eq!(headset("blackshark-v3", 1, 0xff, 0), "Off");
        assert_eq!(headset("blackshark-v3", 1, 50, 0), "50% · Not charging");
        assert_eq!(headset("blackshark-v3", 0, 0xff, 0), "Unavailable");
    }
}
