//! Shared, bounded WebView2 lifecycle for hidden Windows readers and media jobs.
use crate::localization::tr;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use webview2_com::{
    CoTaskMemPWSTR, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, DownloadStartingEventHandler,
    Microsoft::Web::WebView2::Win32::*, NewWindowRequestedEventHandler,
    PermissionRequestedEventHandler,
};
use webview2_windows::{
    Win32::{
        Foundation::{HWND, RECT},
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
        UI::WindowsAndMessaging::*,
    },
    core::{HSTRING, Interface, PWSTR, w},
};

pub(crate) fn pump<T>(
    rx: &mpsc::Receiver<T>,
    cancel: &AtomicBool,
    end: Instant,
    timeout: &str,
) -> Result<T, String> {
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(tr("已停止加载").into());
        }
        if Instant::now() >= end {
            return Err(timeout.into());
        }
        match rx.try_recv() {
            Ok(value) => return Ok(value),
            Err(mpsc::TryRecvError::Disconnected) => return Err(tr("网页嗅探任务意外结束").into()),
            Err(_) => {}
        }
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}
struct Window(HWND);
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}
struct Controller(ICoreWebView2Controller);
impl Drop for Controller {
    fn drop(&mut self) {
        unsafe {
            let _ = self.0.Close();
        }
    }
}
pub(crate) fn get_string(
    work: impl FnOnce(*mut PWSTR) -> webview2_windows::core::Result<()>,
) -> webview2_windows::core::Result<String> {
    let mut ptr = PWSTR::null();
    let result = work(&mut ptr);
    let owned = CoTaskMemPWSTR::from(ptr);
    result?;
    Ok(owned.to_string())
}

// The controller and window must be closed before CoUninitialize.
pub(crate) struct Host {
    pub web: ICoreWebView2,
    pub env: ICoreWebView2Environment,
    _controller: Controller,
    _window: Window,
    _apartment: Apartment,
}

pub(crate) fn open(
    profile_name: &str,
    cancel: &AtomicBool,
    end: Instant,
    timeout: &str,
) -> Result<Host, String> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|_| tr("无法初始化 WebView2").to_owned())?;
    }
    let _apartment = Apartment;
    unsafe {
        let win = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("STATIC"),
            w!(""),
            WS_POPUP,
            0,
            0,
            800,
            450,
            None,
            None,
            None,
            None,
        )
        .map_err(|_| tr("无法创建网页嗅探窗口").to_owned())?;
        let _window = Window(win);
        let profile = crate::last_open_dir_config_path()
            .ok_or_else(|| tr("无法初始化 WebView2").to_owned())?
            .with_file_name(profile_name);
        let (tx, rx) = mpsc::channel();
        let handler =
            CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |status, env| {
                let _ = tx.send(status.and_then(|_| {
                    env.ok_or_else(|| {
                        webview2_windows::core::Error::from_hresult(
                            webview2_windows::core::HRESULT(0x80004005u32 as i32),
                        )
                    })
                }));
                Ok(())
            }));
        CreateCoreWebView2EnvironmentWithOptions(
            None,
            &HSTRING::from(profile.to_string_lossy().as_ref()),
            None,
            &handler,
        )
        .map_err(|_| tr("WebView2 不可用，请安装 Microsoft Edge WebView2 Runtime").to_owned())?;
        let env = pump(&rx, cancel, end, timeout)?.map_err(|_| {
            tr("WebView2 不可用，请安装 Microsoft Edge WebView2 Runtime").to_owned()
        })?;
        let (tx, rx) = mpsc::channel();
        let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
            move |status, controller| {
                let result = status.and_then(|_| {
                    controller.ok_or_else(|| {
                        webview2_windows::core::Error::from_hresult(
                            webview2_windows::core::HRESULT(0x80004005u32 as i32),
                        )
                    })
                });
                if let Err(mpsc::SendError(Ok(controller))) = tx.send(result) {
                    let _ = controller.Close();
                }
                Ok(())
            },
        ));
        env.CreateCoreWebView2Controller(win, &handler)
            .map_err(|_| tr("无法初始化 WebView2").to_owned())?;
        let controller =
            pump(&rx, cancel, end, timeout)?.map_err(|_| tr("无法初始化 WebView2").to_owned())?;
        let _controller = Controller(controller.clone());
        let setup = (|| -> webview2_windows::core::Result<_> {
            controller.SetBounds(RECT {
                left: 0,
                top: 0,
                right: 800,
                bottom: 450,
            })?;
            controller.SetIsVisible(true)?;
            let web = controller.CoreWebView2()?;
            if let Ok(web8) = web.cast::<ICoreWebView2_8>() {
                let _ = web8.SetIsMuted(true);
            }
            let settings = web.Settings()?;
            settings.SetAreDevToolsEnabled(false)?;
            settings.SetAreDefaultContextMenusEnabled(false)?;
            let mut token = 0;
            web.add_NewWindowRequested(
                &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
                    if let Some(args) = args {
                        args.SetHandled(true)?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            web.add_PermissionRequested(
                &PermissionRequestedEventHandler::create(Box::new(|_, args| {
                    if let Some(args) = args {
                        args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            if let Ok(web4) = web.cast::<ICoreWebView2_4>() {
                web4.add_DownloadStarting(
                    &DownloadStartingEventHandler::create(Box::new(|_, args| {
                        if let Some(args) = args {
                            args.SetCancel(true)?;
                        }
                        Ok(())
                    })),
                    &mut token,
                )?;
            }
            Ok(web)
        })()
        .map_err(|error| format!("{} ({})", tr("无法初始化 WebView2"), error.code()))?;
        Ok(Host {
            web: setup,
            env,
            _controller,
            _window,
            _apartment,
        })
    }
}
