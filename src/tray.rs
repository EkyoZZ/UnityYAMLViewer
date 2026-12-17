//! Only the root HWND is subclassed. Programmatic egui Close events (including
//! the continuation after a save prompt) never pass through WM_CLOSE.
use crate::localization::tr;
use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::cell::{Cell, RefCell};
use windows_sys::Win32::{
    Foundation::HWND,
    System::LibraryLoader::GetModuleHandleW,
    UI::{Shell::*, WindowsAndMessaging::*},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Toggle,
    Previous,
    Next,
    Exit,
    Failed,
}

#[derive(Clone, Copy, Default)]
pub struct Controls {
    pub playing: bool,
    pub previous: bool,
    pub next: bool,
}

// The subclass and App::logic run on the same Windows event-loop thread.
// Never hold a borrow across a native call (popup menus pump messages).
thread_local! {
    static HIDDEN: Cell<bool> = const { Cell::new(false) };
    static CONTROLS: Cell<Option<Controls>> = const { Cell::new(None) };
    static WAKE: RefCell<Option<egui::Context>> = const { RefCell::new(None) };
    static ACTIONS: RefCell<Vec<Action>> = const { RefCell::new(Vec::new()) };
    static TASKBAR: Cell<u32> = const { Cell::new(0) };
}

const CALLBACK: u32 = WM_APP + 0x52a;
const ID: usize = 0x5956;

#[cfg(test)]
mod tests {
    #[test]
    fn closing_to_tray_is_opt_in() {
        assert!(!crate::AppSettings::default().close_to_tray);
    }

    #[test]
    fn music_actions_are_consumed_once_without_requesting_exit() {
        use super::*;
        let tray = Tray::default();
        dispatch(Action::Toggle);
        dispatch(Action::Next);
        assert_eq!(tray.actions(), [Action::Toggle, Action::Next]);
        assert!(tray.actions().is_empty());
        assert!(!tray.hidden());
    }
}

#[derive(Default)]
pub struct Tray {
    window: usize,
}

impl Tray {
    pub fn sync(&mut self, ctx: &egui::Context, frame: &eframe::Frame, enabled: bool) -> bool {
        if !enabled {
            self.restore();
            self.detach();
            return true;
        }
        if self.window != 0 {
            return true;
        }
        let Ok(handle) = frame.window_handle() else {
            return false;
        };
        let RawWindowHandle::Win32(window) = handle.as_raw() else {
            return false;
        };
        let hwnd = window.hwnd.get() as HWND;
        unsafe {
            TASKBAR.set(RegisterWindowMessageW(windows_sys::w!("TaskbarCreated")));
            if SetWindowSubclass(hwnd, Some(callback), ID, 0) == 0 {
                return false;
            }
        }
        WAKE.replace(Some(ctx.clone()));
        self.window = hwnd as usize;
        true
    }

    pub fn hidden(&self) -> bool {
        self.window != 0 && HIDDEN.get()
    }
    pub fn controls(&self, controls: Option<Controls>) {
        CONTROLS.set(controls);
    }
    pub fn actions(&self) -> Vec<Action> {
        ACTIONS.take()
    }
    pub fn restore(&self) {
        if self.hidden() {
            restore(self.window as HWND);
        }
    }
    fn detach(&mut self) {
        if self.window == 0 {
            return;
        }
        let hwnd = self.window as HWND;
        remove(hwnd);
        unsafe {
            RemoveWindowSubclass(hwnd, Some(callback), ID);
        }
        WAKE.take();
        CONTROLS.set(None);
        ACTIONS.take();
        self.window = 0;
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        self.detach();
    }
}

fn dispatch(action: Action) {
    ACTIONS.with_borrow_mut(|actions| actions.push(action));
    wake_root();
}

fn wake_root() {
    let wake = WAKE.with_borrow(Clone::clone);
    if let Some(ctx) = wake {
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
}

fn icon(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: ID as u32,
        ..Default::default()
    }
}

fn add(hwnd: HWND) -> bool {
    let mut data = icon(hwnd);
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = CALLBACK;
    // Resource 1 is the shared application icon embedded by build.rs.
    data.hIcon = unsafe { LoadIconW(GetModuleHandleW(std::ptr::null()), 1usize as _) };
    if data.hIcon.is_null() {
        return false;
    }
    for (unit, ch) in data
        .szTip
        .iter_mut()
        .zip("Unity YAML Viewer".encode_utf16())
    {
        *unit = ch;
    }
    unsafe { Shell_NotifyIconW(NIM_ADD, &data) != 0 || Shell_NotifyIconW(NIM_MODIFY, &data) != 0 }
}

fn remove(hwnd: HWND) {
    if HIDDEN.replace(false) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &icon(hwnd));
        }
    }
}

fn restore(hwnd: HWND) {
    unsafe {
        ShowWindow(
            hwnd,
            if IsIconic(hwnd) != 0 {
                SW_RESTORE
            } else {
                SW_SHOW
            },
        );
        SetForegroundWindow(hwnd);
    }
    remove(hwnd);
}

fn menu(hwnd: HWND) {
    let state = CONTROLS.get();
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            restore(hwnd);
            return;
        }
        let item = |id, label: &str, enabled| {
            let text: Vec<_> = tr(label).encode_utf16().chain([0]).collect();
            AppendMenuW(
                menu,
                if enabled { MF_STRING } else { MF_GRAYED },
                id,
                text.as_ptr(),
            );
        };
        item(1, "恢复窗口", true);
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        item(
            2,
            if state.is_some_and(|s| s.playing) {
                "暂停"
            } else {
                "播放"
            },
            state.is_some(),
        );
        item(3, "上一首", state.is_some_and(|s| s.previous));
        item(4, "下一首", state.is_some_and(|s| s.next));
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        item(5, "退出程序", true);
        let mut point = Default::default();
        GetCursorPos(&mut point);
        SetForegroundWindow(hwnd);
        let id = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            point.x,
            point.y,
            0,
            hwnd,
            std::ptr::null(),
        );
        DestroyMenu(menu);
        PostMessageW(hwnd, WM_NULL, 0, 0);
        match id {
            1 => restore(hwnd),
            2 => dispatch(Action::Toggle),
            3 => dispatch(Action::Previous),
            4 => dispatch(Action::Next),
            5 => {
                restore(hwnd);
                dispatch(Action::Exit);
            }
            _ => {}
        }
    }
}

unsafe extern "system" fn callback(
    hwnd: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
    match msg {
        WM_CLOSE => {
            if !HIDDEN.get() {
                if add(hwnd) {
                    HIDDEN.set(true);
                    unsafe {
                        ShowWindow(hwnd, SW_HIDE);
                    }
                    wake_root();
                } else {
                    dispatch(Action::Failed);
                }
            }
            return 0;
        }
        CALLBACK if w == ID => {
            match l as u32 {
                WM_LBUTTONDBLCLK => restore(hwnd),
                WM_RBUTTONUP => menu(hwnd),
                _ => {}
            }
            return 0;
        }
        WM_SHOWWINDOW if w != 0 => remove(hwnd),
        WM_NCDESTROY => {
            remove(hwnd);
            unsafe {
                RemoveWindowSubclass(hwnd, Some(callback), ID);
            }
        }
        _ if msg != 0 && msg == TASKBAR.get() && HIDDEN.get() => {
            if !add(hwnd) {
                restore(hwnd);
            }
        }
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, msg, w, l) }
}
