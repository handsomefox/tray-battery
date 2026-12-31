//! Labels shared by the tray menu and the Windows tooltip.
use crate::{
    drivers::{Device, xbox::Slot},
    monitor::{Reading, Status},
};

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
    pub(crate) fn rows(&self, device: Device) -> Vec<Row> {
        let status = match self {
            Self::Devices(samples) => {
                return samples
                    .iter()
                    .enumerate()
                    .map(|(index, sample)| {
                        let (status, compact) = match sample.status {
                            Status::Battery(b) => (b.to_string(), b.label()),
                            Status::BasicBluetooth => {
                                ("Basic mode, no battery data".into(), "Basic mode".into())
                            }
                            Status::Unavailable => ("Unavailable".into(), "—".into()),
                        };
                        Row::new(
                            device,
                            (samples.len() > 1).then_some(index + 1),
                            format!("{} · {status}", sample.connection.label()),
                            compact,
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
                            Slot::Bluetooth(None) => ("Bluetooth · Unavailable".into(), "—".into()),
                            Slot::Bluetooth(Some(percent)) => {
                                let label = format!("{}%", percent.get());
                                (format!("Bluetooth · {label}"), label)
                            }
                            Slot::Wireless(level) => (
                                format!("Wireless · {}", level.label()),
                                level.label().to_owned(),
                            ),
                            Slot::Wired => ("Wired · No battery data".into(), "Wired".into()),
                            Slot::Unknown => (
                                "Connection unknown · No battery data".into(),
                                "Unknown".into(),
                            ),
                            Slot::Absent => return None,
                        };
                        Some(Row::new(
                            device,
                            multiple.then_some(player),
                            status,
                            compact,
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
        };
        vec![Row::new(device, None, status.into(), "—".into())]
    }
}

pub(crate) fn tooltip(rows: &[Row], capacity: usize) -> String {
    let full = rows
        .iter()
        .map(|r| format!("{}: {}", r.short, r.status))
        .collect::<Vec<_>>()
        .join("\n");
    if full.encode_utf16().count() <= capacity {
        return full;
    }
    let mut lines = Vec::new();
    let mut used = 0;
    for row in rows {
        let line = format!("{}: {}", row.short, row.compact);
        let cost = line.encode_utf16().count() + usize::from(!lines.is_empty());
        if used + cost > capacity {
            if capacity == 0 {
                return String::new();
            }
            // Drop a whole row if the newline and ellipsis need its space.
            if used + 2 > capacity {
                lines.pop();
            }
            lines.push("…".into());
            break;
        }
        lines.push(line);
        used += cost;
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        drivers::{Battery, Charge, Connection, DEVICES, Power, xbox::Gamepads},
        monitor::Sample,
    };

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
            status: Battery::new(75, Power::Charging).into(),
            connection: Connection::Usb,
        };
        let wireless = Sample {
            status: Battery::new(35, Power::OnBattery).into(),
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
        assert_eq!(
            reading.battery(),
            wireless.status.battery().map(Charge::Numeric)
        );
    }

    #[test]
    fn short_tooltips_keep_complete_rows() {
        let row = || Row {
            name: "Model".into(),
            short: "🎮".into(),
            status: "USB · 55%".into(),
            compact: "55%".into(),
        };
        let rows = [row(), row(), row()];
        assert_eq!(tooltip(&rows, 15), "🎮: 55%\n…");
        assert_eq!(tooltip(&rows, 17), "🎮: 55%\n🎮: 55%\n…");
        for limit in 0..48 {
            assert!(tooltip(&rows, limit).encode_utf16().count() <= limit);
        }
    }
}
