//! Bluetooth devices whose battery level Windows keeps, which is what
//! **Bluetooth & devices** in Windows Settings shows.
//!
//! Windows knows a percentage and not whether the device charges. Xbox
//! controllers are in [`xbox`](super::microsoft::xbox), which combines this
//! with what `XInput` knows.

use super::{Device, Kind, named};
use crate::battery::{Battery, Charge, Percentage};
use crate::reading::{Connection, Status, Unit};

/// A connected device, as Windows describes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Peripheral {
    pub(crate) name: String,
    /// The Class of Device, which Bluetooth Low Energy does not have.
    pub(crate) class: Option<u32>,
    /// How many HID collections Windows treats as a keyboard or as a mouse.
    pub(crate) keyboards: usize,
    pub(crate) mice: usize,
    pub(crate) is_xbox: bool,
    /// `None` while Windows has no level.
    pub(crate) percent: Option<Percentage>,
}

/// Returns a unit for each device that has a battery level, except Xbox
/// controllers and devices that the user turned off.
pub(crate) fn units(
    peripherals: &[Peripheral],
    is_off: &dyn Fn(&Device) -> bool,
) -> Vec<(&'static Device, Unit)> {
    peripherals
        .iter()
        .filter(|peripheral| !peripheral.is_xbox && !peripheral.name.trim().is_empty())
        .filter_map(|peripheral| {
            // Windows starts with zero, before the device sends its level.
            let percent = peripheral.percent.filter(|percent| percent.get() > 0)?;
            let device = named::bluetooth(peripheral.kind(), &peripheral.name);
            let unit = Unit {
                player: None,
                connection: Connection::Bluetooth,
                status: Status::Battery(Battery {
                    charge: Charge::Exact(percent),
                    power: None,
                }),
            };
            (!is_off(device)).then_some((device, unit))
        })
        .collect()
}

impl Peripheral {
    fn kind(&self) -> Kind {
        if let Some(kind) = self.class.and_then(kind_of_class) {
            return kind;
        }
        match (self.keyboards, self.mice) {
            (0, 0) => Kind::Other,
            // Mice have a keyboard collection for their extra buttons, and
            // keyboards with a knob have a mouse collection and several others.
            (0 | 1, 1..) => Kind::Mouse,
            _ => Kind::Keyboard,
        }
    }
}

/// Reads the Class of Device from the Bluetooth assigned numbers.
fn kind_of_class(class: u32) -> Option<Kind> {
    const AUDIO: u32 = 0x04;
    const PERIPHERAL: u32 = 0x05;
    let major = class >> 8 & 0x1f;
    let minor = class >> 2 & 0x3f;
    match (major, minor >> 4, minor & 0x0f) {
        (AUDIO, ..) => Some(Kind::Headset),
        // A joystick and a gamepad.
        (PERIPHERAL, _, 1 | 2) => Some(Kind::Controller),
        // A keyboard, alone or with a pointing device.
        (PERIPHERAL, 1 | 3, _) => Some(Kind::Keyboard),
        (PERIPHERAL, 2, _) => Some(Kind::Mouse),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peripheral(name: &str, class: Option<u32>) -> Peripheral {
        Peripheral {
            name: name.to_owned(),
            class,
            percent: Percentage::new(70),
            ..Peripheral::default()
        }
    }

    #[test]
    fn windows_says_what_kind_a_device_is() {
        for (class, kind) in [
            // Headphones, a gamepad, a keyboard, a mouse, and a phone.
            (0x0024_0418, Kind::Headset),
            (0x0000_2508, Kind::Controller),
            (0x0000_2540, Kind::Keyboard),
            (0x0000_2580, Kind::Mouse),
            (0x005a_020c, Kind::Other),
        ] {
            assert_eq!(peripheral("", Some(class)).kind(), kind, "{class:#x}");
        }
        for (keyboards, mice, kind) in [
            (0, 0, Kind::Other),
            (0, 1, Kind::Mouse),
            (1, 1, Kind::Mouse),
            (1, 0, Kind::Keyboard),
            (2, 1, Kind::Keyboard),
        ] {
            let device = Peripheral {
                keyboards,
                mice,
                ..Peripheral::default()
            };
            assert_eq!(device.kind(), kind, "{device:?}");
        }
    }

    #[test]
    fn a_device_needs_a_name_and_a_level() {
        let headset = peripheral("WH-1000XM5", Some(0x0024_0418));
        let without_level = Peripheral {
            percent: Percentage::new(0),
            ..headset.clone()
        };
        let xbox = Peripheral {
            is_xbox: true,
            ..headset.clone()
        };
        let devices = [
            headset.clone(),
            headset,
            without_level,
            xbox,
            peripheral(" ", None),
        ];
        let found = units(&devices, &|_| false);
        let keys: Vec<_> = found.iter().map(|(device, _)| device.key).collect();
        assert_eq!(keys, ["bluetooth-headset:WH-1000XM5"; 2]);
        assert_eq!(units(&devices, &|_| true).len(), 0);
    }
}
