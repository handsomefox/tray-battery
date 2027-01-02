//! The text for the panel, the tooltip, and the alerts.

use crate::battery::{Battery, Charge, Percentage, Power};
use crate::drivers::{Device, Kind};
use crate::history::TimeLeft;
use crate::reading::{Connection, Reading, Status, Unit};

/// What stands out about a device. It decides the color of the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    Normal,
    Charging,
    Low,
    /// The device gives no reading now, so the charge is an old one.
    Old,
}

/// One device in the panel and in the tooltip.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub(crate) name: String,
    pub(crate) kind: Kind,
    pub(crate) tone: Tone,
    pub(crate) charge: Option<Charge>,
    /// The line below the name.
    pub(crate) detail: String,
    /// The charge and what else matters, or why there is no reading.
    pub(crate) brief: String,
}

impl Row {
    /// The row as a sentence, for a screen reader.
    pub(crate) fn spoken(&self) -> String {
        match self.charge {
            Some(charge) if self.tone == Tone::Old => {
                format!("{}: {}, {charge}", self.name, self.detail)
            }
            _ => format!("{}: {}", self.name, self.brief),
        }
        .replace('~', "about ")
        .replace(" · ", ", ")
    }
}

/// Returns a row for each unit, or one row that says why there are none.
/// `time_left` belongs to the only unit, and `last` is the newest reading that
/// the app remembers. A battery is low at `low_limit`.
pub(crate) fn rows(
    device: &Device,
    reading: &Reading,
    time_left: Option<TimeLeft>,
    last: Option<Charge>,
    low_limit: Percentage,
) -> Vec<Row> {
    let row = Row {
        name: device.name.to_owned(),
        kind: device.kind,
        tone: Tone::Normal,
        charge: None,
        detail: String::new(),
        brief: String::new(),
    };
    let message = match reading {
        Reading::Checking => "Checking…",
        Reading::ScanFailed => "HID scan failed",
        Reading::Scanned(units) => match units.as_slice() {
            [] => "Not connected",
            [unit] => return vec![unit_row(row, unit, time_left, last, low_limit)],
            units => {
                let numbered = |(position, unit): (usize, &Unit)| {
                    let number = unit.player.unwrap_or(position);
                    let row = Row {
                        name: format!("{} (#{number})", row.name),
                        ..row.clone()
                    };
                    unit_row(row, unit, None, None, low_limit)
                };
                return (1..).zip(units).map(numbered).collect();
            }
        },
    };
    vec![old_row(row, message, last)]
}

fn unit_row(
    row: Row,
    unit: &Unit,
    time_left: Option<TimeLeft>,
    last: Option<Charge>,
    low_limit: Percentage,
) -> Row {
    let message = match unit.status {
        Status::Battery(battery) => {
            let row = battery_row(row, unit, battery, time_left);
            return if unit.is_low(low_limit) {
                Row {
                    tone: Tone::Low,
                    ..row
                }
            } else {
                row
            };
        }
        Status::Off => return old_row(row, "Off or asleep", last),
        Status::Unavailable => return old_row(row, "Not responding", last),
        Status::BasicReports => "Basic mode, no battery data".to_owned(),
        Status::NoBatteryData if unit.connection == Connection::Unknown => {
            "No battery data".to_owned()
        }
        Status::NoBatteryData => format!("{}, no battery data", unit.connection),
    };
    Row {
        detail: message.clone(),
        brief: message,
        ..row
    }
}

fn battery_row(row: Row, unit: &Unit, battery: Battery, time_left: Option<TimeLeft>) -> Row {
    let note = time_left
        .map(|time| time.to_string())
        .or_else(|| match battery.power? {
            Power::Charging => Some("Charging".to_owned()),
            Power::Full => Some("Fully charged".to_owned()),
            Power::CableConnected => Some("Cable connected".to_owned()),
            Power::OnBattery | Power::NotCharging => None,
        });
    let charge = battery.charge;
    Row {
        tone: if battery.is_filling() {
            Tone::Charging
        } else {
            Tone::Normal
        },
        charge: Some(charge),
        brief: note
            .as_ref()
            .map_or_else(|| charge.to_string(), |note| format!("{charge} · {note}")),
        detail: note.unwrap_or_else(|| unit.connection.to_string()),
        ..row
    }
}

fn old_row(row: Row, message: &str, last: Option<Charge>) -> Row {
    Row {
        tone: Tone::Old,
        charge: last,
        detail: match last {
            Some(_) => format!("{message} · last reading"),
            None => message.to_owned(),
        },
        brief: message.to_owned(),
        ..row
    }
}

/// Joins the rows into at most `capacity` UTF-16 units. If they do not fit, it
/// shows only the charges. If those do not fit either, it ends with an ellipsis
/// after the last whole row.
pub(crate) fn tooltip(rows: &[Row], capacity: usize) -> String {
    let full = join(rows, |row| row.brief.clone());
    if width(&full) <= capacity {
        return full;
    }
    let only_charge = |row: &Row| match row.charge {
        Some(charge) if row.tone != Tone::Old => charge.to_string(),
        _ => row.brief.clone(),
    };
    let short = join(rows, only_charge);
    if width(&short) <= capacity {
        return short;
    }
    (0..rows.len())
        .rev()
        .map(|count| {
            let mut text = join(&rows[..count], only_charge);
            if count > 0 {
                text.push('\n');
            }
            text.push('…');
            text
        })
        .find(|text| width(text) <= capacity)
        .unwrap_or_default()
}

fn join(rows: &[Row], text: impl Fn(&Row) -> String) -> String {
    rows.iter()
        .map(|row| format!("{}: {}", row.name, text(row)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn width(text: &str) -> usize {
    text.encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battery::Level;
    use crate::drivers::by_key;
    use crate::history::History;
    use std::time::Instant;

    fn exact(percent: u8) -> Charge {
        Charge::Exact(Percentage::new(percent).unwrap())
    }

    fn unit(connection: Connection, status: Status) -> Unit {
        Unit {
            player: None,
            connection,
            status,
        }
    }

    fn charged(percent: u8, power: Power) -> Status {
        Status::Battery(Battery {
            charge: exact(percent),
            power: Some(power),
        })
    }

    fn only(reading: &Reading, last: Option<Charge>) -> Row {
        let device = by_key("viper-v3-pro").unwrap();
        let mut rows = rows(device, reading, None, last, Percentage::DEFAULT_LOW_LIMIT);
        assert_eq!(rows.len(), 1);
        rows.remove(0)
    }

    #[test]
    fn a_reading_says_only_what_matters() {
        for (connection, power, tone, detail, brief) in [
            (
                Connection::Wireless,
                Power::NotCharging,
                Tone::Low,
                "Wireless",
                "18%",
            ),
            (
                Connection::Wireless,
                Power::Charging,
                Tone::Charging,
                "Charging",
                "18% · Charging",
            ),
            (
                Connection::Wireless,
                Power::CableConnected,
                Tone::Normal,
                "Cable connected",
                "18% · Cable connected",
            ),
            (
                Connection::Usb,
                Power::NotCharging,
                Tone::Normal,
                "USB",
                "18%",
            ),
        ] {
            let reading = Reading::Scanned(vec![unit(connection, charged(18, power))]);
            let row = only(&reading, None);
            assert_eq!((row.tone, row.charge), (tone, Some(exact(18))));
            assert_eq!((row.detail.as_str(), row.brief.as_str()), (detail, brief));
        }
    }

    #[test]
    fn the_time_left_replaces_the_connection() {
        let device = by_key("viper-v3-pro").unwrap();
        let mut history = History::with_rates([("viper-v3-pro", 60, 1)]);
        let mut row = |power| {
            let reading = Reading::Scanned(vec![unit(Connection::Wireless, charged(60, power))]);
            history.observe(device, &reading, Instant::now());
            rows(
                device,
                &reading,
                history.time_left(device, &reading),
                history.last(device),
                Percentage::DEFAULT_LOW_LIMIT,
            )
            .remove(0)
        };
        assert_eq!(row(Power::NotCharging).detail, "~60h left");
        let charging = row(Power::Charging);
        assert_eq!(charging.brief, "60% · Full in 40m");
        assert_eq!(charging.spoken(), "Razer Viper V3 Pro: 60%, Full in 40m");
    }

    #[test]
    fn a_device_without_a_reading_shows_the_last_one() {
        let silent = |status| Reading::Scanned(vec![unit(Connection::Wireless, status)]);
        for (reading, message) in [
            (Reading::Checking, "Checking…"),
            (Reading::ScanFailed, "HID scan failed"),
            (Reading::Scanned(Vec::new()), "Not connected"),
            (silent(Status::Off), "Off or asleep"),
            (silent(Status::Unavailable), "Not responding"),
        ] {
            let row = only(&reading, Some(exact(40)));
            assert_eq!((row.tone, row.charge), (Tone::Old, Some(exact(40))));
            assert_eq!(row.detail, format!("{message} · last reading"));
            assert_eq!(row.brief, message);
            let row = only(&reading, None);
            assert_eq!((row.charge, row.detail.as_str()), (None, message));
        }
    }

    #[test]
    fn only_several_units_get_numbers() {
        let player = |player, connection, status| Unit {
            player: Some(player),
            ..unit(connection, status)
        };
        let low = Status::Battery(Battery {
            charge: Charge::Coarse(Level::Low),
            power: None,
        });
        let texts = |key: &str, units: Vec<Unit>| -> Vec<(String, String)> {
            let reading = Reading::Scanned(units);
            rows(
                by_key(key).unwrap(),
                &reading,
                None,
                Some(exact(50)),
                Percentage::DEFAULT_LOW_LIMIT,
            )
            .into_iter()
            .map(|row| (row.name, row.brief))
            .collect()
        };
        assert_eq!(
            texts(
                "xinput",
                vec![
                    player(2, Connection::Wired, Status::NoBatteryData),
                    player(4, Connection::Wireless, low),
                ]
            ),
            [
                (
                    "Xbox Controller (#2)".into(),
                    "Wired, no battery data".into()
                ),
                ("Xbox Controller (#4)".into(), "Low".into()),
            ]
        );
        assert_eq!(
            texts(
                "dualsense",
                vec![
                    unit(Connection::Usb, charged(75, Power::Full)),
                    unit(Connection::Bluetooth, Status::BasicReports),
                ]
            ),
            [
                ("Sony DualSense (#1)".into(), "75% · Fully charged".into()),
                (
                    "Sony DualSense (#2)".into(),
                    "Basic mode, no battery data".into()
                ),
            ]
        );
    }

    #[test]
    fn a_long_tooltip_drops_details_and_then_whole_rows() {
        let charging = Reading::Scanned(vec![unit(
            Connection::Usb,
            charged(55, Power::CableConnected),
        )]);
        let row = Row {
            name: "🎮".into(),
            ..only(&charging, None)
        };
        let rows = [row.clone(), row.clone(), row];
        let full = "🎮: 55% · Cable connected";
        assert_eq!(tooltip(&rows, 77), [full; 3].join("\n"));
        assert_eq!(tooltip(&rows, 76), "🎮: 55%\n🎮: 55%\n🎮: 55%");
        assert_eq!(tooltip(&rows, 22), "🎮: 55%\n🎮: 55%\n…");
        assert_eq!(tooltip(&rows, 16), "🎮: 55%\n…");
        assert_eq!(tooltip(&rows, 1), "…");
        assert_eq!(tooltip(&rows, 0), "");
    }
}
