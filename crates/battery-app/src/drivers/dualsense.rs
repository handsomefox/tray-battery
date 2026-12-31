//! Passive `DualSense` input. Never switch the controller into enhanced mode:
//! changing Bluetooth reports under a running game can break its input.
use super::{Battery, Connection, Power};

use super::playstation::{self, Report};

fn decode(connection: Connection, packet: &[u8]) -> Option<Battery> {
    const STATUS: usize = 52;
    let status = *Report::DualSense.payload(connection, packet)?.get(STATUS)?;
    let power = match status >> 4 {
        0 => Power::OnBattery,
        1 => Power::Charging,
        2 => return Battery::new(100, Power::Full),
        _ => return None, // temperature, voltage or charging fault
    };
    playstation::battery(status, power)
}

pub(super) const DEVICE: super::Device = super::Device {
    model: super::Model::DualSense,
    key: "dualsense",
    name: "Sony DualSense",
    short: "DualSense",
    default_enabled: false,
    #[cfg(windows)]
    source: super::Source::Hid(&[
        super::Target {
            id: "vid_054c&pid_0ce6",
            connection: Connection::Usb,
            probe: playstation::input(decode),
        },
        super::Target {
            id: "vid&0002054c_pid&0ce6",
            connection: Connection::Bluetooth,
            probe: playstation::input(decode),
        },
    ]),
};

pub(super) const EDGE: super::Device = super::Device {
    model: super::Model::Edge,
    key: "dualsense-edge",
    name: "Sony DualSense Edge",
    short: "Edge",
    default_enabled: false,
    #[cfg(windows)]
    source: super::Source::Hid(&[
        super::Target {
            id: "vid_054c&pid_0df2",
            connection: Connection::Usb,
            probe: playstation::input(decode),
        },
        super::Target {
            id: "vid&0002054c_pid&0df2",
            connection: Connection::Bluetooth,
            probe: playstation::input(decode),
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
        assert_eq!(decode(Connection::Bluetooth, &packet), None);
        for (status, label) in [
            (0x00, "~5% · On battery"),
            (0x16, "~65% · Charging"),
            (0x2a, "100% · Full"),
        ] {
            packet[53] = status;
            assert_eq!(decode(Connection::Usb, &packet).unwrap().to_string(), label);
        }
        for bad in [0x0b, 0x1f, 0xa1, 0xb0, 0xf0] {
            packet[53] = bad;
            assert_eq!(decode(Connection::Usb, &packet), None);
        }
        assert_eq!(decode(Connection::Usb, &packet[..10]), None);
        assert_eq!(decode(Connection::Usb, &[1; 78]), None);
    }

    #[test]
    fn bluetooth_checks_sequence_offset_and_crc() {
        let mut packet = [0; 78];
        packet[0] = 0x31;
        packet[54] = 0x08;
        let crc = crc32fast::hash(&[&[0xa1][..], &packet[..74]].concat());
        packet[74..].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(
            decode(Connection::Bluetooth, &packet),
            Battery::estimate(85, Power::OnBattery)
        );
        packet[1] ^= 1;
        assert_eq!(decode(Connection::Bluetooth, &packet), None);
    }
}
