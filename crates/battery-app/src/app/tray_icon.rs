//! The icon in the notification area.

use std::ptr::null;

use windows_sys::Win32::Foundation::{LPARAM, POINT, RECT, S_OK, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow, GetSystemMetricsForDpi};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIIF_NONE, NIIF_WARNING, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NIN_BALLOONUSERCLICK, NIN_SELECT, NINF_KEY,
    NOTIFYICON_VERSION_4, NOTIFYICONDATAW, NOTIFYICONIDENTIFIER, Shell_NotifyIconGetRect,
    Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, HICON, IMAGE_ICON, LR_DEFAULTCOLOR, LR_SHARED, LoadImageW, SM_CXSMICON,
    WM_CONTEXTMENU,
};
use windows_sys::core::w;

use super::gdi::Icon;
use super::panel::{to_area, to_point};
use super::window::{self, Window};
use crate::drawing::Image;
use crate::drawing::panel::Area;

/// The longest tooltip, without the NUL after it.
pub(super) const MAX_TOOLTIP: usize = 127;

/// The ID of the icon and of its group in `app.rc`.
pub(super) const APP_ICON: usize = 1;

const ICON_ID: u32 = 1;

/// What the user did with the icon or its notification.
pub(super) enum Event {
    Click,
    /// The Enter key or the space bar.
    KeyPress,
    /// A right-click or the menu key, and where the menu belongs.
    Menu(POINT),
    NotificationClick,
}

impl Event {
    /// Reads a message that Windows sends for the icon since version 4 of its
    /// interface. Most of them only say that the mouse moved.
    pub(super) fn from_message(wparam: WPARAM, lparam: LPARAM) -> Option<Self> {
        const KEY_PRESS: u32 = NIN_SELECT | NINF_KEY;
        match u32::try_from(lparam & 0xffff).ok()? {
            NIN_SELECT => Some(Self::Click),
            KEY_PRESS => Some(Self::KeyPress),
            WM_CONTEXTMENU => Some(Self::Menu(to_point(wparam.cast_signed()))),
            NIN_BALLOONUSERCLICK => Some(Self::NotificationClick),
            _ => None,
        }
    }
}

/// The size of a tray icon in pixels, at the scale of the main taskbar.
pub(super) fn side() -> usize {
    const SMALLEST: usize = 16;
    // SAFETY: the class name is a static string that ends with NUL.
    let taskbar = unsafe { FindWindowW(w!("Shell_TrayWnd"), null()) };
    let dpi = if taskbar.is_null() {
        // SAFETY: takes no arguments.
        unsafe { GetDpiForSystem() }
    } else {
        // SAFETY: Windows checks the handle and returns zero for a bad one.
        unsafe { GetDpiForWindow(taskbar) }
    };
    // SAFETY: takes only numbers.
    let side = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, dpi.max(96)) };
    usize::try_from(side).unwrap_or(0).max(SMALLEST)
}

pub(super) struct TrayIcon {
    window: Window,
}

impl TrayIcon {
    pub(super) fn new(window: Window) -> Self {
        Self { window }
    }

    /// Shows the meter, or the app's own icon when there is none.
    pub(super) fn show(&self, meter: Option<&Image>, tooltip: &str) {
        let icon = meter.and_then(Icon::new);
        let handle = icon.as_ref().map_or_else(app_icon, Icon::handle);
        let mut data = self.data();
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
        data.uCallbackMessage = window::ICON_EVENT;
        data.hIcon = handle;
        copy_text(&mut data.szTip, tooltip);
        // Explorer forgets the icon when it restarts, and may not take it yet
        // at sign-in. The next scan tries again.
        if !notify(NIM_MODIFY, &data) && notify(NIM_ADD, &data) {
            data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            notify(NIM_SETVERSION, &data);
        }
    }

    /// Returns where the icon is on the screen, which can also be in the list of
    /// hidden icons.
    pub(super) fn area(&self) -> Option<Area> {
        let icon = NOTIFYICONIDENTIFIER {
            cbSize: u32::try_from(size_of::<NOTIFYICONIDENTIFIER>()).expect("a small structure"),
            hWnd: self.window.handle(),
            uID: ICON_ID,
            ..NOTIFYICONIDENTIFIER::default()
        };
        let mut area = RECT::default();
        // SAFETY: `icon` has its size set, and `area` is writable.
        let result = unsafe { Shell_NotifyIconGetRect(&raw const icon, &raw mut area) };
        (result == S_OK).then(|| to_area(area))
    }

    /// Shows a notification, which Windows also keeps in its list. Returns
    /// whether Windows took it, which it does not while Explorer restarts.
    pub(super) fn notify(&self, title: &str, text: &str, is_warning: bool) -> bool {
        let mut data = self.data();
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = if is_warning { NIIF_WARNING } else { NIIF_NONE };
        copy_text(&mut data.szInfoTitle, title);
        copy_text(&mut data.szInfo, text);
        notify(NIM_MODIFY, &data)
    }

    pub(super) fn remove(&self) {
        notify(NIM_DELETE, &self.data());
    }

    fn data(&self) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: u32::try_from(size_of::<NOTIFYICONDATAW>()).expect("a small structure"),
            hWnd: self.window.handle(),
            uID: ICON_ID,
            ..NOTIFYICONDATAW::default()
        }
    }
}

/// Cuts the text if it does not fit, and keeps the NUL at the end.
fn copy_text<const SIZE: usize>(field: &mut [u16; SIZE], text: &str) {
    for (unit, character) in field[..SIZE - 1].iter_mut().zip(text.encode_utf16()) {
        *unit = character;
    }
}

/// Returns the icon of the executable. Windows keeps one copy of it, which must
/// not be destroyed.
fn app_icon() -> HICON {
    let side = i32::try_from(side()).unwrap_or(0);
    // SAFETY: null asks for the running executable.
    let module = unsafe { GetModuleHandleW(null()) };
    // SAFETY: the name is the number of a resource in this executable.
    unsafe {
        LoadImageW(
            module,
            std::ptr::without_provenance(APP_ICON),
            IMAGE_ICON,
            side,
            side,
            LR_DEFAULTCOLOR | LR_SHARED,
        )
    }
}

fn notify(message: u32, data: &NOTIFYICONDATAW) -> bool {
    // SAFETY: `data` has its size set, its texts end with NUL, and its icon is
    // alive. Windows copies the icon.
    unsafe { Shell_NotifyIconW(message, &raw const *data) != 0 }
}
