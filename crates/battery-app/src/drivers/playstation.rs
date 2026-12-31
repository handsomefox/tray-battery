//! USB and Bluetooth input framing and controller identity.
use super::{Battery, Connection, Power};

#[cfg(windows)]
pub(super) const fn input(
    report: Report,
    decode: fn(Connection, &[u8]) -> Option<Battery>,
) -> super::Probe {
    super::Probe::Input {
        serial: match report {
            Report::DualSense => 0x09,
            Report::DualShock => 0x12,
        },
        usage: (0x01, 0x05), // Generic Desktop / Game Pad
        timeout: std::time::Duration::from_millis(250),
        decode,
    }
}

#[derive(Clone, Copy)]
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

// USB serial feature reports carry the controller address in little-endian order.
pub(crate) fn serial(id: u8, report: &[u8]) -> Option<[u8; 6]> {
    if report.first() != Some(&id) {
        return None;
    }
    let mut bytes: [u8; 6] = report.get(1..7)?.try_into().ok()?;
    bytes.reverse();
    valid(bytes)
}

pub(crate) fn address(text: &str) -> Option<[u8; 6]> {
    if text.len() != 12 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = [0; 6];
    for (index, byte) in bytes.iter_mut().enumerate() {
        let offset = index * 2;
        *byte = u8::from_str_radix(&text[offset..offset + 2], 16).ok()?;
    }
    valid(bytes)
}

fn valid(bytes: [u8; 6]) -> Option<[u8; 6]> {
    (bytes != [0; 6] && bytes != [255; 6]).then_some(bytes)
}

pub(crate) fn basic(connection: Connection, packet: &[u8]) -> bool {
    connection == Connection::Bluetooth && packet.first() == Some(&1) && packet.len() >= 10
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matching_transport_addresses_and_absent_serials() {
        let usb = serial(9, &[9, 6, 5, 4, 3, 2, 1]);
        assert_eq!(usb, Some([1, 2, 3, 4, 5, 6]));
        assert_eq!(usb, address("010203040506"));
        assert_eq!(serial(9, &[9, 0, 0, 0, 0, 0, 0]), None);
        assert_eq!(serial(9, &[1; 7]), None);
        assert_eq!(address("000000000000"), None);
        assert_eq!(address("invalid"), None);
    }

    #[test]
    fn basic_bluetooth_and_usb_share_an_id() {
        let mut packet = [0; 78];
        packet[0] = 1;
        assert!(basic(Connection::Bluetooth, &packet));
        assert!(!basic(Connection::Usb, &packet[..64]));
        packet[0] = 0x31;
        assert!(!basic(Connection::Bluetooth, &packet));
    }
}
