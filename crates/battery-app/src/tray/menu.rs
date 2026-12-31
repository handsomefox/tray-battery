use super::{Settings, Startup, View, updates};
use crate::settings::Mode;
use std::ptr::null;
use windows_sys::Win32::{
    Foundation::{HWND, POINT},
    UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, HMENU, MF_CHECKED, MF_DISABLED,
        MF_POPUP, MF_SEPARATOR, MF_STRING, PostMessageW, SetForegroundWindow, TPM_RETURNCMD,
        TPM_RIGHTBUTTON, TrackPopupMenu, WM_NULL,
    },
};

#[derive(Clone, Copy)]
pub(super) enum Action {
    Refresh,
    Enhance,
    Exit,
    Startup,
    Update,
    Device(crate::drivers::Device, Mode),
}

// TrackPopupMenu reserves zero for dismissal. Assign one-based IDs as
// commands are added, including commands in the Devices submenu.
#[derive(Default)]
struct Commands(Vec<Action>);
impl Commands {
    fn add(&mut self, menu: HMENU, flags: u32, action: Action, label: &str) {
        self.0.push(action);
        item(menu, flags, self.0.len(), label);
    }
    fn selected(&self, id: i32) -> Option<Action> {
        let index = usize::try_from(id).ok()?.checked_sub(1)?;
        self.0.get(index).copied()
    }
}
fn submenu(parent: HMENU, label: &str) -> Option<HMENU> {
    // SAFETY: on successful insertion the parent owns the new menu.
    let sub = unsafe { CreatePopupMenu() };
    if sub.is_null() {
        return None;
    }
    if !item(parent, MF_POPUP, sub as usize, label) {
        // SAFETY: insertion failed so the parent did not acquire the submenu.
        unsafe { DestroyMenu(sub) };
        return None;
    }
    Some(sub)
}

fn options(commands: &mut Commands, menu: HMENU, settings: &Settings) {
    let Some(devices) = submenu(menu, "&Devices") else {
        return;
    };
    for (device, current) in settings.entries() {
        let label = format!("{}\t{}", device.name, current.label());
        let Some(choices) = submenu(devices, &label) else {
            continue;
        };
        for mode in Mode::ALL {
            let flags = if current == mode {
                MF_CHECKED
            } else if !settings.allows(device, mode) {
                MF_DISABLED
            } else {
                MF_STRING
            };
            let label = if mode == Mode::Icon && flags == MF_DISABLED {
                "Icon and tooltip (meter full)"
            } else {
                mode.label()
            };
            commands.add(choices, flags, Action::Device(device, mode), label);
        }
    }
}

fn item(menu: HMENU, flags: u32, id: usize, label: &str) -> bool {
    let wide: Vec<_> = label.encode_utf16().chain([0]).collect();
    // SAFETY: AppendMenu copies the terminated string into this live menu.
    unsafe { AppendMenuW(menu, flags, id, wide.as_ptr()) != 0 }
}

pub(super) fn popup(hwnd: HWND, view: &View, startup: &Startup) -> Option<Action> {
    // SAFETY: no arguments, ownership stays here until DestroyMenu.
    let menu = unsafe { CreatePopupMenu() };
    if menu.is_null() {
        return None;
    }
    let mut commands = Commands::default();
    for row in &view.rows() {
        item(
            menu,
            MF_DISABLED,
            0,
            &format!("{}\t{}", row.name, row.status),
        );
    }
    item(menu, MF_SEPARATOR, 0, "");
    commands.add(menu, MF_STRING, Action::Refresh, "&Refresh now");
    options(&mut commands, menu, &view.settings);
    if let Some(settings) = submenu(menu, "&Settings") {
        let flags = if view.settings.enhanced {
            MF_CHECKED
        } else {
            MF_STRING
        };
        commands.add(
            settings,
            flags,
            Action::Enhance,
            "Enhanced &DualSense Bluetooth reports",
        );
    }
    let (label, checked) = startup.menu();
    commands.add(
        menu,
        if checked { MF_CHECKED } else { MF_STRING },
        Action::Startup,
        label,
    );
    let (label, available) = updates::menu();
    commands.add(
        menu,
        if available { MF_STRING } else { MF_DISABLED },
        Action::Update,
        label,
    );
    item(menu, MF_SEPARATOR, 0, "");
    commands.add(menu, MF_STRING, Action::Exit, "E&xit");
    let mut pos = POINT::default();
    // SAFETY: pos is writable.
    unsafe { GetCursorPos(&raw mut pos) };
    // SAFETY: hwnd is the receiving window, which must own the foreground for dismissal.
    unsafe { SetForegroundWindow(hwnd) };
    // SAFETY: both handles are live. TPM_RETURNCMD returns the selected command directly.
    let command = unsafe {
        TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pos.x,
            pos.y,
            0,
            hwnd,
            null(),
        )
    };
    // SAFETY: menu is no longer displayed.
    unsafe { DestroyMenu(menu) };
    // SAFETY: post a benign message as required for notification-area menus.
    unsafe { PostMessageW(hwnd, WM_NULL, 0, 0) };
    commands.selected(command)
}
