//! The text for the tray menu and the tooltip.

use crate::battery::{Battery, Power};
use crate::drivers::Device;
use crate::history::TimeLeft;
use crate::reading::{Connection, Reading, Status, Unit};

/// One line of the menu and of the tooltip.
pub(crate) struct Row {
    pub(crate) name: String,
    pub(crate) short_name: String,
    /// The connection, the charge, the power state, and the time left.
    pub(crate) status: String,
    /// Only the charge, whether it charges, and the time left.
    pub(crate) brief: String,
    /// Only the charge, for a tooltip that runs out of space.
    pub(crate) summary: String,
    pub(crate) battery: Option<Battery>,
}

/// Returns a row for each unit, or one row that says why there are none.
/// `time_left` belongs to the only unit.
pub(crate) fn rows(device: &Device, reading: &Reading, time_left: Option<TimeLeft>) -> Vec<Row> {
    let message = match reading {
        Reading::Checking => "Checking…",
        Reading::ScanFailed => "HID scan failed",
        Reading::Scanned(units) if units.is_empty() => "Not detected",
        Reading::Scanned(units) => {
            return (1..)
                .zip(units)
                .map(|(position, unit)| {
                    let number = (units.len() > 1).then_some(unit.player.unwrap_or(position));
                    unit_row(device, number, unit, time_left)
                })
                .collect();
        }
    };
    vec![Row {
        name: device.name.to_owned(),
        short_name: device.short_name.to_owned(),
        status: message.to_owned(),
        brief: message.to_owned(),
        summary: message.to_owned(),
        battery: None,
    }]
}

fn unit_row(
    device: &Device,
    number: Option<usize>,
    unit: &Unit,
    time_left: Option<TimeLeft>,
) -> Row {
    let suffix = number.map_or_else(String::new, |number| format!(" (#{number})"));
    let (status, summary) = match unit.status {
        Status::Battery(battery) => (battery.to_string(), battery.charge.to_string()),
        Status::BasicReports => (
            "Basic mode, no battery data".to_owned(),
            "Basic mode".to_owned(),
        ),
        Status::NoBatteryData => ("No battery data".to_owned(), no_data_summary(unit)),
        Status::Unavailable => ("Unavailable".to_owned(), "—".to_owned()),
    };
    let battery = unit.status.battery();
    let time_left = time_left.map_or_else(String::new, |time| format!(" · {time}"));
    let charging = match battery.and_then(|battery| battery.power) {
        Some(power @ Power::Charging) => format!(" · {power}"),
        _ => String::new(),
    };
    Row {
        name: format!("{}{suffix}", device.name),
        short_name: format!("{}{suffix}", device.short_name),
        status: format!("{} · {status}{time_left}", unit.connection),
        brief: format!("{summary}{charging}{time_left}"),
        summary,
        battery,
    }
}

fn no_data_summary(unit: &Unit) -> String {
    match unit.connection {
        Connection::Unknown => "No data".to_owned(),
        connection => connection.to_string(),
    }
}

/// Joins the rows into at most `capacity` UTF-16 units. If they do not fit, it
/// shortens them. If the summaries do not fit either, it ends with an ellipsis
/// after the last whole row.
pub(crate) fn tooltip(rows: &[Row], capacity: usize) -> String {
    let texts: [fn(&Row) -> &str; 3] = [|row| &row.status, |row| &row.brief, |row| &row.summary];
    for text in texts {
        let joined = join(rows, text);
        if width(&joined) <= capacity {
            return joined;
        }
    }
    (0..rows.len())
        .rev()
        .map(|count| {
            let mut text = join(&rows[..count], |row| &row.summary);
            if count > 0 {
                text.push('\n');
            }
            text.push('…');
            text
        })
        .find(|text| width(text) <= capacity)
        .unwrap_or_default()
}

fn join(rows: &[Row], text: impl Fn(&Row) -> &str) -> String {
    rows.iter()
        .map(|row| format!("{}: {}", row.short_name, text(row)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn width(text: &str) -> usize {
    text.encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battery::{Charge, Level, Percentage};
    use crate::drivers::by_key;
    use crate::history::History;

    fn lines(key: &str, reading: &Reading) -> Vec<(String, String)> {
        rows(by_key(key).unwrap(), reading, None)
            .into_iter()
            .map(|row| (row.name, row.status))
            .collect()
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
            charge: Charge::Exact(Percentage::new(percent).unwrap()),
            power: Some(power),
        })
    }

    #[test]
    fn only_several_units_get_numbers() {
        let usb = unit(Connection::Usb, charged(75, Power::Charging));
        let bluetooth = unit(Connection::Bluetooth, Status::BasicReports);
        assert_eq!(
            lines("dualsense", &Reading::Scanned(vec![usb])),
            [("Sony DualSense".into(), "USB · 75% · Charging".into())]
        );
        assert_eq!(
            lines("dualsense", &Reading::Scanned(vec![usb, bluetooth])),
            [
                ("Sony DualSense (#1)".into(), "USB · 75% · Charging".into()),
                (
                    "Sony DualSense (#2)".into(),
                    "Bluetooth · Basic mode, no battery data".into()
                ),
            ]
        );
    }

    #[test]
    fn xbox_units_keep_their_player_numbers() {
        let player = |player, connection, status| Unit {
            player: Some(player),
            ..unit(connection, status)
        };
        let low = Status::Battery(Battery {
            charge: Charge::Coarse(Level::Low),
            power: None,
        });
        let reading = Reading::Scanned(vec![
            player(2, Connection::Wired, Status::NoBatteryData),
            player(4, Connection::Wireless, low),
        ]);
        assert_eq!(
            lines("xinput", &reading),
            [
                (
                    "Xbox / XInput (#2)".into(),
                    "Wired · No battery data".into()
                ),
                ("Xbox / XInput (#4)".into(), "Wireless · Low".into()),
            ]
        );
    }

    #[test]
    fn the_time_left_comes_last() {
        let device = by_key("viper-v3-pro").unwrap();
        let history = History::parse("viper-v3-pro 36000 10 600 10");
        let texts = |power| {
            let reading = Reading::Scanned(vec![unit(Connection::Wireless, charged(60, power))]);
            let row = rows(device, &reading, history.time_left(device, &reading)).remove(0);
            (row.status, row.brief)
        };
        assert_eq!(
            texts(Power::NotCharging),
            (
                "Wireless · 60% · Not charging · est. 60h left".into(),
                "60% · est. 60h left".into()
            )
        );
        assert_eq!(
            texts(Power::Charging),
            (
                "Wireless · 60% · Charging · est. 40m left".into(),
                "60% · Charging · est. 40m left".into()
            )
        );
    }

    #[test]
    fn a_model_without_units_says_why() {
        for (reading, message) in [
            (Reading::Checking, "Checking…"),
            (Reading::ScanFailed, "HID scan failed"),
            (Reading::Scanned(Vec::new()), "Not detected"),
        ] {
            assert_eq!(
                lines("viper-v3-pro", &reading),
                [("Razer Viper V3 Pro".into(), message.into())]
            );
        }
    }

    #[test]
    fn a_long_tooltip_drops_details_and_then_whole_rows() {
        let row = || Row {
            name: String::new(),
            short_name: "🎮".into(),
            status: "USB · 55%".into(),
            brief: "55% · 1h".into(),
            summary: "55%".into(),
            battery: None,
        };
        let rows = [row(), row(), row()];
        assert_eq!(
            tooltip(&rows, 41),
            "🎮: USB · 55%\n🎮: USB · 55%\n🎮: USB · 55%"
        );
        assert_eq!(
            tooltip(&rows, 40),
            "🎮: 55% · 1h\n🎮: 55% · 1h\n🎮: 55% · 1h"
        );
        assert_eq!(tooltip(&rows, 37), "🎮: 55%\n🎮: 55%\n🎮: 55%");
        assert_eq!(tooltip(&rows, 17), "🎮: 55%\n🎮: 55%\n…");
        assert_eq!(tooltip(&rows, 16), "🎮: 55%\n…");
        assert_eq!(tooltip(&rows, 1), "…");
        assert_eq!(tooltip(&rows, 0), "");
    }
}
