//! `XInput` exposes coarse levels for known wireless battery types only.
//! Player numbers are session slots, not persistent device identities.
use super::{Battery, Charge, Level, Percentage, Power};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Absent,
    Wired,
    Unknown,
    Wireless(Level),
    Bluetooth(Percentage),
}

#[derive(Clone, Copy)]
pub(crate) struct Gamepads([Slot; 4]);

impl Gamepads {
    #[cfg(any(all(windows, debug_assertions), test))]
    pub(crate) fn demo() -> Self {
        Self([
            Slot::Wireless(Level::Low),
            Slot::Wired,
            Slot::Wireless(Level::Full),
            Slot::Absent,
        ])
    }

    // XInput has no device path. Never infer slot order from HID enumeration.
    fn with_bluetooth(mut self, readings: &[Percentage]) -> Self {
        if let [percent] = readings
            && self.players().count() == 1
            && let Some(slot) = self.0.iter_mut().find(|s| **s != Slot::Absent)
        {
            *slot = Slot::Bluetooth(*percent);
        }
        self
    }

    pub(crate) fn lowest(self) -> Option<Charge> {
        let levels = self.0.into_iter().filter_map(|slot| match slot {
            Slot::Wireless(level) => Some(level),
            _ => None,
        });
        if let Some(level) = levels.min() {
            return Some(Charge::Coarse(level));
        }
        self.0.into_iter().find_map(|slot| match slot {
            Slot::Bluetooth(value) => {
                Some(Charge::Numeric(Battery::measured(value, Power::Unknown)))
            }
            _ => None,
        })
    }

    pub(crate) fn players(self) -> impl Iterator<Item = (usize, Slot)> {
        self.0
            .into_iter()
            .enumerate()
            .filter_map(|(index, slot)| (slot != Slot::Absent).then_some((index + 1, slot)))
    }
}

#[cfg(windows)]
fn player(index: u32) -> Slot {
    use windows_sys::Win32::{
        Foundation::{ERROR_DEVICE_NOT_CONNECTED, ERROR_SUCCESS},
        UI::Input::XboxController::{
            BATTERY_DEVTYPE_GAMEPAD, BATTERY_LEVEL_EMPTY, BATTERY_LEVEL_FULL, BATTERY_LEVEL_LOW,
            BATTERY_LEVEL_MEDIUM, BATTERY_TYPE_ALKALINE, BATTERY_TYPE_DISCONNECTED,
            BATTERY_TYPE_NIMH, BATTERY_TYPE_WIRED, XINPUT_BATTERY_INFORMATION,
            XInputGetBatteryInformation,
        },
    };
    let mut info = XINPUT_BATTERY_INFORMATION::default();
    // SAFETY: index is a valid player slot and info is writable for this call.
    match unsafe { XInputGetBatteryInformation(index, BATTERY_DEVTYPE_GAMEPAD, &raw mut info) } {
        ERROR_DEVICE_NOT_CONNECTED => return Slot::Absent,
        ERROR_SUCCESS => {}
        _ => return Slot::Unknown,
    }
    match info.BatteryType {
        BATTERY_TYPE_DISCONNECTED => Slot::Absent,
        BATTERY_TYPE_WIRED => Slot::Wired,
        BATTERY_TYPE_ALKALINE | BATTERY_TYPE_NIMH => match info.BatteryLevel {
            BATTERY_LEVEL_EMPTY => Slot::Wireless(Level::Empty),
            BATTERY_LEVEL_LOW => Slot::Wireless(Level::Low),
            BATTERY_LEVEL_MEDIUM => Slot::Wireless(Level::Medium),
            BATTERY_LEVEL_FULL => Slot::Wireless(Level::Full),
            _ => Slot::Unknown,
        },
        _ => Slot::Unknown,
    }
}

pub(super) const DEVICE: super::Device = super::Device {
    model: super::Model::Xbox,
    key: "xinput",
    name: "Xbox / XInput",
    short: "Xbox",
    default_enabled: false,
    #[cfg(windows)]
    source: super::Source::Gamepads(|readings| {
        Gamepads([0, 1, 2, 3].map(player)).with_bluetooth(readings)
    }),
};

// Microsoft BLE gamepad collections, including Series, One S and Elite Series 2.
#[cfg(any(windows, test))]
pub(crate) fn bluetooth_gamepad(id: &str) -> bool {
    const PRODUCTS: [&str; 3] = [
        "vid_045e&pid_0b13&",
        "vid_045e&pid_0b20&",
        "vid_045e&pid_0b22&",
    ];
    id.contains("{00001812-0000-1000-8000-00805f9b34fb}")
        && id.contains("&ig_")
        && PRODUCTS.iter().any(|product| id.contains(product))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_slots_and_never_invents_a_percentage() {
        let pads = Gamepads([
            Slot::Wired,
            Slot::Wireless(Level::Full),
            Slot::Absent,
            Slot::Wireless(Level::Low),
        ]);
        assert_eq!(
            pads.players().collect::<Vec<_>>(),
            [
                (1, Slot::Wired),
                (2, Slot::Wireless(Level::Full)),
                (4, Slot::Wireless(Level::Low))
            ]
        );
        assert_eq!(pads.lowest(), Some(Charge::Coarse(Level::Low)));
        assert_eq!(Gamepads([Slot::Unknown; 4]).lowest(), None);
        assert_eq!(Gamepads([Slot::Absent; 4]).players().count(), 0);
        assert!(
            Level::Empty < Level::Low && Level::Low < Level::Medium && Level::Medium < Level::Full
        );
    }

    #[test]
    fn bluetooth_never_guesses_between_players() {
        let active = Percentage::new(99).unwrap();
        let mut slots = [Slot::Absent; 4];
        slots[2] = Slot::Wired;
        let single = Gamepads(slots);
        let ble = single.with_bluetooth(&[active]);
        let rows = crate::monitor::Reading::Gamepads(ble).rows(DEVICE);
        assert_eq!(rows[0].status, "Bluetooth · 99%");
        assert_eq!(
            ble.lowest(),
            Battery::new(99, Power::Unknown).map(Charge::Numeric)
        );
        assert_eq!(
            single.with_bluetooth(&[active]).players().next(),
            Some((3, Slot::Bluetooth(active)))
        );
        assert_eq!(single.with_bluetooth(&[active, active]).lowest(), None);
        slots[1] = Slot::Wireless(Level::Medium);
        assert_eq!(
            Gamepads(slots).with_bluetooth(&[active]).lowest(),
            Some(Charge::Coarse(Level::Medium))
        );
        assert_eq!(Percentage::new(101), None);
    }
    #[test]
    fn identifies_ble_gamepad_collection_only() {
        let id = r"hid#{00001812-0000-1000-8000-00805f9b34fb}&dev&vid_045e&pid_0b13&rev_0523&example&ig_00#";
        assert!(bluetooth_gamepad(id));
        for field in ["00001812", "045e", "0b13", "ig_"] {
            assert!(!bluetooth_gamepad(&id.replace(field, "other")));
        }
    }
}
