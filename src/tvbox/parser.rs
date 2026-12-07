//! Playback resolution, shared by opening, changing and retrying episodes.
use super::*;
use std::{time::{Duration,Instant},io::Read};
#[cfg(windows)] mod webview;

pub(super) fn configuration(root:&Value,site:&Value)->Value {
    let video=root.get("video").unwrap_or(root);
    json!({"parses":video.get("parses").or_else(||root.get("parses")).cloned().unwrap_or(json!([])),
        "flags":video.get("flags").or_else(||root.get("flags")).cloned().unwrap_or(json!([])),
        "playUrl":site.get("playUrl").or_else(||site.get("play_url")).cloned().unwrap_or(Value::Null),
        "click":site.get("click").cloned().unwrap_or(Value::Null)})
}
fn kind(v:&Value)->i64 {v.as_i64().or_else(||v.as_str().and_then(|s|s.parse().ok())).unwrap_or(0)}
fn truth(v:&Value)->bool { v==true || v.as_i64().is_some_and(|n|n!=0) || v.as_str().is_some_and(|s|s=="true"||s.parse::<i64>().is_ok_and(|n|n!=0)) }
fn http(url:&str)->bool {reqwest::Url::parse(url).is_ok_and(|u|matches!(u.scheme(),"http"|"https"))}
pub(super) fn media_url(url:&str)->bool {
    reqwest::Url::parse(url).is_ok_and(|url|{
        let path=url.path().to_ascii_lowercase();
        matches!(url.scheme(),"http"|"https") && [".m3u8",".mp4",".mpd",".mkv",".flv",".webm",".m4v",".ts",".mov",".m4a",".mp3",".aac"].iter().any(|ext|path.ends_with(ext))
    })
}
fn headers(value:&Value)->serde_json::Map<String,Value> {
    let mut result=serde_json::Map::new();
    let source=value.get("header").or_else(||value.get("headers")).unwrap_or(&Value::Null);
    let source=if let Some(s)=source.as_str(){serde_json::from_str(s).unwrap_or(Value::Null)}else{source.clone()};
    if let Some(map)=source.as_object(){for (name,value) in map {if let Some(text)=value.as_str(){if valid_header(name,text){result.insert(name.clone(),json!(text));}}}}
    for (key,name) in [("ua","User-Agent"),("user-agent","User-Agent"),("referer","Referer"),("cookie","Cookie")] {
        if let Some(text)=value[key].as_str().filter(|text|valid_header(name,text)){result.insert(name.into(),json!(text));}
    }
    result
}
fn valid_header(name:&str,value:&str)->bool { !name.is_empty()&&!name.contains(['\r','\n',':'])&&!value.contains(['\r','\n'])&&!name.eq_ignore_ascii_case("range") }
fn merge_headers(base:&mut serde_json::Map<String,Value>,extra:serde_json::Map<String,Value>){for (key,value) in extra {base.retain(|name,_|!name.eq_ignore_ascii_case(&key));base.insert(key,value);}}
fn parser_headers(parse:&Value,base:&serde_json::Map<String,Value>)->serde_json::Map<String,Value>{let mut result=base.clone();merge_headers(&mut result,headers(parse));merge_headers(&mut result,headers(&parse["ext"]));result}
fn json_parse(url:&str,headers:&serde_json::Map<String,Value>,timeout:Duration)->Result<Value,String>{
    let client=reqwest::blocking::Client::builder().connect_timeout(Duration::from_secs(4)).timeout(timeout).build().map_err(|_|tr("解析服务初始化失败").to_owned())?;
    let mut request=client.get(url);
    for (key,value) in headers{if let Some(value)=value.as_str(){request=request.header(key,value);}}
    let response=request.send().map_err(|_|tr("JSON 解析请求失败或超时").to_owned())?;
    if !response.status().is_success(){return Err(format!("{} HTTP {}",tr("JSON 解析请求失败或超时"),response.status().as_u16()));}
    let mut bytes=Vec::new();std::io::Read::take(response,2*1024*1024+1).read_to_end(&mut bytes).map_err(|_|tr("JSON 解析响应无效").to_owned())?;
    if bytes.len()>2*1024*1024{return Err(tr("JSON 解析响应过大").into());}
    let value:Value=serde_json::from_slice(&bytes).map_err(|_|tr("JSON 解析响应无效").to_owned())?;
    let nested=value.get("data").filter(|v|v.is_object()).unwrap_or(&value);
    let url=nested["url"].as_str().filter(|url|http(url)).ok_or_else(||tr("解析未返回有效视频地址").to_owned())?;
    if truth(&nested["parse"])||truth(&nested["jx"]){return Err(tr("解析仍返回网页地址").into());}
    let mut result=headers.clone();merge_headers(&mut result,self::headers(&value));merge_headers(&mut result,self::headers(nested));
    Ok(json!({"url":url,"header":result,"parse":0,"jx":0}))
}
fn sniff(url:&str,headers:&serde_json::Map<String,Value>,click:&str,cancel:&AtomicBool,timeout:Duration)->Result<Value,String>{
    #[cfg(windows)] {webview::sniff(url,headers,click,cancel,timeout)}
    #[cfg(not(windows))] {let _=(url,headers,click,cancel,timeout);Err(tr("网页嗅探仅支持 Windows WebView2").into())}
}
pub(super) fn resolve(site:&Site,body:&Value,mut value:Value,cancel:&AtomicBool)->Result<Value,String>{
    if cancel.load(Ordering::Relaxed){return Err(tr("已停止加载").into());}
    let url=value["url"].as_str().unwrap_or("").trim().to_owned();
    if url.is_empty(){return Err(tr("获取播放地址失败").into());}
    let prefix=value["playUrl"].as_str().or_else(||site.parsing["playUrl"].as_str()).unwrap_or("");
    if !truth(&value["parse"])&&!truth(&value["jx"]) {
        if !prefix.is_empty(){value["url"]=json!(format!("{prefix}{url}"));}
        return Ok(value);
    }
    if prefix.is_empty() && media_url(&url) && !truth(&value["jx"]) {value["parse"]=json!(0);return Ok(value);}
    let base=headers(&value);let parses=site.parsing["parses"].as_array().cloned().unwrap_or_default();
    let flag=value["flag"].as_str().or_else(||body["flag"].as_str()).unwrap_or("");
    let use_default=truth(&value["jx"])||prefix.is_empty()&&site.parsing["flags"].as_array().is_some_and(|flags|flags.iter().any(|v|v==flag));
    let mut candidates=if let Some(prefix)=prefix.strip_prefix("json:"){vec![json!({"type":1,"url":prefix})]}
        else if let Some(name)=prefix.strip_prefix("parse:"){parses.iter().filter(|p|p["name"]==name).cloned().collect()}
        else if use_default&&!parses.is_empty(){parses.clone()}
        else{vec![json!({"type":0,"url":prefix})]};
    // Aggregate modes use the compatible JSON and web entries, with one total deadline.
    if candidates.iter().any(|p|[2,3,4].contains(&kind(&p["type"]))){candidates=parses.into_iter().filter(|p|matches!(kind(&p["type"]),0|1)).collect();}
    let started=Instant::now();let mut last=tr("没有可用解析器").to_owned();
    for parse in candidates.into_iter().take(8){
        if cancel.load(Ordering::Relaxed){return Err(tr("已停止加载").into());}
        let remaining=Duration::from_secs(30).saturating_sub(started.elapsed());if remaining.is_zero(){break;}
        let target=format!("{}{}",parse["url"].as_str().unwrap_or(""),url);
        if !http(&target){last=tr("解析地址无效").into();continue;}
        let headers=parser_headers(&parse,&base);
        let click=site.parsing["click"].as_str().or_else(||value["click"].as_str()).or_else(||parse["click"].as_str()).unwrap_or("");
        let result=if kind(&parse["type"])==1{json_parse(&target,&headers,remaining.min(Duration::from_secs(15)))}else{sniff(&target,&headers,click,cancel,remaining.min(Duration::from_secs(15)))};
        match result {Ok(value)=>return Ok(value),Err(error)=>last=error}
    }
    Err(last)
}

#[cfg(test)] mod tests{
    use super::*;
    fn endpoint(response:Value)->(String,std::thread::JoinHandle<String>){
        use std::io::{BufRead,BufReader};
        let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address=format!("http://{}/?url=",listener.local_addr().unwrap());
        let task=std::thread::spawn(move||{
            let (mut stream,_)=listener.accept().unwrap();stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut reader=BufReader::new(&stream);let mut request=String::new();loop{let mut line=String::new();if reader.read_line(&mut line).unwrap()==0{break;}request.push_str(&line);if line=="\r\n"{break;}}
            let bytes=serde_json::to_vec(&response).unwrap();write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",bytes.len()).unwrap();stream.write_all(&bytes).unwrap();request
        });(address,task)
    }
    #[test] fn json_resolver_preserves_signed_input_and_result_headers(){
        let (prefix,task)=endpoint(json!({"data":{"url":"https://media.example/play?token=abc","header":{"Referer":"https://page.example/"}},"ua":"test-agent"}));
        let site=Site{parsing:json!({"parses":[{"type":"1","url":prefix}],"flags":["vip"]}),..Default::default()};
        let result=resolve(&site,&json!({"flag":"vip"}),json!({"parse":"1","url":"https://page.example/watch?id=1&sign=2"}),&AtomicBool::new(false)).unwrap();
        assert_eq!(result["url"],"https://media.example/play?token=abc");assert_eq!(result["header"]["User-Agent"],"test-agent");assert_eq!(result["header"]["Referer"],"https://page.example/");
        assert!(task.join().unwrap().contains("id=1&sign=2"));assert!(super::super::playback_source(&result,"demo".into()).is_ok());
    }
    #[test] fn json_resolver_reports_invalid_response_and_cancel_without_returning_page_as_media(){
        let (prefix,task)=endpoint(json!({"url":"javascript:bad"}));
        let site=Site{parsing:json!({"playUrl":format!("json:{prefix}")}),..Default::default()};
        assert!(resolve(&site,&json!({}),json!({"parse":1,"url":"https://page.example/"}),&AtomicBool::new(false)).is_err());task.join().unwrap();
        assert!(resolve(&site,&json!({}),json!({"parse":1,"url":"https://page.example/"}),&AtomicBool::new(true)).is_err());
        let direct=resolve(&Site::default(),&json!({}),json!({"parse":1,"url":"https://media.example/a.m3u8?key=abc"}),&AtomicBool::new(false)).unwrap();assert_eq!(direct["parse"],0);
    }
    #[test] fn configuration_retains_parser_context_and_filters_headers(){
        let config=configuration(&json!({"parses":[{"type":1,"url":"https://jx.example/?url="}],"flags":["vip"]}),&json!({"playUrl":"json:https://example/?url="}));
        assert_eq!(config["parses"][0]["type"],1);assert_eq!(config["flags"][0],"vip");
        let map=headers(&json!({"header":{"Cookie":"a=b","Range":"bytes=5-","X-Test":"bad\r\nvalue"}}));assert_eq!(map.len(),1);
        assert!(media_url("https://example/v.M3U8?token=123"));assert!(!media_url("https://example/watch?id=.mp4"));
    }
}
