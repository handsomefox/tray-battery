use super::{CLICK, View};
use crate::meter;
use std::ptr::{null, null_mut};
use windows_sys::{
    Win32::{
        Foundation::HWND,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Shell::{
                NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
                Shell_NotifyIconW,
            },
            WindowsAndMessaging::{
                CreateIcon, DestroyIcon, HICON, KillTimer, LoadIconW, SPI_GETCLIENTAREAANIMATION,
                SetTimer, SystemParametersInfoW,
            },
        },
    },
    core::BOOL,
};

pub(super) const ID: usize = 1;
pub(super) const TIMER: usize = 1;
const MASK_BYTES: usize = meter::SIDE.div_ceil(16) * 2 * meter::SIDE;
const FRAME_MS: u32 = 500;

fn animations_enabled() -> bool {
    let mut enabled: BOOL = 0;
    // SAFETY: this action writes a BOOL to the supplied address.
    unsafe {
        SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut enabled).cast(), 0) != 0
            && enabled != 0
    }
}

pub(super) fn remove(hwnd: HWND) {
    // SAFETY: the timer belongs to this window. Missing timers are harmless.
    unsafe { KillTimer(hwnd, TIMER) };
    icon(hwnd, null_mut(), "");
}

impl View {
    pub(super) fn refresh_icon(&self, hwnd: HWND) {
        if meter::animates(&self.levels()) && animations_enabled() {
            // SAFETY: timer messages are dispatched on the owner thread.
            unsafe { SetTimer(hwnd, TIMER, FRAME_MS, None) };
        } else {
            // SAFETY: only our animation timer is stopped.
            unsafe { KillTimer(hwnd, TIMER) };
        }
        self.render(hwnd);
    }
    fn levels(&self) -> Vec<Option<crate::drivers::Battery>> {
        self.readings.iter().map(|r| r.battery()).collect()
    }
    fn tooltip(&self) -> String {
        let tip = self
            .settings
            .devices
            .iter()
            .zip(&self.readings)
            .map(|(d, r)| format!("{}  {}", d.short, r))
            .collect::<Vec<_>>()
            .join("\n");
        if tip.encode_utf16().count() < NOTIFYICONDATAW::default().szTip.len() {
            return tip;
        }
        // Keep every device visible when verbose readings exceed the shell limit.
        self.settings
            .devices
            .iter()
            .zip(&self.readings)
            .map(|(d, r)| {
                let value = match r {
                    crate::monitor::Reading::Gamepads(pads) => pads
                        .lowest()
                        .map_or_else(|| "See menu".into(), |b| format!("Lowest {b}")),
                    _ => r
                        .battery()
                        .map_or_else(|| r.to_string(), |b| b.level().to_string()),
                };
                format!("{}  {value}", d.short)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub(super) fn render(&self, hwnd: HWND) {
        let tip = self.tooltip();
        if let Some(pixels) = meter::pixels(&self.levels(), self.frame) {
            let side = i32::try_from(meter::SIDE).unwrap();
            // SAFETY: 16 word-aligned monochrome rows and 256 BGRA pixels.
            let handle = unsafe {
                CreateIcon(
                    null_mut(),
                    side,
                    side,
                    1,
                    32,
                    [0u8; MASK_BYTES].as_ptr(),
                    pixels.as_ptr().cast(),
                )
            };
            if !handle.is_null() {
                let shown = icon(hwnd, handle, &tip);
                // SAFETY: the shell copies the icon during the call.
                unsafe { DestroyIcon(handle) };
                if shown {
                    return;
                }
            }
        }
        // SAFETY: null selects this executable.
        let module = unsafe { GetModuleHandleW(null()) };
        // SAFETY: shared icon resource 1 is built into this module.
        let handle = unsafe { LoadIconW(module, std::ptr::without_provenance(1)) };
        icon(hwnd, handle, &tip);
    }
}

fn icon(hwnd: HWND, handle: HICON, tip: &str) -> bool {
    let mut data = NOTIFYICONDATAW {
        cbSize: u32::try_from(size_of::<NOTIFYICONDATAW>()).unwrap(),
        hWnd: hwnd,
        uID: u32::try_from(ID).unwrap(),
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: CLICK,
        hIcon: handle,
        ..Default::default()
    };
    let capacity = data.szTip.len() - 1;
    for (unit, c) in data.szTip[..capacity].iter_mut().zip(tip.encode_utf16()) {
        *unit = c;
    }
    let notify = |action| {
        // SAFETY: data is initialized, with a terminated tooltip and a live icon for add/modify.
        unsafe { Shell_NotifyIconW(action, &raw const data) != 0 }
    };
    if handle.is_null() {
        notify(NIM_DELETE)
    } else {
        notify(NIM_MODIFY) || notify(NIM_ADD)
    }
}
