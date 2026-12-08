//! Time-bounded HLS read-ahead. Compressed segments live on disk, never in a
//! thirty-second raw-frame queue. A growing file can serve the first bytes
//! immediately, while the same download continues in the background.
use super::*;
use std::{collections::{HashMap, HashSet}, io::{Seek, SeekFrom, Write}, net::{TcpListener,TcpStream}, sync::{Weak,atomic::{AtomicU64,AtomicUsize}}};
use sha2::{Digest,Sha256};

pub(super) fn decoder_user_agent(ffmpeg:&Path)->String {
    static VALUES:std::sync::OnceLock<Mutex<HashMap<PathBuf,String>>>=std::sync::OnceLock::new();
    let mut values=VALUES.get_or_init(Default::default).lock().unwrap();
    values.entry(ffmpeg.to_owned()).or_insert_with(|| {
        command(ffmpeg).arg("-version").output().ok().and_then(|output| {
            String::from_utf8_lossy(&output.stdout).lines().find(|line|line.trim_start().starts_with("libavformat ")).map(|line| {
                let version:String=line.trim_start().trim_start_matches("libavformat").split('/').next().unwrap_or("").chars().filter(|ch|ch.is_ascii_digit()||*ch=='.').collect();
                format!("Lavf/{version}")
            })
        }).unwrap_or_else(||"Lavf".to_owned())
    }).clone()
}
const AHEAD:f64=30.0;
const BLOCK:usize=32*1024;
const PREFIX_LIMIT:usize=64*1024;
fn png_end(bytes:&[u8])->Option<usize>{
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n"){return None;}
    let mut offset=8;
    while offset+12<=bytes.len(){
        let length=u32::from_be_bytes(bytes[offset..offset+4].try_into().ok()?) as usize;
        let end=offset.checked_add(12)?.checked_add(length)?;
        if end>bytes.len()||end>PREFIX_LIMIT{return None;}
        if &bytes[offset+4..offset+8]==b"IEND"{return (length==0).then_some(end);}
        offset=end;
    }
    None
}
fn ts_after_png(bytes:&[u8])->Option<usize>{
    let end=png_end(bytes)?;
    (end..(end+4096).min(bytes.len())).find(|&offset|(0..6).all(|packet|{
        let index=offset+packet*188;
        bytes.get(index)==Some(&0x47)&&bytes.get(index+1).is_some_and(|b|b&0x80==0)
            &&bytes.get(index+3).is_some_and(|b|b&0x30!=0)
    }))
}
fn segment_prefix(reader:&mut impl Read)->Result<(Vec<u8>,usize),String>{
    let mut prefix=Vec::new();let mut block=[0u8;2048];
    while prefix.len()<8 {
        let n=reader.read(&mut block[..8-prefix.len()]).map_err(|e|e.to_string())?;
        if n==0{return Ok((prefix,0));}prefix.extend_from_slice(&block[..n]);
        if !b"\x89PNG\r\n\x1a\n".starts_with(&prefix){return Ok((prefix,0));}
    }
    if !prefix.starts_with(b"\x89PNG\r\n\x1a\n"){return Ok((prefix,0));}
    while prefix.len()<PREFIX_LIMIT+6*188 {
        if let Some(offset)=ts_after_png(&prefix){return Ok((prefix,offset));}
        let count=block.len().min(PREFIX_LIMIT+6*188-prefix.len());
        let n=reader.read(&mut block[..count]).map_err(|e|e.to_string())?;
        if n==0{break;}prefix.extend_from_slice(&block[..n]);
    }
    let offset=ts_after_png(&prefix).unwrap_or(0);Ok((prefix,offset))
}
const MANIFEST_LIMIT:u64=2*1024*1024;
type ManifestSnapshot=(reqwest::Url,String);
fn probe_manifests()->&'static Mutex<std::collections::VecDeque<(String,ManifestSnapshot,Instant)>>{
    static CACHE:std::sync::OnceLock<Mutex<std::collections::VecDeque<(String,ManifestSnapshot,Instant)>>>=std::sync::OnceLock::new();
    CACHE.get_or_init(Default::default)
}
fn retained_manifest(key:&str)->Option<ManifestSnapshot>{
    let mut cache=probe_manifests().lock().unwrap();
    cache.retain(|(_,_,created)|created.elapsed()<Duration::from_secs(120));
    cache.iter().find(|(entry,_,_)|entry==key).map(|(_,snapshot,_)|snapshot.clone())
}

#[derive(Default)]
pub(super) struct Pool { server:Mutex<Option<Arc<Server>>>,disabled:AtomicBool }
impl Pool {
    pub(super) fn retain_probe_manifests(&self){
        let slot=self.server.lock().unwrap();let Some(server)=slot.as_ref() else{return;};
        if !server.normalized.load(Ordering::Relaxed){return;}
        let snapshots=server.manifests.lock().unwrap();let mut cache=probe_manifests().lock().unwrap();
        for (key,snapshot) in snapshots.iter(){
            cache.retain(|(entry,_,_)|entry!=key);cache.push_front((key.clone(),snapshot.clone(),Instant::now()));
        }
        while cache.len()>8||cache.iter().map(|(_,(_,text),_)|text.len()).sum::<usize>()>4*1024*1024{cache.pop_back();}
    }
    pub(super) fn probe_input(&self,input:&NetworkInput,user_agent:&str)->Option<NetworkInput>{
        let result=self.input(input,0.0,false,None,user_agent,0.0)?;
        if let Some(server)=self.server.lock().unwrap().as_ref(){server.prefetch_enabled.store(false,Ordering::Relaxed);}
        Some(result)
    }
    pub fn disable(&self)->bool {
        // Once a source needed normalization, its original PNG-wrapped bytes
        // are not a usable decoder fallback after a transient network error.
        if self.server.lock().unwrap().as_ref().is_some_and(|server|server.normalized.load(Ordering::Relaxed)){return false;}
        if self.disabled.swap(true,Ordering::Relaxed){return false;}
        if let Some(server)=self.server.lock().unwrap().take(){server.shutdown();}
        true
    }

    pub fn position(&self, position:f64) {
        if let Some(server)=self.server.lock().unwrap().as_ref() {
            server.position.store(position.max(0.0).to_bits(),Ordering::Relaxed);
        }
    }
    pub fn input(&self,input:&NetworkInput,position:f64,audio:bool,meter:Option<Arc<receive_rate::Meter>>,user_agent:&str,expected_duration:f64)->Option<NetworkInput> {
        // FFmpeg's Set-Cookie grammar includes domain/path rules; do not flatten
        // it into a global Cookie header or silently broaden its scope.
        if self.disabled.load(Ordering::Relaxed)||input.local||!input.hls||!input.cookies.is_empty(){return None;}
        let url=crate::network_video::playback_url(&input.path)?;
        if !matches!(url.scheme(),"http"|"https"){return None;}
        let mut slot=self.server.lock().unwrap();
        if slot.is_none(){*slot=Server::start().ok();if let Some(server)=slot.as_ref(){server.position.store(position.max(0.0).to_bits(),Ordering::Relaxed);}}
        let server=slot.as_ref()?;
        if let Some(meter)=&meter {meter.record(0,Instant::now());}
        *server.meter.lock().unwrap()=meter;
        let mut headers=input.headers.clone();
        if !headers.lines().any(|line|line.split_once(':').is_some_and(|(name,_)|name.trim().eq_ignore_ascii_case("user-agent"))) {
            if !headers.is_empty()&&!headers.ends_with('\n'){headers.push_str("\r\n");}
            headers.push_str(&format!("User-Agent: {user_agent}\r\n"));
        }
        let resource=Resource{url,headers,kind:Kind::Manifest,audio,plan:String::new(),expected_duration};
        let mut local=input.clone();
        local.path=PathBuf::from(server.register(resource));
        Some(local)
    }
}
impl Drop for Pool {
    fn drop(&mut self){if let Some(server)=self.server.get_mut().unwrap().as_ref(){server.shutdown();}}
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Kind { Manifest,Segment,Other }
#[derive(Clone)]
struct Resource {url:reqwest::Url,headers:String,kind:Kind,audio:bool,plan:String,expected_duration:f64}
impl Resource {
    fn manifest_key(&self)->String{format!("{:x}",Sha256::digest(format!("{}\n{}",self.url,self.headers).as_bytes()))}
    fn key(&self)->String {format!("{:x}",Sha256::digest(format!("{}\n{}\n{}",self.url,self.headers,self.kind as u8).as_bytes()))}
}
#[derive(Clone)]
struct Part {resource:Resource,start:f64,end:f64}
fn in_window(part:&Part,position:f64)->bool {part.end>position&&part.start<position+AHEAD}

struct State {written:u64,ready:bool,done:bool,status:u16,length:Option<u64>,error:bool,mime:String}
struct Entry {path:PathBuf,state:Mutex<State>,cancel:AtomicBool}
impl Drop for Entry {fn drop(&mut self){let _=std::fs::remove_file(&self.path);}}
struct Server {
    base:String,root:PathBuf,client:reqwest::blocking::Client,meter:Mutex<Option<Arc<receive_rate::Meter>>>,
    resources:Mutex<HashMap<String,Resource>>,plans:Mutex<HashMap<String,Vec<Part>>>,
    active:Mutex<HashMap<bool,String>>,cache:Mutex<HashMap<String,Arc<Entry>>>,
    position:AtomicU64,stop:AtomicBool,downloads:AtomicUsize,handlers:AtomicUsize,clients:Mutex<HashMap<usize,TcpStream>>,next_client:AtomicUsize,
    prefetch_enabled:AtomicBool,
    normalized:AtomicBool,
    manifests:Mutex<HashMap<String,ManifestSnapshot>>,
}
impl Drop for Server {
    fn drop(&mut self){self.cache.get_mut().unwrap().clear();let _=std::fs::remove_dir(&self.root);crate::app_cache::forget_task_cache(&self.root);}
}
impl Server {
    fn start()->Result<Arc<Self>,String> {
        let listener=TcpListener::bind(("127.0.0.1",0)).map_err(|e|e.to_string())?;
        listener.set_nonblocking(true).map_err(|e|e.to_string())?;
        let nonce=format!("{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
        let cache_base=if cfg!(test){std::env::temp_dir().join("UnityYAMLViewer-stream-buffer-tests")}else{crate::app_cache::network_root().join("stream-buffer")};
        let root=cache_base.join(&nonce);
        let client=reqwest::blocking::Client::builder().connect_timeout(Duration::from_secs(4)).timeout(Duration::from_secs(120)).build().map_err(|e|e.to_string())?;
        crate::app_cache::create_task_cache(&root).map_err(|e|e.to_string())?;
        let server=Arc::new(Self{
            base:format!("http://{}/{nonce}",listener.local_addr().map_err(|e|e.to_string())?),root,
            client,
            meter:Mutex::new(None),resources:Mutex::new(HashMap::new()),plans:Mutex::new(HashMap::new()),active:Mutex::new(HashMap::new()),cache:Mutex::new(HashMap::new()),
            position:AtomicU64::new(0.0f64.to_bits()),stop:AtomicBool::new(false),downloads:AtomicUsize::new(0),handlers:AtomicUsize::new(0),clients:Mutex::new(HashMap::new()),next_client:AtomicUsize::new(0),
            prefetch_enabled:AtomicBool::new(true),
            normalized:AtomicBool::new(false),
            manifests:Mutex::new(HashMap::new()),
        });
        let weak=Arc::downgrade(&server);
        std::thread::spawn(move||Self::listen(weak,listener));
        let weak=Arc::downgrade(&server);
        std::thread::spawn(move||loop {
            let Some(server)=weak.upgrade() else{break;};
            if server.stop.load(Ordering::Relaxed){break;}
            server.prefetch();drop(server);
            std::thread::sleep(Duration::from_millis(100));
        });
        Ok(server)
    }
    fn shutdown(&self){
        self.stop.store(true,Ordering::Relaxed);
        for stream in self.clients.lock().unwrap().values(){let _=stream.shutdown(std::net::Shutdown::Both);}
    }
    fn received(&self,bytes:usize){if let Some(meter)=self.meter.lock().unwrap().as_ref(){meter.record(bytes as u64,Instant::now());}}
    fn register(&self,resource:Resource)->String {
        let key=resource.key();let suffix=if resource.kind==Kind::Manifest{"m3u8"}else{"bin"};
        let address=format!("{}/{key}.{suffix}",self.base);
        self.resources.lock().unwrap().insert(format!("/{key}.{suffix}"),resource);
        address
    }
    fn request(&self,resource:&Resource,range:Option<&str>)->Result<reqwest::blocking::Response,String> {
        let mut request=self.client.get(resource.url.clone()).header(reqwest::header::ACCEPT,"*/*").header(reqwest::header::ACCEPT_ENCODING,"identity");
        for line in resource.headers.lines() {
            if let Some((name,value))=line.split_once(':') {
                let name=reqwest::header::HeaderName::from_bytes(name.trim().as_bytes()).map_err(|e|e.to_string())?;
                let value=reqwest::header::HeaderValue::from_str(value.trim()).map_err(|e|e.to_string())?;
                if name!=reqwest::header::CONTENT_LENGTH&&name!=reqwest::header::RANGE&&name!=reqwest::header::ACCEPT_ENCODING {
                    request=request.header(name,value);
                }
            }
        }
        if let Some(range)=range {request=request.header(reqwest::header::RANGE,range);}
        request.send().map_err(|e|e.without_url().to_string())
    }
    fn listen(weak:Weak<Self>,listener:TcpListener) {
        loop {
            let Some(server)=weak.upgrade() else{break;};
            if server.stop.load(Ordering::Relaxed){break;}
            match listener.accept() {
                Ok((mut stream,_))=>{
                    if server.handlers.fetch_add(1,Ordering::Relaxed)>=8 {
                        server.handlers.fetch_sub(1,Ordering::Relaxed);let _=empty(&mut stream,503);continue;
                    }
                    let id=server.next_client.fetch_add(1,Ordering::Relaxed);
                    if let Ok(cancel)=stream.try_clone(){server.clients.lock().unwrap().insert(id,cancel);}
                    std::thread::spawn(move||{
                        if let Err(error)=server.serve(&mut stream){if !server.stop.load(Ordering::Relaxed){crate::error_log::error("media_preview/hls_bridge",error);}}
                        server.clients.lock().unwrap().remove(&id);server.handlers.fetch_sub(1,Ordering::Relaxed);
                    });
                }
                Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>{drop(server);std::thread::sleep(Duration::from_millis(10));}
                Err(_)=>break,
            }
        }
    }
    fn serve(self:&Arc<Self>,stream:&mut TcpStream)->Result<(),String> {
        // Windows accepted sockets may inherit the listener's nonblocking mode.
        stream.set_nonblocking(false).map_err(|e|e.to_string())?;
        stream.set_read_timeout(Some(Duration::from_secs(3))).map_err(|e|e.to_string())?;
        stream.set_write_timeout(None).map_err(|e|e.to_string())?;
        let mut bytes=Vec::new();let mut buffer=[0u8;1024];
        while !bytes.windows(4).any(|v|v==b"\r\n\r\n") {
            let n=stream.read(&mut buffer).map_err(|e|e.to_string())?;
            if n==0{return Ok(());}if bytes.len()+n>16384{return Err("Invalid local HLS request".into());}bytes.extend_from_slice(&buffer[..n]);
        }
        let text=std::str::from_utf8(&bytes).map_err(|e|e.to_string())?;
        let mut first=text.lines().next().unwrap_or("").split_whitespace();
        if first.next()!=Some("GET"){return empty(stream,405);}
        let path=first.next().unwrap_or("");
        let nonce_path=self.base.split_once("127.0.0.1:").and_then(|(_,s)|s.split_once('/')).map(|(_,s)|format!("/{s}")).unwrap_or_default();
        let resource=path.strip_prefix(&nonce_path).and_then(|path|self.resources.lock().unwrap().get(path).cloned());
        let Some(resource)=resource else{return empty(stream,404);};
        let range=text.lines().find_map(|line|line.split_once(':').filter(|(name,_)|name.eq_ignore_ascii_case("range")).map(|(_,value)|value.trim()));
        if resource.kind==Kind::Manifest{return self.manifest(stream,&resource);}
        if resource.kind==Kind::Segment&&(range.is_none()||range.and_then(byte_range).is_some()) {
            self.active.lock().unwrap().insert(resource.audio,resource.plan.clone());
            if let Some(entry)=self.entry(&resource){return self.send_entry(stream,&entry,&resource,range.and_then(byte_range));}
        }
        self.direct(stream,&resource,range)
    }
    fn direct(&self,stream:&mut TcpStream,resource:&Resource,range:Option<&str>)->Result<(),String> {
        if resource.kind==Kind::Segment&&(range.is_none()||range.and_then(byte_range).is_some()){
            let mut response=match self.request(resource,None){Ok(response)=>response,Err(_)=>return redirect(stream,&resource.url)};
            if !response.status().is_success(){return empty(stream,response.status().as_u16());}
            let original_length=response.content_length();
            let original_mime=response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v|v.to_str().ok()).unwrap_or("application/octet-stream").to_owned();
            let (prefix,skip)=segment_prefix(&mut response)?;self.received(skip);
            let length=original_length.map(|length|length.saturating_sub(skip as u64));
            if skip>0{self.normalized.store(true,Ordering::Relaxed);}
            let mime=if skip>0{"video/mp2t"}else{&original_mime};
            let mut start=0;let mut limit=length.unwrap_or(u64::MAX);
            if let (Some((offset,end)),Some(length))=(range.and_then(byte_range),length.filter(|length|*length>0)){
                if offset>=length{return head_type(stream,416,Some(0),&format!("bytes */{length}"),mime);}
                start=offset;limit=end.map_or(length,|end|end.saturating_add(1).min(length));
                head_type(stream,206,Some(limit-start),&format!("bytes {start}-{}/{length}",limit-1),mime)?;
            }else{head_type(stream,200,length,"",mime)?;}
            let mut reader=std::io::Cursor::new(&prefix[skip..]).chain(response);
            let skipped=std::io::copy(&mut reader.by_ref().take(start),&mut std::io::sink()).map_err(|e|e.to_string())?;self.received(skipped as usize);
            let mut block=[0u8;BLOCK];let mut remaining=limit-start;
            while remaining>0{
                let count=remaining.min(block.len() as u64) as usize;let n=reader.read(&mut block[..count]).map_err(|e|e.to_string())?;
                if n==0{break;}self.received(n);write_wait(stream,&block[..n],&self.stop)?;remaining-=n as u64;
            }
            return Ok(());
        }
        let mut response=match self.request(resource,range){Ok(response)=>response,Err(_)=>return redirect(stream,&resource.url)};
        let content_range=response.headers().get(reqwest::header::CONTENT_RANGE).and_then(|v|v.to_str().ok()).unwrap_or("").to_owned();
        let mime=response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|value|value.to_str().ok()).unwrap_or("application/octet-stream");
        head_type(stream,response.status().as_u16(),response.content_length(),&content_range,mime)?;
        let mut block=[0u8;BLOCK];
        loop {let n=response.read(&mut block).map_err(|e|e.to_string())?;if n==0{break;}self.received(n);write_wait(stream,&block[..n],&self.stop)?;}
        Ok(())
    }
    fn manifest(&self,stream:&mut TcpStream,resource:&Resource)->Result<(),String> {
        let key=resource.manifest_key();
        let local=self.manifests.lock().unwrap().get(&key).cloned();
        let retained=if local.is_none(){retained_manifest(&key)}else{None};
        let required=retained.is_some();let saved=local.or(retained);
        if let Some((origin,text))=saved{
            // This snapshot was validated while probing PNG-wrapped media.
            // Keep required normalization active even before the first new segment arrives.
            if required{self.normalized.store(true,Ordering::Relaxed);}
            return self.send_manifest(stream,resource,origin,&text);
        }
        let response=match self.request(resource,None){Ok(response)=>response,Err(_)=>return redirect(stream,&resource.url)};
        if !response.status().is_success(){return empty(stream,response.status().as_u16());}
        let origin=response.url().clone();let mut bytes=Vec::new();
        if let Err(error)=response.take(MANIFEST_LIMIT+1).read_to_end(&mut bytes){crate::error_log::error("media_preview/hls_manifest",error);return redirect(stream,&resource.url);}
        if bytes.starts_with(&[0x1f,0x8b]) {
            let mut inflated=Vec::new();
            if flate2::read::GzDecoder::new(bytes.as_slice()).take(MANIFEST_LIMIT+1).read_to_end(&mut inflated).is_err(){return redirect(stream,&resource.url);}
            bytes=inflated;
        }
        if bytes.len() as u64>MANIFEST_LIMIT{return redirect(stream,&resource.url);}
        let text=match std::str::from_utf8(&bytes){Ok(text)=>text,Err(_)=>return redirect(stream,&resource.url)};
        if !text.trim_start_matches('\u{feff}').starts_with("#EXTM3U"){
            crate::error_log::error("media_preview/hls_manifest",format!("Expected HLS playlist, received {} bytes of non-playlist data (MIME/body not treated as playable media)",bytes.len()));
            return empty(stream,502);
        }
        if text.contains("#EXT-X-DEFINE:"){return redirect(stream,&resource.url);}
        self.send_manifest(stream,resource,origin,text)
    }
    fn send_manifest(&self,stream:&mut TcpStream,resource:&Resource,origin:reqwest::Url,text:&str)->Result<(),String>{
        let (rewritten,parts)=match self.rewrite(resource,&origin,text){Ok(result)=>result,Err(_)=>return redirect(stream,&resource.url)};
        let actual=parts.last().map_or(0.0,|part|part.end);
        if resource.expected_duration>0.0&&actual>0.0&&actual+(resource.expected_duration*0.05).max(5.0)<resource.expected_duration {
            crate::error_log::error("media_preview/hls_manifest",format!("Manifest duration changed: expected {:.3}s, received {actual:.3}s; using original input",resource.expected_duration));
            return redirect(stream,&resource.url);
        }
        if !parts.is_empty(){
            let mut manifests=self.manifests.lock().unwrap();
            if manifests.len()<8&&manifests.values().map(|(_,text)|text.len()).sum::<usize>()+text.len()<=4*1024*1024{
                manifests.insert(resource.manifest_key(),(origin,text.to_owned()));
            }
        }
        self.plans.lock().unwrap().insert(resource.key(),parts);
        head_type(stream,200,Some(rewritten.len() as u64),"","application/vnd.apple.mpegurl")?;
        stream.write_all(rewritten.as_bytes()).map_err(|e|e.to_string())
    }
    fn rewrite(&self,parent:&Resource,origin:&reqwest::Url,text:&str)->Result<(String,Vec<Part>),String> {
        let vod=text.lines().any(|line|line.trim()=="#EXT-X-ENDLIST");
        let byteranges=text.contains("#EXT-X-BYTERANGE");
        let mut output=String::new();let mut parts=Vec::new();let mut time=0.0;let mut duration=0.0;let mut variant=false;
        for line in text.trim_start_matches('\u{feff}').lines() {
            let trimmed=line.trim();
            if let Some(value)=trimmed.strip_prefix("#EXTINF:") {
                duration=value.split(',').next().unwrap_or("").parse::<f64>().ok().filter(|v|v.is_finite()&&*v>0.0).unwrap_or(0.0);
            }
            if trimmed.starts_with("#EXT-X-STREAM-INF:"){variant=true;}
            if !trimmed.is_empty()&&!trimmed.starts_with('#') {
                let kind=if variant{Kind::Manifest}else if vod&&!byteranges&&duration>0.0{Kind::Segment}else{Kind::Other};
                let child=child(parent,origin,trimmed,kind,parent.audio)?;
                if kind==Kind::Segment {parts.push(Part{resource:child.clone(),start:time,end:time+duration});}
                output.push_str(&self.register(child));output.push('\n');
                time+=duration;duration=0.0;variant=false;continue;
            }
            let mut rewritten=line.to_owned();let mut offset=0;
            while let Some(start)=rewritten[offset..].find("URI=\"").map(|i|i+offset+5) {
                let Some(end)=rewritten[start..].find('"').map(|i|i+start) else{break;};
                let kind=if trimmed.starts_with("#EXT-X-MEDIA:")||trimmed.starts_with("#EXT-X-I-FRAME-STREAM-INF:"){Kind::Manifest}else{Kind::Other};
                let child=child(parent,origin,&rewritten[start..end],kind,trimmed.contains("TYPE=AUDIO")||parent.audio)?;
                let address=self.register(child);rewritten.replace_range(start..end,&address);offset=start+address.len()+1;
            }
            output.push_str(&rewritten);output.push('\n');
        }
        Ok((output,parts))
    }
    fn entry(self:&Arc<Self>,resource:&Resource)->Option<Arc<Entry>> {
        let key=resource.key();let mut cache=self.cache.lock().unwrap();
        if let Some(entry)=cache.get(&key) {
            if !entry.state.lock().unwrap().error{return Some(entry.clone());}
            cache.remove(&key);return None;
        }
        if self.downloads.fetch_add(1,Ordering::Relaxed)>=3 {self.downloads.fetch_sub(1,Ordering::Relaxed);return None;}
        let entry=Arc::new(Entry{path:self.root.join(&key),state:Mutex::new(State{written:0,ready:false,done:false,status:200,length:None,error:false,mime:"application/octet-stream".into()}),cancel:AtomicBool::new(false)});
        cache.insert(key,entry.clone());drop(cache);
        let server=self.clone();let task=entry.clone();let resource=resource.clone();
        std::thread::spawn(move||{
            let result=server.download(&resource,&task);
            let mut state=task.state.lock().unwrap();state.ready=true;state.done=true;
            if result.is_err(){state.error=true;if state.written==0&&state.status==200{state.status=502;}}
            else if state.length.is_none(){state.length=Some(state.written);}
            server.downloads.fetch_sub(1,Ordering::Relaxed);
        });
        Some(entry)
    }
    fn download(&self,resource:&Resource,entry:&Entry)->Result<(),String> {
        let mut response=self.request(resource,None)?;
        let mut file=std::fs::File::create(&entry.path).map_err(|e|e.to_string())?;
        {let mut state=entry.state.lock().unwrap();state.status=response.status().as_u16();state.length=response.content_length();state.error=!response.status().is_success();
            state.mime=response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|value|value.to_str().ok()).unwrap_or("application/octet-stream").to_owned();}
        if !response.status().is_success(){return Err("Upstream HLS segment failed".into());}
        let (prefix,skip)=segment_prefix(&mut response)?;self.received(prefix.len());
        {let mut state=entry.state.lock().unwrap();
            if skip>0{self.normalized.store(true,Ordering::Relaxed);state.length=state.length.map(|length|length.saturating_sub(skip as u64));state.mime="video/mp2t".into();}
            state.ready=true;
        }
        file.write_all(&prefix[skip..]).map_err(|e|e.to_string())?;
        entry.state.lock().unwrap().written+=(prefix.len()-skip) as u64;
        let mut bytes=[0u8;BLOCK];
        loop {
            if self.stop.load(Ordering::Relaxed)||entry.cancel.load(Ordering::Relaxed){return Err("Cancelled".into());}
            let n=response.read(&mut bytes).map_err(|e|e.to_string())?;if n==0{break;}
            self.received(n);
            file.write_all(&bytes[..n]).map_err(|e|e.to_string())?;
            entry.state.lock().unwrap().written+=n as u64;
        }
        Ok(())
    }
    fn send_entry(&self,stream:&mut TcpStream,entry:&Entry,resource:&Resource,range:Option<(u64,Option<u64>)>)->Result<(),String> {
        let need_length=range.is_some_and(|(start,end)|start>0||end.is_some());
        loop {let state=entry.state.lock().unwrap();let ready=state.ready&&(!need_length||state.length.is_some()||state.done);drop(state);if ready{break;}if self.stop.load(Ordering::Relaxed){return Err("Cancelled".into());}std::thread::sleep(Duration::from_millis(5));}
        let mut offset=0;let mut limit=u64::MAX;
        {let state=entry.state.lock().unwrap();
            if state.status==502{return redirect(stream,&resource.url);}
            if state.status!=200{return empty(stream,state.status);}
            if let (Some((start,end)),Some(length))=(range,state.length.filter(|length|*length>0)){
                if start>=length{return head_type(stream,416,Some(0),&format!("bytes */{length}"),&state.mime);}
                offset=start;limit=end.map_or(length,|end|end.saturating_add(1).min(length));
                head_type(stream,206,Some(limit-start),&format!("bytes {start}-{}/{length}",limit-1),&state.mime)?;
            }else{head_type(stream,state.status,state.length,"",&state.mime)?;}
        }
        let mut file=std::fs::File::open(&entry.path).map_err(|e|e.to_string())?;
        let mut bytes=[0u8;BLOCK];
        loop {
            if offset>=limit{return Ok(());}
            let (available,done,error)={let state=entry.state.lock().unwrap();(state.written,state.done,state.error)};
            if offset<available {
                file.seek(SeekFrom::Start(offset)).map_err(|e|e.to_string())?;
                let count=(available-offset).min(BLOCK as u64).min(limit-offset) as usize;
                let n=file.read(&mut bytes[..count]).map_err(|e|e.to_string())?;
                if n>0{write_wait(stream,&bytes[..n],&self.stop)?;offset+=n as u64;continue;}
            }
            if done{return if error{Err("Incomplete HLS segment".into())}else{Ok(())};}
            if self.stop.load(Ordering::Relaxed){return Err("Cancelled".into());}
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    fn prefetch(self:&Arc<Self>) {
        if !self.prefetch_enabled.load(Ordering::Relaxed){return;}
        let position=f64::from_bits(self.position.load(Ordering::Relaxed));
        let active:HashSet<_>=self.active.lock().unwrap().values().cloned().collect();
        let plans=self.plans.lock().unwrap();
        let wanted:Vec<_>=plans.iter().filter(|(key,_)|active.contains(*key)).flat_map(|(_,parts)|parts.iter().filter(|part|in_window(part,position))).map(|part|part.resource.clone()).collect();
        drop(plans);
        let keys:HashSet<_>=wanted.iter().map(Resource::key).collect();
        self.cache.lock().unwrap().retain(|key,entry|{
            if keys.contains(key){return true;}
            // Leave a foreground reader's in-flight file alive until it closes.
            if Arc::strong_count(entry)<=2{entry.cancel.store(true,Ordering::Relaxed);}
            false
        });
        // One speculative transfer at a time; foreground requests get two slots.
        if self.downloads.load(Ordering::Relaxed)>0{return;}
        for resource in wanted {
            let missing=self.cache.lock().unwrap().get(&resource.key()).is_none();
            if missing {self.entry(&resource);break;}
        }
    }
}
fn child(parent:&Resource,origin:&reqwest::Url,value:&str,kind:Kind,audio:bool)->Result<Resource,String> {
    let url=origin.join(value).map_err(|e|e.to_string())?;
    if !matches!(url.scheme(),"http"|"https"){return Err("Unsupported HLS resource protocol".into());}
    Ok(Resource{url,headers:parent.headers.clone(),kind,audio,plan:parent.key(),expected_duration:parent.expected_duration})
}
fn write_wait(writer:&mut impl Write,bytes:&[u8],stop:&AtomicBool)->Result<(),String>{
    let mut offset=0;
    while offset<bytes.len(){
        if stop.load(Ordering::Relaxed){return Err("Cancelled".into());}
        match writer.write(&bytes[offset..]) {
            Ok(0)=>return Err("Local HLS connection closed".into()),
            Ok(count)=>offset+=count,
            Err(error) if error.kind()==std::io::ErrorKind::Interrupted=>{},
            Err(error) if matches!(error.kind(),std::io::ErrorKind::TimedOut|std::io::ErrorKind::WouldBlock)=>std::thread::sleep(Duration::from_millis(5)),
            Err(error)=>return Err(error.to_string()),
        }
    }
    Ok(())
}
fn byte_range(value:&str)->Option<(u64,Option<u64>)>{
    let (start,end)=value.strip_prefix("bytes=")?.split_once('-')?;
    let start=start.parse().ok()?;
    let end=if end.is_empty(){None}else{Some(end.parse::<u64>().ok()?)};
    if end.is_some_and(|end|end<start){return None;}Some((start,end))
}
fn head(stream:&mut TcpStream,status:u16,length:Option<u64>,range:&str)->Result<(),String>{head_type(stream,status,length,range,"application/octet-stream")}
fn head_type(stream:&mut TcpStream,status:u16,length:Option<u64>,range:&str,mime:&str)->Result<(),String> {
    let mut header=format!("HTTP/1.1 {status} Response\r\nConnection: close\r\nContent-Type: {mime}\r\n");
    if let Some(length)=length{header.push_str(&format!("Content-Length: {length}\r\n"));}
    if !range.is_empty(){header.push_str(&format!("Content-Range: {range}\r\nAccept-Ranges: bytes\r\n"));}
    header.push_str("\r\n");stream.write_all(header.as_bytes()).map_err(|e|e.to_string())
}
fn redirect(stream:&mut TcpStream,url:&reqwest::Url)->Result<(),String>{
    write!(stream,"HTTP/1.1 307 Temporary Redirect\r\nLocation: {url}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").map_err(|e|e.to_string())
}
fn empty(stream:&mut TcpStream,status:u16)->Result<(),String>{head(stream,status,Some(0),"")}

#[cfg(test)]
mod tests {
    use super::*;
    struct Origin {url:String,stop:Arc<AtomicBool>,thread:Option<std::thread::JoinHandle<()>>}
    impl Drop for Origin {fn drop(&mut self){self.stop.store(true,Ordering::Relaxed);if let Some(thread)=self.thread.take(){thread.join().unwrap();}}}
    fn origin(handler:impl Fn(&mut TcpStream,&str)+Send+Sync+'static)->Origin {
        let listener=TcpListener::bind(("127.0.0.1",0)).unwrap();listener.set_nonblocking(true).unwrap();
        let url=format!("http://{}",listener.local_addr().unwrap());let stop=Arc::new(AtomicBool::new(false));let done=stop.clone();let handler=Arc::new(handler);
        let thread=std::thread::spawn(move||while !done.load(Ordering::Relaxed){
            match listener.accept(){
                Ok((mut stream,_))=>{let handler=handler.clone();std::thread::spawn(move||{
                    stream.set_nonblocking(false).unwrap();
                    stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                    let mut reader=std::io::BufReader::new(&stream);let mut request=String::new();
                    loop {let mut line=String::new();if reader.read_line(&mut line).unwrap_or(0)==0{break;}request.push_str(&line);if line=="\r\n"{break;}}
                    if !request.is_empty(){handler(&mut stream,&request);}
                });}
                Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>std::thread::sleep(Duration::from_millis(5)),
                Err(_)=>break,
            }
        });
        Origin{url,stop,thread:Some(thread)}
    }
    fn body(stream:&mut TcpStream,status:u16,bytes:&[u8]){head(stream,status,Some(bytes.len() as u64),"").unwrap();let _=stream.write_all(bytes);}
    fn client()->reqwest::blocking::Client{reqwest::blocking::Client::builder().no_proxy().timeout(Duration::from_secs(5)).build().unwrap()}
    fn local(pool:&Pool,origin:&Origin)->NetworkInput{pool.input(&NetworkInput::new(PathBuf::from(format!("{}/index.m3u8",origin.url))),0.0,false,None,"Lavf/test",0.0).unwrap()}
    fn wait_for(mut check:impl FnMut()->bool){let until=Instant::now()+Duration::from_secs(5);while !check(){assert!(Instant::now()<until,"Background prefetch timed out");std::thread::sleep(Duration::from_millis(10));}}
    fn png_header()->Vec<u8>{
        let image=image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(1,1,image::Rgba([0,0,0,0])));
        let mut bytes=std::io::Cursor::new(Vec::new());image.write_to(&mut bytes,image::ImageFormat::Png).unwrap();bytes.into_inner()
    }
    fn test_packets()->Vec<u8>{
        (0..8).flat_map(|index|{let mut packet=vec![index as u8;188];packet[..4].copy_from_slice(&[0x47,0,16,0x10]);packet}).collect()
    }
    #[test]
    fn png_prefix_is_removed_only_when_followed_by_repeated_ts_packets(){
        let png=png_header();let packets=test_packets();let mut wrapped=png.clone();wrapped.extend_from_slice(&packets);
        let mut reader=wrapped.as_slice();let (head,offset)=segment_prefix(&mut reader).unwrap();
        let mut normalized=head[offset..].to_vec();reader.read_to_end(&mut normalized).unwrap();
        assert_eq!(offset,png.len());assert_eq!(normalized,packets);
        let mut reader=png.as_slice();let (head,offset)=segment_prefix(&mut reader).unwrap();assert_eq!(offset,0);assert_eq!(head,png);
        let mut reader=packets.as_slice();let (head,offset)=segment_prefix(&mut reader).unwrap();assert_eq!(offset,0);
        let mut raw=head;reader.read_to_end(&mut raw).unwrap();assert_eq!(raw,packets);
        let mut false_positive=png;false_positive.extend_from_slice(&[0x47;2048]);assert!(ts_after_png(&false_positive).is_none());
    }
    #[test]
    fn normalized_segment_ranges_and_content_length_use_unwrapped_bytes(){
        let packets=test_packets();let expected=packets.clone();let mut wrapped=png_header();wrapped.extend(packets);
        let origin=origin(move|stream,request|{
            if request.starts_with("GET /index.m3u8 "){body(stream,200,b"#EXTM3U\n#EXTINF:6,\nx.png\n#EXT-X-ENDLIST\n");}
            else{head_type(stream,200,Some(wrapped.len() as u64),"","image/png").unwrap();let _=stream.write_all(&wrapped);}
        });
        let pool=Pool::default();let local=local(&pool,&origin);let client=client();
        let text=client.get(local.path.to_str().unwrap()).send().unwrap().text().unwrap();let segment=text.lines().find(|line|line.starts_with("http://")).unwrap();
        let response=client.get(segment).send().unwrap();assert_eq!(response.content_length(),Some(expected.len() as u64));
        assert_eq!(response.headers()[reqwest::header::CONTENT_TYPE],"video/mp2t");assert_eq!(response.bytes().unwrap().as_ref(),expected);
        let response=client.get(segment).header("Range","bytes=188-375").send().unwrap();assert_eq!(response.status().as_u16(),206);
        assert_eq!(response.headers()[reqwest::header::CONTENT_RANGE],format!("bytes 188-375/{}",expected.len()));
        assert_eq!(response.bytes().unwrap().as_ref(),&expected[188..376]);
        assert_eq!(client.get(segment).header("Range","bytes=99999-").send().unwrap().status().as_u16(),416);
    }
    #[test]
    fn proxy_prefetches_thirty_seconds_coalesces_reads_and_moves_window_on_seek(){
        let requests=Arc::new(Mutex::new(HashMap::<String,usize>::new()));let counts=requests.clone();
        let origin=origin(move|stream,request|{
            let path=request.lines().next().unwrap().split_whitespace().nth(1).unwrap();
            *counts.lock().unwrap().entry(path.to_owned()).or_default()+=1;
            if path=="/index.m3u8" {
                let mut playlist="#EXTM3U\n#EXT-X-TARGETDURATION:6\n".to_owned();
                for index in 0..14{playlist.push_str(&format!("#EXTINF:6,\ns{index}.ts?token=a%2Fb\n"));}playlist.push_str("#EXT-X-ENDLIST\n");body(stream,200,playlist.as_bytes());
            }else{body(stream,200,b"encoded-segment");}
        });
        let pool=Pool::default();let local=local(&pool,&origin);let client=client();
        let playlist=client.get(local.path.to_str().unwrap()).send().unwrap().text().unwrap();
        let segments:Vec<_>=playlist.lines().filter(|line|!line.starts_with('#')&&!line.is_empty()).collect();
        for _ in 0..2{assert_eq!(client.get(segments[0]).header(reqwest::header::RANGE,"bytes=0-").send().unwrap().bytes().unwrap().as_ref(),b"encoded-segment");}
        wait_for(||requests.lock().unwrap().contains_key("/s4.ts?token=a%2Fb"));
        assert!(!requests.lock().unwrap().contains_key("/s5.ts?token=a%2Fb"));
        assert_eq!(requests.lock().unwrap().get("/s0.ts?token=a%2Fb"),Some(&1));
        pool.position(36.0);
        wait_for(||requests.lock().unwrap().contains_key("/s10.ts?token=a%2Fb"));
        assert!(!requests.lock().unwrap().contains_key("/s11.ts?token=a%2Fb"));
        wait_for(||pool.server.lock().unwrap().as_ref().unwrap().cache.lock().unwrap().len()<=5);
    }
    #[test]
    fn first_segment_streams_before_its_download_finishes(){
        let gate=Arc::new((Mutex::new(false),std::sync::Condvar::new()));let writer_gate=gate.clone();
        let origin=origin(move|stream,request|{
            if request.starts_with("GET /index.m3u8 "){body(stream,200,b"#EXTM3U\n#EXTINF:30,\ns0.ts\n#EXT-X-ENDLIST\n");return;}
            head(stream,200,Some((BLOCK*2) as u64),"").unwrap();stream.write_all(&vec![7;BLOCK]).unwrap();
            let (lock,changed)=&*writer_gate;let guard=lock.lock().unwrap();let _guard=changed.wait_timeout_while(guard,Duration::from_secs(4),|ready|!*ready).unwrap();
            let _=stream.write_all(&vec![9;BLOCK]);
        });
        let pool=Pool::default();let local=local(&pool,&origin);let client=client();
        let playlist=client.get(local.path.to_str().unwrap()).send().unwrap().text().unwrap();
        let segment=playlist.lines().find(|line|line.starts_with("http://")).unwrap();
        let mut response=client.get(segment).send().unwrap();let mut first=[0u8;1];response.read_exact(&mut first).unwrap();assert_eq!(first,[7]);
        assert!(*gate.0.lock().unwrap()==false);
        *gate.0.lock().unwrap()=true;gate.1.notify_all();
        let mut rest=Vec::new();response.read_to_end(&mut rest).unwrap();assert_eq!(rest.len()+1,BLOCK*2);
    }
    #[test]
    fn failed_segment_is_not_cached_as_success_and_next_request_can_recover(){
        let attempts=Arc::new(AtomicUsize::new(0));let calls=attempts.clone();
        let origin=origin(move|stream,request|{
            if request.starts_with("GET /index.m3u8 "){body(stream,200,b"#EXTM3U\n#EXTINF:30,\ns0.ts\n#EXT-X-ENDLIST\n");}
            else if calls.fetch_add(1,Ordering::Relaxed)==0{body(stream,503,b"retry");}else{body(stream,200,b"recovered");}
        });
        let pool=Pool::default();let local=local(&pool,&origin);let client=client();
        let playlist=client.get(local.path.to_str().unwrap()).send().unwrap().text().unwrap();
        let segment=playlist.lines().find(|line|line.starts_with("http://")).unwrap();
        assert_eq!(client.get(segment).send().unwrap().status().as_u16(),503);
        assert_eq!(client.get(segment).send().unwrap().bytes().unwrap().as_ref(),b"recovered");
    }
    #[test]
    fn real_ffmpeg_hls_audio_and_video_match_direct_playback_at_start_and_seek(){
        let ffmpeg=find_tool("ffmpeg").expect("FFmpeg required for HLS buffering regression");
        let fixture=std::env::temp_dir().join(format!("utv-buffer-fixture-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&fixture).unwrap();
        struct Cleanup(PathBuf);
        impl Drop for Cleanup{fn drop(&mut self){assert_eq!(self.0.parent(),Some(std::env::temp_dir().as_path()));let _=std::fs::remove_dir_all(&self.0);}}
        let _cleanup=Cleanup(fixture.clone());
        let generated=command(&ffmpeg).args(["-nostdin","-v","error","-f","lavfi","-i","testsrc2=size=64x48:rate=10:duration=4","-f","lavfi","-i","sine=frequency=500:duration=4","-c:v","libx264","-preset","ultrafast","-g","10","-sc_threshold","0","-c:a","aac","-f","hls","-hls_time","1","-hls_playlist_type","vod","-y"]).arg(fixture.join("index.m3u8")).output().unwrap();
        assert!(generated.status.success(),"{}",String::from_utf8_lossy(&generated.stderr));
        let source=fixture.clone();
        let manifest_reads=Arc::new(AtomicUsize::new(0));let reads=manifest_reads.clone();
        let origin=origin(move|stream,request|{
            let path=request.lines().next().unwrap().split_whitespace().nth(1).unwrap();
            let path=path.trim_start_matches('/').split('?').next().unwrap();
            let wrapped=path.starts_with("wrapped/");let name=path.strip_prefix("wrapped/").unwrap_or(path);
            let mapped=if wrapped&&name=="pan1.php"{"index.m3u8".to_owned()}
                else if wrapped&&name.ends_with(".image"){format!("{}.ts",name.trim_end_matches(".image"))}else{name.to_owned()};
            let name=mapped.as_str();
            if wrapped&&name=="index.m3u8"&&reads.fetch_add(1,Ordering::Relaxed)>=2{
                body(stream,200,b"{\"code\":201,\"msg\":\"parse failed\",\"url\":\"\"}");return;
            }
            if name.contains('/')||name.contains("..") {body(stream,404,b"");return;}
            match std::fs::read(source.join(name)){
                Ok(bytes) if wrapped=>{
                    let bytes=if name.ends_with(".ts"){let mut data=png_header();data.extend(bytes);data}
                        else{String::from_utf8(bytes).unwrap().replace(".ts",".image").into_bytes()};
                    head_type(stream,200,Some(bytes.len() as u64),"","image/png").unwrap();let _=stream.write_all(&bytes);
                },
                Ok(bytes)=>body(stream,200,&bytes),Err(_)=>body(stream,404,b"")
            }
        });
        let pool=Pool::default();let proxied=local(&pool,&origin);let original=format!("{}/index.m3u8",origin.url);
        let wrapped=NetworkInput::new(PathBuf::from(format!("{}/wrapped/pan1.php?token=fixture.m3u8",origin.url)));
        let ffprobe=find_tool("ffprobe").unwrap();let metadata=probe_data(&ffprobe,&wrapped.path,Some(&wrapped)).unwrap();
        assert!(metadata["streams"].as_array().unwrap().iter().any(|s|s["codec_name"]=="h264"&&s["width"]==64));
        assert!(metadata["streams"].as_array().unwrap().iter().any(|s|s["codec_name"]=="aac"));
        let wrapped_pool=Pool::default();let wrapped_local=wrapped_pool.input(&wrapped,0.0,false,None,&decoder_user_agent(&ffmpeg),4.0).unwrap();
        for seek in [0.0,1.3] {
            pool.position(seek);
            wrapped_pool.position(seek);
            for audio in [false,true] {
                let mut outputs=Vec::new();
                for address in [original.as_str(),proxied.path.to_str().unwrap(),wrapped_local.path.to_str().unwrap()] {
                    let mut cmd=command(&ffmpeg);cmd.args(["-nostdin","-v","error"]);
                    crate::network_video::remote_hls_options(&mut cmd);
                    let seek_text=seek.to_string();if seek>0.0{cmd.args(["-ss",&seek_text]);}cmd.args(["-i",address,"-t","0.5"]);
                    if audio{cmd.args(["-map","0:a:0","-vn","-af","aresample=48000:async=1:first_pts=0","-ar","48000","-ac","2","-f","s16le"]);}else{cmd.args(["-map","0:v:0","-an","-pix_fmt","yuv420p","-f","rawvideo"]);}
                    let decoded=cmd.arg("pipe:1").output().unwrap();
                    assert!(decoded.status.success(),"{}",String::from_utf8_lossy(&decoded.stderr));assert!(!decoded.stdout.is_empty(),"Empty decoded output: seek={seek}, audio={audio}, address={address}, stderr={}",String::from_utf8_lossy(&decoded.stderr));outputs.push(decoded.stdout);
                }
                assert!(outputs[0]==outputs[1],"HLS cache changed decoded media at {seek}s, audio={audio}: sizes {} vs {}, digests {:x} vs {:x}",outputs[0].len(),outputs[1].len(),Sha256::digest(&outputs[0]),Sha256::digest(&outputs[1]));
                assert!(outputs[0]==outputs[2],"PNG-wrapped HLS differs at {seek}s, audio={audio}");
            }
        }
        assert!(!pool.server.lock().unwrap().as_ref().unwrap().cache.lock().unwrap().is_empty(),"FFmpeg bypassed the compressed cache");
        assert!(!wrapped_pool.disable(),"Wrapped transport must not fall back to undecodable original PNG bytes");
        assert!(!wrapped_pool.disabled.load(Ordering::Relaxed));
        assert_eq!(manifest_reads.load(Ordering::Relaxed),2,"Playback should reuse the validated wrapped VOD playlist after probing");
        assert!(pool.disable(),"Ordinary HLS keeps its original-input fallback");
    }
    #[test]
    #[ignore = "Requires explicitly supplied expiring user HLS URL"]
    fn supplied_hls_uses_original_duration_and_decodes_past_twenty_seconds(){
        let url=std::env::var("UTV_TEST_HLS_URL").expect("UTV_TEST_HLS_URL is required");
        let ffmpeg=find_tool("ffmpeg").unwrap();let ffprobe=find_tool("ffprobe").unwrap();
        let input=NetworkInput::new(PathBuf::from(&url));
        let value=probe_data(&ffprobe,&input.path,Some(&input)).unwrap();
        let duration=value["format"]["duration"].as_str().unwrap().parse::<f64>().unwrap();
        let pool=Pool::default();let local=pool.input(&input,0.0,false,None,&decoder_user_agent(&ffmpeg),duration).unwrap();
        let mut outputs=Vec::new();
        for address in [url.as_str(),local.path.to_str().unwrap()] {
            let mut cmd=command(&ffmpeg);cmd.args(["-nostdin","-v","error"]);crate::network_video::remote_hls_options(&mut cmd);
            let output=cmd.args(["-i",address,"-t","24","-map","0:v:0","-an","-f","framehash","pipe:1"]).output().unwrap();
            let _=std::fs::write(format!("target/v1.4.4-user-hls-decode-{}.stderr.txt",outputs.len()),&output.stderr);
            assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
            let lines:Vec<_>=String::from_utf8(output.stdout).unwrap().lines().filter(|line|!line.starts_with('#')&&!line.trim().is_empty()).map(str::to_owned).collect();
            let _=std::fs::write(format!("target/v1.4.4-user-hls-frames-{}.txt",outputs.len()),lines.join("\n"));assert!(lines.len()>500,"Sample ended before the full 24-second decode");outputs.push(lines);
        }
        assert!(outputs[0]==outputs[1],"Cached user stream differs: {} vs {} decoded frames, first difference {:?}",outputs[0].len(),outputs[1].len(),outputs[0].iter().zip(&outputs[1]).position(|(a,b)|a!=b));
        assert!(!pool.server.lock().unwrap().as_ref().unwrap().cache.lock().unwrap().is_empty());
    }
    #[test]
    fn slow_local_request_survives_nonblocking_listener_accept(){
        let origin=origin(|stream,_|body(stream,200,b"#EXTM3U\n#EXTINF:1,\nx.ts\n#EXT-X-ENDLIST\n"));
        let pool=Pool::default();let input=local(&pool,&origin);let url=reqwest::Url::parse(input.path.to_str().unwrap()).unwrap();
        let mut stream=TcpStream::connect((url.host_str().unwrap(),url.port().unwrap())).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        write!(stream,"GET {} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",url.path()).unwrap();
        let mut response=String::new();stream.read_to_string(&mut response).unwrap();assert!(response.starts_with("HTTP/1.1 200"));assert!(response.contains("#EXTM3U"));
    }
    #[test]
    fn closing_buffer_interrupts_an_idle_client(){
        let origin=origin(|stream,_|body(stream,200,b"#EXTM3U\n#EXTINF:30,\nx.ts\n#EXT-X-ENDLIST\n"));
        let pool=Pool::default();let input=local(&pool,&origin);
        let address=reqwest::Url::parse(input.path.to_str().unwrap()).unwrap();
        let server=pool.server.lock().unwrap().as_ref().unwrap().clone();
        let _idle=TcpStream::connect((address.host_str().unwrap(),address.port().unwrap())).unwrap();
        wait_for(||!server.clients.lock().unwrap().is_empty());
        assert!(pool.disable());
        wait_for(||server.clients.lock().unwrap().is_empty()&&server.handlers.load(Ordering::Relaxed)==0);
    }
    #[test]
    fn paused_reader_timeouts_retry_without_discarding_partial_output(){
        struct Writer{attempts:usize,bytes:Vec<u8>}
        impl Write for Writer{
            fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{
                self.attempts+=1;
                if self.attempts==2{return Err(std::io::ErrorKind::TimedOut.into());}
                if self.attempts==3{return Err(std::io::ErrorKind::WouldBlock.into());}
                let count=bytes.len().min(2);self.bytes.extend_from_slice(&bytes[..count]);Ok(count)
            }
            fn flush(&mut self)->std::io::Result<()>{Ok(())}
        }
        let mut writer=Writer{attempts:0,bytes:Vec::new()};let stop=AtomicBool::new(false);
        write_wait(&mut writer,b"encoded-data",&stop).unwrap();assert_eq!(writer.bytes,b"encoded-data");
        stop.store(true,Ordering::Relaxed);assert!(write_wait(&mut writer,b"cancelled",&stop).is_err());
    }
    #[test]
    fn bridge_preserves_default_ffmpeg_user_agent_and_rejects_short_replacement_manifest(){
        let origin=origin(|stream,request|{
            if !request.to_ascii_lowercase().contains("user-agent: lavf/test") {body(stream,403,b"wrong agent");return;}
            body(stream,200,b"#EXTM3U\n#EXTINF:20,\nshort.ts\n#EXT-X-ENDLIST\n");
        });
        let pool=Pool::default();let input=NetworkInput::new(PathBuf::from(format!("{}/index.m3u8",origin.url)));
        let local=pool.input(&input,0.0,false,None,"Lavf/test",1469.2).unwrap();
        let client=reqwest::blocking::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).build().unwrap();
        let response=client.get(local.path.to_str().unwrap()).send().unwrap();
        assert_eq!(response.status().as_u16(),307);
        assert_eq!(response.headers().get(reqwest::header::LOCATION).unwrap().to_str().unwrap(),input.path.to_str().unwrap());
        assert!(pool.disable());assert!(!pool.disable());assert!(pool.input(&input,0.0,false,None,"Lavf/test",1469.2).is_none());
    }
    #[test]
    fn encryption_and_initialization_uris_keep_signed_queries_and_ranges_remain_passthrough(){
        let server=Server::start().unwrap();
        let parent=Resource{url:reqwest::Url::parse("https://example.org/v/index.m3u8").unwrap(),headers:"Referer: https://example.org/\r\n".into(),kind:Kind::Manifest,audio:false,plan:String::new(),expected_duration:0.0};
        let playlist="#EXTM3U\n#EXT-X-KEY:METHOD=AES-128,URI=\"key.bin?token=a%2Fb\"\n#EXT-X-MAP:URI=\"init.mp4\"\n#EXTINF:6,\n#EXT-X-BYTERANGE:100@0\nmedia.mp4\n#EXT-X-ENDLIST\n";
        let (rewritten,parts)=server.rewrite(&parent,&parent.url,playlist).unwrap();
        assert!(rewritten.contains("METHOD=AES-128"));
        assert!(rewritten.contains("#EXT-X-BYTERANGE:100@0"));
        assert!(parts.is_empty());
        let resources=server.resources.lock().unwrap();
        let key=resources.values().find(|resource|resource.url.path().ends_with("key.bin")).unwrap();
        assert_eq!(key.url.as_str(),"https://example.org/v/key.bin?token=a%2Fb");
        assert_eq!(key.headers,parent.headers);
        assert!(resources.values().all(|resource|resource.kind==Kind::Other));
        drop(resources);server.shutdown();
    }
    #[test]
    fn thirty_second_window_is_time_based_and_includes_whole_boundary_segments(){
        let resource=Resource{url:reqwest::Url::parse("https://example.org/x.ts").unwrap(),headers:String::new(),kind:Kind::Segment,audio:false,plan:String::new(),expected_duration:0.0};
        let parts:Vec<_>=(0..12).map(|n|Part{resource:resource.clone(),start:n as f64*6.0,end:(n+1) as f64*6.0}).collect();
        assert_eq!(parts.iter().filter(|p|in_window(p,0.0)).count(),5);
        assert_eq!(parts.iter().filter(|p|in_window(p,7.0)).map(|p|p.start).collect::<Vec<_>>(),vec![6.0,12.0,18.0,24.0,30.0,36.0]);
    }
}
