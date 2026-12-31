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

impl Row {
    fn new(device: Device, number: Option<usize>, status: String, compact: String) -> Self {
        let suffix = number.map_or_else(String::new, |n| format!(" (#{n})"));
        Self {
            name: format!("{}{suffix}", device.name),
            short: format!("{}{suffix}", device.short),
            status,
            compact,
        }
    }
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
                    .map(|(index, sample)| {
                        Row::new(
                            device,
                            (samples.len() > 1).then_some(index + 1),
                            format!("{} · {}", sample.connection.label(), sample.battery),
                            sample.battery.level().to_string(),
                        )
                    })
                    .collect();
            }
            Self::Gamepads(pads) => {
                let multiple = pads.players().count() > 1;
                let rows: Vec<_> = pads
                    .players()
                    .filter_map(|(player, slot)| {
                        let (status, compact) = match slot {
                            Slot::Wireless(level) => {
                                (format!("Wireless · {}", level.label()), level.label())
                            }
                            Slot::Wired => ("Wired · No battery data".into(), "Wired"),
                            Slot::Unknown => {
                                ("Connection unknown · No battery data".into(), "Unknown")
                            }
                            Slot::Absent => return None,
                        };
                        Some(Row::new(
                            device,
                            multiple.then_some(player),
                            status,
                            compact.into(),
                        ))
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
        vec![Row::new(device, None, status.into(), "—".into())]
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
    fn player_slot_numbers_match_the_hid_naming_convention() {
        let device = DEVICES.iter().find(|d| d.key == "xinput").unwrap();
        let rows = Reading::Gamepads(Gamepads::demo()).rows(*device);
        assert_eq!(rows[0].name, "Xbox / XInput (#1)");
        assert_eq!(rows[1].short, "Xbox (#2)");
        assert_eq!(rows[1].status, "Wired · No battery data");
    }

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
        assert_eq!(rows[0].name, "Sony DualSense (#1)");
        assert_eq!(rows[1].name, "Sony DualSense (#2)");
        assert_eq!(rows[1].short, "DualSense (#2)");
        assert_eq!(rows[1].status, "Bluetooth · 35% · On battery");
        assert_eq!(
            Reading::Devices(vec![wired]).rows(*device)[0].name,
            "Sony DualSense"
        );
        assert_eq!(reading.battery(), Some(wireless.battery));
    }
}
