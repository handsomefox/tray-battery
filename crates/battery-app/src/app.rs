//! The tray application. Everything here runs on the thread of one hidden
//! window, except the scans in [`monitor`] and the downloads in [`update`],
//! which post a message to the window when they have something new. The
//! [`panel`] has a window of its own on the same thread.

mod appearance;
mod autostart;
#[cfg(debug_assertions)]
mod demo;
pub(crate) mod dialog;
mod gdi;
mod menu;
mod monitor;
mod panel;
mod storage;
mod tray_icon;
mod update;
mod window;

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::io;
use std::rc::Rc;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{LPARAM, POINT, WPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, WM_DISPLAYCHANGE, WM_SETTINGCHANGE, WM_TIMER,
};

use menu::Command;
use monitor::{Monitor, Scan};
use panel::Panel;
use storage::Storage;
use tray_icon::{Event, TrayIcon};
use update::Updates;
use window::{Waker, Window};

use crate::battery::Battery;
use crate::drawing::meter::{self, Frame};
use crate::drivers::{self, Device};
use crate::history::History;
use crate::labels::{self, Row, Tone};
use crate::pages::{Action, Page, Switch, View};
use crate::reading::{Progress, Reading};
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
    let saved = Storage::open();
    let app = Rc::new(App {
        icon: TrayIcon::new(window),
        monitor: Monitor::start(Waker::new(window, window::SCANNED))?,
        updates: Updates::new(Waker::new(window, window::UPDATE_PROGRESS)),
        storage: saved.storage,
        state: RefCell::new(State::new(saved.settings, saved.history)),
        panel: RefCell::new(None),
        closed_by_icon: Cell::new(None),
        notification: Cell::new(Notification::Battery),
        welcomed: Cell::new(None),
        withdrawn: Cell::new(None),
        window,
    });
    APP.with(|cell| cell.set(Rc::clone(&app)).ok());
    app.scan();
    app.refresh_icon();
    if saved.is_first_launch {
        app.welcome();
    }
    window::run_message_loop();
    app.close_panel();
    app.icon.remove();
    Ok(())
}

/// Returns `None` until the app is ready. Messages can arrive before that.
fn app() -> Option<Rc<App>> {
    APP.with(|cell| cell.get().cloned())
}

/// Handles a window message. Returns whether it was for the app.
fn handle_message(message: u32, wparam: WPARAM, lparam: LPARAM) -> bool {
    let Some(app) = app() else {
        return false;
    };
    match message {
        window::ICON_EVENT => match Event::from_message(wparam, lparam) {
            Some(Event::Click) => app.toggle_panel(),
            // Windows can send this twice for one press.
            Some(Event::KeyPress) => app.open_panel(View::Readings, true),
            Some(Event::Menu(position)) => app.show_menu(position),
            Some(Event::NotificationClick) => app.follow_notification(),
            None => {}
        },
        window::SCANNED => app.take_readings(),
        window::UPDATE_PROGRESS => {
            if app.updates.continue_update() {
                window::quit();
            }
            app.refresh_panel();
        }
        WM_TIMER if wparam == window::ANIMATION_TIMER => app.animate(),
        WM_TIMER if wparam == window::PANEL_TIMER => app.scan(),
        WM_TIMER if wparam == window::DEVICES_TIMER => {
            app.window.stop_timer(window::DEVICES_TIMER);
            app.scan();
        }
        _ if window::is_device_change(message, wparam) => app.window.wait_for_devices(),
        // The theme, the scale, or the animation setting may have changed. Let
        // Windows handle the message too.
        WM_SETTINGCHANGE | WM_DISPLAYCHANGE => {
            app.refresh();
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
    /// While it is open.
    panel: RefCell<Option<Rc<Panel>>>,
    /// When the panel closed because the user clicked the icon. Windows reports
    /// the click afterward, and that must not open the panel again.
    closed_by_icon: Cell<Option<Instant>>,
    /// The newest one, which decides what a click on it does.
    notification: Cell<Notification>,
    /// When the app showed its welcome.
    welcomed: Cell<Option<Instant>>,
    /// When the user turned enhanced reports off, until the next scan shows
    /// whether a controller still sends them.
    withdrawn: Cell<Option<Instant>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Notification {
    Battery,
    /// Offers to start with Windows.
    Welcome,
    /// Needs no click.
    Done,
}

struct State {
    settings: Settings,
    history: History,
    readings: Readings,
    /// The models that someone plugged in and that are not full yet.
    filling: Vec<&'static Device>,
    frame: Frame,
    is_menu_open: bool,
}

/// A notification about a battery.
#[derive(Debug, PartialEq, Eq)]
struct Alert {
    device: &'static Device,
    event: BatteryEvent,
    title: String,
    text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BatteryEvent {
    Low,
    Full,
}

impl State {
    fn new(settings: Settings, history: History) -> Self {
        Self {
            settings,
            history,
            readings: Readings::new(),
            filling: Vec::new(),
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
        // A map has no order. The catalog does, and the other devices have
        // names.
        let mut found: Vec<_> = self
            .readings
            .iter()
            .filter(|(_, reading)| reading.found_battery_device())
            .map(|(device, _)| *device)
            .collect();
        found.sort_by_cached_key(|device| {
            let place = drivers::catalog().position(|known| known == *device);
            (place.is_none(), place, device.key)
        });
        for device in found {
            self.settings.remember(device);
        }
    }

    /// Learns from the last scan. Returns whether there is something to save.
    fn learn(&mut self, now: Instant) -> bool {
        let mut is_changed = false;
        for (device, reading) in &self.readings {
            is_changed |= self.history.remember(device, reading);
            if self.settings.estimates {
                is_changed |= self.history.observe(device, reading, now);
            }
        }
        is_changed
    }

    /// Returns an alert for each battery that got low since it was charged, and
    /// for each model that got full since someone plugged it in.
    fn new_alerts(&mut self) -> Vec<Alert> {
        let shown: Vec<_> = self.settings.shown().collect();
        shown
            .into_iter()
            .flat_map(|device| [self.low_alert(device), self.full_alert(device)])
            .flatten()
            .collect()
    }

    fn low_alert(&mut self, device: &'static Device) -> Option<Alert> {
        let limit = self.settings.low_limit();
        let reading = self.reading(device);
        let Some(position) = reading.units().iter().position(|unit| unit.is_low(limit)) else {
            if reading.is_recharged(limit) {
                self.settings.set_low(device, false);
            }
            return None;
        };
        let is_new = self.settings.set_low(device, true);
        (is_new && self.settings.alerts.low).then(|| {
            let row = self.rows(device).swap_remove(position);
            Alert {
                device,
                event: BatteryEvent::Low,
                title: format!("{} is low", row.name),
                text: row.brief,
            }
        })
    }

    fn full_alert(&mut self, device: &'static Device) -> Option<Alert> {
        let was_filling = self.filling.contains(&device);
        match self.reading(device).progress()? {
            Progress::AlmostFull => return None,
            Progress::Filling if was_filling => return None,
            Progress::Filling => {
                self.filling.push(device);
                return None;
            }
            Progress::Unplugged => {
                self.filling.retain(|known| *known != device);
                return None;
            }
            Progress::Full => self.filling.retain(|known| *known != device),
        }
        (was_filling && self.settings.alerts.full).then(|| Alert {
            device,
            event: BatteryEvent::Full,
            title: format!("{} is fully charged", device.name),
            text: "You can unplug it.".to_owned(),
        })
    }

    /// Lets the next scan make this alert again.
    fn repeat(&mut self, alert: &Alert) {
        match alert.event {
            BatteryEvent::Low => {
                self.settings.set_low(alert.device, false);
            }
            BatteryEvent::Full => self.filling.push(alert.device),
        }
    }

    fn rows(&self, device: &Device) -> Vec<Row> {
        let reading = self.reading(device);
        let time_left = if self.settings.estimates {
            self.history.time_left(device, reading)
        } else {
            None
        };
        labels::rows(
            device,
            reading,
            time_left,
            self.history.last(device),
            self.settings.low_limit(),
        )
    }

    /// The rows of the panel. Devices that it already shows keep their places.
    /// Of the others, those with a low battery come first, and those without a
    /// reading come last.
    fn panel_rows(&self, shown: &[&'static Device]) -> Vec<(&'static Device, Row)> {
        let mut devices: Vec<_> = self
            .settings
            .shown()
            .map(|device| (device, self.rows(device)))
            .collect();
        devices.sort_by_key(|(device, rows)| {
            let has = |tone| rows.iter().any(|row| row.tone == tone);
            let place = shown.iter().position(|known| known == device);
            (
                place.unwrap_or(shown.len()),
                !has(Tone::Low),
                has(Tone::Old),
            )
        });
        devices
            .into_iter()
            .flat_map(|(device, rows)| rows.into_iter().map(move |row| (device, row)))
            .collect()
    }

    fn meter_rows(&self) -> Vec<Option<Battery>> {
        self.settings
            .on_icon()
            .map(|device| self.reading(device).lowest())
            .collect()
    }

    fn tooltip(&self) -> String {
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
        let Some(Scan { started, readings }) = self.monitor.latest() else {
            return;
        };
        let mut state = self.state.borrow_mut();
        let old_settings = state.settings.clone();
        state.update(readings);
        let has_learned = state.learn(Instant::now());
        // A click does not say which notification it was on, so an alert waits
        // until the welcome is gone.
        let alerts = if self.is_welcoming() {
            Vec::new()
        } else {
            state.new_alerts()
        };
        drop(state);
        self.refresh();
        for alert in alerts {
            if self
                .icon
                .notify(&alert.title, &alert.text, alert.event == BatteryEvent::Low)
            {
                self.notification.set(Notification::Battery);
            } else {
                self.state.borrow_mut().repeat(&alert);
            }
        }
        // If these fail, the app still has everything in memory. The user did
        // nothing that needs an answer.
        let state = self.state.borrow();
        if state.settings != old_settings {
            let _ = self.storage.save(&state.settings);
        }
        if has_learned {
            let _ = self.storage.save_history(&state.history);
        }
        drop(state);
        let withdrawn = self.withdrawn.get();
        if withdrawn.is_some_and(|withdrawn| started >= withdrawn) {
            self.withdrawn.set(None);
            self.advise_to_reconnect();
        }
    }

    /// Shows the current state everywhere.
    fn refresh(&self) {
        self.refresh_icon();
        self.refresh_panel();
    }

    fn refresh_panel(&self) {
        let Some(panel) = self.panel() else {
            return;
        };
        panel.update(self.page(panel.view(), &panel.devices()));
    }

    /// `shown` has the devices that the page already shows.
    fn page(&self, view: View, shown: &[&'static Device]) -> Page {
        let state = self.state.borrow();
        match view {
            View::Readings => Page::readings(state.panel_rows(shown)),
            View::Settings => Page::settings(&state.settings, autostart::is_on()),
            View::Notifications => Page::notifications(&state.settings),
            View::About => Page::about(&self.updates.state()),
            View::Devices => Page::devices(&state.settings),
            View::Device(device) => Page::device(
                &state.settings,
                device,
                state.reading(device).is_not_detected(),
            ),
        }
    }

    /// Redraws the icon, and starts or stops its animation.
    fn refresh_icon(&self) {
        let state = self.state.borrow();
        let is_filling = state
            .meter_rows()
            .into_iter()
            .flatten()
            .any(Battery::is_filling);
        drop(state);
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
        let theme = appearance::theme();
        let low_limit = state.settings.low_limit();
        let picture = meter::draw(&state.meter_rows(), low_limit, state.frame, side, theme);
        // The tooltip would cover the menu and the panel.
        let tooltip = if state.is_menu_open || self.panel().is_some() {
            String::new()
        } else {
            state.tooltip()
        };
        self.icon.show(picture.as_ref(), &tooltip);
    }

    /// Returns the panel if it is open. Its window procedure needs it, so never
    /// keep the field borrowed.
    fn panel(&self) -> Option<Rc<Panel>> {
        self.panel.borrow().clone()
    }

    fn toggle_panel(&self) {
        const LONGEST_CLICK: Duration = Duration::from_secs(1);
        let closed = self.closed_by_icon.take();
        if closed.is_some_and(|closed| closed.elapsed() < LONGEST_CLICK) {
            return;
        }
        match self.panel() {
            Some(panel) if !panel.is_blocked() => self.close_panel(),
            _ => self.open_panel(View::Readings, false),
        }
    }

    fn open_panel(&self, view: View, has_focus: bool) {
        if let Some(panel) = self.panel() {
            if panel.is_blocked() {
                panel.show_dialog();
            }
            return;
        }
        let icon = self.icon.area().unwrap_or_default();
        let readings = self.page(View::Readings, &[]);
        let other = (view != View::Readings).then(|| (view, self.page(view, &[])));
        match Panel::new(icon, readings, other, has_focus) {
            Ok(panel) => {
                let panel = Rc::new(panel);
                *self.panel.borrow_mut() = Some(Rc::clone(&panel));
                panel.show();
                self.draw_icon();
                self.scan();
                self.window.start_panel_timer();
            }
            Err(error) => dialog::error("The panel did not open", &error.to_string()),
        }
    }

    /// Goes to the page before, or closes the panel on the first page.
    fn go_back(&self) {
        let Some(panel) = self.panel() else {
            return;
        };
        match panel.before() {
            Some((view, shown)) => panel.go_back(self.page(view, &shown)),
            None => self.close_panel(),
        }
    }

    fn open_view(&self, view: View) {
        match self.panel() {
            Some(panel) => panel.open(view, self.page(view, &[])),
            None => self.open_panel(view, false),
        }
    }

    fn close_panel(&self) {
        let Some(panel) = self.panel.take() else {
            return;
        };
        self.window.stop_timer(window::PANEL_TIMER);
        panel.close();
        self.draw_icon();
    }

    /// Closes the panel after a click somewhere else, but not for a dialog of
    /// the app.
    fn leave_panel(&self) {
        if self.panel().is_some_and(|panel| panel.is_blocked()) {
            return;
        }
        let mut pointer = POINT::default();
        // SAFETY: `pointer` is writable.
        unsafe { GetCursorPos(&raw mut pointer) };
        let icon = self.icon.area();
        if icon.is_some_and(|icon| icon.contains(pointer.x, pointer.y)) {
            self.closed_by_icon.set(Some(Instant::now()));
        }
        self.close_panel();
    }

    /// Says where the app is, because Windows may hide its icon.
    fn welcome(&self) {
        let offer = if autostart::is_on() {
            ""
        } else {
            " Click here to start it with Windows."
        };
        let is_shown = self.icon.notify(
            "Tray Battery is running",
            &format!("Drag its icon out of the ^ menu to keep it in view.{offer}"),
            false,
        );
        if is_shown {
            self.notification.set(Notification::Welcome);
            self.welcomed.set(Some(Instant::now()));
        }
        // The file marks that this was not the last launch.
        let _ = self.storage.save(&self.state.borrow().settings);
    }

    fn is_welcoming(&self) -> bool {
        // Windows shows a notification for five seconds, unless the user asked
        // for more.
        const LONG_ENOUGH: Duration = Duration::from_secs(20);
        self.welcomed
            .get()
            .is_some_and(|welcomed| welcomed.elapsed() < LONG_ENOUGH)
    }

    fn follow_notification(&self) {
        match self.notification.get() {
            Notification::Battery => self.open_panel(View::Readings, false),
            Notification::Welcome if !autostart::is_on() => {
                autostart::toggle();
                if autostart::is_on() {
                    self.notification.set(Notification::Done);
                    self.icon.notify(
                        "Tray Battery starts with Windows",
                        "You can change this in its settings.",
                        false,
                    );
                }
            }
            Notification::Welcome | Notification::Done => {}
        }
    }

    fn show_menu(&self, position: POINT) {
        if self.state.borrow().is_menu_open {
            return;
        }
        self.state.borrow_mut().is_menu_open = true;
        self.draw_icon();
        let command = menu::show(self.window.handle(), position);
        self.state.borrow_mut().is_menu_open = false;
        self.draw_icon();
        match command {
            Some(Command::Open) => self.open_panel(View::Readings, false),
            Some(Command::Settings) => self.open_panel(View::Settings, false),
            Some(Command::CheckForUpdates) => {
                // This page shows what comes of it.
                self.updates.check();
                self.open_panel(View::About, false);
            }
            Some(Command::Exit) => window::quit(),
            None => {}
        }
    }

    /// Does what a click in the panel asks for.
    fn run(&self, action: Action) {
        match action {
            Action::Open(view) => return self.open_view(view),
            Action::Toggle(Switch::Autostart) => autostart::toggle(),
            Action::Toggle(Switch::Estimates) => {
                self.change_settings(|settings| settings.estimates = !settings.estimates);
            }
            Action::Toggle(Switch::LowAlerts) => {
                self.change_settings(|settings| settings.alerts.low = !settings.alerts.low);
            }
            Action::Toggle(Switch::FullAlerts) => {
                self.change_settings(|settings| settings.alerts.full = !settings.alerts.full);
            }
            Action::SetLowLimit(limit) => {
                self.change_settings(|settings| settings.set_low_limit(limit));
            }
            Action::Toggle(Switch::EnhancedReports) => self.toggle_enhanced_reports(),
            Action::SetVisibility(device, visibility) => {
                self.change_settings(|settings| settings.set(device, visibility));
            }
            Action::Forget(device) => {
                self.forget(device);
                return self.go_back();
            }
            Action::CheckForUpdates => self.updates.check(),
            Action::InstallUpdate => self.updates.install(),
            Action::OpenLink(url) => window::open_url(url),
        }
        self.refresh_panel();
    }

    fn forget(&self, device: &'static Device) {
        if self.change_settings(|settings| settings.forget(device)) {
            let mut state = self.state.borrow_mut();
            state.history.forget(device);
            let _ = self.storage.save_history(&state.history);
        }
    }

    /// Changes the settings if they can be saved, and scans again. Returns
    /// whether the change is in effect.
    fn change_settings(&self, change: impl FnOnce(&mut Settings)) -> bool {
        let mut settings = self.state.borrow().settings.clone();
        change(&mut settings);
        if settings == self.state.borrow().settings {
            return true;
        }
        if let Err(error) = self.storage.save(&settings) {
            dialog::error("Your settings were not saved", &error.to_string());
            return false;
        }
        self.state.borrow_mut().settings = settings;
        self.scan();
        self.refresh();
        true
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
        if self.change_settings(|settings| settings.enhanced_reports = turn_on) {
            self.withdrawn.set((!turn_on).then(Instant::now));
            self.scan();
        }
    }

    fn advise_to_reconnect(&self) {
        let is_enhanced = drivers::by_key(DUALSENSE)
            .is_some_and(|device| self.state.borrow().reading(device).has_bluetooth_battery());
        if is_enhanced {
            dialog::inform(
                "Reconnect your DualSense",
                "It stays in enhanced mode until it disconnects. Turn the controller off and on \
                 again to go back to basic mode.",
            );
        }
    }
}

const DUALSENSE: &str = "dualsense";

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

    fn on_icon(keys: &[&str]) -> Settings {
        Settings::with_devices(keys.iter().map(|key| (*key, Visibility::Icon)))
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
            state.settings,
            Settings::with_devices([
                ("inzone-h9-ii", Visibility::Icon),
                ("dualsense", Visibility::Panel),
            ])
        );
        assert_eq!(state.meter_rows(), [Some(headset)]);
        assert_eq!(
            state.tooltip(),
            "Sony INZONE H9 II: 86%\nSony DualSense: 35% · Charging"
        );
    }

    #[test]
    fn an_unplugged_device_keeps_its_row_but_leaves_the_tooltip() {
        let mut state = State::new(
            on_icon(&["inzone-h9-ii", "viper-v3-pro"]),
            History::default(),
        );
        let mouse = battery(65, Power::NotCharging);
        state.update(Readings::from([
            (device("inzone-h9-ii"), Reading::Scanned(Vec::new())),
            (device("viper-v3-pro"), scanned(Status::Battery(mouse))),
        ]));
        assert_eq!(state.meter_rows(), [None, Some(mouse)]);
        assert_eq!(state.tooltip(), "Razer Viper V3 Pro: 65%");
        state.update(Readings::from([(
            device("viper-v3-pro"),
            Reading::Scanned(Vec::new()),
        )]));
        state.settings.forget(device("inzone-h9-ii"));
        assert_eq!(state.tooltip(), "Tray Battery: no devices found");
    }

    #[test]
    fn a_device_that_is_off_is_not_drawn() {
        let mut state = State::new(
            on_icon(&["inzone-h9-ii", "viper-v3-pro"]),
            History::default(),
        );
        state.settings.set(device("inzone-h9-ii"), Visibility::Off);
        assert_eq!(state.meter_rows(), [None]);
        assert_eq!(state.tooltip(), "Razer Viper V3 Pro: Checking…");
    }

    #[test]
    fn a_low_battery_gets_one_alert_until_it_is_charged() {
        let history = History::with_rates([("viper-v3-pro", 60, 1)]);
        let mut state = State::new(Settings::default(), history);
        let mut alerts = |percent, power| {
            state.update(mouse(percent, power));
            state.learn(Instant::now());
            state.new_alerts()
        };
        assert_eq!(alerts(21, Power::NotCharging), []);
        assert_eq!(
            alerts(20, Power::NotCharging),
            [Alert {
                device: device("viper-v3-pro"),
                event: BatteryEvent::Low,
                title: "Razer Viper V3 Pro is low".into(),
                text: "20% · ~20h left".into(),
            }]
        );
        assert_eq!(alerts(21, Power::NotCharging), []);
        assert_eq!(alerts(19, Power::NotCharging), []);
        assert_eq!(alerts(19, Power::Charging), []);
        assert_eq!(alerts(19, Power::NotCharging).len(), 1);
    }

    #[test]
    fn a_full_battery_gets_one_alert_for_each_charge() {
        let mut settings = on_icon(&["viper-v3-pro"]);
        settings.alerts.full = true;
        let mut state = State::new(settings, History::default());
        let mut alerts = |percent, power| {
            state.update(mouse(percent, power));
            state.new_alerts()
        };
        // Nobody saw it charge.
        assert_eq!(alerts(100, Power::Charging), []);
        assert_eq!(alerts(60, Power::Charging), []);
        assert_eq!(alerts(99, Power::Charging), []);
        assert_eq!(
            alerts(100, Power::Charging),
            [Alert {
                device: device("viper-v3-pro"),
                event: BatteryEvent::Full,
                title: "Razer Viper V3 Pro is fully charged".into(),
                text: "You can unplug it.".into(),
            }]
        );
        assert_eq!(alerts(99, Power::Charging), []);
        assert_eq!(alerts(100, Power::Charging), []);
        // It came off the charger before it was full.
        assert_eq!(alerts(80, Power::Charging), []);
        assert_eq!(alerts(90, Power::NotCharging), []);
        assert_eq!(alerts(100, Power::NotCharging), []);
    }

    #[test]
    fn a_failed_alert_comes_again() {
        let mut settings = on_icon(&["viper-v3-pro"]);
        settings.alerts.full = true;
        let mut state = State::new(settings, History::default());
        for readings in [[60, 100], [60, 10]] {
            let [before, after] = readings;
            state.update(mouse(before, Power::Charging));
            assert_eq!(state.new_alerts(), []);
            let power = if after == 100 {
                Power::Charging
            } else {
                Power::NotCharging
            };
            state.update(mouse(after, power));
            let alerts = state.new_alerts();
            assert_eq!(alerts.len(), 1);
            state.repeat(&alerts[0]);
            assert_eq!(state.new_alerts(), alerts);
            assert_eq!(state.new_alerts(), []);
        }
    }

    #[test]
    fn estimates_and_alerts_can_be_turned_off() {
        let mut settings = on_icon(&["viper-v3-pro"]);
        settings.estimates = false;
        settings.alerts.low = false;
        let history = History::with_rates([("viper-v3-pro", 60, 1)]);
        let mut state = State::new(settings, history);
        state.update(mouse(10, Power::NotCharging));
        state.learn(Instant::now());
        assert_eq!(state.new_alerts(), []);
        assert_eq!(state.tooltip(), "Razer Viper V3 Pro: 10%");
    }
}
