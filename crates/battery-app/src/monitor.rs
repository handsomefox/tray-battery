//! A scan enumerates HID interfaces once and preserves the selected device order.
use crate::{
    drivers::{Battery, Device, Source, xbox::Gamepads},
    hid,
};
#[derive(Clone, Copy)]
pub(crate) enum Reading {
    Gamepads(Gamepads),
    Checking,
    ScanFailed,
    Missing,
    Unavailable,
    Ready {
        battery: Battery,
        connection: &'static str,
    },
}

impl Reading {
    pub(crate) fn battery(self) -> Option<Battery> {
        match self {
            Self::Gamepads(pads) => pads.lowest(),
            Self::Ready { battery, .. } => Some(battery),
            _ => None,
        }
    }
}

impl std::fmt::Display for Reading {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Gamepads(pads) => write!(f, "{pads}"),
            Self::Checking => f.write_str("Checking…"),
            Self::ScanFailed => f.write_str("HID scan failed"),
            Self::Missing => f.write_str("Not detected"),
            Self::Unavailable => f.write_str("Unavailable"),
            Self::Ready {
                battery,
                connection,
            } => write!(f, "{connection}{battery}"),
        }
    }
}

pub(super) fn poll(enabled: &[Device]) -> Vec<Reading> {
    #[cfg(debug_assertions)]
    if std::env::var_os("TRAY_BATTERY_DEMO").is_some() {
        use crate::drivers::Power;
        return enabled
            .iter()
            .map(|device| {
                let (level, power) = match device.key {
                    "inzone-h9-ii" => (86, Power::Charging),
                    "viper-v3-pro" => (65, Power::NotCharging),
                    "xinput" => return Reading::Gamepads(Gamepads::demo()),
                    "dualsense" => (35, Power::OnBattery),
                    _ => (100, Power::CableConnected),
                };
                Reading::Ready {
                    battery: Battery::new(level, power).unwrap(),
                    connection: "Demo · ",
                }
            })
            .collect();
    }
    // XInput is independent of HID enumeration, including scan failures.
    let paths = enabled
        .iter()
        .any(|device| matches!(device.source, Source::Hid(_)))
        .then(hid::paths)
        .flatten();
    let interfaces = paths.as_ref().map(|paths| {
        paths
            .iter()
            .map(|p| {
                (
                    String::from_utf16_lossy(p).to_ascii_lowercase(),
                    p.as_slice(),
                )
            })
            .collect::<Vec<_>>()
    });
    enabled
        .iter()
        .map(|device| match device.source {
            Source::Gamepads(poll) => Reading::Gamepads(poll()),
            Source::Hid(targets) => interfaces
                .as_ref()
                .map_or(Reading::ScanFailed, |list| hid::probe_device(targets, list)),
        })
        .collect()
}
