//! The Windows settings that change how the app looks.

use std::ptr::null_mut;

use windows_sys::Wdk::System::SystemServices::RtlGetVersion;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows_sys::Win32::System::SystemInformation::OSVERSIONINFOW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
};
use windows_sys::core::{BOOL, PCWSTR, w};

use crate::drawing::Theme;

/// Windows has one theme for the taskbar and one for apps and their menus.
#[derive(Clone, Copy)]
pub(super) enum Setting {
    Taskbar,
    Apps,
}

pub(super) fn theme(setting: Setting) -> Theme {
    let name = match setting {
        Setting::Taskbar => w!("SystemUsesLightTheme"),
        Setting::Apps => w!("AppsUseLightTheme"),
    };
    if personalization(name) == Some(0) {
        Theme::Dark
    } else {
        Theme::Light
    }
}

fn personalization(name: PCWSTR) -> Option<u32> {
    let mut value = 0u32;
    let mut size = u32::try_from(size_of_val(&value)).ok()?;
    // SAFETY: the key and the name are static strings that end with NUL, and
    // `value` has `size` writable bytes.
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            name,
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut value).cast(),
            &raw mut size,
        )
    };
    (result == ERROR_SUCCESS).then_some(value)
}

/// Whether the user lets windows animate. Windows Settings calls this
/// **Animation effects**.
pub(super) fn animations_are_on() -> bool {
    let mut is_on: BOOL = 0;
    // SAFETY: this action writes one BOOL.
    let result =
        unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut is_on).cast(), 0) };
    result != 0 && is_on != 0
}

/// Makes this process's menus follow the theme for apps. Returns whether that
/// worked. Otherwise, menus are always light.
///
/// Windows has no documented way to do this. File Explorer and many other
/// programs call the same two functions in `uxtheme.dll`, which have numbers
/// instead of names. They have meant the same since Windows 10 version 1903,
/// so this does nothing on an older version.
pub(super) fn follow_theme_in_menus() -> bool {
    const VERSION_1903: u32 = 18362;
    const SET_PREFERRED_APP_MODE: usize = 135;
    const FLUSH_MENU_THEMES: usize = 136;
    const ALLOW_DARK: i32 = 1;

    if build_number() < VERSION_1903 {
        return false;
    }
    // SAFETY: the name is a static string, and Windows looks only in System32.
    let library =
        unsafe { LoadLibraryExW(w!("uxtheme.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
    if library.is_null() {
        return false;
    }
    let function = |number: usize| {
        // SAFETY: a name below 65536 is the number of an export.
        unsafe { GetProcAddress(library, std::ptr::without_provenance(number)) }
    };
    let (Some(set_mode), Some(flush)) = (
        function(SET_PREFERRED_APP_MODE),
        function(FLUSH_MENU_THEMES),
    ) else {
        return false;
    };
    // SAFETY: export 135 takes and returns an int on the versions checked above.
    let set_mode = unsafe {
        std::mem::transmute::<unsafe extern "system" fn() -> isize, extern "system" fn(i32) -> i32>(
            set_mode,
        )
    };
    // SAFETY: export 136 takes and returns nothing.
    let flush = unsafe {
        std::mem::transmute::<unsafe extern "system" fn() -> isize, extern "system" fn()>(flush)
    };
    set_mode(ALLOW_DARK);
    flush();
    true
}

fn build_number() -> u32 {
    let mut version = OSVERSIONINFOW {
        dwOSVersionInfoSize: u32::try_from(size_of::<OSVERSIONINFOW>()).expect("a small structure"),
        ..OSVERSIONINFOW::default()
    };
    // SAFETY: `version` has its size set. This function always succeeds.
    unsafe { RtlGetVersion(&raw mut version) };
    version.dwBuildNumber
}
