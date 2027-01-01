//! The icon in the notification area.

use std::ptr::null;

use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow, GetSystemMetricsForDpi};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, HICON, IMAGE_ICON, LR_DEFAULTCOLOR, LR_SHARED, LoadImageW, SM_CXSMICON,
};
use windows_sys::core::w;

use super::gdi::Icon;
use super::window::{self, Window};
use crate::drawing::Image;

/// The longest tooltip, without the NUL after it.
pub(super) const MAX_TOOLTIP: usize = 127;

/// The ID of the icon and of its group in `app.rc`.
pub(super) const APP_ICON: usize = 1;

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
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = window::ICON_CLICKED;
        data.hIcon = handle;
        for (unit, character) in data.szTip[..MAX_TOOLTIP]
            .iter_mut()
            .zip(tooltip.encode_utf16())
        {
            *unit = character;
        }
        // Explorer forgets the icon when it restarts, and may not take it yet
        // at sign-in. The next scan tries again.
        if !notify(NIM_MODIFY, &data) {
            notify(NIM_ADD, &data);
        }
    }

    pub(super) fn remove(&self) {
        notify(NIM_DELETE, &self.data());
    }

    fn data(&self) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: u32::try_from(size_of::<NOTIFYICONDATAW>()).expect("a small structure"),
            hWnd: self.window.handle(),
            uID: 1,
            ..NOTIFYICONDATAW::default()
        }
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
    // SAFETY: `data` has its size set, its tooltip ends with NUL, and its icon
    // is alive. Windows copies the icon.
    unsafe { Shell_NotifyIconW(message, &raw const *data) != 0 }
}
