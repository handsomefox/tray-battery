use std::io;
use std::ptr::{null, null_mut};
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::Duration;

use windows_sys::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Shell::{
                NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
                Shell_NotifyIconW,
            },
            WindowsAndMessaging::{
                AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
                DispatchMessageW, GetCursorPos, GetMessageW, HMENU, LoadIconW, MF_DISABLED,
                MF_SEPARATOR, MF_STRING, MSG, PostMessageW, PostQuitMessage, RegisterClassW,
                RegisterWindowMessageW, SetForegroundWindow, TPM_RETURNCMD, TPM_RIGHTBUTTON,
                TrackPopupMenu, WM_APP, WM_DESTROY, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WNDCLASSW,
            },
        },
    },
    core::w,
};

const CLICK: u32 = WM_APP + 1;
const UPDATED: u32 = WM_APP + 2;
const REFRESH: i32 = 1;
const EXIT: i32 = 2;

// Window callbacks may re-enter during TrackPopupMenu. Never hold a lock across a UI call.
struct State {
    rows: Mutex<[String; 2]>,
    refresh: mpsc::SyncSender<()>,
    taskbar_created: u32,
}
static STATE: OnceLock<State> = OnceLock::new();

fn icon(hwnd: HWND, action: u32, rows: &[String; 2]) -> bool {
    // SAFETY: null selects this process's executable.
    let module = unsafe { GetModuleHandleW(null()) };
    let mut data = NOTIFYICONDATAW {
        cbSize: u32::try_from(size_of::<NOTIFYICONDATAW>()).unwrap(),
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: CLICK,
        // SAFETY: app.rc defines shared icon resource 1 in this module.
        hIcon: unsafe { LoadIconW(module, std::ptr::without_provenance(1)) },
        ..Default::default()
    };
    let tip = rows.join("\n");
    for (unit, c) in data.szTip[..127].iter_mut().zip(tip.encode_utf16()) {
        *unit = c;
    }
    // SAFETY: data contains a live window, shared icon and terminated tooltip.
    unsafe { Shell_NotifyIconW(action, &raw const data) != 0 }
}

fn item(menu: HMENU, flags: u32, id: usize, label: &str) {
    let wide: Vec<_> = label.encode_utf16().chain([0]).collect();
    // SAFETY: AppendMenu copies the terminated string into this live menu.
    unsafe { AppendMenuW(menu, flags, id, wide.as_ptr()) };
}

fn popup(hwnd: HWND, rows: &[String; 2]) -> i32 {
    // SAFETY: no arguments, ownership stays here until DestroyMenu.
    let menu = unsafe { CreatePopupMenu() };
    if menu.is_null() {
        return 0;
    }
    for row in rows {
        item(menu, MF_DISABLED, 0, row);
    }
    item(menu, MF_SEPARATOR, 0, "");
    item(menu, MF_STRING, 1, "&Refresh now");
    item(menu, MF_STRING, 2, "E&xit");
    let mut pos = POINT::default();
    // SAFETY: pos is writable.
    unsafe { GetCursorPos(&raw mut pos) };
    // SAFETY: hwnd is the receiving window, which must own the foreground for dismissal.
    unsafe { SetForegroundWindow(hwnd) };
    // SAFETY: both handles are live. TPM_RETURNCMD returns the selected command directly.
    let command = unsafe {
        TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pos.x,
            pos.y,
            0,
            hwnd,
            null(),
        )
    };
    // SAFETY: menu is no longer displayed.
    unsafe { DestroyMenu(menu) };
    // SAFETY: post a benign message as required for notification-area menus.
    unsafe { PostMessageW(hwnd, WM_NULL, 0, 0) };
    command
}

unsafe extern "system" fn window(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if let Some(state) = STATE.get() {
        let rows = || {
            state
                .rows
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone()
        };
        match msg {
            CLICK if w == 1 && matches!(u32::try_from(l), Ok(WM_LBUTTONUP | WM_RBUTTONUP)) => {
                match popup(hwnd, &rows()) {
                    REFRESH => {
                        let _ = state.refresh.try_send(());
                    }
                    EXIT => {
                        // SAFETY: this is our own GUI thread.
                        unsafe { PostQuitMessage(0) };
                    }
                    _ => {}
                }
                return 0;
            }
            UPDATED => {
                if !icon(hwnd, NIM_MODIFY, &rows()) {
                    icon(hwnd, NIM_ADD, &rows());
                }
                return 0;
            }
            WM_DESTROY => {
                // SAFETY: this window owns the GUI thread's message loop.
                unsafe { PostQuitMessage(0) };
                return 0;
            }
            id if id != 0 && id == state.taskbar_created => {
                icon(hwnd, NIM_ADD, &rows());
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

fn labels([sony, razer]: [String; 2]) -> [String; 2] {
    [
        format!("Sony INZONE H9 II   {sony}"),
        format!("Razer Viper V3 Pro   {razer}"),
    ]
}

pub(super) fn run() -> io::Result<()> {
    let hwnd = create_window()?;
    let (refresh, requests) = mpsc::sync_channel(1);
    let initial = labels(["Checking…".into(), "Checking…".into()]);
    let state = STATE.get_or_init(|| State {
        refresh,
        rows: Mutex::new(initial.clone()),
        // SAFETY: constant terminated wide string.
        taskbar_created: unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) },
    });
    icon(hwnd, NIM_ADD, &initial);
    let address = hwnd as usize;
    std::thread::spawn(move || {
        loop {
            let rows = labels(crate::hid::poll());
            *state.rows.lock().unwrap() = rows;
            // SAFETY: PostMessage accepts a cross-thread window ID, with no borrowed payload.
            unsafe { PostMessageW(address as HWND, UPDATED, 0, 0) };
            let _ = requests.recv_timeout(Duration::from_secs(30));
        }
    });
    let mut msg = MSG::default();
    // SAFETY: msg is writable, null selects all messages on this thread.
    while unsafe { GetMessageW(&raw mut msg, null_mut(), 0, 0) } > 0 {
        // SAFETY: msg was filled by GetMessageW.
        unsafe { DispatchMessageW(&raw const msg) };
    }
    icon(hwnd, NIM_DELETE, &initial);
    Ok(())
}
