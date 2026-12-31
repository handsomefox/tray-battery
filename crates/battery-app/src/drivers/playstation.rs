//! Passive input reports only. Switching Bluetooth modes can disrupt a game.
use super::{Battery, Connection, Power};

#[cfg(windows)]
pub(super) const fn input(decode: fn(Connection, &[u8]) -> Option<Battery>) -> super::Probe {
    super::Probe::Input {
        usage: (0x01, 0x05), // Generic Desktop / Game Pad
        timeout: std::time::Duration::from_millis(250),
        decode,
    }
}

pub(super) enum Report {
    DualSense,
    DualShock,
}

impl Report {
    pub(super) fn payload(self, connection: Connection, packet: &[u8]) -> Option<&[u8]> {
        const HID_INPUT: u8 = 0xa1;
        const USB_ID: u8 = 1;
        const USB_SIZE: usize = 64;
        const BT_SIZE: usize = 78;
        const HID_DATA_PRESENT: u8 = 0x80;
        let id = *packet.first()?;
        if connection == Connection::Usb {
            return (id == USB_ID && packet.len() == USB_SIZE).then_some(&packet[1..]);
        }
        if connection != Connection::Bluetooth {
            return None;
        }
        // Windows can pad DS4 Bluetooth input to the longest report in the collection.
        let prefix = match (self, id, packet.len()) {
            (Self::DualSense, 0x31, BT_SIZE) => 2,
            (Self::DualShock, 0x11..=0x19, BT_SIZE..) if packet[1] & HID_DATA_PRESENT != 0 => 3,
            _ => return None,
        };
        let (body, checksum) = packet[..BT_SIZE].split_last_chunk::<4>()?;
        let mut crc = crc32fast::Hasher::new();
        crc.update(&[HID_INPUT]);
        crc.update(body);
        (crc.finalize() == u32::from_le_bytes(*checksum)).then_some(&body[prefix..])
    }
}

pub(super) fn battery(status: u8, power: Power) -> Option<Battery> {
    // The low nibble counts ten-point intervals. Show the midpoint.
    match status & 0x0f {
        bucket @ 0..=9 => Battery::estimate(bucket * 10 + 5, power),
        10 => Battery::new(100, power),
        _ => None,
    }
}
