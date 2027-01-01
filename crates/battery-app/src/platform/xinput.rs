//! The battery level of each `XInput` player.

use crate::battery::Level;
use crate::drivers::microsoft::xbox::{PLAYERS, Slot};
use windows_sys::Win32::Foundation::{ERROR_DEVICE_NOT_CONNECTED, ERROR_SUCCESS};
use windows_sys::Win32::UI::Input::XboxController::{
    BATTERY_DEVTYPE_GAMEPAD, BATTERY_LEVEL_EMPTY, BATTERY_LEVEL_FULL, BATTERY_LEVEL_LOW,
    BATTERY_LEVEL_MEDIUM, BATTERY_TYPE_ALKALINE, BATTERY_TYPE_DISCONNECTED, BATTERY_TYPE_NIMH,
    BATTERY_TYPE_WIRED, XINPUT_BATTERY_INFORMATION, XInputGetBatteryInformation,
};
pub(crate) fn slots() -> [Slot; PLAYERS] {
    [0, 1, 2, 3].map(slot)
}

fn slot(index: u32) -> Slot {
    let mut info = XINPUT_BATTERY_INFORMATION::default();
    // SAFETY: the index is below four, and `info` is writable.
    let result =
        unsafe { XInputGetBatteryInformation(index, BATTERY_DEVTYPE_GAMEPAD, &raw mut info) };
    match result {
        ERROR_SUCCESS => {}
        ERROR_DEVICE_NOT_CONNECTED => return Slot::Empty,
        _ => return Slot::Unknown,
    }
    match info.BatteryType {
        BATTERY_TYPE_DISCONNECTED => Slot::Empty,
        BATTERY_TYPE_WIRED => Slot::Wired,
        // Windows documents the level only for these two types.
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
