//! Passive `DualSense` input. Never switch the controller into enhanced mode:
//! changing Bluetooth reports under a running game can break its input.
use super::{Battery, Power};

const USB_ID: u8 = 0x01;
const USB_SIZE: usize = 64;
const BT_ID: u8 = 0x31;
const BT_SIZE: usize = 78;
const STATUS_IN_PAYLOAD: usize = 52;
const HID_INPUT_PREFIX: u8 = 0xa1;

fn bluetooth_payload(packet: &[u8]) -> Option<&[u8]> {
    let (body, checksum) = packet.split_last_chunk::<4>()?;
    let mut crc = crc32fast::Hasher::new();
    crc.update(&[HID_INPUT_PREFIX]);
    crc.update(body);
    if crc.finalize() != u32::from_le_bytes(*checksum) {
        return None;
    }
    // Bluetooth adds a sequence byte between the report ID and state.
    body.get(2..)
}

fn decode(packet: &[u8]) -> Option<Battery> {
    let payload = match (*packet.first()?, packet.len()) {
        (USB_ID, USB_SIZE) => &packet[1..],
        (BT_ID, BT_SIZE) => bluetooth_payload(packet)?,
        _ => return None,
    };
    let status = payload[STATUS_IN_PAYLOAD];
    let bucket = status & 0x0f;
    let power = match status >> 4 {
        0 => Power::OnBattery,
        1 => Power::Charging,
        2 => return Battery::new(100, Power::Full),
        _ => return None, // temperature, voltage or charging fault
    };
    // Report the midpoint of the ten-point interval as an estimate.
    match bucket {
        0..=9 => Battery::estimate(bucket * 10 + 5, power),
        10 => Battery::new(100, power),
        _ => None,
    }
}

#[cfg(windows)]
const INPUT: super::Probe = super::Probe::Input {
    usage: (0x01, 0x05), // Generic Desktop / Game Pad
    timeout: std::time::Duration::from_millis(250),
    decode,
};

#[cfg(windows)]
pub(super) const DEVICE: super::Device = super::Device {
    key: "dualsense",
    name: "Sony DualSense",
    short: "DualSense",
    default_enabled: false,
    source: super::Source::Hid(&[
        super::Target {
            id: "vid_054c&pid_0ce6",
            connection: super::Connection::Usb,
            probe: INPUT,
        },
        super::Target {
            id: "vid&0002054c_pid&0ce6",
            connection: super::Connection::Bluetooth,
            probe: INPUT,
        },
    ]),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usb_buckets_and_faults() {
        let mut packet = [0; 64];
        packet[0] = 1;
        for (status, label) in [
            (0x00, "~5% · On battery"),
            (0x16, "~65% · Charging"),
            (0x2a, "100% · Full"),
        ] {
            packet[53] = status;
            assert_eq!(decode(&packet).unwrap().to_string(), label);
        }
        for bad in [0x0b, 0x1f, 0xa1, 0xb0, 0xf0] {
            packet[53] = bad;
            assert_eq!(decode(&packet), None);
        }
        assert_eq!(decode(&packet[..10]), None);
        assert_eq!(decode(&[1; 78]), None);
    }

    #[test]
    fn bluetooth_checks_sequence_offset_and_crc() {
        let mut packet = [0; 78];
        packet[0] = 0x31;
        packet[54] = 0x08;
        let crc = crc32fast::hash(&[&[0xa1][..], &packet[..74]].concat());
        packet[74..].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(decode(&packet), Battery::estimate(85, Power::OnBattery));
        packet[1] ^= 1;
        assert_eq!(decode(&packet), None);
    }
}
