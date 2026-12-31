mod icon;
mod menu;
use crate::{
    drivers::DEVICES, meter::Frame, monitor::Reading, settings::Settings, startup::Startup, updates,
};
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
    readings: Vec<Reading>,
    frame: Frame,
}

impl View {
    fn new(settings: Settings) -> Self {
        Self {
            frame: Frame::default(),
            readings: vec![Reading::Checking; settings.devices.len()],
            settings,
        }
    }
    fn rows(&self) -> Vec<String> {
        self.settings
            .devices
            .iter()
            .zip(&self.readings)
            .map(|(d, r)| format!("{}   {}", d.name, r))
            .collect()
    }
}
impl State {
    fn snapshot(&self) -> View {
        self.view.lock().unwrap().clone()
    }

    fn show_menu(&self, hwnd: HWND) {
        let startup = Startup::read();
        let current = self.snapshot();
        let Some(action) = menu::popup(hwnd, &current, &startup) else {
            return;
        };
        match action {
            Action::Device(device) => {
                let mut settings = current.settings;
                settings.toggle(device);
                if let Err(error) = settings.save() {
                    alert(&error.to_string());
                    return;
                }
                *self.view.lock().unwrap() = View::new(settings);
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
                state.snapshot().refresh_icon(hwnd);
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
            let devices = state.view.lock().unwrap().settings.devices.clone();
            let readings = crate::monitor::poll(&devices);
            {
                let mut view = state.view.lock().unwrap();
                if !view
                    .settings
                    .devices
                    .iter()
                    .map(|d| d.key)
                    .eq(devices.iter().map(|d| d.key))
                {
                    continue;
                }
                view.readings = readings;
            }
            // SAFETY: PostMessage accepts a cross-thread window ID, with no borrowed payload.
            unsafe { PostMessageW(address as HWND, UPDATED, 0, 0) };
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
