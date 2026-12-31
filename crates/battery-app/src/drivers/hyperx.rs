//! Cloud III Wireless, interface 3. The cable flag does not establish charging.
use super::{Battery, Power};

const REPORT_ID: u8 = 0x66;
const CONNECTION_EVENT: u8 = 0x0d;
const STATUS: usize = 2;
const LEVEL: usize = 4;
const REPORT_SIZE: usize = 62;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Query {
    Connected = 0x82,
    Level = 0x89,
    Cable = 0x8a,
}

impl Query {
    fn request(self) -> [u8; REPORT_SIZE] {
        let mut request = [0; REPORT_SIZE];
        request[..2].copy_from_slice(&[REPORT_ID, self as u8]);
        request
    }

    fn reply(self, packet: &[u8]) -> Option<u8> {
        let [REPORT_ID, command, ..] = packet else {
            return None;
        };
        let event = self == Self::Connected && *command == CONNECTION_EVENT;
        if *command != self as u8 && !event {
            return None;
        }
        let offset = match self {
            Self::Level => LEVEL,
            Self::Connected | Self::Cable => STATUS,
        };
        packet.get(offset).copied()
    }
}

fn read(mut query: impl FnMut(Query) -> Option<u8>) -> Option<Battery> {
    if query(Query::Connected)? != 1 {
        return None;
    }
    let percent = query(Query::Level)?;
    let power = match query(Query::Cable) {
        Some(0) => Power::OnBattery,
        Some(1) => Power::CableConnected,
        _ => Power::Unknown,
    };
    Battery::new(percent, power)
}

pub(super) const DEVICE: super::Device = super::Device {
    model: super::Model::Cloud,
    key: "cloud-iii-wireless",
    name: "HyperX Cloud III Wireless",
    short: "Cloud III",
    default_enabled: true,
    #[cfg(windows)]
    source: super::Source::Hid(&[super::Target {
        id: "vid_03f0&pid_05b7&mi_03",
        connection: super::Connection::Wireless,
        probe: super::Probe::Reports(|io| {
            const TIMEOUT: std::time::Duration = std::time::Duration::from_millis(600);
            if io.input_size() <= LEVEL {
                return None;
            }
            read(|query| io.query(query.request(), TIMEOUT, |packet| query.reply(packet)))
        }),
    }]),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_only_expected_status_reports() {
        assert_eq!(&Query::Level.request()[..2], &[0x66, 0x89]);
        assert_eq!(Query::Level.reply(&[0x66, 0x89, 0, 0, 77]), Some(77));
        assert_eq!(Query::Level.reply(&[0x66, 0x89]), None);
        assert_eq!(Query::Level.reply(&[0x66, 0x8a, 1]), None);
        assert_eq!(Query::Connected.reply(&[0x66, 0x0d, 1]), Some(1));
    }

    #[test]
    fn requires_a_connected_headset_and_valid_level() {
        assert_eq!(read(|_| Some(0)), None);
        assert_eq!(
            read(|id| Some(if id == Query::Connected { 1 } else { 101 })),
            None
        );
        for (cable, power) in [
            (None, Power::Unknown),
            (Some(1), Power::CableConnected),
            (Some(0), Power::OnBattery),
        ] {
            assert_eq!(
                read(|id| match id {
                    Query::Connected => Some(1),
                    Query::Level => Some(77),
                    Query::Cable => cable,
                }),
                Battery::new(77, power)
            );
        }
    }
}
