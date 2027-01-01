//! The window of the panel, which opens above the tray icon.
//!
//! It exists only while the panel is open. Clicking anywhere else closes it,
//! because the window then stops being the active one.

use std::cell::{Cell, RefCell, RefMut};
use std::io;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_CLOAK, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DWMWINDOWATTRIBUTE,
    DwmExtendFrameIntoClientArea, DwmFlush, DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, InvalidateRect, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
    ScreenToClient, UpdateWindow,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Accessibility::NotifyWinEvent;
use windows_sys::Win32::UI::Controls::{MARGINS, WM_MOUSELEAVE};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, IsWindowEnabled, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_DOWN, VK_ESCAPE,
    VK_RETURN, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, CS_DROPSHADOW, CreateWindowExW, DefWindowProcW, DestroyWindow,
    EVENT_OBJECT_FOCUS, FindWindowW, GetCursorPos, GetLastActivePopup, GetWindowRect, HTCLIENT,
    IDC_ARROW, KillTimer, LoadCursorW, OBJID_CLIENT, RegisterClassW, SW_HIDE, SW_SHOWNOACTIVATE,
    SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SetForegroundWindow, SetTimer, SetWindowPos,
    SetWindowTextW, ShowWindow, WA_INACTIVE, WHEEL_DELTA, WM_ACTIVATE, WM_DPICHANGED, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCACTIVATE, WM_NCCALCSIZE,
    WM_NCHITTEST, WM_PAINT, WM_TIMER, WNDCLASSW, WS_BORDER, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP, WS_THICKFRAME,
};
use windows_sys::core::w;

use super::App;
use super::appearance;
use super::gdi::{self, Fonts};
use crate::drawing::panel::lines::fill_share;
use crate::drawing::panel::{self, Area, Attention, Entrance, Layout, Scale, Target};
use crate::drivers::Device;
use crate::pages::{Action, Line, Page, View};

const OPENING: Duration = Duration::from_millis(170);
/// How far the panel slides while it opens, in units of 1/96 inch. More than
/// its distance from the taskbar would cover the icon.
const SLIDE: i32 = 12;

/// Runs while something in the panel moves.
const FRAME_TIMER: usize = 1;
const FRAME_MILLISECONDS: u32 = 10;
/// How long a bar takes to its new length.
const FILLING: Duration = Duration::from_millis(300);
const SCROLLING: Duration = Duration::from_millis(150);
const TURNING: Duration = Duration::from_millis(170);

/// The open panel. It keeps its size, because Windows shows a window that grows
/// white until it has painted.
pub(super) struct Panel {
    window: HWND,
    scale: Scale,
    area: Area,
    fonts: Fonts,
    content: RefCell<Content>,
    attention: Cell<Attention>,
    /// Where the mouse button went down, and what it would have done there.
    pressed: Cell<Option<(Target, Option<Action>)>>,
}

struct Content {
    view: View,
    page: Page,
    /// The pages that the back button goes to. The last one comes first.
    before: Vec<Before>,
    /// One for each entry, even if it has no bar.
    bars: Vec<Glide>,
    scroll: Glide,
    /// How much of the way the page is from its place, when it opens.
    entrance: Glide,
}

/// A page to go back to.
struct Before {
    view: View,
    /// How far it was scrolled.
    scroll: f32,
    /// The devices in the order that it showed them.
    shown: Vec<&'static Device>,
}

impl Content {
    fn is_moving(&self) -> bool {
        self.scroll.is_moving()
            || self.entrance.is_moving()
            || self.bars.iter().any(|bar| bar.is_moving())
    }

    /// What a screen reader says when a target gets the focus.
    fn spoken(&self, target: Target) -> String {
        match target {
            Target::Back => "Back".to_owned(),
            Target::Info => "About Tray Battery".to_owned(),
            Target::Gear => "Settings".to_owned(),
            Target::Entry(index) => {
                let entry = self.page.entries.get(index);
                entry.map_or_else(String::new, |entry| entry.line.spoken())
            }
        }
    }
}

/// A number on its way to a new value.
#[derive(Clone, Copy)]
struct Glide {
    from: f32,
    to: f32,
    started: Instant,
    duration: Duration,
}

impl Glide {
    fn still(at: f32) -> Self {
        Self {
            from: at,
            to: at,
            started: Instant::now(),
            duration: Duration::ZERO,
        }
    }

    fn is_moving(self) -> bool {
        self.started.elapsed() < self.duration
    }

    fn now(self) -> f32 {
        if self.is_moving() {
            self.from + (self.to - self.from) * progress(self.started, self.duration)
        } else {
            self.to
        }
    }

    /// Goes there at once if the user does not want animations.
    fn toward(self, to: f32, duration: Duration) -> Self {
        if (self.to - to).abs() <= f32::EPSILON {
            return self;
        }
        if !appearance::animations_are_on() {
            return Self::still(to);
        }
        Self {
            from: self.now(),
            to,
            started: Instant::now(),
            duration,
        }
    }
}

/// How far a movement is, from 0 to 1. It slows down toward the end.
fn progress(started: Instant, duration: Duration) -> f32 {
    let share = started.elapsed().as_secs_f32() / duration.as_secs_f32();
    1.0 - (1.0 - share.min(1.0)).powi(3)
}

impl Panel {
    /// Creates the window without showing it. `readings` is the first page, and
    /// `other` is one to open right away. With `has_focus`, the first entry is
    /// ready for the Enter key.
    pub(super) fn new(
        icon: Area,
        readings: Page,
        other: Option<(View, Page)>,
        has_focus: bool,
    ) -> io::Result<Self> {
        let (screen, scale) = display(icon);
        let area = panel::place(&readings, scale, icon, screen);
        let (before, view, page) = match other {
            Some((view, page)) => {
                let before = Before {
                    view: View::Readings,
                    scroll: 0.0,
                    shown: readings.shown(),
                };
                (vec![before], view, page)
            }
            None => (Vec::new(), View::Readings, readings),
        };
        let panel = Self {
            window: create_window(area)?,
            scale,
            area,
            fonts: Fonts::new(|units| scale.pixels(units)),
            content: RefCell::new(Content {
                view,
                before,
                bars: bars(&page),
                page,
                scroll: Glide::still(0.0),
                entrance: Glide::still(0.0),
            }),
            attention: Cell::default(),
            pressed: Cell::default(),
        };
        if has_focus {
            panel.focus(panel.first_target());
        }
        panel.introduce();
        Ok(panel)
    }

    pub(super) fn view(&self) -> View {
        self.content.borrow().view
    }

    /// The page that the back button goes to, and the devices in the order that
    /// it showed them.
    pub(super) fn before(&self) -> Option<(View, Vec<&'static Device>)> {
        let content = self.content.borrow();
        let before = content.before.last()?;
        Some((before.view, before.shown.clone()))
    }

    /// The devices in the order that the panel shows them.
    pub(super) fn devices(&self) -> Vec<&'static Device> {
        self.content.borrow().page.shown()
    }

    /// Opens another page, which comes in from the right.
    pub(super) fn open(&self, view: View, page: Page) {
        let mut content = self.content.borrow_mut();
        let current = Before {
            view: content.view,
            scroll: content.scroll.to,
            shown: content.page.shown(),
        };
        content.before.push(current);
        content.view = view;
        self.turn_to(content, page, 0.0, 1.0);
        self.arrive(self.first_target());
    }

    /// Goes back to the page [`before`](Self::before), which comes in from the
    /// left.
    pub(super) fn go_back(&self, page: Page) {
        let mut content = self.content.borrow_mut();
        let Some(Before { view, scroll, .. }) = content.before.pop() else {
            return;
        };
        let left = std::mem::replace(&mut content.view, view);
        let opener = match left {
            View::Settings => Some(Target::Gear),
            View::About => Some(Target::Info),
            _ => page.opener(left).map(Target::Entry),
        };
        self.turn_to(content, page, scroll, -1.0);
        self.arrive(opener.or_else(|| self.first_target()));
    }

    fn turn_to(&self, mut content: RefMut<Content>, page: Page, scroll: f32, side: f32) {
        content.bars = bars(&page);
        content.page = page;
        content.scroll = Glide::still(scroll);
        self.limit_scroll(&mut content);
        content.entrance = Glide::still(side).toward(0.0, TURNING);
        drop(content);
        self.pressed.set(None);
    }

    /// Puts the focus on a target of a new page, if the user uses the keyboard.
    fn arrive(&self, target: Option<Target>) {
        if self.attention.get().focused.is_some() {
            self.focus(target);
        }
        self.introduce();
        self.follow_pointer();
        self.redraw();
    }

    /// The first thing on the page that is not the button that goes back.
    fn first_target(&self) -> Option<Target> {
        let content = self.content.borrow();
        let targets = self.layout(&content, 0.0).targets(&content.page);
        targets.into_iter().find(|target| *target != Target::Back)
    }

    fn layout(&self, content: &Content, scroll: f32) -> Layout {
        Layout::new(&content.page, self.scale, self.area, round(scroll))
    }

    /// Whether a dialog of the app is open in front of the panel.
    pub(super) fn is_blocked(&self) -> bool {
        // SAFETY: the window belongs to this thread.
        unsafe { IsWindowEnabled(self.window) == 0 }
    }

    /// The newest dialog in front of the panel, or the panel itself.
    pub(super) fn front(&self) -> HWND {
        // SAFETY: the window belongs to this thread.
        unsafe { GetLastActivePopup(self.window) }
    }

    /// Brings that dialog to the foreground.
    pub(super) fn show_dialog(&self) {
        // SAFETY: Windows checks the handle.
        unsafe { SetForegroundWindow(self.front()) };
    }

    /// Shows the newest content of the page, and moves the bars to their new
    /// length.
    pub(super) fn update(&self, page: Page) {
        let mut content = self.content.borrow_mut();
        let mut bars = bars(&page);
        let old = content.page.entries.iter().zip(&content.bars);
        for ((bar, entry), (old_entry, old_bar)) in bars.iter_mut().zip(&page.entries).zip(old) {
            if entry.action == old_entry.action {
                *bar = old_bar.toward(bar.to, FILLING);
            }
        }
        let attention = self.attention.get();
        let spoken = attention.focused.map(|target| content.spoken(target));
        // Lines can come and go above the one with the focus.
        let focused = attention.focused.map(|target| match target {
            Target::Entry(index) => Target::Entry(page.find(&content.page, index)),
            button => button,
        });
        self.attention.set(Attention {
            focused,
            ..attention
        });
        content.page = page;
        content.bars = bars;
        self.limit_scroll(&mut content);
        let news = focused
            .map(|target| content.spoken(target))
            .filter(|text| spoken.as_ref() != Some(text));
        drop(content);
        if let Some(text) = news {
            self.speak(&text);
        }
        if attention.hovered.is_some() {
            self.follow_pointer();
        }
        self.redraw();
    }

    /// Stays on the page after it got shorter.
    fn limit_scroll(&self, content: &mut Content) {
        let end = to_f32(self.layout(content, 0.0).scroll_end());
        if content.scroll.to > end {
            content.scroll = Glide::still(end);
        }
    }

    /// Shows the window and makes it the active one. It comes from the taskbar,
    /// and this returns when it has arrived.
    pub(super) fn show(&self) {
        let distance = if appearance::animations_are_on() {
            self.scale.pixels(SLIDE)
        } else {
            0
        };
        self.move_down_by(distance);
        // Windows does not paint a hidden window, and shows a new one white until
        // its first paint is on the screen. So the window stays cloaked until
        // the next frame, which has the paint in it.
        set_attribute(self.window, DWMWA_CLOAK, 1);
        // SAFETY: the window belongs to this thread.
        unsafe { ShowWindow(self.window, SW_SHOWNOACTIVATE) };
        // SAFETY: the same.
        unsafe { UpdateWindow(self.window) };
        // SAFETY: takes no arguments.
        unsafe { DwmFlush() };
        set_attribute(self.window, DWMWA_CLOAK, 0);
        // SAFETY: the window belongs to this thread.
        unsafe { SetForegroundWindow(self.window) };
        if distance > 0 {
            animate(OPENING, |progress| {
                self.move_down_by(share_of(distance, 1.0 - progress));
            });
        }
    }

    /// Hides the window. Dropping the panel then destroys it.
    pub(super) fn close(&self) {
        // SAFETY: the window belongs to this thread.
        unsafe { ShowWindow(self.window, SW_HIDE) };
    }

    fn move_down_by(&self, distance: i32) {
        // SAFETY: the window belongs to this thread.
        unsafe {
            SetWindowPos(
                self.window,
                null_mut(),
                self.area.left,
                self.area.top + distance,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOSIZE,
            )
        };
    }

    /// Draws the panel again, and goes on with that while something moves.
    fn redraw(&self) {
        if self.content.borrow().is_moving() {
            // SAFETY: the window belongs to this thread.
            unsafe { SetTimer(self.window, FRAME_TIMER, FRAME_MILLISECONDS, None) };
        }
        // SAFETY: the window belongs to this thread. Null means all of it.
        unsafe { InvalidateRect(self.window, null(), 0) };
    }

    /// Handles a message of the window. Returns whether that was all.
    fn handle(&self, app: &App, message: u32, wparam: WPARAM, lparam: LPARAM) -> bool {
        match message {
            WM_PAINT => self.paint(),
            WM_ACTIVATE if low_word(wparam) == WA_INACTIVE => app.leave_panel(),
            WM_KEYDOWN => return self.press_key(app, wparam, lparam),
            WM_MOUSEMOVE => {
                self.hover(self.target_at(to_point(lparam)));
                self.wait_for_mouse_to_leave();
            }
            WM_MOUSELEAVE => self.hover(None),
            WM_MOUSEWHEEL => self.scroll(wparam),
            WM_LBUTTONDOWN => self.pressed.set(self.pressed_at(to_point(lparam))),
            WM_LBUTTONUP => {
                let released = self.pressed_at(to_point(lparam));
                if let Some((target, _)) = released
                    && self.pressed.take() == released
                {
                    self.activate(app, target);
                }
            }
            WM_TIMER if wparam == FRAME_TIMER => self.move_on(),
            // The measurements are wrong now. The next click gets them right.
            WM_DPICHANGED if !self.is_blocked() => app.close_panel(),
            _ => return false,
        }
        true
    }

    fn press_key(&self, app: &App, key: WPARAM, details: LPARAM) -> bool {
        /// The key was already down, so Windows repeats it.
        const IS_REPEATED: LPARAM = 1 << 30;
        // SAFETY: takes only a number.
        let has_shift = unsafe { GetKeyState(VK_SHIFT.into()) } < 0;
        match u16::try_from(key) {
            Ok(VK_ESCAPE) => app.go_back(),
            Ok(VK_TAB) if has_shift => self.move_focus(-1),
            Ok(VK_UP) => self.move_focus(-1),
            Ok(VK_TAB | VK_DOWN) => self.move_focus(1),
            // A line can get another action while the key is down.
            Ok(VK_RETURN | VK_SPACE) if details & IS_REPEATED != 0 => {}
            Ok(VK_RETURN | VK_SPACE) => match self.attention.get().focused {
                Some(target) => self.activate(app, target),
                None => self.move_focus(1),
            },
            _ => return false,
        }
        true
    }

    fn activate(&self, app: &App, target: Target) {
        if target == Target::Back {
            app.go_back();
        } else if let Some(action) = self.action(target) {
            app.run(action);
        }
    }

    fn action(&self, target: Target) -> Option<Action> {
        match target {
            Target::Back => None,
            Target::Info => Some(Action::Open(View::About)),
            Target::Gear => Some(Action::Open(View::Settings)),
            Target::Entry(index) => self.content.borrow().page.entries.get(index)?.action,
        }
    }

    fn pressed_at(&self, point: POINT) -> Option<(Target, Option<Action>)> {
        let target = self.target_at(point)?;
        Some((target, self.action(target)))
    }

    /// Goes to the next target, or to the one before with a `step` of -1. After
    /// the last one comes the first.
    fn move_focus(&self, step: isize) {
        let content = self.content.borrow();
        let targets = self.layout(&content, 0.0).targets(&content.page);
        let current = self
            .attention
            .get()
            .focused
            .and_then(|focused| targets.iter().position(|target| *target == focused));
        let last = targets.len().saturating_sub(1);
        let next = match (current, step) {
            (Some(current), _) => current.checked_add_signed(step).unwrap_or(last),
            (None, ..0) => last,
            (None, _) => 0,
        };
        let Some(target) = targets.get(next).or(targets.first()).copied() else {
            return;
        };
        let text = content.spoken(target);
        drop(content);
        self.focus(Some(target));
        self.speak(&text);
        self.redraw();
    }

    /// Marks a target as the one for the Enter key, and scrolls to it.
    fn focus(&self, target: Option<Target>) {
        let attention = self.attention.get();
        self.attention.set(Attention {
            focused: target,
            ..attention
        });
        if let Some(target) = target {
            let mut content = self.content.borrow_mut();
            let layout = self.layout(&content, content.scroll.to);
            let scroll = to_f32(layout.scroll_to(target));
            content.scroll = content.scroll.toward(scroll, SCROLLING);
        }
    }

    /// Says which page this is, and what has the focus. The first page reads
    /// out all of its lines anyway.
    fn introduce(&self) {
        let content = self.content.borrow();
        let mut text = content.page.spoken();
        if content.page.title.is_some()
            && let Some(target) = self.attention.get().focused
        {
            text.extend([". ", &content.spoken(target)]);
        }
        drop(content);
        self.speak(&text);
    }

    /// Moves a page that is too long.
    fn scroll(&self, wparam: WPARAM) {
        let turned = f32::from(high_word(wparam)) / to_f32(WHEEL_DELTA.cast_signed());
        let distance = turned * to_f32(self.scale.wheel_step());
        let mut content = self.content.borrow_mut();
        let end = to_f32(self.layout(&content, 0.0).scroll_end());
        let to = (content.scroll.to - distance).clamp(0.0, end);
        content.scroll = content.scroll.toward(to, SCROLLING);
        drop(content);
        self.redraw();
    }

    /// Makes a text the title of the window, which screen readers read.
    fn speak(&self, text: &str) {
        let title: Vec<u16> = text.encode_utf16().chain([0]).collect();
        // SAFETY: the title ends with NUL. Windows copies it.
        unsafe { SetWindowTextW(self.window, title.as_ptr()) };
        // SAFETY: takes only the window and numbers.
        unsafe {
            NotifyWinEvent(
                EVENT_OBJECT_FOCUS,
                self.window,
                OBJID_CLIENT,
                CHILDID_SELF.cast_signed(),
            );
        };
    }

    fn paint(&self) {
        let content = self.content.borrow();
        let shares: Vec<f32> = content.bars.iter().map(|bar| bar.now()).collect();
        let away = content.entrance.now();
        let items = self.layout(&content, content.scroll.now()).draw(
            &content.page,
            &shares,
            self.attention.get(),
            &appearance::palette(),
            Entrance {
                shift: round(away * to_f32(self.scale.pixels(SLIDE))),
                share: 1.0 - away.abs(),
            },
        );
        gdi::paint(self.window, self.area, &self.fonts, &items);
    }

    /// Draws the next step of a movement.
    fn move_on(&self) {
        if !self.content.borrow().is_moving() {
            // SAFETY: the window belongs to this thread.
            unsafe { KillTimer(self.window, FRAME_TIMER) };
        }
        self.follow_pointer();
        self.redraw();
    }

    /// Finds out what is under the pointer after something moved there.
    fn follow_pointer(&self) {
        let mut pointer = POINT::default();
        // SAFETY: `pointer` is writable.
        unsafe { GetCursorPos(&raw mut pointer) };
        // SAFETY: the window belongs to this thread, and `pointer` is writable.
        unsafe { ScreenToClient(self.window, &raw mut pointer) };
        self.hover(self.target_at(pointer));
    }

    fn hover(&self, target: Option<Target>) {
        let attention = self.attention.get();
        if attention.hovered != target {
            self.attention.set(Attention {
                hovered: target,
                ..attention
            });
            self.redraw();
        }
    }

    fn target_at(&self, point: POINT) -> Option<Target> {
        let content = self.content.borrow();
        self.layout(&content, content.scroll.now())
            .target_at(&content.page, point.x, point.y)
    }

    /// Windows sends `WM_MOUSELEAVE` only once for each request.
    fn wait_for_mouse_to_leave(&self) {
        let mut request = TRACKMOUSEEVENT {
            cbSize: u32::try_from(size_of::<TRACKMOUSEEVENT>()).expect("a small structure"),
            dwFlags: TME_LEAVE,
            hwndTrack: self.window,
            dwHoverTime: 0,
        };
        // SAFETY: `request` has its size set, and the window belongs to this
        // thread.
        unsafe { TrackMouseEvent(&raw mut request) };
    }
}

/// A bar for each entry, which does not move.
fn bars(page: &Page) -> Vec<Glide> {
    page.entries
        .iter()
        .map(|entry| {
            Glide::still(match &entry.line {
                Line::Reading(row) => fill_share(row),
                _ => 0.0,
            })
        })
        .collect()
}

impl Drop for Panel {
    fn drop(&mut self) {
        // SAFETY: the window belongs to this thread.
        unsafe { DestroyWindow(self.window) };
    }
}

/// The space on the screen with the icon, and its scale.
fn display(icon: Area) -> (Area, Scale) {
    let center = POINT {
        x: icon.left + icon.width / 2,
        y: icon.top + icon.height / 2,
    };
    // SAFETY: takes only numbers, and always returns a monitor.
    let monitor = unsafe { MonitorFromPoint(center, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: u32::try_from(size_of::<MONITORINFO>()).expect("a small structure"),
        ..MONITORINFO::default()
    };
    // SAFETY: `info` is writable and has its size set.
    unsafe { GetMonitorInfoW(monitor, &raw mut info) };
    let (mut dpi, mut same) = (96, 96);
    // SAFETY: both numbers are writable.
    unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &raw mut dpi, &raw mut same) };

    let mut taskbar = RECT::default();
    // SAFETY: the class name is a static string that ends with NUL.
    let window = unsafe { FindWindowW(w!("Shell_TrayWnd"), null()) };
    // SAFETY: Windows checks the handle, and `taskbar` is writable.
    unsafe { GetWindowRect(window, &raw mut taskbar) };
    let screen = to_area(info.rcWork).without_taskbar(to_area(taskbar));
    let dpi = i32::try_from(dpi).unwrap_or(96);
    (screen, Scale { dpi })
}

fn create_window(area: Area) -> io::Result<HWND> {
    let is_windows_11 = appearance::is_windows_11();
    // SAFETY: null means that the cursor belongs to Windows.
    let cursor = unsafe { LoadCursorW(null_mut(), IDC_ARROW) };
    let class = WNDCLASSW {
        // SAFETY: null asks for the running executable.
        hInstance: unsafe { GetModuleHandleW(null()) },
        lpszClassName: w!("TrayBatteryPanel"),
        lpfnWndProc: Some(window_procedure),
        hCursor: cursor,
        style: if is_windows_11 { 0 } else { CS_DROPSHADOW },
        ..WNDCLASSW::default()
    };
    // This fails when the class exists, which is every time but the first.
    // SAFETY: the class name and the procedure exist as long as the process.
    unsafe { RegisterClassW(&raw const class) };
    // Windows 11 rounds the corners only of a window with a frame, and gives it
    // a shadow. The window procedure then lets the content cover the frame.
    let frame = if is_windows_11 {
        WS_THICKFRAME
    } else {
        WS_BORDER
    };
    // SAFETY: the class was registered above.
    let window = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class.lpszClassName,
            null(),
            WS_POPUP | frame,
            area.left,
            area.top,
            area.width,
            area.height,
            null_mut(),
            null_mut(),
            class.hInstance,
            null(),
        )
    };
    if window.is_null() {
        return Err(io::Error::last_os_error());
    }
    if is_windows_11 {
        // With one line of the frame left, the window keeps its shadow.
        let margins = MARGINS {
            cyBottomHeight: 1,
            ..MARGINS::default()
        };
        // SAFETY: the window was created above.
        unsafe { DwmExtendFrameIntoClientArea(window, &raw const margins) };
    }
    // Windows 10 does not know this attribute and ignores it.
    set_attribute(window, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND);
    Ok(window)
}

fn set_attribute(window: HWND, attribute: DWMWINDOWATTRIBUTE, value: i32) {
    // SAFETY: Windows checks the window, and reads one number.
    unsafe {
        DwmSetWindowAttribute(
            window,
            attribute.cast_unsigned(),
            (&raw const value).cast(),
            u32::try_from(size_of_val(&value)).expect("a small number"),
        )
    };
}

/// Calls `step` once for each frame of the display, with the progress from 0
/// to 1.
fn animate(duration: Duration, mut step: impl FnMut(f32)) {
    let started = Instant::now();
    while started.elapsed() < duration {
        step(progress(started, duration));
        // SAFETY: takes no arguments. It waits for the next frame.
        if unsafe { DwmFlush() } < 0 {
            break;
        }
    }
    step(1.0);
}

fn share_of(whole: i32, share: f32) -> i32 {
    round(to_f32(whole) * share)
}

#[expect(clippy::cast_possible_truncation, reason = "a page is short")]
fn round(pixels: f32) -> i32 {
    pixels.round() as i32
}

#[expect(clippy::cast_precision_loss, reason = "a page is short")]
fn to_f32(pixels: i32) -> f32 {
    pixels as f32
}

fn low_word(wparam: WPARAM) -> u32 {
    u32::try_from(wparam & 0xffff).unwrap_or(0)
}

fn high_word(wparam: WPARAM) -> i16 {
    let bytes = wparam.to_le_bytes();
    i16::from_le_bytes([bytes[2], bytes[3]])
}

/// Mouse messages have a signed position in each half of a number.
pub(super) fn to_point(packed: LPARAM) -> POINT {
    let bytes = packed.to_le_bytes();
    POINT {
        x: i16::from_le_bytes([bytes[0], bytes[1]]).into(),
        y: i16::from_le_bytes([bytes[2], bytes[3]]).into(),
    }
}

pub(super) fn to_area(rect: RECT) -> Area {
    Area {
        left: rect.left,
        top: rect.top,
        width: rect.right - rect.left,
        height: rect.bottom - rect.top,
    }
}

unsafe extern "system" fn window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    mut lparam: LPARAM,
) -> LRESULT {
    match message {
        // The answer 0 makes the content as large as the window.
        WM_NCCALCSIZE if appearance::is_windows_11() => return 0,
        // Otherwise, the mouse could resize the panel at its edges.
        WM_NCHITTEST => return HTCLIENT.cast_signed().try_into().unwrap_or(0),
        // Windows would draw the old frame over the content. This number tells
        // it not to.
        WM_NCACTIVATE => lparam = -1,
        _ => {}
    }
    if let Some(app) = super::app()
        && let Some(panel) = app.panel()
        && panel.window == window
        && panel.handle(&app, message, wparam, lparam)
    {
        return 0;
    }
    // SAFETY: passes on the arguments that Windows gave.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}
