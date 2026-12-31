//! `DualShock` 4 CUH-ZCT1 and CUH-ZCT2 share the same battery flags.
use super::{
    Battery, Connection, Power,
    playstation::{self, Report},
};

fn decode(connection: Connection, packet: &[u8]) -> Option<Battery> {
    const STATUS: usize = 29;
    const CABLE: u8 = 0x10;
    const LEVEL: u8 = 0x0f;
    const CHARGED: u8 = 11;
    let status = *Report::DualShock.payload(connection, packet)?.get(STATUS)?;
    let power = match (status & CABLE != 0, status & LEVEL) {
        (true, CHARGED) => return Battery::new(100, Power::Full),
        (true, _) => Power::Charging,
        (false, _) => Power::OnBattery,
    };
    playstation::battery(status, power)
}

pub(super) const DEVICE: super::Device = super::Device {
    model: super::Model::DualShock,
    key: "dualshock-4",
    name: "Sony DualShock 4",
    short: "DS4",
    default_enabled: false,
    #[cfg(windows)]
    source: super::Source::Hid(&[
        super::Target {
            id: "vid_054c&pid_05c4",
            connection: Connection::Usb,
            probe: playstation::input(Report::DualShock, decode),
        },
        super::Target {
            id: "vid_054c&pid_09cc",
            connection: Connection::Usb,
            probe: playstation::input(Report::DualShock, decode),
        },
        super::Target {
            id: "vid&0002054c_pid&05c4",
            connection: Connection::Bluetooth,
            probe: playstation::input(Report::DualShock, decode),
        },
        super::Target {
            id: "vid&0002054c_pid&09cc",
            connection: Connection::Bluetooth,
            probe: playstation::input(Report::DualShock, decode),
        },
    ]),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usb_power_and_faults() {
        let mut p = [0; 64];
        p[0] = 1;
        for (status, expected) in [
            (0x04, "~45% · On battery"),
            (0x13, "~35% · Charging"),
            (0x1b, "100% · Full"),
        ] {
            p[30] = status;
            assert_eq!(decode(Connection::Usb, &p).unwrap().to_string(), expected);
        }
        p[30] = 0x1f;
        assert_eq!(decode(Connection::Usb, &p), None);
        assert_eq!(decode(Connection::Usb, &p[..10]), None);
    }

    #[test]
    fn bluetooth_requires_hid_data_and_valid_checksum() {
        let mut p = [0; 78];
        p[0] = 0x11;
        p[1] = 0x80;
        p[32] = 0x08;
        let crc = crc32fast::hash(&[&[0xa1][..], &p[..74]].concat());
        p[74..].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(
            decode(Connection::Bluetooth, &p),
            Battery::estimate(85, Power::OnBattery)
        );
        p[32] ^= 1;
        assert_eq!(decode(Connection::Bluetooth, &p), None);
        p[1] = 0;
        assert_eq!(decode(Connection::Bluetooth, &p), None);
    }
}
