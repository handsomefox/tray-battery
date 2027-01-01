//! The hidden window that receives the app's messages, and the message loop.

use std::io;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, KillTimer, MSG, PostMessageW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SW_SHOWNORMAL, SetTimer, WM_APP,
    WM_DESTROY, WNDCLASSW,
};
use windows_sys::core::w;

/// The mouse did something over the tray icon.
pub(super) const ICON_CLICKED: u32 = WM_APP + 1;
/// A scan finished.
pub(super) const SCANNED: u32 = WM_APP + 2;
/// An update check or a download got further.
pub(super) const UPDATE_PROGRESS: u32 = WM_APP + 3;

pub(super) const ANIMATION_TIMER: usize = 1;
const FRAME_MILLISECONDS: u32 = 500;

#[derive(Clone, Copy)]
pub(super) struct Window(HWND);

impl Window {
    /// Creates a top-level window, because Windows announces a new taskbar only
    /// to those. It never becomes visible.
    pub(super) fn create() -> io::Result<Self> {
        let class = WNDCLASSW {
            // SAFETY: null asks for the running executable.
            hInstance: unsafe { GetModuleHandleW(null()) },
            lpszClassName: w!("TrayBattery"),
            lpfnWndProc: Some(window_procedure),
            ..WNDCLASSW::default()
        };
        // SAFETY: the class name and the procedure exist as long as the process.
        if unsafe { RegisterClassW(&raw const class) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the class was registered above, and both strings are static.
        let handle = unsafe {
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
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(handle))
    }

    pub(super) fn handle(self) -> HWND {
        self.0
    }

    /// Starts or stops the animation timer. Starting it again resets it.
    pub(super) fn set_animation(self, is_on: bool) {
        if is_on {
            // SAFETY: the window belongs to this thread.
            unsafe { SetTimer(self.0, ANIMATION_TIMER, FRAME_MILLISECONDS, None) };
        } else {
            // SAFETY: the window belongs to this thread. Stopping a timer that
            // does not run only fails.
            unsafe { KillTimer(self.0, ANIMATION_TIMER) };
        }
    }
}

/// Whether Explorer says that it made a new taskbar, which has no icons
/// yet. That happens when it restarts.
pub(super) fn is_taskbar_created(message: u32) -> bool {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    let expected = *MESSAGE.get_or_init(|| {
        // SAFETY: the name is a static string that ends with NUL.
        unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) }
    });
    expected != 0 && message == expected
}

/// Posts one message to the window from any thread.
#[derive(Clone, Copy)]
pub(super) struct Waker {
    /// The window handle as a number. Only `PostMessageW` uses it, which takes
    /// a handle from any thread and checks that the window still exists.
    window: usize,
    message: u32,
}

impl Waker {
    pub(super) fn new(window: Window, message: u32) -> Self {
        Self {
            window: window.0.addr(),
            message,
        }
    }

    pub(super) fn wake(self) {
        let window = std::ptr::without_provenance_mut(self.window);
        // SAFETY: the message carries no pointers.
        unsafe { PostMessageW(window, self.message, 0, 0) };
    }
}

pub(super) fn run_message_loop() {
    let mut message = MSG::default();
    // SAFETY: `message` is writable. Null means every window of this thread.
    while unsafe { GetMessageW(&raw mut message, null_mut(), 0, 0) } > 0 {
        // SAFETY: GetMessageW filled `message`.
        unsafe { DispatchMessageW(&raw const message) };
    }
}

/// Ends the message loop.
pub(super) fn quit() {
    // SAFETY: called on the thread that runs the loop.
    unsafe { PostQuitMessage(0) };
}

/// Opens a web page or an `ms-settings:` page.
pub(super) fn open_url(url: &str) {
    let url: Vec<u16> = url.encode_utf16().chain([0]).collect();
    // SAFETY: both strings end with NUL and outlive the call.
    unsafe {
        ShellExecuteW(
            null_mut(),
            w!("open"),
            url.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
}

unsafe extern "system" fn window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if super::handle_message(message, wparam, lparam) {
        return 0;
    }
    if message == WM_DESTROY {
        quit();
        return 0;
    }
    // SAFETY: passes on the arguments that Windows gave.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}
