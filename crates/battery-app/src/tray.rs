mod icon;
mod menu;
use crate::{meter::Frame, monitor::Reading, settings::Settings, startup::Startup, updates};
use menu::Action;
use std::{
    io,
    ptr::{null, null_mut},
    sync::{Mutex, OnceLock, mpsc},
    time::Duration,
};
use windows_sys::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, IDYES, MB_DEFBUTTON2,
            MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_YESNO, MSG, MessageBoxW,
            PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW, WM_APP,
            WM_DESTROY, WM_LBUTTONUP, WM_RBUTTONUP, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSW,
        },
    },
    core::w,
};

const POLL_INTERVAL: Duration = Duration::from_secs(30);
const CLICK: u32 = WM_APP + 1;
const UPDATED: u32 = WM_APP + 2;
fn dialog(text: &str, flags: u32) -> i32 {
    let wide: Vec<_> = text.encode_utf16().chain([0]).collect();
    // SAFETY: both strings are terminated and live through the modal call.
    unsafe { MessageBoxW(null_mut(), wide.as_ptr(), w!("Tray Battery"), flags) }
}
pub(super) fn alert(text: &str) {
    dialog(text, MB_ICONERROR);
}
pub(super) fn inform(text: &str) {
    dialog(text, MB_ICONINFORMATION);
}
pub(super) fn confirm(text: &str) -> bool {
    dialog(text, MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION) == IDYES
}

// Window callbacks may re-enter during TrackPopupMenu. Never hold a lock across a UI call.
struct State {
    view: Mutex<View>,
    refresh: mpsc::SyncSender<()>,
    taskbar_created: u32,
}
static STATE: OnceLock<State> = OnceLock::new();

#[derive(Clone)]
struct View {
    settings: Settings,
    readings: crate::monitor::Readings,
    frame: Frame,
    menu_open: bool,
    check_reconnect: bool,
}

impl View {
    fn new(settings: Settings) -> Self {
        Self {
            frame: Frame::default(),
            menu_open: false,
            check_reconnect: false,
            readings: crate::monitor::Readings::new(),
            settings,
        }
    }
    fn apply_settings(&mut self, settings: Settings) {
        self.readings
            .retain(|model, _| settings.active().any(|(d, _)| d.model == *model));
        if self.settings.enhanced != settings.enhanced {
            self.check_reconnect = !settings.enhanced;
        }
        self.settings = settings;
        self.frame = Frame::default();
    }

    fn rows(&self) -> Vec<crate::presentation::Row> {
        self.settings
            .active()
            .flat_map(|(device, _)| {
                self.readings
                    .get(&device.model)
                    .unwrap_or(&Reading::Checking)
                    .rows(device)
            })
            .collect()
    }
}
impl State {
    fn snapshot(&self) -> View {
        self.view.lock().unwrap().clone()
    }

    fn show_menu(&self, hwnd: HWND) {
        let startup = Startup::read();
        // TrackPopupMenu runs a nested message loop. Timer and scan updates
        // must leave the tooltip hidden until the menu closes.
        let current = {
            let mut view = self.view.lock().unwrap();
            if view.menu_open {
                return;
            }
            view.menu_open = true;
            view.clone()
        };
        current.render(hwnd);
        let selected = menu::popup(hwnd, &current, &startup);
        self.view.lock().unwrap().menu_open = false;
        self.snapshot().render(hwnd);
        let Some(action) = selected else { return };
        match action {
            Action::Device(..) | Action::Enhance => {
                let mut settings = current.settings.clone();
                if let Action::Device(device, mode) = action {
                    settings.set(device, mode);
                } else {
                    if !settings.enhanced
                        && !confirm(
                            "Enable enhanced Bluetooth reports for Sony DualSense?\n\nTray Battery will request battery data each time a monitored DualSense connects. This changes the input format for all games. Some games may stop recognizing the controller.\n\nTo restore basic mode, turn this setting off and reconnect the controller.",
                        )
                    {
                        return;
                    }
                    settings.enhanced = !settings.enhanced;
                }
                if settings == current.settings {
                    return;
                }
                if let Err(error) = settings.save() {
                    alert(&error.to_string());
                    return;
                }
                self.view.lock().unwrap().apply_settings(settings);
                self.snapshot().refresh_icon(hwnd);
                let _ = self.refresh.try_send(());
            }
            Action::Startup => startup.toggle(),
            Action::Update => updates::handle(true),
            Action::Refresh => {
                let _ = self.refresh.try_send(());
            }
            Action::Exit => {
                // SAFETY: menu commands run on this window's thread.
                unsafe { PostQuitMessage(0) };
            }
        }
    }
}

unsafe extern "system" fn window(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if let Some(state) = STATE.get() {
        match msg {
            CLICK
                if w == icon::ID && matches!(u32::try_from(l), Ok(WM_LBUTTONUP | WM_RBUTTONUP)) =>
            {
                state.show_menu(hwnd);
                return 0;
            }
            WM_TIMER if w == icon::TIMER => {
                let view = {
                    let mut view = state.view.lock().unwrap();
                    view.frame.advance();
                    view.clone()
                };
                view.render(hwnd);
                return 0;
            }
            updates::WAKE => {
                updates::handle(false);
                return 0;
            }
            UPDATED | WM_SETTINGCHANGE => {
                let view = state.snapshot();
                view.refresh_icon(hwnd);
                if msg == UPDATED && w != 0 && !view.settings.enhanced {
                    inform(
                        "A DualSense is still sending enhanced Bluetooth reports. You may need to disconnect and reconnect it to restore basic mode.",
                    );
                }
                return 0;
            }

            WM_DESTROY => {
                // SAFETY: this window owns the GUI thread's message loop.
                unsafe { PostQuitMessage(0) };
                return 0;
            }
            id if id != 0 && id == state.taskbar_created => {
                state.snapshot().refresh_icon(hwnd);
                return 0;
            }
            _ => {}
        }
    }
    // SAFETY: pass the original arguments through for all other messages.
    unsafe { DefWindowProcW(hwnd, msg, w, l) }
}

fn create_window() -> io::Result<HWND> {
    let class = WNDCLASSW {
        // SAFETY: null selects this executable.
        hInstance: unsafe { GetModuleHandleW(null()) },
        lpszClassName: w!("TrayBattery"),
        lpfnWndProc: Some(window),
        ..Default::default()
    };
    // SAFETY: the window procedure and class name last for the process lifetime.
    if unsafe { RegisterClassW(&raw const class) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a hidden top-level window receives Explorer's TaskbarCreated broadcast.
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class.lpszClassName,
            w!("Tray Battery"),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            class.hInstance,
            null(),
        )
    };
    if hwnd.is_null() {
        return Err(io::Error::last_os_error());
    }
    Ok(hwnd)
}

pub(super) fn run() -> io::Result<()> {
    let hwnd = create_window()?;
    updates::init(hwnd);
    let (refresh, requests) = mpsc::sync_channel(1);
    let initial = View::new(Settings::load().unwrap_or_else(|e| {
        alert(&e.to_string());
        Settings::default()
    }));
    let state = STATE.get_or_init(|| State {
        refresh,
        view: Mutex::new(initial.clone()),
        // SAFETY: constant terminated wide string.
        taskbar_created: unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) },
    });
    initial.refresh_icon(hwnd);
    let address = hwnd as usize;
    std::thread::spawn(move || {
        loop {
            let settings = state.view.lock().unwrap().settings.clone();
            let readings = crate::monitor::poll(&settings.monitored(), || {
                let current = &state.view.lock().unwrap().settings;
                settings.enhanced && *current == settings
            });
            let reconnect = {
                let mut view = state.view.lock().unwrap();
                if view.settings != settings {
                    continue;
                }
                view.readings = readings;
                std::mem::take(&mut view.check_reconnect)
                    && view
                        .readings
                        .get(&crate::drivers::Model::DualSense)
                        .is_some_and(Reading::enhanced_bluetooth)
            };
            // SAFETY: only the window ID and a boolean flag cross threads.
            unsafe { PostMessageW(address as HWND, UPDATED, usize::from(reconnect), 0) };
            let _ = requests.recv_timeout(POLL_INTERVAL);
        }
    });
    let mut msg = MSG::default();
    // SAFETY: msg is writable, null selects all messages on this thread.
    while unsafe { GetMessageW(&raw mut msg, null_mut(), 0, 0) } > 0 {
        // SAFETY: msg was filled by GetMessageW.
        unsafe { DispatchMessageW(&raw const msg) };
    }
    icon::remove(hwnd);
    Ok(())
}
