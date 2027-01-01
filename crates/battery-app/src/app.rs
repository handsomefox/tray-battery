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
use std::time::Instant;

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
use crate::history::History;
use crate::labels::{self, Row};
use crate::reading::{Reading, Unit};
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
    let (storage, settings, history) = Storage::open();
    let app = Rc::new(App {
        icon: TrayIcon::new(window),
        monitor: Monitor::start(Waker::new(window, window::SCANNED))?,
        updates: Updates::new(Waker::new(window, window::UPDATE_PROGRESS)),
        storage,
        state: RefCell::new(State::new(settings, history)),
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
    history: History,
    readings: Readings,
    frame: Frame,
    is_menu_open: bool,
}

/// A notification about a low battery.
#[derive(Debug, PartialEq, Eq)]
struct Alert {
    title: String,
    text: String,
}

impl State {
    fn new(settings: Settings, history: History) -> Self {
        Self {
            settings,
            history,
            readings: Readings::new(),
            frame: Frame::default(),
            is_menu_open: false,
        }
    }

    fn reading(&self, device: &Device) -> &Reading {
        self.readings.get(device).unwrap_or(&Reading::Checking)
    }

    /// Takes the results of a scan and remembers the devices that it found.
    fn update(&mut self, readings: Readings) {
        self.readings = readings;
        // A map has no order. The catalog does.
        for device in drivers::catalog() {
            if self.reading(device).found_battery_device() {
                self.settings.remember(device);
            }
        }
    }

    /// Learns from the last scan. Returns whether there is something to save.
    fn learn(&mut self, now: Instant) -> bool {
        if !self.settings.estimates {
            return false;
        }
        let mut is_changed = false;
        for (device, reading) in &self.readings {
            is_changed |= self.history.observe(device, reading, now);
        }
        is_changed
    }

    /// Returns an alert for each battery that got low since it was charged.
    fn new_alerts(&mut self) -> Vec<Alert> {
        let shown: Vec<_> = self.settings.shown().collect();
        let mut alerts = Vec::new();
        for device in shown {
            let reading = self.reading(device);
            if let Some(position) = reading.units().iter().position(Unit::is_low) {
                if self.settings.set_low(device, true) && self.settings.alerts {
                    let row = self.rows(device).swap_remove(position);
                    alerts.push(Alert {
                        title: format!("{}: low battery", row.name),
                        text: row.brief,
                    });
                }
            } else if reading.is_recharged() {
                self.settings.set_low(device, false);
            }
        }
        alerts
    }

    fn rows(&self, device: &Device) -> Vec<Row> {
        let reading = self.reading(device);
        let time_left = if self.settings.estimates {
            self.history.time_left(device, reading)
        } else {
            None
        };
        labels::rows(device, reading, time_left)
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
            .filter(|device| !self.reading(device).is_not_detected())
            .flat_map(|device| self.rows(device))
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
        let mut state = self.state.borrow_mut();
        let old_settings = state.settings.clone();
        state.update(readings);
        let has_learned = state.learn(Instant::now());
        let alerts = state.new_alerts();
        // If these fail, the app still has everything in memory. The user did
        // nothing that needs an answer.
        if state.settings != old_settings {
            let _ = self.storage.save(&state.settings);
        }
        if has_learned {
            let _ = self.storage.save_history(&state.history);
        }
        drop(state);
        self.refresh_icon();
        for alert in alerts {
            self.icon.alert(&alert.title, &alert.text);
        }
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
                state: &state,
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
            Action::Forget(device) => self.forget(device),
            Action::ToggleEstimates => {
                self.change_settings(|settings| settings.estimates = !settings.estimates);
            }
            Action::ToggleAlerts => {
                self.change_settings(|settings| settings.alerts = !settings.alerts);
            }
            Action::ToggleEnhancedReports => self.toggle_enhanced_reports(),
            Action::ToggleAutostart => autostart::toggle(),
            Action::ShowSupportedDevices => window::open_url(SUPPORTED_DEVICES),
            Action::CheckForUpdates => self.updates.check(),
            Action::Exit => window::quit(),
        }
    }

    fn forget(&self, device: &'static Device) {
        self.change_settings(|settings| settings.forget(device));
        let mut state = self.state.borrow_mut();
        // The device is still there if the settings could not be saved.
        if state.settings.visibility(device).is_none() {
            state.history.forget(device);
            let _ = self.storage.save_history(&state.history);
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

    fn mouse(percent: u8, power: Power) -> Readings {
        let unit = Unit {
            player: None,
            connection: Connection::Wireless,
            status: Status::Battery(battery(percent, power)),
        };
        Readings::from([(device("viper-v3-pro"), Reading::Scanned(vec![unit]))])
    }

    #[test]
    fn found_devices_appear_where_their_kind_belongs() {
        let mut state = State::new(Settings::default(), History::default());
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
        state.update(readings());
        state.update(readings());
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
        let mut state = State::new(
            Settings::parse("inzone-h9-ii\nviper-v3-pro"),
            History::default(),
        );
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
        let mut state = State::new(
            Settings::parse("inzone-h9-ii\nviper-v3-pro"),
            History::default(),
        );
        state.settings.set(device("inzone-h9-ii"), Visibility::Off);
        assert_eq!(state.meter_rows(), [None]);
        assert_eq!(state.tooltip(), "Viper: Checking…");
    }

    #[test]
    fn a_low_battery_gets_one_alert_until_it_is_charged() {
        let history = History::parse("viper-v3-pro 36000 10 0 0");
        let mut state = State::new(Settings::default(), history);
        let mut alerts = |percent, power| {
            state.update(mouse(percent, power));
            state.new_alerts()
        };
        assert_eq!(alerts(21, Power::NotCharging), []);
        assert_eq!(
            alerts(20, Power::NotCharging),
            [Alert {
                title: "Razer Viper V3 Pro: low battery".into(),
                text: "20% · est. 20h left".into(),
            }]
        );
        assert_eq!(alerts(21, Power::NotCharging), []);
        assert_eq!(alerts(19, Power::NotCharging), []);
        assert_eq!(alerts(19, Power::Charging), []);
        assert_eq!(alerts(19, Power::NotCharging).len(), 1);
    }

    #[test]
    fn estimates_and_alerts_can_be_turned_off() {
        let settings = Settings::parse("viper-v3-pro\nestimates:off\nalerts:off");
        let history = History::parse("viper-v3-pro 36000 10 0 0");
        let mut state = State::new(settings, history);
        state.update(mouse(10, Power::NotCharging));
        assert!(!state.learn(Instant::now()));
        assert_eq!(state.new_alerts(), []);
        assert_eq!(state.tooltip(), "Viper: Wireless · 10% · Not charging");
    }
}
