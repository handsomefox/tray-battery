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
    fn levels(&self) -> Vec<Option<crate::drivers::Charge>> {
        self.settings
            .active()
            .filter(|(_, mode)| *mode == crate::settings::Mode::Icon)
            .map(|(device, _)| self.readings.get(&device.model)?.battery())
            .collect()
    }
    fn tooltip(&self) -> String {
        if self.menu_open {
            return String::new();
        }
        let rows: Vec<_> = self
            .settings
            .active()
            .filter_map(|(device, _)| {
                let reading = self
                    .readings
                    .get(&device.model)
                    .unwrap_or(&crate::monitor::Reading::Checking);
                reading.detected().then(|| reading.rows(device))
            })
            .flatten()
            .collect();
        if rows.is_empty() {
            return "Tray Battery · No devices detected".into();
        }
        crate::presentation::tooltip(&rows, NOTIFYICONDATAW::default().szTip.len() - 1)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        drivers::{Battery, Charge, Model, Power},
        monitor::Reading,
        settings::Settings,
    };

    fn ready(percent: u8, power: Power) -> Reading {
        Reading::Devices(vec![crate::monitor::Sample {
            status: Battery::new(percent, power).into(),
            connection: crate::drivers::Connection::Usb,
        }])
    }

    #[test]
    fn controller_on_hover_does_not_take_a_row_or_animate() {
        let mut view =
            View::new(Settings::parse("inzone-h9-ii\nviper-v3-pro\ntooltip:dualsense").unwrap());
        view.readings = [
            (Model::Inzone, ready(86, Power::OnBattery)),
            (Model::Viper, ready(65, Power::NotCharging)),
            (Model::DualSense, ready(35, Power::Charging)),
        ]
        .into();
        assert_eq!(view.levels().len(), 2);
        assert!(!meter::animates(&view.levels()));
        assert!(view.tooltip().contains("DualSense: USB · 35% · Charging"));
        assert_eq!(view.rows().len(), 3);
        view.menu_open = true;
        assert_eq!(view.tooltip(), "");
        view.menu_open = false;

        view.apply_settings(Settings::parse("viper-v3-pro\ndualsense").unwrap());
        assert_eq!(
            view.levels(),
            [
                Battery::new(65, Power::NotCharging).map(Charge::Numeric),
                Battery::new(35, Power::Charging).map(Charge::Numeric)
            ]
        );
        assert!(meter::animates(&view.levels()));
        assert!(!view.tooltip().contains("INZONE"));

        view.apply_settings(Settings::parse("tooltip:dualsense").unwrap());
        assert_eq!(view.levels(), Vec::new());
        assert!(view.tooltip().contains("35%"));
    }

    #[test]
    fn tooltip_omits_missing_devices_but_menu_keeps_them() {
        let mut view = View::new(Settings::parse("inzone-h9-ii\ntooltip:dualsense").unwrap());
        view.readings = [
            (Model::Inzone, ready(85, Power::NotCharging)),
            (Model::DualSense, Reading::Missing),
        ]
        .into();
        assert_eq!(view.tooltip(), "INZONE: USB · 85% · Not charging");
        assert_eq!(view.rows().len(), 2);
        view.readings.insert(Model::Inzone, Reading::Missing);
        assert_eq!(view.tooltip(), "Tray Battery · No devices detected");
    }
}
