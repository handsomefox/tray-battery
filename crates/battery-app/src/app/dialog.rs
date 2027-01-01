//! Message and question dialogs.

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, LPARAM, S_OK, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{
    TASKDIALOG_BUTTON, TASKDIALOG_COMMON_BUTTON_FLAGS, TASKDIALOGCONFIG, TASKDIALOGCONFIG_0,
    TD_ERROR_ICON, TDCBF_CANCEL_BUTTON, TDCBF_CLOSE_BUTTON, TDF_ALLOW_DIALOG_CANCELLATION,
    TDF_SIZE_TO_CONTENT, TDN_CREATED, TaskDialogIndirect,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{IDCANCEL, SetForegroundWindow};
use windows_sys::core::{HRESULT, PCWSTR, w};

use super::tray_icon::APP_ICON;

/// The result of the button that accepts a question. Lower numbers belong to
/// the standard buttons.
const ACCEPT: i32 = 100;

pub(crate) fn inform(heading: &str, text: &str) {
    show(heading, text, app_icon(), None);
}

pub(crate) fn error(heading: &str, text: &str) {
    show(heading, text, TD_ERROR_ICON, None);
}

pub(super) struct Question<'a> {
    pub(super) heading: &'a str,
    pub(super) text: &'a str,
    /// The label of the button that accepts.
    pub(super) accept: &'a str,
    /// Makes Cancel the default button.
    pub(super) is_risky: bool,
}

/// Returns whether the user accepted.
pub(super) fn confirm(question: &Question) -> bool {
    show(question.heading, question.text, app_icon(), Some(question)) == ACCEPT
}

fn app_icon() -> PCWSTR {
    std::ptr::without_provenance(APP_ICON)
}

/// The open panel, or a dialog in front of it. Windows disables the owner until
/// the new dialog closes.
fn owner() -> HWND {
    super::app()
        .and_then(|app| app.panel())
        .map_or(null_mut(), |panel| panel.front())
}

/// Shows a dialog and returns the ID of the button that closed it.
fn show(heading: &str, text: &str, icon: PCWSTR, question: Option<&Question>) -> i32 {
    let heading = wide(heading);
    let text = wide(text);
    let accept = wide(question.map_or("", |question| question.accept));
    let buttons = [TASKDIALOG_BUTTON {
        nButtonID: ACCEPT,
        pszButtonText: accept.as_ptr(),
    }];
    let (common, count, default): (TASKDIALOG_COMMON_BUTTON_FLAGS, _, _) = match question {
        None => (TDCBF_CLOSE_BUTTON, 0, 0),
        Some(question) if question.is_risky => (TDCBF_CANCEL_BUTTON, 1, IDCANCEL),
        Some(_) => (TDCBF_CANCEL_BUTTON, 1, ACCEPT),
    };
    let config = TASKDIALOGCONFIG {
        cbSize: u32::try_from(size_of::<TASKDIALOGCONFIG>()).expect("a small structure"),
        hwndParent: owner(),
        // SAFETY: null asks for the running executable, which has the icon.
        hInstance: unsafe { GetModuleHandleW(null()) },
        dwFlags: TDF_ALLOW_DIALOG_CANCELLATION | TDF_SIZE_TO_CONTENT,
        dwCommonButtons: common,
        pszWindowTitle: w!("Tray Battery"),
        Anonymous1: TASKDIALOGCONFIG_0 { pszMainIcon: icon },
        pszMainInstruction: heading.as_ptr(),
        pszContent: text.as_ptr(),
        cButtons: count,
        pButtons: buttons.as_ptr(),
        nDefaultButton: default,
        pfCallback: Some(bring_to_front),
        ..TASKDIALOGCONFIG::default()
    };
    let mut pressed = 0;
    // SAFETY: every string ends with NUL and, like the buttons, outlives the
    // call.
    unsafe { TaskDialogIndirect(&raw const config, &raw mut pressed, null_mut(), null_mut()) };
    pressed
}

/// While the panel is closed, the app has no visible window, so Windows can
/// open its dialogs behind others.
unsafe extern "system" fn bring_to_front(
    dialog: HWND,
    notification: u32,
    _: WPARAM,
    _: LPARAM,
    _: isize,
) -> HRESULT {
    if notification == TDN_CREATED.cast_unsigned() {
        // SAFETY: Windows passed the handle of the new dialog.
        unsafe { SetForegroundWindow(dialog) };
    }
    S_OK
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
