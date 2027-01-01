//! The Windows settings that change how the app looks.

use std::ptr::null_mut;

use windows_sys::Wdk::System::SystemServices::RtlGetVersion;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Registry::{
    HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RRF_RT_REG_DWORD, RegGetValueW,
};
use windows_sys::Win32::System::SystemInformation::OSVERSIONINFOW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
};
use windows_sys::core::{BOOL, PCWSTR, w};

use crate::drawing::panel::lines::Palette;
use crate::drawing::{Color, Theme};

/// The theme of the taskbar and its flyouts. Apps have another one.
pub(super) fn theme() -> Theme {
    if personalization(w!("SystemUsesLightTheme")) == Some(0) {
        Theme::Dark
    } else {
        Theme::Light
    }
}

/// The colors of the panel.
pub(super) fn palette() -> Palette {
    let theme = theme();
    Palette::new(theme, accent(theme))
}

/// The accent color that the user chose in Windows, in the shade that Windows
/// uses for its switches. Without one, this is the blue of a new installation.
fn accent(theme: Theme) -> Color {
    // Eight colors of four bytes, from the lightest to the darkest.
    let mut shades = [[0u8; 4]; 8];
    let mut size = u32::try_from(size_of_val(&shades)).expect("a small number");
    // SAFETY: the key and the name are static strings that end with NUL, and
    // `shades` has `size` writable bytes.
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent"),
            w!("AccentPalette"),
            RRF_RT_REG_BINARY,
            null_mut(),
            (&raw mut shades).cast(),
            &raw mut size,
        )
    };
    let (shade, fallback) = match theme {
        Theme::Dark => (1, 0x4c_c2ff),
        Theme::Light => (4, 0x00_67c0),
    };
    let [red, green, blue, _] = shades[shade];
    Color::rgb(if result == ERROR_SUCCESS {
        u32::from_be_bytes([0, red, green, blue])
    } else {
        fallback
    })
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

/// Gives the menus of this process a theme, so that they match the panel.
/// Without this, they are always light.
///
/// Windows has no documented way to do this. File Explorer and many other
/// programs call the same two functions in `uxtheme.dll`, which have numbers
/// instead of names. They have meant the same since Windows 10 version 1903,
/// so this does nothing on an older version.
pub(super) fn set_menu_theme(theme: Theme) {
    const VERSION_1903: u32 = 18362;
    const SET_PREFERRED_APP_MODE: usize = 135;
    const FLUSH_MENU_THEMES: usize = 136;
    const FORCE_DARK: i32 = 2;
    const FORCE_LIGHT: i32 = 3;

    if build_number() < VERSION_1903 {
        return;
    }
    // Windows loads this library into every process with a window.
    // SAFETY: the name is a static string that ends with NUL.
    let library = unsafe { GetModuleHandleW(w!("uxtheme.dll")) };
    if library.is_null() {
        return;
    }
    let function = |number: usize| {
        // SAFETY: a name below 65536 is the number of an export.
        unsafe { GetProcAddress(library, std::ptr::without_provenance(number)) }
    };
    let (Some(set_mode), Some(flush)) = (
        function(SET_PREFERRED_APP_MODE),
        function(FLUSH_MENU_THEMES),
    ) else {
        return;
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
    set_mode(match theme {
        Theme::Dark => FORCE_DARK,
        Theme::Light => FORCE_LIGHT,
    });
    flush();
}

/// Windows 11 brought new fonts and rounded corners. It still calls itself
/// version 10, so only the build number tells.
pub(super) fn is_windows_11() -> bool {
    const FIRST_BUILD: u32 = 22000;
    build_number() >= FIRST_BUILD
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
