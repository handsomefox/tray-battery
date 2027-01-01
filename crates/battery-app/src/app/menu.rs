//! The menu of the tray icon.

use std::ptr::null;
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, GetMenuItemCount, HMENU,
    MENU_ITEM_FLAGS, MENUITEMINFOW, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING,
    MFT_RADIOCHECK, MIIM_BITMAP, MIIM_FTYPE, PostMessageW, SetForegroundWindow, SetMenuItemInfoW,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_NULL,
};

use super::State;
use super::appearance::{self, Setting};
use super::gdi::Bitmap;
use super::tray_icon;
use super::window::Window;
use crate::battery::Battery;
use crate::drawing::{Theme, symbol};
use crate::drivers::Device;
use crate::settings::{Settings, Visibility};

#[derive(Clone, Copy)]
pub(super) enum Action {
    Refresh,
    SetVisibility(&'static Device, Visibility),
    Forget(&'static Device),
    ToggleEstimates,
    ToggleAlerts,
    ToggleEnhancedReports,
    ToggleAutostart,
    ShowSupportedDevices,
    CheckForUpdates,
    Exit,
}

/// What the menu depends on.
pub(super) struct Contents<'a> {
    pub(super) state: &'a State,
    pub(super) starts_with_windows: bool,
    /// What an update that runs right now is doing.
    pub(super) update_progress: Option<&'static str>,
}

/// An ampersand in a label marks the next letter as the key for the item, and
/// what follows a tab is aligned to the right.
pub(super) struct Menu {
    /// Owns every submenu too.
    root: HMENU,
    /// The ID of an item is the position of its action plus one. Windows
    /// returns zero when the user chose nothing.
    actions: Vec<Action>,
    /// Windows uses these without owning them.
    bitmaps: Vec<Bitmap>,
    theme: Theme,
}

impl Menu {
    pub(super) fn new(contents: &Contents) -> Self {
        static FOLLOWS_THEME: OnceLock<bool> = OnceLock::new();
        let follows_theme = *FOLLOWS_THEME.get_or_init(appearance::follow_theme_in_menus);
        let mut menu = Self {
            root: create_popup(),
            actions: Vec::new(),
            bitmaps: Vec::new(),
            theme: if follows_theme {
                appearance::theme(Setting::Apps)
            } else {
                Theme::Light
            },
        };
        menu.add_devices(contents);
        separator(menu.root);
        menu.add_commands(contents);
        menu
    }

    fn add_devices(&mut self, contents: &Contents) {
        let settings = &contents.state.settings;
        let mut is_empty = true;
        for device in settings.shown() {
            let is_gone = contents.state.reading(device).is_not_detected();
            for row in contents.state.rows(device) {
                let submenu = submenu(self.root, &format!("{}\t{}", row.name, row.status));
                self.draw_symbol(self.root, row.battery);
                self.add_choices(submenu, settings, device, is_gone);
                is_empty = false;
            }
        }
        if is_empty {
            note(self.root, "No devices found");
            self.add(
                self.root,
                "&Supported devices",
                Action::ShowSupportedDevices,
            );
        }
        let mut off = settings.off().peekable();
        if off.peek().is_some() {
            let parent = submenu(self.root, "&Turned off");
            for device in off {
                self.add_choices(submenu(parent, device.name), settings, device, true);
            }
        }
    }

    /// Adds where to show a device, and a way to remove it from the list if it
    /// is gone.
    fn add_choices(
        &mut self,
        menu: HMENU,
        settings: &Settings,
        device: &'static Device,
        can_forget: bool,
    ) {
        for visibility in Visibility::ALL {
            if visibility == Visibility::IconAndTooltip && !settings.has_free_row(device) {
                note(menu, &format!("{visibility}\tIcon is full"));
                continue;
            }
            let is_chosen = settings.visibility(device) == Some(visibility);
            let action = Action::SetVisibility(device, visibility);
            self.add_choice(menu, &visibility.to_string(), is_chosen, action);
            // A dot says that only one of these can be chosen.
            change_last_item(
                menu,
                &MENUITEMINFOW {
                    fMask: MIIM_FTYPE,
                    fType: MFT_RADIOCHECK,
                    ..MENUITEMINFOW::default()
                },
            );
        }
        if can_forget {
            separator(menu);
            self.add(menu, "&Forget this device", Action::Forget(device));
        }
    }

    fn add_commands(&mut self, contents: &Contents) {
        self.add(self.root, "&Refresh now", Action::Refresh);
        let settings = submenu(self.root, "&Settings");
        self.add_choice(
            settings,
            "Start with &Windows",
            contents.starts_with_windows,
            Action::ToggleAutostart,
        );
        self.add_choice(
            settings,
            "Battery &estimates",
            contents.state.settings.estimates,
            Action::ToggleEstimates,
        );
        self.add_choice(
            settings,
            "&Low battery alerts",
            contents.state.settings.alerts,
            Action::ToggleAlerts,
        );
        self.add_choice(
            settings,
            "Enhanced &DualSense Bluetooth reports",
            contents.state.settings.enhanced_reports,
            Action::ToggleEnhancedReports,
        );
        if let Some(progress) = contents.update_progress {
            note(self.root, progress);
        } else {
            let label = concat!("Check for &updates…\t", env!("CARGO_PKG_VERSION"));
            self.add(self.root, label, Action::CheckForUpdates);
        }
        separator(self.root);
        self.add(self.root, "E&xit", Action::Exit);
    }

    fn add(&mut self, menu: HMENU, label: &str, action: Action) {
        self.add_choice(menu, label, false, action);
    }

    fn add_choice(&mut self, menu: HMENU, label: &str, is_checked: bool, action: Action) {
        self.actions.push(action);
        let flags = if is_checked { MF_CHECKED } else { MF_STRING };
        append(menu, flags, self.actions.len(), label);
    }

    /// Puts a battery symbol before the last item.
    fn draw_symbol(&mut self, menu: HMENU, battery: Option<Battery>) {
        let image = symbol::draw(battery, tray_icon::side(), self.theme);
        let Some(bitmap) = Bitmap::for_menu(&image) else {
            return;
        };
        change_last_item(
            menu,
            &MENUITEMINFOW {
                fMask: MIIM_BITMAP,
                hbmpItem: bitmap.handle(),
                ..MENUITEMINFOW::default()
            },
        );
        self.bitmaps.push(bitmap);
    }

    /// Opens the menu at the mouse pointer and waits until it closes. Returns
    /// what the user chose.
    pub(super) fn show(self, window: Window) -> Option<Action> {
        let mut pointer = POINT::default();
        // SAFETY: `pointer` is writable.
        unsafe { GetCursorPos(&raw mut pointer) };
        // Without this, a click elsewhere does not close the menu.
        // SAFETY: the window belongs to this thread.
        unsafe { SetForegroundWindow(window.handle()) };
        // SAFETY: the menu and the window exist until after this call.
        let chosen = unsafe {
            TrackPopupMenu(
                self.root,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                pointer.x,
                pointer.y,
                0,
                window.handle(),
                null(),
            )
        };
        // Microsoft asks for this message, or the next menu may close at once.
        // SAFETY: the message carries nothing.
        unsafe { PostMessageW(window.handle(), WM_NULL, 0, 0) };
        let position = usize::try_from(chosen).ok()?.checked_sub(1)?;
        self.actions.get(position).copied()
    }
}

impl Drop for Menu {
    fn drop(&mut self) {
        // SAFETY: this owns the menu. The bitmaps drop after this.
        unsafe { DestroyMenu(self.root) };
    }
}

/// Returns null if Windows runs out of menus. Adding items to that does
/// nothing.
fn create_popup() -> HMENU {
    // SAFETY: takes no arguments.
    unsafe { CreatePopupMenu() }
}

/// Adds an empty submenu, which `parent` then owns.
fn submenu(parent: HMENU, label: &str) -> HMENU {
    let submenu = create_popup();
    append(parent, MF_POPUP, submenu.addr(), label);
    submenu
}

/// Adds text that cannot be chosen.
fn note(menu: HMENU, text: &str) {
    append(menu, MF_GRAYED, 0, text);
}

fn separator(menu: HMENU) {
    append(menu, MF_SEPARATOR, 0, "");
}

fn append(menu: HMENU, flags: MENU_ITEM_FLAGS, id: usize, label: &str) {
    let label: Vec<u16> = label.encode_utf16().chain([0]).collect();
    // SAFETY: Windows checks the menu, and copies the label, which ends with
    // NUL.
    unsafe { AppendMenuW(menu, flags, id, label.as_ptr()) };
}

fn change_last_item(menu: HMENU, change: &MENUITEMINFOW) {
    let info = MENUITEMINFOW {
        cbSize: u32::try_from(size_of::<MENUITEMINFOW>()).expect("a small structure"),
        ..*change
    };
    // SAFETY: Windows checks the menu, and returns -1 for a bad one.
    let count = unsafe { GetMenuItemCount(menu) };
    let Some(last) = u32::try_from(count)
        .ok()
        .and_then(|count| count.checked_sub(1))
    else {
        return;
    };
    // SAFETY: `info` has its size set, and its bitmap outlives the menu.
    unsafe { SetMenuItemInfoW(menu, last, 1, &raw const info) };
}
