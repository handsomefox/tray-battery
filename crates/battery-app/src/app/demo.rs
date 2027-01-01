//! Simulated readings for a debug build with `TRAY_BATTERY_DEMO=1`, to check
//! the icon, the menu, the tooltip, and the alerts without hardware.

use super::Readings;
use crate::battery::{Battery, Charge, Level, Percentage, Power};
use crate::drivers::Device;
use crate::drivers::microsoft::xbox::{self, Slot};
use crate::history::History;
use crate::reading::{Connection, Reading, Status, Unit};

pub(super) fn is_on() -> bool {
    std::env::var_os("TRAY_BATTERY_DEMO").is_some_and(|value| value == "1")
}

pub(super) fn readings(devices: &[&'static Device]) -> Readings {
    devices
        .iter()
        .map(|&device| (device, Reading::Scanned(units(device.key))))
        .collect()
}

pub(super) fn history() -> History {
    History::parse("inzone-h9-ii 90000 80 3600 40\nviper-v3-pro 240000 70 0 0")
}

fn units(key: &str) -> Vec<Unit> {
    use Connection::{Bluetooth, Usb, Wireless};
    match key {
        "inzone-h9-ii" => vec![unit(Wireless, exact(86), Power::Charging)],
        "viper-v3-pro" => vec![unit(Wireless, exact(18), Power::NotCharging)],
        "cloud-iii-wireless" => vec![unit(Wireless, exact(62), Power::CableConnected)],
        "xinput" => xbox::units(
            [
                Slot::Wireless(Level::Low),
                Slot::Wired,
                Slot::Wireless(Level::Full),
                Slot::Empty,
            ],
            &[],
        ),
        "dualsense" => vec![
            unit(Usb, estimate(75), Power::Charging),
            unit(Bluetooth, estimate(35), Power::OnBattery),
            Unit {
                player: None,
                connection: Bluetooth,
                status: Status::BasicReports,
            },
        ],
        // The rest are not connected.
        _ => Vec::new(),
    }
}

fn unit(connection: Connection, charge: Option<Charge>, power: Power) -> Unit {
    Unit {
        player: None,
        connection,
        status: charge
            .map(|charge| Battery {
                charge,
                power: Some(power),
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
