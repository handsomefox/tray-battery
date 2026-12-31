//! `XInput` exposes coarse levels for known wireless battery types only.
//! Player numbers are session slots, not persistent device identities.
use super::{Battery, Level, Power};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Absent,
    Wired,
    Unknown,
    Wireless(Level),
}

#[derive(Clone, Copy)]
pub(crate) struct Gamepads([Slot; 4]);

impl Gamepads {
    #[cfg(all(windows, any(debug_assertions, test)))]
    pub(crate) fn demo() -> Self {
        Self([
            Slot::Wireless(Level::Low),
            Slot::Wired,
            Slot::Wireless(Level::Full),
            Slot::Absent,
        ])
    }

    pub(crate) fn lowest(self) -> Option<Battery> {
        self.0
            .into_iter()
            .filter_map(|slot| match slot {
                Slot::Wireless(level) => Some(level),
                _ => None,
            })
            .min()
            .map(|level| Battery {
                level: super::Charge::Coarse(level),
                power: Power::Unknown,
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

#[cfg(windows)]
pub(super) const DEVICE: super::Device = super::Device {
    key: "xinput",
    name: "Xbox / XInput",
    short: "Xbox",
    default_enabled: false,
    source: super::Source::Gamepads(|| Gamepads([0, 1, 2, 3].map(player))),
};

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
        assert_eq!(pads.lowest().unwrap().to_string(), "Low");
        assert_eq!(Gamepads([Slot::Unknown; 4]).lowest(), None);
        assert_eq!(Gamepads([Slot::Absent; 4]).players().count(), 0);
        assert!(
            Level::Empty < Level::Low && Level::Low < Level::Medium && Level::Medium < Level::Full
        );
    }
}
