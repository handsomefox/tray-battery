//! The menu of the tray icon. Everything else is in the panel.

use std::ptr::null;

use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, MF_SEPARATOR, MF_STRING, PostMessageW,
    SetForegroundWindow, SetMenuDefaultItem, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu,
    WM_NULL,
};
use windows_sys::core::{PCWSTR, w};

use super::appearance;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    Open,
    Settings,
    CheckForUpdates,
    Exit,
}

impl Command {
    const ALL: [Self; 4] = [
        Self::Open,
        Self::Settings,
        Self::CheckForUpdates,
        Self::Exit,
    ];

    /// An ampersand marks the next letter as the key for the item.
    fn label(self) -> PCWSTR {
        match self {
            Self::Open => w!("&Open"),
            Self::Settings => w!("&Settings"),
            Self::CheckForUpdates => w!("Check for &updates…"),
            Self::Exit => w!("E&xit"),
        }
    }
}

/// Opens the menu and waits until it closes. Returns what the user chose.
pub(super) fn show(owner: HWND, position: POINT) -> Option<Command> {
    appearance::set_menu_theme(appearance::theme());
    // SAFETY: takes no arguments. If this fails, the calls below do nothing.
    let menu = unsafe { CreatePopupMenu() };
    // Zero means that the user chose nothing.
    for (id, command) in (1..).zip(Command::ALL) {
        if command == Command::Exit {
            // SAFETY: a separator has no label.
            unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, null()) };
        }
        // SAFETY: the label is a static string that ends with NUL.
        unsafe { AppendMenuW(menu, MF_STRING, id, command.label()) };
    }
    // A bold item is the one that a click on the icon chooses.
    // SAFETY: takes only the menu and numbers.
    unsafe { SetMenuDefaultItem(menu, 0, 1) };
    // Without this, a click elsewhere does not close the menu.
    // SAFETY: the window belongs to this thread.
    unsafe { SetForegroundWindow(owner) };
    // SAFETY: the menu and the window exist until after this call.
    let chosen = unsafe {
        TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            position.x,
            position.y,
            0,
            owner,
            null(),
        )
    };
    // Microsoft asks for this message, or the next menu may close at once.
    // SAFETY: the message carries nothing.
    unsafe { PostMessageW(owner, WM_NULL, 0, 0) };
    // SAFETY: this created the menu.
    unsafe { DestroyMenu(menu) };
    let position = usize::try_from(chosen).ok()?.checked_sub(1)?;
    Command::ALL.get(position).copied()
}
