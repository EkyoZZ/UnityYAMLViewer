//! One bounded STA session per sniff. No browser UI or host-object bridge.
use super::*;
use webview2_com::{Microsoft::Web::WebView2::Win32::*,CreateCoreWebView2EnvironmentCompletedHandler,CreateCoreWebView2ControllerCompletedHandler,CoTaskMemPWSTR,NewWindowRequestedEventHandler,PermissionRequestedEventHandler,DownloadStartingEventHandler,WebResourceRequestedEventHandler,WebResourceResponseReceivedEventHandler,NavigationCompletedEventHandler,NavigationStartingEventHandler};
use webview2_windows::{core::{w,HSTRING,Interface,PWSTR},Win32::{Foundation::{HWND,RECT},System::Com::{CoInitializeEx,CoUninitialize,COINIT_APARTMENTTHREADED},UI::WindowsAndMessaging::*}};

fn pump<T>(rx:&mpsc::Receiver<T>,cancel:&AtomicBool,end:Instant)->Result<T,String>{
    loop {
        if cancel.load(Ordering::Relaxed){return Err(tr("已停止加载").into());}
        if Instant::now()>=end{return Err(tr("网页嗅探超时，未找到视频地址").into());}
        match rx.try_recv(){Ok(value)=>return Ok(value),Err(mpsc::TryRecvError::Disconnected)=>return Err(tr("网页嗅探任务意外结束").into()),Err(_)=>{}}
        unsafe {let mut msg=MSG::default();while PeekMessageW(&mut msg,None,0,0,PM_REMOVE).as_bool(){let _=TranslateMessage(&msg);DispatchMessageW(&msg);}}
        std::thread::sleep(Duration::from_millis(10));
    }
}
struct Apartment;
impl Drop for Apartment{fn drop(&mut self){unsafe{CoUninitialize();}}}
struct Window(HWND);
impl Drop for Window{fn drop(&mut self){unsafe{let _=DestroyWindow(self.0);}}}
struct Controller(ICoreWebView2Controller);
impl Drop for Controller{fn drop(&mut self){unsafe{let _=self.0.Close();}}}
fn get_string(work:impl FnOnce(*mut PWSTR)->webview2_windows::core::Result<()>)->webview2_windows::core::Result<String>{
    let mut ptr=PWSTR::null();let result=work(&mut ptr);let owned=CoTaskMemPWSTR::from(ptr);result?;Ok(owned.to_string())
}
unsafe fn capture(request:&ICoreWebView2WebResourceRequest,base:&serde_json::Map<String,Value>)->webview2_windows::core::Result<Value>{unsafe{
    let url=get_string(|out|request.Uri(out))?;
    let mut map=base.clone();let source=request.Headers()?;
    for name in ["User-Agent","Referer","Cookie","Origin","Authorization"] {
        if let Ok(value)=get_string(|out|source.GetHeader(&HSTRING::from(name),out)) {if !value.is_empty()&&valid_header(name,&value){merge_headers(&mut map,serde_json::Map::from_iter([(name.to_owned(),json!(value))]));}}
    }
    Ok(json!({"url":url,"header":map,"parse":0,"jx":0}))
}}
pub(super) fn sniff(url:&str,headers:&serde_json::Map<String,Value>,click:&str,cancel:&AtomicBool,timeout:Duration)->Result<Value,String>{
    // Browser COM objects and their callbacks stay on this calling worker thread.
    // Serialize sessions without blocking cancellation while waiting for a slot.
    static SLOT:std::sync::Mutex<()>=std::sync::Mutex::new(());
    let end=Instant::now()+timeout;
    let _slot=loop{if cancel.load(Ordering::Relaxed){return Err(tr("已停止加载").into());}if Instant::now()>=end{return Err(tr("网页嗅探超时，未找到视频地址").into());}if let Ok(slot)=SLOT.try_lock(){break slot;}std::thread::sleep(Duration::from_millis(20));};
    unsafe{CoInitializeEx(None,COINIT_APARTMENTTHREADED).ok().map_err(|_|tr("无法初始化 WebView2").to_owned())?;}
    let _apartment=Apartment;
    let result=unsafe{session(url,headers,click,cancel,end)};
    result
}
unsafe fn session(url:&str,headers:&serde_json::Map<String,Value>,click:&str,cancel:&AtomicBool,end:Instant)->Result<Value,String>{unsafe{
    let win=CreateWindowExW(WS_EX_TOOLWINDOW|WS_EX_NOACTIVATE,w!("STATIC"),w!(""),WS_POPUP,0,0,800,450,None,None,None,None).map_err(|_|tr("无法创建网页嗅探窗口").to_owned())?;
    let _window=Window(win);
    let profile=crate::last_open_dir_config_path().ok_or_else(||tr("无法初始化 WebView2").to_owned())?.with_file_name("webview2-video");
    let (tx,rx)=mpsc::channel();
    let handler=CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move|status,env|{let _=tx.send(status.and_then(|_|env.ok_or_else(||webview2_windows::core::Error::from_hresult(webview2_windows::core::HRESULT(0x80004005u32 as i32)))));Ok(())}));
    CreateCoreWebView2EnvironmentWithOptions(None,&HSTRING::from(profile.to_string_lossy().as_ref()),None,&handler).map_err(|_|tr("WebView2 不可用，请安装 Microsoft Edge WebView2 Runtime").to_owned())?;
    let env=pump(&rx,cancel,end)?.map_err(|_|tr("WebView2 不可用，请安装 Microsoft Edge WebView2 Runtime").to_owned())?;
    let (tx,rx)=mpsc::channel();
    let handler=CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move|status,controller|{
        let result=status.and_then(|_|controller.ok_or_else(||webview2_windows::core::Error::from_hresult(webview2_windows::core::HRESULT(0x80004005u32 as i32))));
        if let Err(mpsc::SendError(Ok(controller)))=tx.send(result){let _=controller.Close();}Ok(())
    }));
    env.CreateCoreWebView2Controller(win,&handler).map_err(|_|tr("无法初始化 WebView2").to_owned())?;
    let controller=pump(&rx,cancel,end)?.map_err(|_|tr("无法初始化 WebView2").to_owned())?;
    let _controller=Controller(controller.clone());
    let setup=(||->webview2_windows::core::Result<_>{
        controller.SetBounds(RECT{left:0,top:0,right:800,bottom:450})?;controller.SetIsVisible(true)?;
        let web=controller.CoreWebView2()?;
        if let Ok(web8)=web.cast::<ICoreWebView2_8>() {let _=web8.SetIsMuted(true);}
        let settings=web.Settings()?;settings.SetAreDevToolsEnabled(false)?;settings.SetAreDefaultContextMenusEnabled(false)?;
        if let Some(ua)=headers.iter().find(|(name,_)|name.eq_ignore_ascii_case("User-Agent")).and_then(|(_,value)|value.as_str()) {settings.cast::<ICoreWebView2Settings2>()?.SetUserAgent(&HSTRING::from(ua))?;}
        let mut token=0;
        web.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(|_,args|{if let Some(args)=args{let url=get_string(|out|args.Uri(out))?;if !http(&url)&&url!="about:blank"{args.SetCancel(true)?;}}Ok(())})),&mut token)?;
        web.add_NewWindowRequested(&NewWindowRequestedEventHandler::create(Box::new(|_,args|{if let Some(args)=args{args.SetHandled(true)?;}Ok(())})),&mut token)?;
        web.add_PermissionRequested(&PermissionRequestedEventHandler::create(Box::new(|_,args|{if let Some(args)=args{args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)?;}Ok(())})),&mut token)?;
        if let Ok(web4)=web.cast::<ICoreWebView2_4>() {web4.add_DownloadStarting(&DownloadStartingEventHandler::create(Box::new(|_,args|{if let Some(args)=args{args.SetCancel(true)?;}Ok(())})),&mut token)?;}
        let (tx,rx)=mpsc::channel();
        let request_headers=headers.clone();let request_tx=tx.clone();
        web.AddWebResourceRequestedFilter(w!("*"),COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
        web.add_WebResourceRequested(&WebResourceRequestedEventHandler::create(Box::new(move|_,args|{
            if let Some(args)=args {let request=args.Request()?;let uri=get_string(|out|request.Uri(out))?;
                if media_url(&uri){let _=request_tx.send(capture(&request,&request_headers)?);}

            }Ok(())
        })),&mut token)?;
        let response_headers=headers.clone();
        web.cast::<ICoreWebView2_2>()?.add_WebResourceResponseReceived(&WebResourceResponseReceivedEventHandler::create(Box::new(move|_,args|{
            if let Some(args)=args {let response=args.Response()?;let request=args.Request()?;
                let mime=get_string(|out|response.Headers()?.GetHeader(w!("Content-Type"),out)).unwrap_or_default().to_ascii_lowercase();
                let uri=get_string(|out|request.Uri(out))?;
                if http(&uri)&&(mime.starts_with("video/")||mime.contains("mpegurl")||mime.contains("dash+xml")){let _=tx.send(capture(&request,&response_headers)?);}
            }Ok(())
        })),&mut token)?;
        let script=format!("setInterval(()=>{{document.querySelectorAll('video,audio').forEach(v=>{{v.muted=true;if(v.paused){{let p=v.play();if(p)p.catch(()=>{{}});}}}})}},500);\n{click}");
        web.add_NavigationCompleted(&NavigationCompletedEventHandler::create(Box::new(move|sender,_|{
            if let Some(web)=sender{let _=web.ExecuteScript(&HSTRING::from(&script),None);}
            Ok(())
        })),&mut token)?;
        let mut raw=String::new();for (name,value) in headers{if let Some(value)=value.as_str(){if valid_header(name,value)&&!name.eq_ignore_ascii_case("user-agent"){raw.push_str(&format!("{name}: {value}\r\n"));}}}
        let request=env.cast::<ICoreWebView2Environment2>()?.CreateWebResourceRequest(&HSTRING::from(url),w!("GET"),None,&HSTRING::from(raw))?;
        web.cast::<ICoreWebView2_2>()?.NavigateWithWebResourceRequest(&request)?;
        Ok((web,rx))
    })().map_err(|error|format!("{} ({})",tr("网页嗅探初始化失败"),error.code()))?;
    let (_web,rx)=setup;
    pump(&rx,cancel,end)
}}

#[cfg(test)] mod tests {
    use super::*;
    #[test]
    #[ignore="Requires installed WebView2 Runtime; opens a hidden native test session"]
    fn local_page_sniffs_extensionless_video_response_and_retains_user_agent(){
        use std::io::{BufRead,BufReader};
        let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();listener.set_nonblocking(true).unwrap();
        let url=format!("http://{}/index",listener.local_addr().unwrap());
        let stop=Arc::new(AtomicBool::new(false));let done=stop.clone();
        let task=std::thread::spawn(move||while !done.load(Ordering::Relaxed){
            if let Ok((mut stream,_))=listener.accept(){
                stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                let mut reader=BufReader::new(&stream);let mut request=String::new();loop{let mut line=String::new();if reader.read_line(&mut line).unwrap_or(0)==0{break;}request.push_str(&line);if line=="\r\n"{break;}}
                let (mime,body)=if request.starts_with("GET /media?"){("video/mp4","media")}else{("text/html","<!doctype html><title>fixture</title>")};
                let _=write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
            }else{std::thread::sleep(Duration::from_millis(5));}
        });
        let headers=serde_json::Map::from_iter([("User-Agent".into(),json!("UTV-sniff-test"))]);
        let result=sniff(&url,&headers,"fetch('/media?token=abc')",&AtomicBool::new(false),Duration::from_secs(15));
        stop.store(true,Ordering::Relaxed);task.join().unwrap();
        let result=result.unwrap();assert!(result["url"].as_str().unwrap().ends_with("/media?token=abc"));assert_eq!(result["header"]["User-Agent"],"UTV-sniff-test");
    }
}
