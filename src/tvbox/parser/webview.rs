//! One bounded STA session per sniff. No browser UI or host-object bridge.
use super::*;
use crate::webview_host::{self,get_string};
use webview2_com::{Microsoft::Web::WebView2::Win32::*,WebResourceResponseReceivedEventHandler,NavigationCompletedEventHandler,NavigationStartingEventHandler};
use webview2_windows::core::{w,HSTRING,Interface};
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
    let timeout=tr("网页嗅探超时，未找到视频地址");
    let host=webview_host::open("webview2-video",cancel,end,timeout)?;
    let web=&host.web;
    let env=&host.env;
    let setup=unsafe{(||->webview2_windows::core::Result<_>{
        let settings=web.Settings()?;
        if let Some(ua)=headers.iter().find(|(name,_)|name.eq_ignore_ascii_case("User-Agent")).and_then(|(_,value)|value.as_str()) {settings.cast::<ICoreWebView2Settings2>()?.SetUserAgent(&HSTRING::from(ua))?;}
        let mut token=0;
        web.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(|_,args|{if let Some(args)=args{let url=get_string(|out|args.Uri(out))?;if !http(&url)&&url!="about:blank"{args.SetCancel(true)?;}}Ok(())})),&mut token)?;
        let (tx,rx)=mpsc::channel();
        let response_headers=headers.clone();
        web.cast::<ICoreWebView2_2>()?.add_WebResourceResponseReceived(&WebResourceResponseReceivedEventHandler::create(Box::new(move|_,args|{
            if let Some(args)=args {let response=args.Response()?;let request=args.Request()?;
                let mime=get_string(|out|response.Headers()?.GetHeader(w!("Content-Type"),out)).unwrap_or_default().to_ascii_lowercase();
                let uri=get_string(|out|request.Uri(out))?;
                let mut status=0;response.StatusCode(&mut status)?;
                if sniffable_response(&uri,status,&mime){let _=tx.send(capture(&request,&response_headers)?);}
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
        Ok(rx)
    })()}.map_err(|error|format!("{} ({})",tr("网页嗅探初始化失败"),error.code()))?;
    webview_host::pump(&setup,cancel,end,timeout)
}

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
                let (mime,body)=if request.starts_with("GET /media?"){("video/mp4","media")}
                    else if request.starts_with("GET /dispatch.ts"){("application/json","{\"code\":0}")}
                    else{("text/html","<!doctype html><title>fixture</title>")};
                let _=write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
            }else{std::thread::sleep(Duration::from_millis(5));}
        });
        let headers=serde_json::Map::from_iter([("User-Agent".into(),json!("UTV-sniff-test"))]);
        let result=sniff(&url,&headers,"fetch('/dispatch.ts').then(()=>fetch('/media?token=abc'))",&AtomicBool::new(false),Duration::from_secs(15));
        stop.store(true,Ordering::Relaxed);task.join().unwrap();
        let result=result.unwrap();assert!(result["url"].as_str().unwrap().ends_with("/media?token=abc"));assert_eq!(result["header"]["User-Agent"],"UTV-sniff-test");
    }
}
