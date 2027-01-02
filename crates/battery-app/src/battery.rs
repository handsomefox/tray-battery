//! What a device reports about its battery.

use std::fmt;

use serde::{Deserialize, Serialize};

/// A whole percentage from 0 to 100.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "u8")]
pub(crate) struct Percentage(u8);

impl Percentage {
    pub(crate) const FULL: Self = Self(100);

    /// Where the user can set the limit for a low battery.
    pub(crate) const LOW_LIMITS: [Self; 3] = [Self(10), Self(20), Self(30)];
    pub(crate) const DEFAULT_LOW_LIMIT: Self = Self(20);

    /// Returns `None` above 100, which a device sends only in a report that
    /// means something else.
    pub(crate) fn new(value: u8) -> Option<Self> {
        (value <= Self::FULL.0).then_some(Self(value))
    }

    pub(crate) fn get(self) -> u8 {
        self.0
    }
}

impl TryFrom<u8> for Percentage {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value).ok_or("a percentage above 100")
    }
}

impl fmt::Display for Percentage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}%", self.0)
    }
}

/// Points on a discharge curve: millivolts, and the percentage that is left.
/// Starts with the highest voltage.
pub(crate) type Curve = [(u16, u8)];

/// The four steps of the meter, which are also the four levels that
/// `XInput` reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Level {
    Empty,
    Low,
    Medium,
    Full,
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "Empty",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::Full => "Full",
        })
    }
}

/// How full the battery is, as precisely as the device says and no more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Charge {
    Exact(Percentage),
    /// The midpoint of the range that the device reported.
    Estimate(Percentage),
    /// One of four steps. Never turned into a percentage.
    Coarse(Level),
}

impl Charge {
    /// Estimates the charge between the two nearest points of a curve.
    pub(crate) fn from_voltage(millivolts: u16, curve: &Curve) -> Self {
        let above = curve.iter().rev().find(|(point, _)| *point >= millivolts);
        let below = curve.iter().find(|(point, _)| *point <= millivolts);
        let percent = match (above, below) {
            (Some(&(high, upper)), Some(&(low, lower))) if high > low => {
                let rise = u32::from(upper - lower) * u32::from(millivolts - low);
                let step = u32::from(high - low);
                u32::from(lower) + (rise + step / 2) / step
            }
            (Some(&(_, percent)), _) | (None, Some(&(_, percent))) => percent.into(),
            (None, None) => 0,
        };
        let percent = u8::try_from(percent).ok().and_then(Percentage::new);
        Self::Estimate(percent.unwrap_or(Percentage::FULL))
    }

    /// A percentage of `low_limit` or less is the last level.
    pub(crate) fn level(self, low_limit: Percentage) -> Level {
        match self {
            Self::Coarse(level) => level,
            Self::Exact(percent) | Self::Estimate(percent) => match percent.get() {
                _ if percent <= low_limit => Level::Empty,
                0..=40 => Level::Low,
                41..=65 => Level::Medium,
                _ => Level::Full,
            },
        }
    }

    pub(crate) fn percentage(self) -> Option<Percentage> {
        match self {
            Self::Exact(percent) | Self::Estimate(percent) => Some(percent),
            Self::Coarse(_) => None,
        }
    }
}

impl fmt::Display for Charge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exact(percent) => percent.fmt(f),
            Self::Estimate(percent) => write!(f, "~{percent}"),
            Self::Coarse(level) => level.fmt(f),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Power {
    OnBattery,
    Charging,
    /// The device says that it is not charging, and not whether a cable is in.
    NotCharging,
    /// A cable is in, and the device does not say whether it charges.
    CableConnected,
    /// Plugged in with charging finished.
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Battery {
    pub(crate) charge: Charge,
    /// `None` when the device does not report a power state.
    pub(crate) power: Option<Power>,
}

impl Battery {
    /// Whether the battery is filling up right now. A full battery on a charger
    /// is not.
    pub(crate) fn is_filling(self) -> bool {
        self.power == Some(Power::Charging) && !self.is_full()
    }

    pub(crate) fn is_full(self) -> bool {
        self.power == Some(Power::Full) || self.charge.percentage() == Some(Percentage::FULL)
    }
}

/// The tests compare readings as text.
#[cfg(test)]
impl fmt::Display for Battery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.charge.fmt(f)?;
        f.write_str(match self.power {
            None => "",
            Some(Power::OnBattery) => " · On battery",
            Some(Power::Charging) => " · Charging",
            Some(Power::NotCharging) => " · Not charging",
            Some(Power::CableConnected) => " · Cable connected",
            Some(Power::Full) => " · Full",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_percentage_stops_at_one_hundred() {
        assert_eq!(Percentage::new(100), Some(Percentage::FULL));
        assert_eq!(Percentage::new(101), None);
    }

    #[test]
    fn percentages_map_to_the_documented_levels() {
        for limit in Percentage::LOW_LIMITS {
            for (range, level) in [
                (0..=limit.get(), Level::Empty),
                (limit.get() + 1..=40, Level::Low),
                (41..=65, Level::Medium),
                (66..=100, Level::Full),
            ] {
                for percent in range.filter_map(Percentage::new) {
                    assert_eq!(Charge::Exact(percent).level(limit), level);
                    assert_eq!(Charge::Estimate(percent).level(limit), level);
                }
            }
            assert_eq!(Charge::Coarse(Level::Low).level(limit), Level::Low);
        }
    }

    #[test]
    fn text_shows_how_precise_the_reading_is() {
        let percent = Percentage::new(65).unwrap();
        for (charge, text) in [
            (Charge::Exact(percent), "65%"),
            (Charge::Estimate(percent), "~65%"),
            (Charge::Coarse(Level::Medium), "Medium"),
        ] {
            assert_eq!(charge.to_string(), text);
        }
    }

    #[test]
    fn a_full_battery_is_not_filling() {
        let charging = |percent| Battery {
            charge: Charge::Exact(Percentage::new(percent).unwrap()),
            power: Some(Power::Charging),
        };
        assert!(charging(99).is_filling());
        assert!(!charging(100).is_filling());
        let cable = Battery {
            power: Some(Power::CableConnected),
            ..charging(50)
        };
        assert!(!cable.is_filling());
    }

    #[test]
    fn a_voltage_lies_between_two_points() {
        let curve = &[(4200, 100), (4000, 90), (3500, 0)];
        let percent = |millivolts| {
            let charge = Charge::from_voltage(millivolts, curve);
            charge.percentage().unwrap().get()
        };
        assert_eq!(percent(5000), 100);
        assert_eq!(percent(4200), 100);
        assert_eq!(percent(4100), 95);
        assert_eq!(percent(3500), 0);
        assert_eq!(percent(1000), 0);
    }
}
