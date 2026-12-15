//! Playback resolution, shared by opening, changing and retrying episodes.
use super::*;
use std::{time::{Duration,Instant},io::Read};
use base64::Engine;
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
fn platform_page(url:&str)->bool {
    reqwest::Url::parse(url).is_ok_and(|u|match u.host_str().unwrap_or(""){
        "v.youku.com"=>u.path().starts_with("/v_show/"),
        "www.iqiyi.com"|"m.iqiyi.com"=>u.path().ends_with(".html"),
        "v.qq.com"=>u.path().starts_with("/x/")||u.path().starts_with("/cover/"),
        "www.mgtv.com"=>u.path().starts_with("/b/"),
        _=>false,
    })
}
fn original_platform_page(body:&Value)->Option<String>{
    let id=body["id"].as_str()?.trim();
    if platform_page(id){return Some(id.to_owned());}
    if id.len()>65536{return None;}
    let bytes=base64::engine::general_purpose::STANDARD.decode(id).ok()?;
    let value:Value=serde_json::from_slice(&bytes).ok()?;
    value["playUrl"].as_str().filter(|url|platform_page(url)).map(str::to_owned)
}
fn source_payload(id:&str)->Option<Value>{
    if id.len()>65536{return None;}
    let bytes=base64::engine::general_purpose::STANDARD.decode(id).ok()?;
    serde_json::from_slice(&bytes).ok()
}
fn zijian_episode(id:&str)->Option<(String,usize)>{
    let value=source_payload(id)?;
    if value["vodPlayFrom"]!="duanju"{return None;}
    let url=value["playUrl"].as_str()?;
    if !url.starts_with("zijian_"){return None;}
    let (series,episode)=hongguo_episode(url)?;Some((series.to_owned(),episode))
}
pub(super) fn movie_context(movie:&Movie,entries:&[(String,String)],id:&str)->Value{
    let group=zijian_episode(id);
    let count=if let Some((series,_))=&group {
        entries.iter().filter(|(_,id)|zijian_episode(id).is_some_and(|(key,_)|key==*series)).count()
    }else{entries.len()};
    json!({"name":movie.vod_name,"intro":movie.vod_content,"count":count})
}
#[derive(Debug,PartialEq)]
enum ResponseKind {Html,NonMedia,HttpError,Other}
fn response_kind(status:u16,mime:&str)->ResponseKind{
    if status>=400&&status!=405&&status!=501{return ResponseKind::HttpError;}
    if !(200..300).contains(&status){return ResponseKind::Other;}
    match mime.split(';').next().unwrap_or("").trim().to_ascii_lowercase().as_str(){
        "text/html"|"application/xhtml+xml"=>ResponseKind::Html,
        "application/json"|"text/json"|"application/xml"|"text/xml"=>ResponseKind::NonMedia,
        value if value.starts_with("image/")=>ResponseKind::NonMedia,
        _=>ResponseKind::Other,
    }
}
fn inspect_response(url:&str,headers:&serde_json::Map<String,Value>)->ResponseKind{
    let result=(||{
        let client=reqwest::blocking::Client::builder().connect_timeout(Duration::from_secs(2)).timeout(Duration::from_secs(4)).build().ok()?;
        let started=Instant::now();
        let send=|method:reqwest::Method|{
            let remaining=Duration::from_secs(4).saturating_sub(started.elapsed());
            if remaining.is_zero(){return None;}
            let mut request=client.request(method.clone(),url).timeout(remaining);
            for (name,value) in headers {if let Some(value)=value.as_str(){request=request.header(name,value);}}
            let response=request.send().ok()?;
            let kind=response_kind(response.status().as_u16(),response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v|v.to_str().ok()).unwrap_or(""));
            if method==reqwest::Method::GET&&kind==ResponseKind::NonMedia{
                let mut prefix=Vec::new();response.take(2048).read_to_end(&mut prefix).ok()?;
                if String::from_utf8_lossy(&prefix).trim_start_matches('\u{feff}').trim_start().starts_with("#EXTM3U"){return Some(ResponseKind::Other);}
            }
            Some(kind)
        };
        let kind=send(reqwest::Method::HEAD)?;
        // A CDN may reject HEAD while accepting playback GET. Confirm errors
        // with GET headers, dropping the response without consuming its body.
        if matches!(kind,ResponseKind::HttpError|ResponseKind::NonMedia) {send(reqwest::Method::GET)}else{Some(kind)}
    })();
    result.unwrap_or(ResponseKind::Other)
}
pub(super) fn media_url(url:&str)->bool {
    reqwest::Url::parse(url).is_ok_and(|url|{
        let path=url.path().to_ascii_lowercase();
        matches!(url.scheme(),"http"|"https") && [".m3u8",".mp4",".mpd",".mkv",".flv",".webm",".m4v",".ts",".mov",".m4a",".mp3",".aac"].iter().any(|ext|path.ends_with(ext))
    })
}
fn sniffable_response(url:&str,status:i32,mime:&str)->bool {
    if !(200..300).contains(&status)||!http(url){return false;}
    let mime=mime.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    mime.starts_with("video/")||mime.starts_with("audio/")
        ||matches!(mime.as_str(),"application/vnd.apple.mpegurl"|"application/x-mpegurl"|"application/dash+xml")
        ||matches!(mime.as_str(),"application/octet-stream"|"binary/octet-stream")&&media_url(url)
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
fn select_playback_url(value:&mut Value)->Result<(),String>{
    if let Some(values)=value["url"].as_array(){
        // CatPaw quality lists alternate labels and URLs in preferred order.
        let url=values.iter().filter_map(Value::as_str).find(|url|http(url))
            .ok_or_else(||tr("解析未返回有效视频地址").to_owned())?.to_owned();
        value["url"]=json!(url);
    }
    Ok(())
}
fn hongguo_episode(url:&str)->Option<(&str,usize)>{
    let (rest,delimiter)=if let Some(rest)=url.strip_prefix("hongguo-"){(rest,'-')}
        else{(url.strip_prefix("zijian_")?,'_')};
    let (series,episode)=rest.split_once(delimiter)?;
    if !(10..=24).contains(&series.len())||!series.bytes().all(|b|b.is_ascii_digit())||!episode.bytes().all(|b|b.is_ascii_digit()){return None;}
    let episode=episode.parse().ok()?;
    (episode>0&&episode<=10000).then_some((series,episode))
}
fn hongguo_provider(site:&Site)->Option<Site>{
    let mut api=reqwest::Url::parse(&site.api).ok()?;
    if site.kind!=SiteKind::CatPaw||api.scheme()!="http"||!api.username().is_empty()||api.password().is_some()
        ||!api.host_str().is_some_and(|host|host=="127.0.0.1"||host=="[::1]"||host=="::1")
        ||!matches!(api.path().trim_end_matches('/'),"/spider/pingguo/3"|"/spider/juzhi/3"){return None;}
    // Reuse this subscription's existing provider; never invent a public URL
    // for a private ID or send it to an unrelated parser service.
    api.set_path("/spider/manjuhongguo/3");api.set_query(None);api.set_fragment(None);
    let mut provider=site.clone();provider.api=api.to_string();Some(provider)
}
fn normalized_series_title(title:&str)->String{
    fn number(value:&str)->Option<u32>{
        if let Ok(value)=value.parse(){return Some(value);}
        let digit=|s:&str|match s{"零"|"〇"=>Some(0),"一"=>Some(1),"二"|"两"=>Some(2),"三"=>Some(3),"四"=>Some(4),"五"=>Some(5),"六"=>Some(6),"七"=>Some(7),"八"=>Some(8),"九"=>Some(9),_=>None};
        if let Some((tens,units))=value.split_once('十'){
            Some(if tens.is_empty(){1}else{digit(tens)?}*10+if units.is_empty(){0}else{digit(units)?})
        }else{digit(value)}
    }
    static SEASON:std::sync::OnceLock<regex::Regex>=std::sync::OnceLock::new();
    let pattern=SEASON.get_or_init(||regex::Regex::new(r"第([0-9]{1,3}|[零〇一二两三四五六七八九十]{1,3})季").unwrap());
    pattern.replace_all(title,|captures:&regex::Captures|number(&captures[1]).map_or_else(||captures[0].to_owned(),|number|format!("第{number}季")))
        .chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}
fn equivalent_series_title(left:&str,right:&str)->bool{
    let left=normalized_series_title(left);!left.is_empty()&&left==normalized_series_title(right)
}
fn direct_zijian_movie(movie:&Movie,context:&Value)->bool{
    let name=context["name"].as_str().unwrap_or("").trim();
    let intro=clean_source_text(context["intro"].as_str().unwrap_or(""));
    !name.is_empty()&&(movie.vod_name.trim()==name||equivalent_series_title(&movie.vod_name,name)
        &&(matches!(intro.trim(),""|"暂无简介"|"暂无简介，敬请期待"|"暂无简介,敬请期待")
            ||clean_source_text(&movie.vod_content).trim()==intro.trim()))
        &&context["count"].as_u64().is_some_and(|count|count>0&&episodes::lines(movie).iter().any(|(_,entries)|entries.len()==count as usize))
}
fn matching_hongguo_movie(movie:&Movie,context:&Value)->bool {
    let name=context["name"].as_str().unwrap_or("").trim();
    let intro=clean_source_text(context["intro"].as_str().unwrap_or(""));
    let count=context["count"].as_u64().unwrap_or(0) as usize;
    !name.is_empty()&&!intro.trim().is_empty()&&count>0&&equivalent_series_title(&movie.vod_name,name)
        &&clean_source_text(&movie.vod_content).trim()==intro.trim()
        &&episodes::lines(movie).iter().any(|(_,entries)|entries.len()==count
            &&entries.iter().enumerate().all(|(index,(name,_))|{
                let number=(index+1).to_string();name.trim()==number||name.trim()==format!("第{number}集")
            }))
}
fn resolve_hongguo(site:&Site,url:&str,body:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
    let Some((series,episode))=hongguo_episode(url) else{return Ok(None)};
    let Some(provider)=hongguo_provider(site) else{return Ok(None)};
    let context=&body["_utvbox_movie"];
    let zijian=url.starts_with("zijian_");
    if zijian&&!body["id"].as_str().and_then(zijian_episode).is_some_and(|(key,index)|key==series&&index==episode){return Ok(None);}
    let started=Instant::now();
    let remaining=||->Result<u64,String>{
        if cancel.load(Ordering::Relaxed){return Err(tr("已停止加载").into());}
        let left=Duration::from_secs(30).saturating_sub(started.elapsed());
        if left.is_zero(){return Err(tr("红果播放地址获取失败").into());}
        Ok((left.as_secs_f64().ceil() as u64).min(15))
    };
    let original=provider.request("detail",&json!({"id":series,"ids":[series]}),remaining()?)
        .and_then(|value|movies(&value)).and_then(|items|items.into_iter().find(|m|m.vod_id==series)
            .ok_or_else(||tr("红果播放地址获取失败").to_owned()));
    let movie=match original {
        Ok(movie) if !zijian||direct_zijian_movie(&movie,context)=>movie,
        Ok(_)=>return Err(tr("红果播放地址获取失败").into()),
        Err(original_error)=>{
            let name=context["name"].as_str().unwrap_or("").trim();
            if name.is_empty()||context["intro"].as_str().unwrap_or("").trim().is_empty()
                ||context["count"].as_u64().unwrap_or(0)==0{return Err(original_error);}
            let search=provider.request("search",&json!({"wd":name,"keyword":name,"page":1,"quick":false}),remaining()?)?;
            let candidates=movies(&search)?.into_iter().filter(|m|equivalent_series_title(&m.vod_name,name)).collect::<Vec<_>>();
            if candidates.is_empty()||candidates.len()>3{return Err(original_error);}
            let mut verified=Vec::new();let mut ids=std::collections::HashSet::new();
            for candidate in candidates {
                if !ids.insert(candidate.vod_id.clone()){continue;}
                let detail=provider.request("detail",&json!({"id":candidate.vod_id,"ids":[candidate.vod_id]}),remaining()?)?;
                if let Some(movie)=movies(&detail)?.into_iter().find(|m|m.vod_id==candidate.vod_id&&matching_hongguo_movie(m,context)){
                    verified.push(movie);
                }
            }
            if verified.len()!=1{return Err(original_error);}
            verified.pop().unwrap()
        }
    };
    let label=episode.to_string();let numbered=format!("第{episode}集");
    let choice=episodes::lines(&movie).into_iter().find_map(|(flag,entries)|entries.into_iter()
        .find(|(name,_)|name.trim()==label||name.trim()==numbered).map(|(_,id)|(flag,id)))
        .ok_or_else(||tr("红果播放地址获取失败").to_owned())?;
    let mut value=provider.request("play",&json!({"id":choice.1,"flag":choice.0}),remaining()?)?;
    remaining()?;
    select_playback_url(&mut value)?;
    if !value["url"].as_str().is_some_and(http)||truth(&value["parse"])||truth(&value["jx"]){return Err(tr("红果播放地址获取失败").into());}
    Ok(Some(value))
}
pub(super) fn resolve(site:&Site,body:&Value,mut value:Value,cancel:&AtomicBool)->Result<Value,String>{
    let started=Instant::now();
    if cancel.load(Ordering::Relaxed){return Err(tr("已停止加载").into());}
    select_playback_url(&mut value)?;
    let mut url=value["url"].as_str().unwrap_or("").trim().to_owned();
    if url.is_empty(){return Err(tr("获取播放地址失败").into());}
    if !truth(&value["parse"])&&!truth(&value["jx"])&&http(&url)&&!platform_page(&url){
        let original=original_platform_page(body).filter(|page|page!=&url);
        if original.is_some()||!media_url(&url){
            let source_headers=headers(&value);let response=inspect_response(&url,&source_headers);
            if let Some(page)=original.filter(|_|matches!(response,ResponseKind::Html|ResponseKind::NonMedia|ResponseKind::HttpError)){
                // Do not carry a failed proxy's cookies or credentials to another origin.
                let safe:serde_json::Map<_,_>=source_headers.into_iter().filter(|(name,_)|name.eq_ignore_ascii_case("User-Agent")).collect();
                url=page;value=json!({"url":url,"parse":1,"header":safe});
            }else if response==ResponseKind::Html{value["parse"]=json!(1);}
            if cancel.load(Ordering::Relaxed){return Err(tr("已停止加载").into());}
        }
    }
    let updated = site.lease.as_ref().and_then(|lease| lease._inner.updated_urls(&site.parsing));
    let parsing = updated.as_ref().unwrap_or(&site.parsing);
    let prefix=value["playUrl"].as_str().or_else(||parsing["playUrl"].as_str()).unwrap_or("");
    if crate::network_video::playback_url(Path::new(&url)).is_none()&&prefix.is_empty(){
        if let Some(resolved)=resolve_hongguo(site,&url,body,cancel)?{return Ok(resolved);}
        if !truth(&value["parse"])&&!truth(&value["jx"])||parsing["parses"].as_array().is_none_or(Vec::is_empty){
            return Err(tr("播放接口未将内部标识转换为视频地址").into());
        }
    }
    if !truth(&value["parse"])&&!truth(&value["jx"])&&!platform_page(&url) {
        if !prefix.is_empty(){value["url"]=json!(format!("{prefix}{url}"));}
        return Ok(value);
    }
    if prefix.is_empty() && media_url(&url) && !truth(&value["jx"]) {value["parse"]=json!(0);return Ok(value);}
    let base=headers(&value);let parses=parsing["parses"].as_array().cloned().unwrap_or_default();
    let flag=value["flag"].as_str().or_else(||body["flag"].as_str()).unwrap_or("");
    let use_default=truth(&value["jx"])||prefix.is_empty()&&parsing["flags"].as_array().is_some_and(|flags|flags.iter().any(|v|v==flag));
    let mut candidates=if let Some(prefix)=prefix.strip_prefix("json:"){vec![json!({"type":1,"url":prefix})]}
        else if let Some(name)=prefix.strip_prefix("parse:"){parses.iter().filter(|p|p["name"]==name).cloned().collect()}
        else if use_default&&!parses.is_empty(){parses.clone()}
        else{vec![json!({"type":0,"url":prefix})]};
    // Aggregate modes use the compatible JSON and web entries, with one total deadline.
    if candidates.iter().any(|p|[2,3,4].contains(&kind(&p["type"]))){candidates=parses.into_iter().filter(|p|matches!(kind(&p["type"]),0|1)).collect();}
    let mut last=tr("没有可用解析器").to_owned();
    for parse in candidates.into_iter().take(8){
        if cancel.load(Ordering::Relaxed){return Err(tr("已停止加载").into());}
        let remaining=Duration::from_secs(30).saturating_sub(started.elapsed());if remaining.is_zero(){break;}
        let target=format!("{}{}",parse["url"].as_str().unwrap_or(""),url);
        if !http(&target){last=tr("解析地址无效").into();continue;}
        let headers=parser_headers(&parse,&base);
        let click=parsing["click"].as_str().or_else(||value["click"].as_str()).or_else(||parse["click"].as_str()).unwrap_or("");
        let result=if kind(&parse["type"])==1{json_parse(&target,&headers,remaining.min(Duration::from_secs(15)))}else{sniff(&target,&headers,click,cancel,remaining.min(Duration::from_secs(15)))};
        match result {Ok(value)=>return Ok(value),Err(error)=>last=error}
    }
    Err(last)
}

#[cfg(test)] mod tests{
    use super::*;
    #[test] fn original_page_fallback_uses_only_actual_platform_urls_and_response_evidence(){
        let url="https://v.qq.com/x/cover/show/episode.html";
        let id=base64::engine::general_purpose::STANDARD.encode(serde_json::to_vec(&json!({"vodPlayFrom":"qq","playUrl":url})).unwrap());
        assert_eq!(original_platform_page(&json!({"id":id})).as_deref(),Some(url));
        assert_eq!(original_platform_page(&json!({"id":url})).as_deref(),Some(url));
        assert!(original_platform_page(&json!({"id":"not-base64"})).is_none());
        let id=base64::engine::general_purpose::STANDARD.encode(br#"{"playUrl":"https://unknown.example/page"}"#);
        assert!(original_platform_page(&json!({"id":id})).is_none());
        assert_eq!(response_kind(200,"image/png"),ResponseKind::NonMedia);
        assert_eq!(response_kind(200,"application/json"),ResponseKind::NonMedia);
        assert_eq!(response_kind(200,"text/html; charset=utf-8"),ResponseKind::Html);
        assert_eq!(response_kind(403,"text/html"),ResponseKind::HttpError);
        assert_eq!(response_kind(405,"text/html"),ResponseKind::Other);
        assert_eq!(response_kind(200,"application/vnd.apple.mpegurl"),ResponseKind::Other);
    }
    #[test] fn response_inspection_requests_headers_without_reading_a_media_body(){
        use std::io::{BufRead,BufReader};
        let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url=format!("http://{}/drama/1",listener.local_addr().unwrap());
        let task=std::thread::spawn(move||{
            let (mut stream,_)=listener.accept().unwrap();stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut reader=BufReader::new(&stream);let mut first=String::new();reader.read_line(&mut first).unwrap();
            loop{let mut line=String::new();reader.read_line(&mut line).unwrap();if line=="\r\n"{break;}}
            assert!(first.starts_with("HEAD /drama/1 "));
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 100000000\r\nConnection: close\r\n\r\n").unwrap();
        });
        assert_eq!(inspect_response(&url,&Default::default()),ResponseKind::Html);task.join().unwrap();
    }
    #[test] fn head_rejection_is_not_enough_to_replace_a_working_get_resource(){
        use std::io::{BufRead,BufReader};
        let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url=format!("http://{}/video.m3u8",listener.local_addr().unwrap());
        let task=std::thread::spawn(move||{
            for method in ["HEAD","GET"]{
                let (mut stream,_)=listener.accept().unwrap();stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                let mut reader=BufReader::new(&stream);let mut first=String::new();reader.read_line(&mut first).unwrap();
                loop{let mut line=String::new();reader.read_line(&mut line).unwrap();if line=="\r\n"{break;}}
                assert!(first.starts_with(method));
                let (status,mime)=if method=="HEAD"{("403 Forbidden","text/html")}else{("200 OK","application/vnd.apple.mpegurl")};
                write!(stream,"HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
            }
        });
        assert_eq!(inspect_response(&url,&Default::default()),ResponseKind::Other);task.join().unwrap();
    }
    #[test] fn mislabeled_png_content_type_does_not_replace_a_real_hls_manifest(){
        use std::io::{BufRead,BufReader};
        let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url=format!("http://{}/video.m3u8",listener.local_addr().unwrap());
        let task=std::thread::spawn(move||{
            for method in ["HEAD","GET"]{
                let (mut stream,_)=listener.accept().unwrap();stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                let mut reader=BufReader::new(&stream);let mut first=String::new();reader.read_line(&mut first).unwrap();
                loop{let mut line=String::new();reader.read_line(&mut line).unwrap();if line=="\r\n"{break;}}
                assert!(first.starts_with(method));let body=b"#EXTM3U\n#EXTINF:6,\nx.png\n#EXT-X-ENDLIST\n";
                write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len()).unwrap();
                if method=="GET"{stream.write_all(body).unwrap();}
            }
        });
        assert_eq!(inspect_response(&url,&Default::default()),ResponseKind::Other);task.join().unwrap();
    }
    #[test] fn mislabeled_platform_pages_require_web_resolution_but_cdn_media_does_not(){
        assert!(platform_page("https://v.youku.com/v_show/id_example==.html"));
        assert!(platform_page("https://v.qq.com/x/cover/a/b.html"));
        assert!(platform_page("https://www.iqiyi.com/v_example.html"));
        assert!(!platform_page("https://data.video.iqiyi.com/videos/vts/a.ts"));
        assert!(!platform_page("https://cdn.youku.com/video.mp4"));
        assert!(!platform_page("https://v.youku.com.attacker.invalid/v_show/a.html"));
    }
    #[test] fn sniffing_requires_a_successful_media_response_not_a_ts_shaped_api(){
        let api="https://data.video.iqiyi.com/videos/vts/20251227/d3/10/dispatch.ts?qd_vip=0";
        assert!(media_url(api));
        for mime in ["application/json","application/javascript","text/html","application/xml",""]{
            assert!(!sniffable_response(api,200,mime));
        }
        assert!(!sniffable_response("https://example/video.mp4",404,"video/mp4"));
        assert!(!sniffable_response("https://example/video.mp4",302,"text/html"));
        assert!(sniffable_response("https://example/stream?token=x",206,"Video/MP4; charset=binary"));
        assert!(sniffable_response("https://example/live",200,"application/vnd.apple.mpegurl"));
        assert!(sniffable_response("https://example/stream.ts",200,"application/octet-stream"));
        assert!(!sniffable_response("https://example/dispatch",200,"application/octet-stream"));
    }
    #[test] fn private_ids_are_not_web_pages_and_live_urls_still_pass(){
        assert_eq!(hongguo_episode("hongguo-7704243360042601496-1"),Some(("7704243360042601496",1)));
        assert!(hongguo_episode("hongguo-7704243360042601496-0").is_none());
        assert!(hongguo_episode("hongguo-7704243360042601496-1-extra").is_none());
        assert!(hongguo_provider(&Site{api:"https://example.invalid/spider/pingguo/3".into(),..Default::default()}).is_none());
        let cancel=AtomicBool::new(false);
        assert!(resolve(&Site::default(),&json!({}),json!({"url":"private-token","parse":0}),&cancel).unwrap_err().contains(tr("播放接口未将内部标识转换为视频地址")));
        assert_eq!(resolve(&Site::default(),&json!({}),json!({"url":"rtsp://example.invalid/live","parse":0}),&cancel).unwrap()["url"],"rtsp://example.invalid/live");
        let mut qualities=json!({"url":["1080P","https://example.invalid/one.mp4","720P","https://example.invalid/two.mp4"]});
        select_playback_url(&mut qualities).unwrap();assert_eq!(qualities["url"],"https://example.invalid/one.mp4");
    }
    #[test] fn apple_hongguo_id_uses_same_runtime_provider_and_exact_episode_label(){
        use std::io::{BufRead,BufReader};
        let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let api=format!("http://{}/spider/pingguo/3",listener.local_addr().unwrap());
        let task=std::thread::spawn(move||{
            for step in 0..2 {
                let (mut stream,_)=listener.accept().unwrap();stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                let mut reader=BufReader::new(&stream);let mut first=String::new();reader.read_line(&mut first).unwrap();let mut length=0;
                loop{let mut line=String::new();reader.read_line(&mut line).unwrap();if line=="\r\n"{break;}if let Some(value)=line.to_ascii_lowercase().strip_prefix("content-length:"){length=value.trim().parse::<usize>().unwrap();}}
                let mut body=vec![0;length];reader.read_exact(&mut body).unwrap();let body:Value=serde_json::from_slice(&body).unwrap();
                let reply=if step==0 {
                    assert!(first.starts_with("POST /spider/manjuhongguo/3/detail "));assert_eq!(body["id"],"7704243360042601496");
                    json!({"list":[{"vod_id":"7704243360042601496","vod_play_from":"native","vod_play_url":"第1集$episode-one#第2集$episode-two"}]})
                }else{
                    assert!(first.starts_with("POST /spider/manjuhongguo/3/play "));assert_eq!(body["id"],"episode-one");
                    json!({"parse":0,"url":["1080P","https://media.example/one.mp4","720P","https://media.example/two.mp4"],"header":{"Referer":"https://page.example/"}})
                };
                let bytes=serde_json::to_vec(&reply).unwrap();write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",bytes.len()).unwrap();stream.write_all(&bytes).unwrap();
            }
        });
        let value=resolve(&Site{api,..Default::default()},&json!({}),json!({"parse":0,"url":"hongguo-7704243360042601496-1"}),&AtomicBool::new(false)).unwrap();
        assert_eq!(value["url"],"https://media.example/one.mp4");assert_eq!(value["header"]["Referer"],"https://page.example/");
        assert!(super::super::playback_source(&value,"demo".into()).is_ok());task.join().unwrap();
    }
    #[test] fn hongguo_fallback_rejects_same_title_with_different_intro_count_or_episode_order(){
        let context=json!({"name":"Exact title","intro":"Exact intro","count":2});
        let movie=Movie{vod_name:"Exact title".into(),vod_content:"Exact intro".into(),vod_play_from:"native".into(),vod_play_url:"第1集$one#第2集$two".into(),..Default::default()};
        assert!(matching_hongguo_movie(&movie,&context));
        assert!(!matching_hongguo_movie(&Movie{vod_content:"Different intro".into(),..movie.clone()},&context));
        assert!(!matching_hongguo_movie(&Movie{vod_name:"Exact title 2".into(),..movie.clone()},&context));
        assert!(!matching_hongguo_movie(&Movie{vod_play_url:"第1集$one".into(),..movie.clone()},&context));
        assert!(!matching_hongguo_movie(&Movie{vod_play_url:"第2集$two#第1集$one".into(),..movie.clone()},&context));
        assert!(!matching_hongguo_movie(&movie,&json!({"name":"Exact title","count":2})));
    }
    #[test] fn joined_zijian_lines_keep_each_native_series_count_and_episode_number(){
        let encoded=|series:&str,index:usize|base64::engine::general_purpose::STANDARD.encode(
            serde_json::to_vec(&json!({"vodPlayFrom":"duanju","playUrl":format!("zijian_{series}_{index}")})).unwrap());
        let mut entries=Vec::new();
        for (series,count) in [("7639964716827167768",2),("7595783977646967870",3)]{
            for episode in 1..=count{entries.push(((entries.len()+1).to_string(),encoded(series,episode)));}
        }
        let movie=Movie{vod_name:"Exact title".into(),..Default::default()};
        assert_eq!(movie_context(&movie,&entries,&entries[0].1)["count"],2);
        assert_eq!(movie_context(&movie,&entries,&entries[2].1)["count"],3);
        assert_eq!(zijian_episode(&entries[2].1),Some(("7595783977646967870".into(),1)));
        assert!(zijian_episode("zijian_7595783977646967870_1").is_none());
        assert_eq!(entries[2].0,"3");
    }
    #[test] fn verified_native_ids_allow_punctuation_and_season_notation_but_not_other_seasons(){
        let movie=Movie{vod_name:"一见钟情：顾影帝高攀了-追妻有点甜第3季".into(),vod_content:"Same full synopsis".into(),
            vod_play_from:"native".into(),vod_play_url:"第1集$one#第2集$two".into(),..Default::default()};
        let context=json!({"name":"一见钟情顾影帝高攀了追妻有点甜第三季","intro":"<p>Same full synopsis</p>","count":2});
        assert!(direct_zijian_movie(&movie,&context));
        assert!(!direct_zijian_movie(&Movie{vod_name:movie.vod_name.replace("第3季","第2季"),..movie.clone()},&context));
        assert!(!direct_zijian_movie(&Movie{vod_content:"Other synopsis".into(),..movie.clone()},&context));
        assert!(!direct_zijian_movie(&movie,&json!({"name":context["name"],"intro":context["intro"],"count":3})));
        assert!(equivalent_series_title("某剧第二十一季","某剧 第21季"));
        assert!(!equivalent_series_title("某剧第3季","某剧第30季"));
        assert!(!equivalent_series_title("---",":"));
    }
    #[test] fn verified_native_ids_allow_missing_source_synopsis_but_keep_title_and_count_guards(){
        let movie=Movie{vod_name:"符仙人：符道之祖第六季".into(),vod_content:"真实简介".into(),
            vod_play_from:"native".into(),vod_play_url:"第1集$one#第2集$two".into(),..Default::default()};
        let context=json!({"name":"符仙人符道之祖第六季","intro":"暂无简介，敬请期待","count":2});
        assert!(direct_zijian_movie(&movie,&context));
        assert!(!direct_zijian_movie(&Movie{vod_name:"符仙人：符道之祖第五季".into(),..movie.clone()},&context));
        assert!(!direct_zijian_movie(&movie,&json!({"count":3,"name":context["name"],"intro":context["intro"]})));
        // A search result still needs matching real synopsis; only an already verified native ID permits a placeholder.
        assert!(!matching_hongguo_movie(&movie,&context));
    }
    #[test] fn zijian_resolution_checks_group_count_and_uses_native_episode_instead_of_display_index(){
        use std::io::{BufRead,BufReader};
        let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let api=format!("http://{}/spider/juzhi/3",listener.local_addr().unwrap());
        let task=std::thread::spawn(move||{
            for step in 0..2 {
                let (mut stream,_)=listener.accept().unwrap();stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                let mut reader=BufReader::new(&stream);let mut first=String::new();reader.read_line(&mut first).unwrap();let mut length=0;
                loop{let mut line=String::new();reader.read_line(&mut line).unwrap();if line=="\r\n"{break;}if let Some(value)=line.to_ascii_lowercase().strip_prefix("content-length:"){length=value.trim().parse::<usize>().unwrap();}}
                let mut bytes=vec![0;length];reader.read_exact(&mut bytes).unwrap();let body:Value=serde_json::from_slice(&bytes).unwrap();
                let reply=if step==0 {
                    assert_eq!(body["id"],"7595783977646967870");
                    json!({"list":[{"vod_id":"7595783977646967870","vod_name":"Exact title","vod_play_from":"native","vod_play_url":"第1集$one#第2集$two#第3集$three"}]})
                }else{assert_eq!(body["id"],"one");json!({"parse":0,"url":["1080P","https://media.example/one.mp4"]})};
                let bytes=serde_json::to_vec(&reply).unwrap();write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",bytes.len()).unwrap();stream.write_all(&bytes).unwrap();
            }
        });
        let url="zijian_7595783977646967870_1";
        let id=base64::engine::general_purpose::STANDARD.encode(serde_json::to_vec(&json!({"vodPlayFrom":"duanju","playUrl":url})).unwrap());
        let body=json!({"id":id,"_utvbox_movie":{"name":"Exact title","count":3}});
        let value=resolve(&Site{api,..Default::default()},&body,json!({"parse":0,"url":url}),&AtomicBool::new(false)).unwrap();
        assert_eq!(value["url"],"https://media.example/one.mp4");task.join().unwrap();
    }
    #[test] fn stale_hongguo_series_id_searches_and_verifies_before_resolving_episode(){
        use std::io::{BufRead,BufReader};
        let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let api=format!("http://{}/spider/pingguo/3",listener.local_addr().unwrap());
        let task=std::thread::spawn(move||{
            for step in 0..4 {
                let (mut stream,_)=listener.accept().unwrap();stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                let mut reader=BufReader::new(&stream);let mut first=String::new();reader.read_line(&mut first).unwrap();let mut length=0;
                loop{let mut line=String::new();reader.read_line(&mut line).unwrap();if line=="\r\n"{break;}if let Some(value)=line.to_ascii_lowercase().strip_prefix("content-length:"){length=value.trim().parse::<usize>().unwrap();}}
                let mut body=vec![0;length];reader.read_exact(&mut body).unwrap();let body:Value=serde_json::from_slice(&body).unwrap();
                assert!(body.get("_utvbox_movie").is_none());
                let reply=match step {
                    0=>{assert_eq!(body["id"],"7712940042163618338");json!({"message":"empty"})},
                    1=>{assert!(first.contains("/search "));assert_eq!(body["wd"],"Exact title");json!({"list":[{"vod_id":"7704586051527920664","vod_name":"Exact title"}]})},
                    2=>{assert_eq!(body["id"],"7704586051527920664");json!({"list":[{"vod_id":"7704586051527920664","vod_name":"Exact title","vod_content":"Exact intro","vod_play_from":"native","vod_play_url":"第1集$one#第2集$two"}]})},
                    _=>{assert!(first.contains("/play "));assert_eq!(body["id"],"two");json!({"parse":0,"url":["1080P","https://media.example/two.mp4"]})},
                };
                let bytes=serde_json::to_vec(&reply).unwrap();let status=if step==0{"500 Internal Server Error"}else{"200 OK"};
                write!(stream,"HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",bytes.len()).unwrap();stream.write_all(&bytes).unwrap();
            }
        });
        let value=resolve(&Site{api,..Default::default()},&json!({"_utvbox_movie":{"name":"Exact title","intro":"Exact intro","count":2}}),
            json!({"parse":0,"url":"hongguo-7712940042163618338-2"}),&AtomicBool::new(false)).unwrap();
        assert_eq!(value["url"],"https://media.example/two.mp4");task.join().unwrap();
    }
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
