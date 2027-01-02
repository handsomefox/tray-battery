//! Xbox controllers, which Windows reads for us.
//!
//! `XInput` knows each controller's player number and one of four battery
//! levels. For a Bluetooth controller, Windows may also keep a percentage, but
//! nothing says which player that controller is. [`units`] combines the two
//! only where there is one way to do it.

use crate::battery::{Battery, Charge, Level, Percentage};
use crate::drivers::bluetooth::Peripheral;
use crate::drivers::{Device, Kind, Source};
use crate::reading::{Connection, Status, Unit};

pub(super) const DEVICE: Device = Device {
    key: "xinput",
    name: "Xbox Controller",
    kind: Kind::Controller,
    hardware: &[],
    source: Source::Xbox,
};

/// The number of controllers that `XInput` supports.
pub(crate) const PLAYERS: usize = 4;

/// What `XInput` says about one player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Empty,
    Wired,
    Wireless(Level),
    /// A controller is there, without a battery type or level.
    Unknown,
}

/// Lists the connected controllers. Of the devices on Bluetooth, only the Xbox
/// controllers count.
pub(crate) fn units(slots: [Slot; PLAYERS], bluetooth: &[Peripheral]) -> Vec<Unit> {
    let percentages: Vec<_> = bluetooth
        .iter()
        .filter(|device| device.is_xbox)
        .map(|device| device.percent)
        .collect();
    let mut units: Vec<Unit> = (1..)
        .zip(slots)
        .filter_map(|(player, slot)| {
            let (connection, status) = match slot {
                Slot::Empty => return None,
                Slot::Wired => (Connection::Wired, Status::NoBatteryData),
                Slot::Unknown => (Connection::Unknown, Status::NoBatteryData),
                Slot::Wireless(level) => (
                    Connection::Wireless,
                    Status::Battery(battery(Charge::Coarse(level))),
                ),
            };
            Some(Unit {
                player: Some(player),
                connection,
                status,
            })
        })
        .collect();
    match (units.as_mut_slice(), percentages.as_slice()) {
        // XInput can miss a connected controller. Without players, nothing
        // can be assigned to the wrong one.
        ([], _) => percentages
            .into_iter()
            .map(|percent| bluetooth_unit(None, percent))
            .collect(),
        ([only], [Some(percent)]) => {
            *only = bluetooth_unit(only.player, Some(*percent));
            units
        }
        _ => units,
    }
}

fn bluetooth_unit(player: Option<usize>, percent: Option<Percentage>) -> Unit {
    Unit {
        player,
        connection: Connection::Bluetooth,
        status: percent
            .map(|percent| battery(Charge::Exact(percent)))
            .into(),
    }
}

/// Neither source says whether the controller is charging.
fn battery(charge: Charge) -> Battery {
    Battery {
        charge,
        power: None,
    }
}

/// Whether a device ID is the HID service of a Bluetooth Low Energy Xbox
/// controller. Expects lowercase.
pub(crate) fn is_bluetooth_service(device_id: &str) -> bool {
    /// 1812 is the HID service, 045e is Microsoft, and 02 says that the USB
    /// Implementers Forum assigned that vendor ID.
    const PREFIX: &str = r"bthledevice\{00001812-0000-1000-8000-00805f9b34fb}_dev_vid&02045e_pid&";
    const SERIES: &str = "0b13";
    const ONE_S: &str = "0b20";
    const ELITE_2: &str = "0b22";
    device_id
        .strip_prefix(PREFIX)
        .and_then(|rest| rest.split_once('_'))
        .is_some_and(|(product, _)| [SERIES, ONE_S, ELITE_2].contains(&product))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: [Slot; PLAYERS] = [Slot::Empty; PLAYERS];

    /// The result with these Xbox controllers on Bluetooth, and a headset.
    fn units(slots: [Slot; PLAYERS], percentages: &[Option<Percentage>]) -> Vec<Unit> {
        let headset = Peripheral {
            percent: Some(Percentage::FULL),
            ..Peripheral::default()
        };
        let controllers = percentages.iter().map(|percent| Peripheral {
            is_xbox: true,
            percent: *percent,
            ..Peripheral::default()
        });
        super::units(slots, &controllers.chain([headset]).collect::<Vec<_>>())
    }

    fn texts(units: &[Unit]) -> Vec<(Option<usize>, Connection, String)> {
        units
            .iter()
            .map(|unit| {
                let status = match unit.status {
                    Status::Battery(battery) => battery.to_string(),
                    status => format!("{status:?}"),
                };
                (unit.player, unit.connection, status)
            })
            .collect()
    }

    #[test]
    fn players_keep_their_numbers() {
        let slots = [
            Slot::Wired,
            Slot::Empty,
            Slot::Wireless(Level::Full),
            Slot::Unknown,
        ];
        let expected = [
            (Some(1), Connection::Wired, "NoBatteryData".to_owned()),
            (Some(3), Connection::Wireless, "Full".to_owned()),
            (Some(4), Connection::Unknown, "NoBatteryData".to_owned()),
        ];
        assert_eq!(texts(&units(slots, &[])), expected);
        // Three players and one percentage. It could belong to any of them.
        let percent = Percentage::new(99);
        assert_eq!(texts(&units(slots, &[percent])), expected);
    }

    #[test]
    fn a_single_player_gets_the_bluetooth_percentage() {
        let mut slots = EMPTY;
        slots[2] = Slot::Wireless(Level::Low);
        let percent = Percentage::new(99);
        assert_eq!(
            texts(&units(slots, &[percent])),
            [(Some(3), Connection::Bluetooth, "99%".to_owned())]
        );
        let level = [(Some(3), Connection::Wireless, "Low".to_owned())];
        assert_eq!(texts(&units(slots, &[None])), level);
        assert_eq!(texts(&units(slots, &[percent, percent])), level);
    }

    #[test]
    fn bluetooth_controllers_show_without_any_player() {
        assert_eq!(units(EMPTY, &[]), []);
        assert_eq!(
            texts(&units(EMPTY, &[Percentage::new(97), None])),
            [
                (None, Connection::Bluetooth, "97%".to_owned()),
                (None, Connection::Bluetooth, "Unavailable".to_owned()),
            ]
        );
    }

    #[test]
    fn recognizes_only_the_hid_service_of_known_controllers() {
        let id = r"bthledevice\{00001812-0000-1000-8000-00805f9b34fb}_dev_vid&02045e_pid&0b13_rev&0523_x\8&1";
        assert!(is_bluetooth_service(id));
        for part in ["00001812", "045e", "0b13"] {
            assert!(!is_bluetooth_service(&id.replace(part, "ffff")));
        }
    }
}
