//! The tray application. Everything here runs on the thread of one hidden
//! window, except the scans in [`monitor`] and the downloads in [`update`],
//! which post a message to the window when they have something new.

mod appearance;
mod autostart;
#[cfg(debug_assertions)]
mod demo;
pub(crate) mod dialog;
mod gdi;
mod menu;
mod monitor;
mod storage;
mod tray_icon;
mod update;
mod window;

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::io;
use std::rc::Rc;

use windows_sys::Win32::Foundation::{LPARAM, WPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    WM_DISPLAYCHANGE, WM_LBUTTONUP, WM_RBUTTONUP, WM_SETTINGCHANGE, WM_TIMER,
};

use appearance::Setting;
use menu::{Action, Contents, Menu};
use monitor::Monitor;
use storage::Storage;
use tray_icon::TrayIcon;
use update::Updates;
use window::{Waker, Window};

use crate::battery::Battery;
use crate::drawing::meter::{self, Frame};
use crate::drivers::{self, Device};
use crate::labels::{self, Row};
use crate::reading::Reading;
use crate::settings::Settings;

/// Names the instance lock, the startup entry, and the settings folder.
pub(crate) const ID: &str = "tray-battery";

pub(crate) type Readings = HashMap<&'static Device, Reading>;

thread_local! {
    static APP: OnceCell<Rc<App>> = const { OnceCell::new() };
}

/// Shows the icon and returns when the user exits.
pub(crate) fn run() -> io::Result<()> {
    let window = Window::create()?;
    let (storage, settings) = Storage::open();
    let app = Rc::new(App {
        icon: TrayIcon::new(window),
        monitor: Monitor::start(Waker::new(window, window::SCANNED))?,
        updates: Updates::new(Waker::new(window, window::UPDATE_PROGRESS)),
        storage,
        state: RefCell::new(State::new(settings)),
        window,
    });
    APP.with(|cell| cell.set(Rc::clone(&app)).ok());
    app.scan();
    app.refresh_icon();
    window::run_message_loop();
    app.icon.remove();
    Ok(())
}

/// Handles a window message. Returns whether it was for the app.
fn handle_message(message: u32, wparam: WPARAM, lparam: LPARAM) -> bool {
    // A message can arrive before the app is ready.
    let Some(app) = APP.with(|cell| cell.get().cloned()) else {
        return false;
    };
    match message {
        window::ICON_CLICKED => {
            // Windows sends every mouse event over the icon here.
            if matches!(u32::try_from(lparam), Ok(WM_LBUTTONUP | WM_RBUTTONUP)) {
                app.show_menu();
            }
        }
        window::SCANNED => app.take_readings(),
        window::UPDATE_PROGRESS => app.updates.continue_update(),
        WM_TIMER if wparam == window::ANIMATION_TIMER => app.animate(),
        WM_TIMER if wparam == window::DEVICES_TIMER => {
            app.window.stop_timer(window::DEVICES_TIMER);
            app.scan();
        }
        _ if window::is_device_change(message, wparam) => app.window.wait_for_devices(),
        // The theme, the scale, or the animation setting may have changed. Let
        // Windows handle the message too.
        WM_SETTINGCHANGE | WM_DISPLAYCHANGE => {
            app.refresh_icon();
            return false;
        }
        _ if window::is_taskbar_created(message) => app.refresh_icon(),
        _ => return false,
    }
    true
}

/// A dialog or an open menu runs a message loop of its own, which can call back
/// into these methods. So never keep `state` borrowed while showing one.
struct App {
    window: Window,
    icon: TrayIcon,
    monitor: Monitor,
    updates: Updates,
    storage: Storage,
    state: RefCell<State>,
}

struct State {
    settings: Settings,
    readings: Readings,
    frame: Frame,
    is_menu_open: bool,
}

impl State {
    fn new(settings: Settings) -> Self {
        Self {
            settings,
            readings: Readings::new(),
            frame: Frame::default(),
            is_menu_open: false,
        }
    }

    fn reading(&self, device: &Device) -> &Reading {
        self.readings.get(device).unwrap_or(&Reading::Checking)
    }

    /// Takes the results of a scan and remembers the devices that it found.
    /// Returns whether one of them is new.
    fn update(&mut self, readings: Readings) -> bool {
        self.readings = readings;
        // A map has no order. The catalog does.
        drivers::catalog().fold(false, |found, device| {
            let is_there = self
                .readings
                .get(device)
                .is_some_and(Reading::found_battery_device);
            (is_there && self.settings.remember(device)) || found
        })
    }

    fn meter_rows(&self) -> Vec<Option<Battery>> {
        self.settings
            .on_icon()
            .map(|device| self.reading(device).lowest())
            .collect()
    }

    fn tooltip(&self) -> String {
        // The tooltip would cover the menu.
        if self.is_menu_open {
            return String::new();
        }
        let rows: Vec<Row> = self
            .settings
            .shown()
            .map(|device| (device, self.reading(device)))
            .filter(|(_, reading)| !reading.is_not_detected())
            .flat_map(|(device, reading)| labels::rows(device, reading))
            .collect();
        if rows.is_empty() {
            return "Tray Battery: no devices found".to_owned();
        }
        labels::tooltip(&rows, tray_icon::MAX_TOOLTIP)
    }
}

impl App {
    fn scan(&self) {
        self.monitor.scan(&self.state.borrow().settings);
    }

    fn take_readings(&self) {
        let Some(readings) = self.monitor.latest() else {
            return;
        };
        let found_new = self.state.borrow_mut().update(readings);
        if found_new {
            // If this fails, the next scan finds the device again. The user did
            // nothing that needs an answer.
            let _ = self.storage.save(&self.state.borrow().settings);
        }
        self.refresh_icon();
    }

    /// Redraws the icon, and starts or stops its animation.
    fn refresh_icon(&self) {
        let is_filling = self
            .state
            .borrow()
            .meter_rows()
            .into_iter()
            .flatten()
            .any(Battery::is_filling);
        self.window
            .set_animation(is_filling && appearance::animations_are_on());
        self.draw_icon();
    }

    fn animate(&self) {
        let mut state = self.state.borrow_mut();
        state.frame = state.frame.next();
        drop(state);
        self.draw_icon();
    }

    fn draw_icon(&self) {
        let state = self.state.borrow();
        let side = tray_icon::side();
        let theme = appearance::theme(Setting::Taskbar);
        let meter = meter::draw(&state.meter_rows(), state.frame, side, theme);
        self.icon.show(meter.as_ref(), &state.tooltip());
    }

    fn show_menu(&self) {
        {
            let mut state = self.state.borrow_mut();
            if state.is_menu_open {
                return;
            }
            state.is_menu_open = true;
        }
        self.draw_icon();
        let menu = {
            let state = self.state.borrow();
            Menu::new(&Contents {
                settings: &state.settings,
                readings: &state.readings,
                starts_with_windows: autostart::is_on(),
                update_progress: self.updates.progress(),
            })
        };
        let action = menu.show(self.window);
        self.state.borrow_mut().is_menu_open = false;
        self.draw_icon();
        if let Some(action) = action {
            self.run(action);
        }
    }

    fn run(&self, action: Action) {
        match action {
            Action::Refresh => self.scan(),
            Action::SetVisibility(device, visibility) => {
                self.change_settings(|settings| settings.set(device, visibility));
            }
            Action::Forget(device) => self.change_settings(|settings| settings.forget(device)),
            Action::ToggleEnhancedReports => self.toggle_enhanced_reports(),
            Action::ToggleAutostart => autostart::toggle(),
            Action::ShowSupportedDevices => window::open_url(SUPPORTED_DEVICES),
            Action::CheckForUpdates => self.updates.check(),
            Action::Exit => window::quit(),
        }
    }

    /// Changes the settings if they can be saved, and scans again.
    fn change_settings(&self, change: impl FnOnce(&mut Settings)) {
        let mut settings = self.state.borrow().settings.clone();
        change(&mut settings);
        if settings == self.state.borrow().settings {
            return;
        }
        if let Err(error) = self.storage.save(&settings) {
            dialog::error("Your settings were not saved", &error.to_string());
            return;
        }
        self.state.borrow_mut().settings = settings;
        self.scan();
        self.refresh_icon();
    }

    fn toggle_enhanced_reports(&self) {
        let turn_on = !self.state.borrow().settings.enhanced_reports;
        if turn_on
            && !dialog::confirm(&dialog::Question {
                heading: "Turn on enhanced DualSense reports?",
                text: "A DualSense on Bluetooth reports its battery only in enhanced mode. Tray \
                       Battery will switch each one that connects.\n\nThis changes how the \
                       controller sends input to every game. Some games may stop recognizing it. \
                       To undo that, turn this setting off and reconnect the controller.",
                accept: "Turn on",
                is_risky: true,
            })
        {
            return;
        }
        self.change_settings(|settings| settings.enhanced_reports = turn_on);
        let is_enhanced = drivers::by_key(DUALSENSE)
            .is_some_and(|device| self.state.borrow().reading(device).has_bluetooth_battery());
        if !turn_on && is_enhanced {
            dialog::inform(
                "Reconnect your DualSense",
                "It stays in enhanced mode until it disconnects. Turn the controller off and on \
                 again to go back to basic mode.",
            );
        }
    }
}

const DUALSENSE: &str = "dualsense";
const SUPPORTED_DEVICES: &str =
    "https://github.com/handsomefox/tray-battery/blob/main/docs/devices.md";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battery::{Charge, Percentage, Power};
    use crate::drivers::by_key;
    use crate::reading::{Connection, Status, Unit};
    use crate::settings::Visibility;

    fn device(key: &str) -> &'static Device {
        by_key(key).unwrap()
    }

    fn battery(percent: u8, power: Power) -> Battery {
        Battery {
            charge: Charge::Exact(Percentage::new(percent).unwrap()),
            power: Some(power),
        }
    }

    fn scanned(status: Status) -> Reading {
        Reading::Scanned(vec![Unit {
            player: None,
            connection: Connection::Usb,
            status,
        }])
    }

    #[test]
    fn found_devices_appear_where_their_kind_belongs() {
        let mut state = State::new(Settings::default());
        let headset = battery(86, Power::NotCharging);
        let controller = battery(35, Power::Charging);
        let readings = || {
            Readings::from([
                (device("dualsense"), scanned(Status::Battery(controller))),
                (device("inzone-h9-ii"), scanned(Status::Battery(headset))),
                (device("viper-v3-pro"), Reading::Scanned(Vec::new())),
                (device("xinput"), scanned(Status::NoBatteryData)),
            ])
        };
        assert!(state.update(readings()));
        assert!(!state.update(readings()));
        assert_eq!(
            state.settings.to_text(),
            "inzone-h9-ii\ntooltip:dualsense\n"
        );
        assert_eq!(state.meter_rows(), [Some(headset)]);
        assert_eq!(
            state.tooltip(),
            "INZONE: USB · 86% · Not charging\nDualSense: USB · 35% · Charging"
        );
    }

    #[test]
    fn an_unplugged_device_keeps_its_row_but_leaves_the_tooltip() {
        let mut state = State::new(Settings::parse("inzone-h9-ii\nviper-v3-pro"));
        let mouse = battery(65, Power::NotCharging);
        state.update(Readings::from([
            (device("inzone-h9-ii"), Reading::Scanned(Vec::new())),
            (device("viper-v3-pro"), scanned(Status::Battery(mouse))),
        ]));
        assert_eq!(state.meter_rows(), [None, Some(mouse)]);
        assert_eq!(state.tooltip(), "Viper: USB · 65% · Not charging");
        state.update(Readings::from([(
            device("viper-v3-pro"),
            Reading::Scanned(Vec::new()),
        )]));
        state.settings.forget(device("inzone-h9-ii"));
        assert_eq!(state.tooltip(), "Tray Battery: no devices found");
        state.is_menu_open = true;
        assert_eq!(state.tooltip(), "");
    }

    #[test]
    fn a_device_that_is_off_is_not_drawn() {
        let mut state = State::new(Settings::parse("inzone-h9-ii\nviper-v3-pro"));
        state.settings.set(device("inzone-h9-ii"), Visibility::Off);
        assert_eq!(state.meter_rows(), [None]);
        assert_eq!(state.tooltip(), "Viper: Checking…");
    }
}
