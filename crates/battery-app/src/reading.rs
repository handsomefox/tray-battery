//! The result of scanning for one model.

use std::fmt;

use crate::battery::{Battery, Charge, Level, Power};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Connection {
    Usb,
    /// The device's own USB receiver, or an Xbox wireless link.
    Wireless,
    Bluetooth,
    /// `XInput` reports a cable, without saying what kind.
    Wired,
    Unknown,
}

impl fmt::Display for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Usb => "USB",
            Self::Wireless => "Wireless",
            Self::Bluetooth => "Bluetooth",
            Self::Wired => "Wired",
            Self::Unknown => "Connection unknown",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Battery(Battery),
    /// A `PlayStation` controller that sends basic Bluetooth reports, which
    /// have no battery field.
    BasicReports,
    /// Windows knows the controller and has no battery level for it.
    NoBatteryData,
    /// The device is listed, but it did not answer with a usable report.
    Unavailable,
}

impl Status {
    pub(crate) fn battery(self) -> Option<Battery> {
        match self {
            Self::Battery(battery) => Some(battery),
            Self::BasicReports | Self::NoBatteryData | Self::Unavailable => None,
        }
    }
}

impl From<Option<Battery>> for Status {
    fn from(battery: Option<Battery>) -> Self {
        battery.map_or(Self::Unavailable, Self::Battery)
    }
}

/// One physical device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Unit {
    /// The player number that Windows gave an Xbox controller.
    pub(crate) player: Option<usize>,
    pub(crate) connection: Connection,
    pub(crate) status: Status,
}

/// Which way a charge goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Trend {
    Draining,
    Filling,
}

impl Unit {
    /// Returns `None` while the battery does neither, or if nobody can tell.
    pub(crate) fn trend(&self) -> Option<Trend> {
        let battery = self.status.battery()?;
        match battery.power {
            Some(Power::Charging) => battery.is_filling().then_some(Trend::Filling),
            Some(Power::Full | Power::CableConnected) => None,
            Some(Power::OnBattery | Power::NotCharging) | None => {
                let has_cable = matches!(self.connection, Connection::Usb | Connection::Wired);
                (!has_cable).then_some(Trend::Draining)
            }
        }
    }

    /// Whether the battery needs a charger soon. The meter is red then.
    pub(crate) fn is_low(&self) -> bool {
        self.trend() == Some(Trend::Draining)
            && self
                .status
                .battery()
                .is_some_and(|battery| battery.charge.level() == Level::Empty)
    }

    /// Whether someone charged the battery since it was low. Readings that
    /// wobble around the limit do not count.
    fn is_recharged(&self) -> bool {
        const CLEARLY_ABOVE_LOW: u8 = 30;
        self.trend() == Some(Trend::Filling)
            || self
                .status
                .battery()
                .is_some_and(|battery| match battery.charge {
                    Charge::Exact(percent) | Charge::Estimate(percent) => {
                        percent.get() >= CLEARLY_ABOVE_LOW
                    }
                    Charge::Coarse(level) => level >= Level::Medium,
                })
    }
}

/// Every unit of one model, or why there is no list yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reading {
    /// The first scan has not finished.
    Checking,
    /// Windows could not list the HID interfaces.
    ScanFailed,
    /// Empty when no unit is connected.
    Scanned(Vec<Unit>),
}

impl Reading {
    pub(crate) fn units(&self) -> &[Unit] {
        match self {
            Self::Scanned(units) => units,
            Self::Checking | Self::ScanFailed => &[],
        }
    }

    /// Whether the scan worked and found nothing.
    pub(crate) fn is_not_detected(&self) -> bool {
        matches!(self, Self::Scanned(units) if units.is_empty())
    }

    /// Whether the scan found a unit that can report its battery, now or in
    /// another mode. A wired Xbox controller never does.
    pub(crate) fn found_battery_device(&self) -> bool {
        self.units()
            .iter()
            .any(|unit| unit.status != Status::NoBatteryData)
    }

    /// The battery that runs out first, which is the one the meter shows.
    pub(crate) fn lowest(&self) -> Option<Battery> {
        self.units()
            .iter()
            .filter_map(|unit| unit.status.battery())
            .min_by_key(|battery| (battery.charge.level(), battery.charge.percentage()))
    }

    /// Whether there are units, and none of them still needs a charger.
    pub(crate) fn is_recharged(&self) -> bool {
        !self.units().is_empty() && self.units().iter().all(Unit::is_recharged)
    }

    /// Whether a controller answered over Bluetooth with its battery level.
    /// For a `PlayStation` controller, only an enhanced report holds one.
    pub(crate) fn has_bluetooth_battery(&self) -> bool {
        self.units()
            .iter()
            .any(|unit| unit.connection == Connection::Bluetooth && unit.status.battery().is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battery::Percentage;

    fn unit(connection: Connection, charge: Option<Charge>) -> Unit {
        Unit {
            player: None,
            connection,
            status: charge
                .map(|charge| Battery {
                    charge,
                    power: None,
                })
                .into(),
        }
    }

    fn exact(percent: u8) -> Option<Charge> {
        Percentage::new(percent).map(Charge::Exact)
    }

    #[test]
    fn the_lowest_battery_skips_units_without_one() {
        let reading = Reading::Scanned(vec![
            unit(Connection::Usb, exact(75)),
            unit(Connection::Usb, None),
            unit(Connection::Bluetooth, exact(35)),
        ]);
        assert_eq!(reading.lowest().map(|battery| battery.charge), exact(35));
        for empty in [
            Reading::Checking,
            Reading::ScanFailed,
            Reading::Scanned(vec![unit(Connection::Usb, None)]),
        ] {
            assert_eq!(empty.lowest(), None);
        }
    }

    #[test]
    fn a_cable_is_not_use() {
        let trend = |connection, power| {
            Unit {
                player: None,
                connection,
                status: Status::Battery(Battery {
                    charge: Charge::Exact(Percentage::FULL),
                    power,
                }),
            }
            .trend()
        };
        assert_eq!(trend(Connection::Usb, Some(Power::NotCharging)), None);
        assert_eq!(
            trend(Connection::Wireless, Some(Power::CableConnected)),
            None
        );
        // Full, although it still says that it charges.
        assert_eq!(trend(Connection::Wireless, Some(Power::Charging)), None);
        assert_eq!(trend(Connection::Bluetooth, None), Some(Trend::Draining));
    }

    #[test]
    fn a_low_battery_is_recharged_only_well_above_the_limit() {
        let state = |charge| {
            let unit = unit(Connection::Wireless, charge);
            (unit.is_low(), unit.is_recharged())
        };
        assert_eq!(state(exact(20)), (true, false));
        assert_eq!(state(exact(21)), (false, false));
        assert_eq!(state(exact(30)), (false, true));
        assert_eq!(state(Some(Charge::Coarse(Level::Empty))), (true, false));
        assert_eq!(state(Some(Charge::Coarse(Level::Low))), (false, false));
        assert_eq!(state(Some(Charge::Coarse(Level::Medium))), (false, true));
        assert_eq!(state(None), (false, false));
        assert!(!Reading::Scanned(Vec::new()).is_recharged());
    }

    #[test]
    fn coarse_levels_compare_by_step() {
        let levels = [Level::Full, Level::Low, Level::Medium];
        let reading = Reading::Scanned(
            levels
                .map(|level| unit(Connection::Wireless, Some(Charge::Coarse(level))))
                .into(),
        );
        assert_eq!(
            reading.lowest().map(|battery| battery.charge),
            Some(Charge::Coarse(Level::Low))
        );
    }

    #[test]
    fn only_a_finished_empty_scan_means_not_detected() {
        assert!(Reading::Scanned(Vec::new()).is_not_detected());
        assert!(!Reading::Checking.is_not_detected());
        assert!(!Reading::ScanFailed.is_not_detected());
        assert!(!Reading::Scanned(vec![unit(Connection::Usb, None)]).is_not_detected());
    }

    #[test]
    fn a_bluetooth_battery_needs_both() {
        let has = |units: &[Unit]| Reading::Scanned(units.into()).has_bluetooth_battery();
        assert!(has(&[unit(Connection::Bluetooth, exact(95))]));
        assert!(!has(&[
            unit(Connection::Usb, exact(95)),
            unit(Connection::Bluetooth, None),
        ]));
    }
}
