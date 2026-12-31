//! A scan enumerates HID interfaces once and preserves the selected device order.
use crate::{
    drivers::{
        Battery, Charge, Connection, Device, Source,
        xbox::{Gamepads, Slot},
    },
    hid,
};

#[derive(Clone, Copy)]
pub(crate) struct Sample {
    pub(crate) battery: Battery,
    pub(crate) connection: Connection,
}

#[derive(Clone)]
pub(crate) enum Reading {
    Gamepads(Gamepads),
    Checking,
    ScanFailed,
    Missing,
    Unavailable,
    Devices(Vec<Sample>),
}

pub(crate) struct Row {
    pub(crate) name: String,
    pub(crate) status: String,
    pub(crate) short: String,
    pub(crate) compact: String,
}

impl Reading {
    /// Keep meter positions stable across hotplug. Each model gets one row.
    pub(crate) fn battery(&self) -> Option<Battery> {
        match self {
            Self::Gamepads(pads) => pads.lowest(),
            Self::Devices(samples) => {
                samples
                    .iter()
                    .map(|s| s.battery)
                    .min_by_key(|b| match b.level() {
                        Charge::Percent(p) | Charge::Estimate(p) => p,
                        Charge::Coarse(_) => unreachable!("XInput has its own level ordering"),
                    })
            }
            _ => None,
        }
    }

    pub(crate) fn rows(&self, device: Device) -> Vec<Row> {
        let status = match self {
            Self::Devices(samples) => {
                return samples
                    .iter()
                    .enumerate()
                    .map(|(i, sample)| {
                        let suffix = if samples.len() > 1 {
                            format!(" #{}", i + 1)
                        } else {
                            String::new()
                        };
                        Row {
                            name: format!(
                                "{}{suffix} ({})",
                                device.name,
                                sample.connection.label()
                            ),
                            short: format!("{}{suffix}", device.short),
                            status: sample.battery.to_string(),
                            compact: sample.battery.level().to_string(),
                        }
                    })
                    .collect();
            }
            Self::Gamepads(pads) => {
                let rows: Vec<_> = pads
                    .players()
                    .map(|(player, slot)| {
                        let (link, status) = match slot {
                            Slot::Wireless(level) => ("Wireless", level.label()),
                            Slot::Wired => ("Wired", "No battery data"),
                            Slot::Unknown => ("Unknown", "No battery data"),
                            Slot::Absent => unreachable!("players skips empty slots"),
                        };
                        let summary = if matches!(slot, Slot::Wireless(_)) {
                            status
                        } else {
                            link
                        };
                        Row {
                            name: format!("Xbox P{player} ({link})"),
                            status: status.into(),
                            short: format!("Xbox P{player}"),
                            compact: summary.into(),
                        }
                    })
                    .collect();
                if !rows.is_empty() {
                    return rows;
                }
                "Not detected"
            }
            Self::Checking => "Checking…",
            Self::ScanFailed => "HID scan failed",
            Self::Missing => "Not detected",
            Self::Unavailable => "Unavailable",
        };
        vec![Row {
            name: device.name.into(),
            short: device.short.into(),
            status: status.into(),
            compact: "—".into(),
        }]
    }
}

pub(super) fn poll(enabled: &[Device]) -> Vec<Reading> {
    #[cfg(debug_assertions)]
    if std::env::var_os("TRAY_BATTERY_DEMO").is_some() {
        use crate::drivers::Power;
        return enabled
            .iter()
            .map(|device| {
                let sample = |percent, power, connection| Sample {
                    battery: Battery::new(percent, power).unwrap(),
                    connection,
                };
                match device.key {
                    "inzone-h9-ii" => {
                        Reading::Devices(vec![sample(92, Power::NotCharging, Connection::Wireless)])
                    }
                    "viper-v3-pro" => {
                        Reading::Devices(vec![sample(72, Power::NotCharging, Connection::Wireless)])
                    }
                    "xinput" => Reading::Gamepads(Gamepads::demo()),
                    "dualsense" => Reading::Devices(vec![
                        sample(75, Power::Charging, Connection::Usb),
                        sample(35, Power::OnBattery, Connection::Bluetooth),
                    ]),
                    _ => Reading::Devices(vec![sample(
                        100,
                        Power::CableConnected,
                        Connection::Wireless,
                    )]),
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
        let mut list = paths
            .iter()
            .map(|p| {
                (
                    String::from_utf16_lossy(p).to_ascii_lowercase(),
                    p.as_slice(),
                )
            })
            .collect::<Vec<_>>();
        list.sort_unstable();
        list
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drivers::{DEVICES, Power};

    #[test]
    fn two_controllers_keep_transport_and_charge_separate() {
        let device = DEVICES.iter().find(|d| d.key == "dualsense").unwrap();
        let wired = Sample {
            battery: Battery::new(75, Power::Charging).unwrap(),
            connection: Connection::Usb,
        };
        let wireless = Sample {
            battery: Battery::new(35, Power::OnBattery).unwrap(),
            connection: Connection::Bluetooth,
        };
        let reading = Reading::Devices(vec![wired, wireless]);
        let rows = reading.rows(*device);
        assert_eq!(rows[0].name, "Sony DualSense #1 (USB)");
        assert_eq!(rows[1].name, "Sony DualSense #2 (Bluetooth)");
        assert_eq!(rows[1].status, "35% · On battery");
        assert_eq!(reading.battery(), Some(wireless.battery));
    }
}
