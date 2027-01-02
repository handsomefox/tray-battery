//! The ways in which a HID++ device tells its charge.

use super::hidpp::{Channel, Failure, Feature, Parameters, Register, Target};
use crate::battery::{Battery, Charge, Level, Percentage, Power};
use crate::reading::Status;

const UNIFIED_BATTERY: Feature = Feature(0x1004);
const BATTERY_STATUS: Feature = Feature(0x1000);
const BATTERY_VOLTAGE: Feature = Feature(0x1001);
/// What headsets have in place of the others.
const VOLTAGE_MEASUREMENT: Feature = Feature(0x1f20);

/// Points on a discharge curve: millivolts, and the percentage that is left.
/// Starts with the highest voltage.
pub(super) type Curve = [(u16, u8)];

/// The curve that Solaar uses for mice and keyboards.
const LITHIUM_CELL: &Curve = &[
    (4186, 100),
    (4067, 90),
    (3989, 80),
    (3922, 70),
    (3859, 60),
    (3811, 50),
    (3778, 40),
    (3751, 30),
    (3717, 20),
    (3671, 10),
    (3646, 5),
    (3579, 2),
    (3500, 0),
];

/// Reads a mouse or a keyboard. Returns `None` if it has no battery.
pub(super) fn read(channel: &mut Channel, target: Target) -> Option<Status> {
    match from_features(channel, target) {
        Ok(status) => status,
        Err(Failure::NoFeatures) => from_registers(channel, target),
        Err(Failure::Refused) => Some(Status::Off),
        Err(Failure::Silent) => Some(Status::Unavailable),
    }
}

/// Reads what the handle belongs to. Returns `Ok(None)` for a device without a
/// battery, and [`Failure::NoFeatures`] for a receiver.
pub(super) fn read_direct(channel: &mut Channel) -> Result<Option<Status>, Failure> {
    from_features(channel, Target::DIRECT)
}

/// Returns `Ok(None)` for a device without a battery.
fn from_features(channel: &mut Channel, target: Target) -> Result<Option<Status>, Failure> {
    /// A feature, the function that returns the charge, and how to read it.
    type Source = (Feature, u8, fn(Parameters) -> Option<Battery>);
    const SOURCES: [Source; 3] = [
        (UNIFIED_BATTERY, 1, unified),
        (BATTERY_STATUS, 0, percentage),
        (BATTERY_VOLTAGE, 0, voltage),
    ];
    for (feature, function, parse) in SOURCES {
        if let Some(index) = channel.find(target, feature)? {
            return channel
                .call(target, index, function, &[])
                .map(|reply| Some(parse(reply).into()));
        }
    }
    Ok(None)
}

/// Reads a headset, which measures a voltage.
pub(super) fn read_headset(channel: &mut Channel, curve: &Curve) -> Status {
    /// The measurement is valid, so the headset is on.
    const ON: u8 = 1 << 0;
    const CHARGING: u8 = 1 << 1;
    let mut measure = || {
        let index = channel.find(Target::DIRECT, VOLTAGE_MEASUREMENT)?;
        let index = index.ok_or(Failure::Refused)?;
        channel.call(Target::DIRECT, index, 0, &[])
    };
    match measure() {
        Ok([high, low, flags, ..]) if flags & ON != 0 => Status::Battery(Battery {
            charge: Charge::Estimate(percent_left(curve, u16::from_be_bytes([high, low]))),
            power: Some(if flags & CHARGING != 0 {
                Power::Charging
            } else {
                Power::NotCharging
            }),
        }),
        Ok(_) | Err(Failure::Refused | Failure::NoFeatures) => Status::Off,
        Err(Failure::Silent) => Status::Unavailable,
    }
}

/// Some devices give a percentage, and the others only one of four levels.
fn unified([percent, level, state, ..]: Parameters) -> Option<Battery> {
    let charge = match (percent, level) {
        (1.., _) => Charge::Exact(Percentage::new(percent)?),
        (0, 8) => Charge::Coarse(Level::Full),
        (0, 4) => Charge::Coarse(Level::Medium),
        (0, 2) => Charge::Coarse(Level::Low),
        (0, 1) => Charge::Coarse(Level::Empty),
        _ => return None,
    };
    let power = match state {
        0 => Some(Power::NotCharging),
        // 2 is charging slowly.
        1 | 2 => Some(Power::Charging),
        3 => Some(Power::Full),
        _ => None,
    };
    Some(Battery { charge, power })
}

fn percentage([percent, _, state, ..]: Parameters) -> Option<Battery> {
    let power = match state {
        0 => Some(Power::NotCharging),
        // 2 is almost full, and 4 is charging slowly.
        1 | 2 | 4 => Some(Power::Charging),
        3 => Some(Power::Full),
        _ => None,
    };
    let percent = match (percent, power) {
        // A device that charges can lose count of its percentage.
        (0, Some(Power::Full)) => Percentage::FULL,
        (0, _) => return None,
        _ => Percentage::new(percent)?,
    };
    Some(Battery {
        charge: Charge::Exact(percent),
        power,
    })
}

fn voltage([high, low, flags, ..]: Parameters) -> Option<Battery> {
    const PLUGGED_IN: u8 = 1 << 7;
    /// Says what the charger does, and means nothing without one.
    const CHARGER_STATE: u8 = 0b11;
    const DONE: u8 = 1;
    let millivolts = u16::from_be_bytes([high, low]);
    if millivolts == 0 {
        return None;
    }
    let power = if flags & PLUGGED_IN == 0 {
        Power::NotCharging
    } else if flags & CHARGER_STATE == DONE {
        Power::Full
    } else {
        Power::Charging
    };
    let charge = if power == Power::Full {
        Charge::Exact(Percentage::FULL)
    } else {
        Charge::Estimate(percent_left(LITHIUM_CELL, millivolts))
    };
    Some(Battery {
        charge,
        power: Some(power),
    })
}

/// Reads a device from before HID++ 2.0. It has one of two registers.
fn from_registers(channel: &mut Channel, target: Target) -> Option<Status> {
    const CHARGE: Register = Register::short(0x0d);
    const LEVEL: Register = Register::short(0x07);
    let mut failure = Failure::Refused;
    for (register, parse) in [
        (CHARGE, register_charge as fn(Parameters) -> Option<Battery>),
        (LEVEL, register_level),
    ] {
        match channel.read(target, register, &[]) {
            Ok(reply) => return Some(parse(reply).into()),
            Err(reason) => failure = reason,
        }
    }
    (failure == Failure::Silent).then_some(Status::Unavailable)
}

fn register_charge([percent, _, state, ..]: Parameters) -> Option<Battery> {
    let power = match state & 0xf0 {
        0x30 => Some(Power::NotCharging),
        0x50 => Some(Power::Charging),
        0x90 => Some(Power::Full),
        _ => None,
    };
    Some(Battery {
        charge: Charge::Exact(Percentage::new(percent)?),
        power,
    })
}

fn register_level([level, state, ..]: Parameters) -> Option<Battery> {
    let level = match level {
        7 => Level::Full,
        5 => Level::Medium,
        3 => Level::Low,
        1 => Level::Empty,
        _ => return None,
    };
    let power = match state {
        0x00 => Some(Power::NotCharging),
        0x21 => Some(Power::Charging),
        0x22 => Some(Power::Full),
        _ => None,
    };
    Some(Battery {
        charge: Charge::Coarse(level),
        power,
    })
}

/// Finds the percentage between the two nearest points of a curve.
fn percent_left(curve: &Curve, millivolts: u16) -> Percentage {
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
    u8::try_from(percent)
        .ok()
        .and_then(Percentage::new)
        .unwrap_or(Percentage::FULL)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(parse: fn(Parameters) -> Option<Battery>, start: &[u8]) -> Option<String> {
        let mut parameters = Parameters::default();
        parameters[..start.len()].copy_from_slice(start);
        parse(parameters).map(|battery| battery.to_string())
    }

    #[test]
    fn every_feature_has_its_own_answer() {
        let volts = |millivolts: u16, flags| {
            let [high, low] = millivolts.to_be_bytes();
            text(voltage, &[high, low, flags])
        };
        for (actual, expected) in [
            (text(unified, &[55, 4, 1]), Some("55% · Charging")),
            (text(unified, &[100, 8, 3]), Some("100% · Full")),
            (text(unified, &[0, 2, 0]), Some("Low · Not charging")),
            (text(unified, &[0, 0, 0]), None),
            (text(percentage, &[30, 20, 0]), Some("30% · Not charging")),
            (text(percentage, &[0, 0, 3]), Some("100% · Full")),
            (text(percentage, &[0, 0, 1]), None),
            (volts(3811, 0), Some("~50% · Not charging")),
            (volts(3811, 0x80), Some("~50% · Charging")),
            (volts(4180, 0x81), Some("100% · Full")),
            (volts(0, 0), None),
            (
                text(register_charge, &[70, 0, 0x30]),
                Some("70% · Not charging"),
            ),
            (text(register_level, &[5, 0x21]), Some("Medium · Charging")),
            (text(register_level, &[0, 0x21]), None),
        ] {
            assert_eq!(actual.as_deref(), expected);
        }
    }

    #[test]
    fn a_voltage_lies_between_two_points() {
        let percent = |millivolts| percent_left(LITHIUM_CELL, millivolts).get();
        assert_eq!(percent(5000), 100);
        assert_eq!(percent(4186), 100);
        assert_eq!(percent(4127), 95);
        assert_eq!(percent(3500), 0);
        assert_eq!(percent(1000), 0);
    }
}
