//! `XInput` exposes coarse levels for known wireless battery types only.
//! Player numbers are session slots, not persistent device identities.
use super::{Battery, Charge, Level, Percentage, Power};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Absent,
    Wired,
    Unknown,
    Wireless(Level),
    Bluetooth(Option<Percentage>),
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
    fn with_bluetooth(mut self, readings: &[Option<Percentage>]) -> Self {
        match (self.players().count(), readings) {
            // A connected BLE controller can have no XInput battery slot at all.
            // Use scan order only when there are no player numbers to preserve.
            (0, _) => {
                for (slot, reading) in self.0.iter_mut().zip(readings) {
                    *slot = Slot::Bluetooth(*reading);
                }
            }
            (1, [Some(percent)]) => {
                if let Some(slot) = self.0.iter_mut().find(|s| **s != Slot::Absent) {
                    *slot = Slot::Bluetooth(Some(*percent));
                }
            }
            _ => {}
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
        self.0
            .into_iter()
            .filter_map(|slot| match slot {
                Slot::Bluetooth(value) => value,
                _ => None,
            })
            .min()
            .map(|value| Charge::Numeric(Battery::measured(value, Power::Unknown)))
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

// Windows exposes the BLE HID service even when no XInput slot is assigned.
pub(crate) fn bluetooth_service(id: &str) -> bool {
    const HID_SERVICE: &str =
        r"bthledevice\{00001812-0000-1000-8000-00805f9b34fb}_dev_vid&02045e_pid&";
    // Series, One S and Elite Series 2.
    matches!(
        id.strip_prefix(HID_SERVICE)
            .and_then(|tail| tail.split_once('_')),
        Some(("0b13" | "0b20" | "0b22", _))
    )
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
        let active = Percentage::new(99);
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
    fn identifies_ble_hid_service_only() {
        let id = r"bthledevice\{00001812-0000-1000-8000-00805f9b34fb}_dev_vid&02045e_pid&0b13_rev&0523_example";
        assert!(bluetooth_service(id));
        for field in ["00001812", "045e", "0b13"] {
            assert!(!bluetooth_service(&id.replace(field, "other")));
        }
    }

    #[test]
    fn bluetooth_still_reports_when_all_slots_are_absent() {
        let empty = Gamepads([Slot::Absent; 4]);
        assert!(!crate::monitor::Reading::Gamepads(empty).detected());
        let pads = empty.with_bluetooth(&[Percentage::new(97)]);
        let rows = crate::monitor::Reading::Gamepads(pads).rows(DEVICE);
        assert_eq!(rows[0].status, "Bluetooth · 97%");
        let pads = empty.with_bluetooth(&[Percentage::new(97), None, Percentage::new(43)]);
        assert_eq!(pads.players().count(), 3);
        assert_eq!(
            pads.lowest(),
            Battery::new(43, Power::Unknown).map(Charge::Numeric)
        );
    }
}
