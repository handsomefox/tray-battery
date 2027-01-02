//! Simulated readings for a debug build with `TRAY_BATTERY_DEMO` set, to check
//! the icon, the panel, the tooltip, and the alerts without hardware. `1` is a
//! usual set of devices, and `2` has several units of some models.

use std::sync::atomic::{AtomicU8, Ordering};

use super::Readings;
use crate::battery::{Battery, Charge, Level, Percentage, Power};
use crate::drivers::Device;
use crate::drivers::microsoft::xbox::{self, Slot};
use crate::history::History;
use crate::reading::{Connection, Reading, Status, Unit};
use crate::settings::Settings;

pub(super) fn is_on() -> bool {
    number().is_some()
}

fn number() -> Option<u8> {
    let value = std::env::var("TRAY_BATTERY_DEMO").ok()?;
    value.parse().ok().filter(|number| *number > 0)
}

pub(super) fn readings(devices: &[&'static Device]) -> Readings {
    // The charging headset gets a little fuller with every scan.
    static SCANS: AtomicU8 = AtomicU8::new(0);
    let charge = 86 + SCANS.fetch_add(1, Ordering::Relaxed) % 15;
    let units = if number() == Some(1) {
        usual_units
    } else {
        many_units
    };
    devices
        .iter()
        .map(|&device| (device, Reading::Scanned(units(device.key, charge))))
        .collect()
}

/// Remembers a headset that is not connected, a controller that is off, and a
/// device that is not in the catalog.
pub(super) fn settings() -> Settings {
    Settings::parse(
        "inzone-h9-ii\nviper-v3-pro\ntooltip:dualsense\ntooltip:xinput\n\
         tooltip:cloud-iii-wireless\noff:dualshock-4\n\
         tooltip:lemokey-link\ntooltip:bluetooth-headset:WH-1000XM5",
    )
}

pub(super) fn history() -> History {
    History::parse(
        "inzone-h9-ii 90000 80 3600 40\nviper-v3-pro 60000 50 0 0\n\
         dualsense 14000 50 0 0\ncloud-iii-wireless 0 0 0 0 40%",
    )
}

fn usual_units(key: &str, charge: u8) -> Vec<Unit> {
    use Connection::{Bluetooth, Wireless};
    let slots = [
        Slot::Wireless(Level::Medium),
        Slot::Empty,
        Slot::Empty,
        Slot::Empty,
    ];
    match key {
        "inzone-h9-ii" => vec![unit(Wireless, exact(charge), Power::Charging)],
        "viper-v3-pro" => vec![unit(Wireless, exact(18), Power::NotCharging)],
        "dualsense" => vec![unit(Bluetooth, estimate(65), Power::OnBattery)],
        "xinput" => xbox::units(slots, &[]),
        "lemokey-link" => vec![unit(Wireless, exact(90), None)],
        "bluetooth-headset:WH-1000XM5" => vec![unit(Bluetooth, exact(70), None)],
        // The rest are not connected.
        _ => Vec::new(),
    }
}

fn many_units(key: &str, charge: u8) -> Vec<Unit> {
    use Connection::{Bluetooth, Usb, Wireless};
    let slots = [
        Slot::Wireless(Level::Low),
        Slot::Wired,
        Slot::Wireless(Level::Full),
        Slot::Empty,
    ];
    match key {
        "inzone-h9-ii" => vec![unit(Wireless, exact(charge), Power::Charging)],
        "viper-v3-pro" => vec![Unit {
            player: None,
            connection: Wireless,
            status: Status::Off,
        }],
        "cloud-iii-wireless" => vec![unit(Wireless, exact(62), Power::CableConnected)],
        "xinput" => xbox::units(slots, &[]),
        "dualsense" => vec![
            unit(Usb, estimate(75), Power::Charging),
            unit(Bluetooth, estimate(35), Power::OnBattery),
            Unit {
                player: None,
                connection: Bluetooth,
                status: Status::BasicReports,
            },
        ],
        _ => Vec::new(),
    }
}

fn unit(connection: Connection, charge: Option<Charge>, power: impl Into<Option<Power>>) -> Unit {
    Unit {
        player: None,
        connection,
        status: charge
            .map(|charge| Battery {
                charge,
                power: power.into(),
            })
            .into(),
    }
}

fn exact(percent: u8) -> Option<Charge> {
    Percentage::new(percent).map(Charge::Exact)
}

fn estimate(percent: u8) -> Option<Charge> {
    Percentage::new(percent).map(Charge::Estimate)
}
