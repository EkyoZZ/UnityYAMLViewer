//! Register the boss binding only for the lifetime of the floating player.
use super::*;
#[cfg(windows)]
use std::sync::{Arc, Mutex, mpsc};

fn error_id() -> egui::Id {
    egui::Id::new("floating_media_hotkey_error")
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn global_boss_routes_without_focus_and_capture_suspends_and_drop_unregisters() {
        let ctx = egui::Context::default();
        let binding = WindowSettings::default().boss_hotkey;
        let (commands, command_rx) = mpsc::channel();
        let (event_tx, events) = mpsc::channel();
        let service = Arc::new(Service {
            commands,
            events: Mutex::new(events),
            requested: Mutex::new(Some(binding)),
        });
        ctx.data_mut(|data| data.insert_temp(service_id(), service));
        event_tx.send(Event::Toggle(binding)).unwrap();
        assert!(
            poll(&ctx, binding, false),
            "A global event does not require a focused viewport"
        );
        event_tx.send(Event::Toggle(binding)).unwrap();
        assert!(
            !poll(&ctx, binding, true),
            "Capturing a replacement must not close the player"
        );
        assert!(matches!(command_rx.try_recv().unwrap(), Command::Set(None)));
        event_tx
            .send(Event::Applied(Some("occupied".into())))
            .unwrap();
        assert!(!poll(&ctx, binding, true));
        assert_eq!(
            ctx.data(|data| data.get_temp::<String>(error_id()))
                .as_deref(),
            Some("occupied")
        );
        stop(&ctx);
        assert!(matches!(command_rx.try_recv().unwrap(), Command::Exit));
        assert!(
            ctx.data(|data| data.get_temp::<String>(error_id()))
                .is_none()
        );
    }
}
fn service_id() -> egui::Id {
    egui::Id::new("floating_media_hotkey_service")
}

pub(super) fn stop(ctx: &egui::Context) {
    #[cfg(windows)]
    ctx.data_mut(|data| {
        data.remove::<Arc<Service>>(service_id());
    });
    set_capture(ctx, false);
    ctx.data_mut(|data| {
        data.remove::<String>(error_id());
    });
}

#[cfg(windows)]
enum Event {
    Toggle(Hotkey),
    Applied(Option<String>),
}
#[cfg(windows)]
enum Command {
    Set(Option<Hotkey>),
    Exit,
}
#[cfg(windows)]
struct Service {
    commands: mpsc::Sender<Command>,
    events: Mutex<mpsc::Receiver<Event>>,
    requested: Mutex<Option<Hotkey>>,
}
#[cfg(windows)]
impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Exit);
    }
}

#[cfg(windows)]
pub(super) fn poll(ctx: &egui::Context, binding: Hotkey, suspended: bool) -> bool {
    let requested = (!suspended).then_some(binding);
    let existing = ctx.data(|data| data.get_temp::<Arc<Service>>(service_id()));
    let service = existing.unwrap_or_else(|| {
        let (commands, rx) = mpsc::channel();
        let (tx, events) = mpsc::channel();
        let context = ctx.clone();
        std::thread::spawn(move || native::run(rx, tx, context, requested));
        let service = Arc::new(Service {
            commands,
            events: Mutex::new(events),
            requested: Mutex::new(requested),
        });
        ctx.data_mut(|data| data.insert_temp(service_id(), service.clone()));
        service
    });
    let mut previous = service.requested.lock().unwrap();
    if *previous != requested {
        *previous = requested;
        let _ = service.commands.send(Command::Set(requested));
    }
    drop(previous);
    let mut toggle = false;
    let receiver = service.events.lock().unwrap();
    while let Ok(event) = receiver.try_recv() {
        match event {
            Event::Toggle(key) => toggle |= requested == Some(key),
            Event::Applied(error) => ctx.data_mut(|data| {
                data.remove::<String>(error_id());
                if let Some(error) = error {
                    data.insert_temp(error_id(), error);
                }
            }),
        }
    }
    toggle
}

#[cfg(not(windows))]
pub(super) fn poll(ctx: &egui::Context, binding: Hotkey, suspended: bool) -> bool {
    if suspended || !is_window(ctx) || !ctx.input(|i| i.viewport().focused.unwrap_or(false)) {
        return false;
    }
    let name = if (0x70..=0x87).contains(&binding.key) {
        format!("F{}", binding.key - 0x70 + 1)
    } else {
        char::from_u32(binding.key).unwrap_or('?').to_string()
    };
    let Some(key) = egui::Key::from_name(&name) else {
        return false;
    };
    let mut modifiers = egui::Modifiers::NONE;
    modifiers.ctrl = binding.modifiers & 2 != 0;
    modifiers.alt = binding.modifiers & 1 != 0;
    modifiers.shift = binding.modifiers & 4 != 0;
    ctx.input_mut(|input| input.consume_key(modifiers, key))
}

#[cfg(windows)]
mod native {
    use super::*;
    use std::{ffi::c_void, time::Duration};
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    struct Message {
        hwnd: *mut c_void,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        point: Point,
        private: u32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterHotKey(window: *mut c_void, id: i32, modifiers: u32, key: u32) -> i32;
        fn UnregisterHotKey(window: *mut c_void, id: i32) -> i32;
        fn PeekMessageW(
            message: *mut Message,
            window: *mut c_void,
            first: u32,
            last: u32,
            remove: u32,
        ) -> i32;
    }
    struct Registration;
    impl Drop for Registration {
        fn drop(&mut self) {
            unsafe {
                UnregisterHotKey(std::ptr::null_mut(), 1);
            }
        }
    }
    fn apply(binding: Option<Hotkey>, events: &mpsc::Sender<Event>, ctx: &egui::Context) -> bool {
        unsafe {
            UnregisterHotKey(std::ptr::null_mut(), 1);
        }
        // Discard messages for the old binding before installing a new one.
        unsafe {
            let mut message: Message = std::mem::zeroed();
            while PeekMessageW(&mut message, std::ptr::null_mut(), 0x312, 0x312, 1) != 0 {}
        }
        let error = binding.and_then(|binding| {
            if !valid_close_hotkey(binding) {
                return Some(
                    crate::localization::tr(
                        "请选择有效组合键；字母和数字需要 Ctrl 或 Alt，F12 不可使用。",
                    )
                    .to_owned(),
                );
            }
            if unsafe {
                RegisterHotKey(
                    std::ptr::null_mut(),
                    1,
                    binding.modifiers | 0x4000,
                    binding.key,
                )
            } != 0
            {
                None
            } else {
                Some(format!(
                    "{}: {} ({})",
                    crate::localization::tr("快捷键注册失败，可能已被系统或其他程序占用。"),
                    binding.label(),
                    std::io::Error::last_os_error()
                ))
            }
        });
        let registered = binding.is_some() && error.is_none();
        let _ = events.send(Event::Applied(error));
        ctx.request_repaint_of(egui::ViewportId::ROOT);
        ctx.request_repaint_of(viewport());
        registered
    }
    pub(super) fn run(
        commands: mpsc::Receiver<Command>,
        events: mpsc::Sender<Event>,
        ctx: egui::Context,
        mut binding: Option<Hotkey>,
    ) {
        let _guard = Registration;
        let mut registered = apply(binding, &events, &ctx);
        loop {
            match commands.recv_timeout(Duration::from_millis(16)) {
                Ok(Command::Set(next)) => {
                    binding = next;
                    registered = apply(binding, &events, &ctx);
                }
                Ok(Command::Exit) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => (),
            }
            unsafe {
                let mut message: Message = std::mem::zeroed();
                while PeekMessageW(&mut message, std::ptr::null_mut(), 0x312, 0x312, 1) != 0 {
                    if registered
                        && message.wparam == 1
                        && let Some(binding) = binding
                    {
                        let _ = events.send(Event::Toggle(binding));
                        ctx.request_repaint_of(egui::ViewportId::ROOT);
                        ctx.request_repaint_of(viewport());
                    }
                }
            }
        }
    }
}
