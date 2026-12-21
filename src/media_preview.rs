//! External FFmpeg decoding with bounded frame/audio queues. No codec is bundled.
mod lyrics;
pub(crate) mod desktop_lyrics;
pub(crate) mod audio_mini;
pub(crate) fn load_lyrics_text(source:&str)->Result<String,String>{lyrics::load_text(source)}
use crate::network_video::{Format as NetworkFormat, Input as NetworkInput};
use std::{io::{Read,BufRead}, path::{Path,PathBuf}, process::{Child,Stdio}, sync::{Arc,Mutex,mpsc,atomic::{AtomicBool,AtomicU32,Ordering}}, time::{Duration,Instant}};
use eframe::egui;
use crate::media_tools::{command,find_tool};
mod receive_rate;
mod buffering;
mod stream_buffer;
mod timing;
pub(crate) mod floating;
mod subtitle_editor;
mod subtitle_overlay;
pub(crate) mod edit_audio;

fn compact_error(error:&str)->String {error.lines().map(str::trim_end).filter(|line|!line.trim().is_empty()).collect::<Vec<_>>().join("\n")}
fn placeholder_video(info:&Info)->bool {
    info.video==Some([1,1])&&!info.audio&&matches!(info.video_codec.as_str(),"png"|"mjpeg"|"gif"|"webp"|"bmp")
}
fn text_input_active(ctx:&egui::Context)->bool{
    ctx.memory(|memory|memory.focused()).is_some_and(|id|egui::TextEdit::load_state(ctx,id).is_some())
}

pub(crate) fn keep_controls_visible(ctx:&egui::Context){
    if floating::controls_locked(ctx){return;}
    let now=ctx.input(|input|input.time);
    let id=egui::Id::new(("media_last_motion",ctx.viewport_id()));
    ctx.data_mut(|data|data.insert_temp(id,now));
}
pub fn fullscreen_controls_visible(ctx:&egui::Context)->bool {
    if floating::controls_locked(ctx){let id=egui::Id::new(("media_last_motion",ctx.viewport_id()));ctx.data_mut(|data|data.remove::<f64>(id));return false;}
    let screen=ctx.content_rect();
    if floating::is_window(ctx) && !ctx.input(|input| input.pointer.hover_pos().is_some_and(|pos|screen.contains(pos))) { return false; }
    let (now, active) = ctx.input(|input| {
        let active = input.pointer.any_down() || input.events.iter().any(|event| match event {
            egui::Event::Key { pressed: true, key, .. } => !matches!(
                key, egui::Key::ArrowLeft | egui::Key::ArrowRight | egui::Key::ArrowUp | egui::Key::ArrowDown
            ),
            egui::Event::PointerMoved(_) | egui::Event::MouseWheel { .. } | egui::Event::Text(_) => true,
            _ => false,
        });
        (input.time, active)
    });
    let editing=text_input_active(ctx) || egui::Popup::is_any_open(ctx);
    let id=egui::Id::new(("media_last_motion",ctx.viewport_id()));
    let last=ctx.data_mut(|data|{let last=if active||editing{now}else{data.get_temp::<f64>(id).unwrap_or(now)};data.insert_temp(id,last);last});
    let visible=now-last<1.0;
    if visible{ctx.request_repaint_after(Duration::from_secs_f64((1.0-(now-last)).max(0.001)));}
    visible
}
fn fullscreen_id(ctx:&egui::Context)->egui::Id {egui::Id::new(("media_fullscreen",ctx.viewport_id()))}
pub fn is_fullscreen(ctx:&egui::Context)->bool {let id=fullscreen_id(ctx);ctx.data(|data|data.get_temp::<bool>(id)).unwrap_or(false)}
pub fn set_fullscreen(ctx:&egui::Context,fullscreen:bool) {set_fullscreen_for(ctx,ctx.viewport_id(),fullscreen);}
pub(crate) fn set_fullscreen_for(ctx:&egui::Context,target:egui::ViewportId,fullscreen:bool) {
    let exclusive=egui::Id::new("media_exclusive_fullscreen");
    let previous=ctx.data(|data|data.get_temp::<egui::ViewportId>(exclusive));
    if fullscreen {
        if let Some(previous)=previous.filter(|previous|*previous!=target) {
            ctx.data_mut(|data|data.insert_temp(egui::Id::new(("media_fullscreen",previous)),false));
            ctx.send_viewport_cmd_to(previous,egui::ViewportCommand::Fullscreen(false));
            floating::restore_geometry(ctx,previous);
            ctx.request_repaint_of(previous);
        }
    }
    let now=ctx.input(|input|input.time);
    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new(("media_fullscreen",target)),fullscreen);
        data.insert_temp(egui::Id::new(("media_last_motion",target)),now);
        if fullscreen {data.insert_temp(exclusive,target);} else if previous==Some(target){data.remove::<egui::ViewportId>(exclusive);}
    });
    ctx.send_viewport_cmd_to(target,egui::ViewportCommand::Fullscreen(fullscreen));
    if !fullscreen{floating::restore_geometry(ctx,target);}
    ctx.request_repaint_of(target);
}

fn fullscreen_button(ui:&mut egui::Ui,fullscreen:bool)->bool {
    let response=ui.add_sized([28.0,28.0],egui::Button::new(""));
    let rect=response.rect;
    let color=ui.visuals().text_color();let bounds=rect.shrink(6.0);let length=4.0;
    for (corner,dx,dy) in [(bounds.left_top(),1.0,1.0),(bounds.right_top(),-1.0,1.0),(bounds.left_bottom(),1.0,-1.0),(bounds.right_bottom(),-1.0,-1.0)] {
        let corner=if fullscreen{corner+egui::vec2(dx,dy)*length}else{corner};
        let direction=if fullscreen{-1.0}else{1.0};
        ui.painter().line_segment([corner+egui::vec2(dx*length*direction,0.0),corner],egui::Stroke::new(1.5_f32,color));
        ui.painter().line_segment([corner,corner+egui::vec2(0.0,dy*length*direction)],egui::Stroke::new(1.5_f32,color));
    }
    response.on_hover_text(crate::localization::tr(if fullscreen{"退出全屏 (F11 / Esc)"}else{"全屏播放 (F11)"})).clicked()
}

pub fn is_media(path:&Path)->bool {
    if crate::remote_file::is_hls(path) { return true; }
    let known=matches!(path.extension().and_then(|e|e.to_str()).unwrap_or("").to_ascii_lowercase().as_str(),
        "mp3"|"wav"|"ogg"|"oga"|"flac"|"aac"|"m4a"|"wma"|"opus"|"aiff"|"aif"|"gif"|"mp4"|"m4v"|"mkv"|"webm"|"mov"|"avi"|"wmv"|"flv"|"mpeg"|"mpg"|"ts"|"mts"|"m2ts"|"3gp");
    known || has_media_header(path)
}
fn has_media_header(path:&Path)->bool {
    use std::{collections::HashMap,sync::OnceLock,time::SystemTime};
    type Entry=(u64,Option<SystemTime>,bool);
    static CACHE:OnceLock<Mutex<HashMap<PathBuf,Entry>>>=OnceLock::new();
    let Ok(metadata)=std::fs::metadata(path) else{return false};
    if !metadata.is_file(){return false;}
    let stamp=(metadata.len(),metadata.modified().ok());
    let cache=CACHE.get_or_init(||Mutex::new(HashMap::new()));
    if let Some(entry)=cache.lock().unwrap().get(path) {if (entry.0,entry.1)==stamp{return entry.2;}}
    let result=std::fs::File::open(path).ok().and_then(|mut file| {
        let mut header=[0u8;4096];let count=file.read(&mut header).ok()?;
        Some(is_mp4_header(&header[..count]))
    }).unwrap_or(false);
    let mut cache=cache.lock().unwrap();if cache.len()>=256{cache.clear();}cache.insert(path.to_owned(),(stamp.0,stamp.1,result));result
}
fn is_mp4_header(bytes:&[u8])->bool {
    let mut offset=0;
    while offset+8<=bytes.len() {
        let size=u32::from_be_bytes(bytes[offset..offset+4].try_into().unwrap()) as usize;
        let kind=&bytes[offset+4..offset+8];
        if size<8 {return false;}
        if kind==b"ftyp" {
            if size<16 || offset+size>bytes.len(){return false;}
            let brands=std::iter::once(&bytes[offset+8..offset+12]).chain(bytes[offset+16..offset+size].chunks_exact(4));
            return brands.into_iter().any(|brand|matches!(brand,b"isom"|b"iso2"|b"iso3"|b"iso4"|b"iso5"|b"iso6"|b"mp41"|b"mp42"|b"avc1"|b"M4V "|b"M4A "|b"qt  "|b"dash"|b"3gp4"|b"3gp5"|b"3gp6"));
        }
        if !matches!(kind,b"free"|b"skip"|b"wide") || size>bytes.len()-offset{return false;}
        offset+=size;
    }
    false
}
#[derive(Clone)]
pub(crate) struct AudioTrack {end:Option<f64>,codec:String,rate:u64,channels:u64,layout:String,sample_format:String,depth:Option<u64>,profile:String,bit_rate:u64,index:u64,label:String,default:bool,ordinal:usize,language_name:Option<&'static str>,details:String}
impl AudioTrack {
    fn display_label(&self)->String {
        match self.language_name {
            Some(name)=>format!("{}.{} · {}",self.ordinal,crate::localization::tr(name),self.details),
            None=>self.label.clone(),
        }
    }
}
pub(crate) fn audio_language_name(title:&str,language:&str)->Option<&'static str> {
    fn identify(value:&str)->Option<&'static str> {
        match value.trim().to_lowercase().replace('_', "-").as_str() {
            "en" | "eng" | "english" | "英语" | "英語"=>Some("英语"),
            "cmn" | "zh-cmn" | "mandarin" | "mandarin chinese" | "国语" | "國語" | "普通话" | "普通話"=>Some("国语"),
            "yue" | "zh-yue" | "cantonese" | "cantonese chinese" | "粤语" | "粵語" | "广东话" | "廣東話"=>Some("粤语"),
            "zh" | "zho" | "chi" | "chinese" | "中文"=>Some("中文"),
            "ja" | "jpn" | "japanese" | "日本語" | "日语" | "日語"=>Some("日语"),
            "ko" | "kor" | "korean" | "한국어" | "韩语" | "韓語"=>Some("韩语"),
            "de" | "deu" | "ger" | "german" | "deutsch"=>Some("德语"),
            "fr" | "fra" | "fre" | "french" | "français"=>Some("法语"),
            "es" | "spa" | "spanish" | "español"=>Some("西班牙语"),
            "it" | "ita" | "italian" | "italiano"=>Some("意大利语"),
            "pt" | "por" | "portuguese" | "português"=>Some("葡萄牙语"),
            "ru" | "rus" | "russian" | "русский"=>Some("俄语"),
            "ar" | "ara" | "arabic"=>Some("阿拉伯语"),
            "hi" | "hin" | "hindi"=>Some("印地语"),
            "th" | "tha" | "thai"=>Some("泰语"),
            "vi" | "vie" | "vietnamese"=>Some("越南语"),
            "id" | "ind" | "indonesian"=>Some("印度尼西亚语"),
            "ms" | "msa" | "may" | "malay"=>Some("马来语"),
            "und"=>Some("未标注语言"), "mul"=>Some("多种语言"),
            "zxx"=>Some("无语言内容"), _=>None,
        }
    }
    // A recognized track name may correct an inconsistent container language tag.
    identify(title).or_else(|| {
        let normalized=language.trim().to_lowercase().replace('_', "-");
        identify(&normalized).or_else(|| {
            if normalized.starts_with("zh-yue-") { Some("粤语") }
            else if normalized.starts_with("zh-cmn-") { Some("国语") }
            else { normalized.split_once('-').and_then(|(base,_)|identify(base)) }
        })
    })
}
#[derive(Clone)]
struct Info { subtitle_cache_identity:Option<String>, network_video:Option<NetworkInput>, network_audio:Option<NetworkInput>, variants:(Vec<NetworkFormat>,Vec<NetworkFormat>), stream_title:Option<String>,audio_tags:Vec<(String,String)>,video_details:Vec<(String,String)>,reported_fps:Option<f64>,subtitles:Vec<crate::subtitle_player::Source>,gif:Option<crate::gif_playback::Metadata>,ffmpeg:PathBuf,ffprobe:PathBuf,duration:f64,start_time:f64,video:Option<[usize;2]>,audio:bool,channels:usize,sample_rate:u64,bits:u64,source_channels:u64,file_size:u64,fps:f64,audio_tracks:Vec<AudioTrack>,video_codec:String,pixel_format:String,container:String,bit_rate:u64,subtitle_count:usize,sample_aspect:String,video_bits:Option<u64>,dynamic_range:String,color_transfer:String }
pub(crate) fn hls_input_options(command: &mut std::process::Command, path: &Path) {
    if crate::remote_file::is_hls(path) {
        crate::network_video::remote_hls_options(command);
        command.args(["-protocol_whitelist", "http,https,tcp,tls,crypto", "-rw_timeout", "15000000", "-f", "hls"]);
    } else if cached_hls(path) {
        command.args(["-protocol_whitelist", "file", "-f", "hls"]);
    }
}

fn cached_hls(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("m3u8"))
        && crate::remote_file::is_cached(path)
}

fn container_title(tags: &serde_json::Value) -> Option<&str> {
    tags.as_object()?.iter().find_map(|(name, value)| {
        if name.eq_ignore_ascii_case("title") { value.as_str() } else { None }
    })
}

fn probe_stream_title(data: &serde_json::Value) -> Option<String> {
    use crate::remote_file::clean_title;
    if let Some(title) = container_title(&data["format"]["tags"]).and_then(clean_title) {
        return Some(title);
    }
    let mut titles = data["programs"].as_array()?.iter()
        .filter_map(|program| container_title(&program["tags"]).and_then(clean_title));
    let title = titles.next()?;
    titles.all(|other| other == title).then_some(title)
}

fn probe_data(ffprobe: &Path, path: &Path, input: Option<&NetworkInput>) -> Result<serde_json::Value, String> {
    let result=probe_data_once(ffprobe,path,input);
    let image_stream=result.as_ref().is_ok_and(|data|data["streams"].as_array().is_some_and(|streams|
        streams.iter().any(|stream|matches!(stream["codec_name"].as_str(),Some("png"|"mjpeg"|"webp"|"bmp")))
            &&!streams.iter().any(|stream|stream["codec_type"]=="audio")));
    if image_stream||result.is_err() {
        if let Some(input)=input.filter(|input|input.hls&&!input.local){
            let pool=stream_buffer::Pool::default();
            if let Some(local)=pool.probe_input(input,&stream_buffer::decoder_user_agent(ffprobe)){
                let compatible=probe_data_once(ffprobe,&local.path,Some(&local));
                if compatible.is_ok(){pool.retain_probe_manifests();}
                if compatible.is_ok()||result.is_ok(){return compatible;}
            }
        }
    }
    result
}
fn probe_data_once(ffprobe: &Path, path: &Path, input: Option<&NetworkInput>) -> Result<serde_json::Value, String> {
    let mut probe = command(ffprobe);
    probe.args(["-v", "error", "-show_streams", "-show_format", "-of", "json"]);
    if input.is_some_and(|input|crate::network_video::is_realtime(&input.path)) {
        probe.args(["-analyzeduration","5000000","-probesize","5000000"]);
    }
    if input.map_or_else(|| crate::remote_file::is_hls(path), |input| input.hls) { probe.arg("-show_programs"); }
    if let Some(input) = input { input.options(&mut probe); } else { hls_input_options(&mut probe, path); }
    probe.arg(path);
    let output = if input.is_some_and(|input|crate::network_video::is_realtime(&input.path)) {
        realtime_probe_output(&mut probe)?
    } else { probe.output().map_err(|error|error.to_string())? };
    if !output.status.success() { return Err(String::from_utf8_lossy(&output.stderr).into()); }
    serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())
}

fn realtime_probe_output(command: &mut std::process::Command) -> Result<std::process::Output,String> {
    let mut child=command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|error|error.to_string())?;
    fn capture(reader: impl Read + Send + 'static) -> std::thread::JoinHandle<std::io::Result<Vec<u8>>> {
        std::thread::spawn(move||{
            let mut limited=reader.take(2*1024*1024);let mut bytes=Vec::new();limited.read_to_end(&mut bytes)?;
            std::io::copy(&mut limited.into_inner(),&mut std::io::sink())?;Ok(bytes)
        })
    }
    let stdout=capture(child.stdout.take().expect("piped stdout"));
    let stderr=capture(child.stderr.take().expect("piped stderr"));
    let started=Instant::now();
    let status=loop {
        match child.try_wait() {
            Ok(Some(status))=>break Ok(status),
            Ok(None) if started.elapsed()<Duration::from_secs(20)=>std::thread::sleep(Duration::from_millis(50)),
            result=>{
                let _=child.kill();let _=child.wait();
                break Err(match result {
                    Err(error)=>error.to_string(),
                    _=>crate::localization::tr("网络流读取超时，请检查频道地址、网络线路及组播接收条件。").to_owned(),
                });
            }
        }
    };
    let stdout=stdout.join().map_err(|_|"Probe output reader failed".to_owned())?.map_err(|error|error.to_string())?;
    let stderr=stderr.join().map_err(|_|"Probe error reader failed".to_owned())?.map_err(|error|error.to_string())?;
    Ok(std::process::Output{status:status?,stdout,stderr})
}

fn direct_variants(data: &serde_json::Value, input: &NetworkInput) -> (Vec<NetworkFormat>, Vec<NetworkFormat>) {
    let mut video = Vec::new();
    let mut audio = Vec::new();
    if let Some(streams) = data["streams"].as_array() {
        for stream in streams {
            let Some(index) = stream["index"].as_u64() else { continue; };
            let mut input = input.clone();
            input.stream = Some(index);
            if stream["codec_type"] == "video" && stream["disposition"]["attached_pic"] != 1 {
                let label = format!("{} × {} · #{}", stream["width"], stream["height"], index);
                video.push(NetworkFormat { id: format!("direct/video/{index}"), label, input: Some(input), language: String::new(), separate_audio: true });
            } else if stream["codec_type"] == "audio" {
                let language = crate::network_video::language_key(stream["tags"]["language"].as_str().unwrap_or_default());
                let name = stream["tags"]["title"].as_str().or_else(||stream["tags"]["language"].as_str())
                    .or_else(||stream["codec_name"].as_str()).unwrap_or("—");
                audio.push(NetworkFormat { id: format!("direct/audio/{index}"), label: format!("{name} · #{index}"), input: Some(input), language, separate_audio: false });
            }
        }
    }
    let separate = input.hls && (video.len() > 1 ||
        audio.iter().filter(|track| !track.language.is_empty()).map(|track| &track.language).collect::<std::collections::HashSet<_>>().len() > 1);
    if !separate {
        for format in &mut video { format.separate_audio = false; }
        audio.clear();
    }
    (video, audio)
}

fn probe(path: &Path, video_input: Option<NetworkInput>, audio_input: Option<NetworkInput>, discover: bool) -> Result<Info, String> {
    probe_with_live(path,video_input,audio_input,discover,false)
}

pub(crate) fn song_cache_info(input: &NetworkInput) -> Result<(String, f64), String> {
    let info = probe(&input.path, Some(input.clone()), None, false)?;
    if info.video.is_none() && info.audio && info.duration.is_finite() && info.duration > 0.0 {
        if let Some(track) = info.audio_tracks.first() {
            return Ok((track.codec.clone(), info.duration));
        }
    }
    Err(crate::localization::tr("缓存结果不完整。").into())
}

fn probe_number(value:&serde_json::Value)->Option<f64>{
    value.as_f64().or_else(||value.as_str()?.parse().ok()).filter(|value|value.is_finite())
}
fn audio_track_end(stream:&serde_json::Value,origin:f64)->Option<f64>{
    let duration=probe_number(&stream["duration"]).or_else(||{
        let ticks=probe_number(&stream["duration_ts"])?;
        let (num,den)=stream["time_base"].as_str()?.split_once('/')?;
        Some(ticks*num.parse::<f64>().ok()?/den.parse::<f64>().ok()?)
    })?;
    if !duration.is_finite()||duration<=0.0{return None;}
    let end=probe_number(&stream["start_time"]).unwrap_or(origin)-origin+duration;
    (end.is_finite()&&end>0.0).then_some(end)
}

fn probe_with_live(path: &Path, video_input: Option<NetworkInput>, audio_input: Option<NetworkInput>, discover: bool, allow_live: bool) -> Result<Info, String> {
    let ffmpeg=find_tool("ffmpeg").ok_or("未安装 FFmpeg，请前往第三方支持安装。")?;
    let ffprobe=find_tool("ffprobe").ok_or("未安装 ffprobe，请前往第三方支持安装。")?;
    let data = probe_data(&ffprobe, path, video_input.as_ref())?;
    let variants = video_input.as_ref().filter(|_| discover).map(|input| direct_variants(&data, input)).unwrap_or_default();
    let mut streams = data["streams"].as_array().ok_or("无法读取媒体流")?.clone();
    let mut audio_origin=probe_number(&data["format"]["start_time"]).unwrap_or(0.0);
    if let Some(index) = video_input.as_ref().and_then(|input| input.stream) {
        streams.retain(|stream| stream["codec_type"] != "video" || stream["index"].as_u64() == Some(index));
    }
    if let Some(input) = &audio_input {
        streams.retain(|stream| stream["codec_type"] != "audio");
        let audio_data = if input.path == path && video_input.as_ref().is_some_and(|video| video.headers == input.headers) {
            data.clone()
        } else {
            probe_data(&ffprobe, &input.path, Some(input))?
        };
        let audio = audio_data["streams"].as_array().and_then(|streams| streams.iter().find(|stream|
            stream["codec_type"] == "audio" && input.stream.is_none_or(|index| stream["index"].as_u64() == Some(index))))
            .ok_or("无法读取媒体流")?;
        audio_origin=probe_number(&audio_data["format"]["start_time"]).unwrap_or(0.0);
        streams.push(audio.clone());
    }
    let stream_title = (video_input.is_some() || crate::remote_file::is_hls(path)).then(|| probe_stream_title(&data)).flatten();
    let mut audio_tags=Vec::new();
    if let Some(tags)=data["format"]["tags"].as_object() {
        for (label,key) in [("标题","title"),("艺术家","artist"),("专辑","album"),("专辑艺术家","album_artist"),("作曲者","composer"),("曲目编号","track"),("流派","genre"),("日期","date"),("版权","copyright")] {
            if let Some(value)=tags.iter().find(|(name,_)|name.eq_ignore_ascii_case(key)).and_then(|(_,value)|value.as_str()).filter(|value|!value.trim().is_empty()) {
                audio_tags.push((label.to_owned(),value.to_owned()));
            }
        }
    }
    let audio_tracks=streams.iter().filter(|s|s["codec_type"]=="audio").enumerate().map(|(ordinal,s)| {
        let index=s["index"].as_u64().unwrap_or(ordinal as u64);
        let language=s["tags"]["language"].as_str().filter(|v|!v.is_empty()).unwrap_or("und");
        let title=s["tags"]["title"].as_str().map(str::trim).filter(|v|!v.is_empty())
            .or_else(||s["tags"]["handler_name"].as_str().map(str::trim).filter(|v|!v.is_empty())).unwrap_or("");
        let codec=s["codec_name"].as_str().unwrap_or("—").to_owned();
        let rate=s["sample_rate"].as_str().and_then(|s|s.parse().ok()).unwrap_or(0);
        let channels=s["channels"].as_u64().unwrap_or(0);let default=s["disposition"]["default"]==1;
        let description=if title.is_empty(){language.to_owned()}else{format!("{title} ({language})")};
        let depth=s["bits_per_raw_sample"].as_str().and_then(|v|v.parse::<u64>().ok()).filter(|v|*v>0)
            .or_else(||s["bits_per_sample"].as_u64().filter(|v|*v>0));
        AudioTrack {end:audio_track_end(s,audio_origin),codec:codec.clone(),rate,channels,layout:s["channel_layout"].as_str().unwrap_or("未知").to_owned(),
            sample_format:s["sample_fmt"].as_str().unwrap_or("未知").to_owned(),depth,profile:s["profile"].as_str().unwrap_or("未知").to_owned(),bit_rate:s["bit_rate"].as_str().and_then(|v|v.parse::<u64>().ok()).or_else(||s["bit_rate"].as_u64()).unwrap_or(0),index,label:format!("{} · {description} · {codec} · {rate} Hz · {channels} ch",ordinal+1),default,
            ordinal:ordinal+1,language_name:audio_language_name(title,language),details:format!("{codec} · {rate} Hz · {channels} ch")}
    }).collect();
    let video_stream=streams.iter().find(|s|s["codec_type"]=="video" && s["disposition"]["attached_pic"]!=1);
    let reported_fps=video_stream.and_then(|stream|stream["avg_frame_rate"].as_str()).and_then(|rate| {
        let (numerator,denominator)=rate.split_once('/')?;
        let rate=numerator.parse::<f64>().ok()?/denominator.parse::<f64>().ok()?;
        (rate.is_finite() && rate>0.0).then_some(rate)
    });
    let mut video_details=Vec::new();
    if let Some(stream)=video_stream {
        for (label,key) in [("编码配置","profile"),("编码标记","codec_tag_string"),("颜色空间","color_space"),("色域原色","color_primaries"),("颜色范围","color_range"),("场序","field_order"),("显示宽高比","display_aspect_ratio")] {
            let value=stream[key].as_str().filter(|v|!v.is_empty() && !matches!(*v,"unknown"|"N/A"|"unspecified"));
            video_details.push((label.to_owned(),value.unwrap_or("未知").to_owned()));
        }
        if let (Some(width),Some(height))=(stream["width"].as_u64(),stream["height"].as_u64()) {
            video_details.push(("源分辨率".to_owned(),format!("{width} × {height}")));
        }
    }
    let video_codec=video_stream.and_then(|s|s["codec_name"].as_str()).unwrap_or("—").to_owned();
    let pixel_format=video_stream.and_then(|s|s["pix_fmt"].as_str()).unwrap_or("—").to_owned();
    let sample_aspect=video_stream.and_then(|s|s["sample_aspect_ratio"].as_str()).filter(|v|*v!="N/A" && *v!="0:1").unwrap_or("未知").to_owned();
    let color_transfer=video_stream.and_then(|s|s["color_transfer"].as_str()).unwrap_or("unknown").to_owned();
    let dynamic_range=match color_transfer.as_str() {"smpte2084"=>"HDR (PQ)","arib-std-b67"=>"HDR (HLG)","bt709"|"gamma22"|"gamma28"|"smpte170m"|"smpte240m"|"iec61966-2-1"|"bt2020-10"|"bt2020-12"=>"SDR",_=>"未知"}.to_owned();
    // Pixel-format descriptors report per-component precision, unlike container
    // or decoder output sample sizes. Missing descriptors remain unknown.
    let video_bits=video_stream.and_then(|s|s["bits_per_raw_sample"].as_str()).and_then(|s|s.parse::<u64>().ok()).filter(|v|*v>0).or_else(|| {
        if video_stream.is_none(){return None;}
        let output=command(&ffprobe).args(["-v","error","-show_pixel_formats","-of","json"]).output().ok()?;
        if !output.status.success(){return None;}
        let formats:serde_json::Value=serde_json::from_slice(&output.stdout).ok()?;
        formats["pixel_formats"].as_array()?.iter().find(|format|format["name"].as_str()==Some(pixel_format.as_str()))?["components"].as_array()?.iter().filter_map(|c|c["bit_depth"].as_u64()).max()
    });
    let container=data["format"]["format_name"].as_str().unwrap_or("—").to_owned();
    let bit_rate=video_stream.and_then(|s|s["bit_rate"].as_str()).and_then(|s|s.parse().ok()).unwrap_or(0);
    let subtitle_count=streams.iter().filter(|s|s["codec_type"]=="subtitle").count();
    let subtitles=streams.iter().filter(|s|s["codec_type"]=="subtitle").enumerate().map(|(ordinal,s)|{
        let codec=s["codec_name"].as_str().unwrap_or("");let language=s["tags"]["language"].as_str().unwrap_or("und");
        let title=s["tags"]["title"].as_str().unwrap_or("");
        let name=audio_language_name(title,language).map(crate::localization::tr).unwrap_or(language);
        crate::subtitle_player::Source{path:path.to_owned(),ordinal,codec:codec.to_owned(),label:format!("{}. {} · {} · {}",ordinal+1,name,title,codec),default:s["disposition"]["default"]==1,text:matches!(codec,"subrip"|"ass"|"ssa"|"webvtt"|"mov_text"|"text"),language:audio_language_name(title,language)}
    }).collect();
    let audio=streams.iter().any(|s|s["codec_type"]=="audio");
    let channels=streams.iter().find(|s|s["codec_type"]=="audio").and_then(|s|s["channels"].as_u64()).unwrap_or(1).clamp(1,2) as usize;
    let audio_stream=streams.iter().find(|s|s["codec_type"]=="audio");
    let sample_rate=audio_stream.and_then(|s|s["sample_rate"].as_str()).and_then(|s|s.parse().ok()).unwrap_or(0);
    let bits=audio_stream.and_then(|s|s["bits_per_raw_sample"].as_str().and_then(|v|v.parse::<u64>().ok()).filter(|v|*v>0).or_else(||s["bits_per_sample"].as_u64())).unwrap_or(0);
    let source_channels=audio_stream.and_then(|s|s["channels"].as_u64()).unwrap_or(0);
    let file_size=std::fs::metadata(path).map_or(0,|m|m.len());
    let fps=streams.iter().find(|s|s["codec_type"]=="video" && s["disposition"]["attached_pic"]!=1)
        .and_then(|s|s["avg_frame_rate"].as_str()).and_then(|s|s.split_once('/'))
        .and_then(|(a,b)|Some(a.parse::<f64>().ok()?/b.parse::<f64>().ok()?)).filter(|v|v.is_finite() && *v>0.0).unwrap_or(30.0);
    let video=streams.iter().find(|s|s["codec_type"]=="video" && s["disposition"]["attached_pic"]!=1).map(|s| {
        let w=s["width"].as_u64().unwrap_or(1).max(1) as f64;
        let h=s["height"].as_u64().unwrap_or(1).max(1) as f64;
        let rotation=s["side_data_list"].as_array().and_then(|list|list.iter().find_map(|entry|entry["rotation"].as_i64())).unwrap_or(0);
        if rotation.rem_euclid(180)==90 {[h as usize,w as usize]}else{[w as usize,h as usize]}
    });
    if video.is_some_and(|[w,h]|w>8192 || h>8192 || w.saturating_mul(h)>32*1024*1024) {return Err("视频分辨率超过预览内存预算".into());}
    if !audio && video.is_none() {return Err("没有可播放的音视频流".into());}
    let duration=data["format"]["duration"].as_str().and_then(|s|s.parse::<f64>().ok()).or_else(||streams.iter().filter_map(|s|s["duration"].as_str()?.parse::<f64>().ok()).max_by(f64::total_cmp)).unwrap_or(0.0);
    if !allow_live && (crate::remote_file::is_hls(path) || video_input.as_ref().is_some_and(|input|input.hls)) && !(duration.is_finite() && duration > 0.0) {
        return Err(crate::localization::tr("HLS 仅支持具有已知时长的点播流。").into());
    }
    let start_time=data["format"]["start_time"].as_str().and_then(|s|s.parse::<f64>().ok()).filter(|t|t.is_finite()).unwrap_or(0.0);
    let subtitle_cache_input=audio_input.as_ref().or(video_input.as_ref());
    let subtitle_cache_source=subtitle_cache_input.map_or(path,|input|input.path.as_path());
    let subtitle_cache_identity=if subtitle_cache_source.is_file(){crate::live_subtitle_cache::identity(subtitle_cache_source,subtitle_cache_input,duration)}else{None};
    Ok(Info {subtitle_cache_identity,network_video:video_input,network_audio:audio_input,variants,stream_title,audio_tags,video_details,reported_fps,subtitles,gif:if video_codec=="gif" {Some(crate::gif_playback::read(path)?)}else{None},ffmpeg,ffprobe,start_time,duration:if duration.is_finite(){duration.max(0.0)}else{0.0},video,audio,channels,sample_rate,bits,source_channels,file_size,fps,audio_tracks,video_codec,pixel_format,container,bit_rate,subtitle_count,sample_aspect,video_bits,dynamic_range,color_transfer})
}
struct Control { audio_peaks:Arc<[AtomicU32;2]>, stream_duration:f64, stream_buffer_used:AtomicBool, stream_buffer:Arc<stream_buffer::Pool>, decoder_errors:Mutex<Vec<String>>, speed:f64, recovery:Mutex<buffering::Recovery>,buffering:AtomicBool, network_buffer:bool, video_fps:f64, video_queue:Arc<buffering::QueueState>, audio_queue:Arc<buffering::QueueState>,audio_written:std::sync::atomic::AtomicU64, live_subtitle:Mutex<Option<crate::live_subtitle::Tap>>, stop:AtomicBool, volume:Arc<AtomicU32>, children:Mutex<Vec<Child>>, clock:Mutex<Option<Instant>>,video_ready:AtomicBool,paused:AtomicBool,pause_at:Mutex<Option<Instant>>,receive_rate:Option<Arc<receive_rate::Meter>>, audio_samples:Option<Arc<std::sync::atomic::AtomicU64>>,audio_ended:AtomicBool,video_progress:Mutex<f64>,video_ended:AtomicBool,network_video:bool,last_video:Mutex<Instant> }
impl Control {
    fn decode_error(&self, message: &str) -> String {
        let errors=self.decoder_errors.lock().unwrap();
        if errors.is_empty() { message.to_owned() }
        else { format!("{message}\n{}", errors.join("\n")) }
    }
    fn suspended(&self)->bool {self.paused.load(Ordering::Relaxed)||self.buffering.load(Ordering::Relaxed)}
    fn begin_buffering(&self, wake:&PlaybackWake) {
        if !self.buffering.load(Ordering::Relaxed) {
            self.suspend(None,Some(true));
            wake.request_repaint();
        }
    }
    fn suspend(&self,user:Option<bool>,buffering:Option<bool>) {
        let mut pause=self.pause_at.lock().unwrap();
        let before=self.suspended();
        if buffering==Some(true)&&!self.buffering.load(Ordering::Relaxed){self.recovery.lock().unwrap().start(Instant::now(),false);}
        if let Some(value)=user {self.paused.store(value,Ordering::Relaxed);}
        if let Some(value)=buffering {self.buffering.store(value,Ordering::Relaxed);}
        let after=self.suspended();
        if !before&&after {*pause=Some(Instant::now());}
        if before&&!after {if let Some(paused)=pause.take(){if let Some(clock)=self.clock.lock().unwrap().as_mut(){*clock+=Instant::now().saturating_duration_since(paused.max(*clock));}}}
    }
    fn audio_reserve(&self)->f64 {
        self.audio_samples.as_ref().map_or(f64::INFINITY,|played|self.audio_written.load(Ordering::Relaxed).saturating_sub(played.load(Ordering::Relaxed)) as f64/96000.0)
    }
    fn refill(&self) {
        if !self.network_buffer||!self.buffering.load(Ordering::Relaxed){return;}
        let seconds=self.recovery.lock().unwrap().reserve_seconds();
        let capacity=self.video_queue.target.load(Ordering::Relaxed);
        let target=buffering::reserve_frames(self.video_fps,seconds*self.speed,capacity);
        let video=!self.network_video||buffering::ready(self.video_queue.queued.load(Ordering::Relaxed),target,self.video_queue.ended.load(Ordering::Acquire));
        let audio=self.audio_reserve()>=seconds||self.audio_queue.ended.load(Ordering::Acquire);
        if video&&audio {self.suspend(None,Some(false));*self.last_video.lock().unwrap()=Instant::now();}
    }
    fn refill_audio(&self,wake:&PlaybackWake) {
        if !self.buffering.load(Ordering::Relaxed) {return;}
        self.refill();
        // Audio-only players have no incoming video frame to restart the meter.
        if !self.network_video && !self.suspended() {wake.request_repaint();}
    }

    fn buffer_timeout(&self) -> Duration {
        let seconds=self.recovery.lock().unwrap().reserve_seconds();
        let capacity=self.video_queue.target.load(Ordering::Relaxed);
        let video_missing=!buffering::ready(self.video_queue.queued.load(Ordering::Relaxed),buffering::reserve_frames(self.video_fps,seconds*self.speed,capacity),self.video_queue.ended.load(Ordering::Acquire));
        let audio_missing=self.audio_reserve()<seconds&&self.audio_queue.queued.load(Ordering::Relaxed)==0&&!self.audio_queue.ended.load(Ordering::Acquire);
        let mut elapsed=Duration::ZERO;
        if video_missing {elapsed=self.video_queue.last_data.lock().unwrap().elapsed();}
        if audio_missing {elapsed=elapsed.max(self.audio_queue.last_data.lock().unwrap().elapsed());}
        Duration::from_secs(20).saturating_sub(elapsed)
    }
    fn network_stalled(&self,duration:f64,origin:f64)->bool {
        if !self.network_video||self.paused.load(Ordering::Relaxed){return false;}
        let ended=self.video_ended.load(Ordering::Relaxed);
        let decoded=*self.video_progress.lock().unwrap();
        if ended{return network_video_stalled(self.last_video.lock().unwrap().elapsed(),true,duration,origin+decoded);}
        if self.buffering.load(Ordering::Relaxed){return self.buffer_timeout().is_zero();}
        // A future-dated frame can legitimately wait on the audio clock.
        self.elapsed()+0.25>=decoded&&network_video_stalled(self.last_video.lock().unwrap().elapsed(),false,duration,origin+decoded)
    }
    fn next_network_check(&self) -> Duration {
        let ended=self.video_ended.load(Ordering::Relaxed);
        if !ended && self.buffering.load(Ordering::Relaxed) {return self.buffer_timeout();}
        let timeout=frame_timeout(ended);
        let elapsed=self.last_video.lock().unwrap().elapsed();
        // A frame ahead of the clock or a normal EOF may already be past the deadline.
        timeout.checked_sub(elapsed).unwrap_or(timeout)
    }

    fn clock_elapsed(&self)->f64 {
        let pause=self.pause_at.lock().unwrap();
        self.clock.lock().unwrap().map_or(0.0,|clock|pause.unwrap_or_else(Instant::now).saturating_duration_since(clock).as_secs_f64()*self.speed)
    }
    fn elapsed(&self)->f64 {
        if self.audio_ended.load(Ordering::Relaxed){return self.clock_elapsed();}
        self.audio_samples.as_ref().map_or_else(||self.clock_elapsed(),|samples|samples.load(Ordering::Relaxed) as f64/96000.0*self.speed)
    }
    fn wait_for_video(&self)->bool {
        !self.buffering.load(Ordering::Relaxed) && self.network_video && !self.video_ended.load(Ordering::Relaxed) && self.elapsed()>*self.video_progress.lock().unwrap()+0.2
    }
}
struct ProgressAudio {volume:Arc<AtomicU32>,peaks:Arc<[AtomicU32;2]>,channel:usize,source:rodio::buffer::SamplesBuffer<i16>,samples:Arc<std::sync::atomic::AtomicU64>}
fn frame_step_key(input:&mut egui::InputState,gif:bool,paused:bool)->i32 {
    let legacy=if gif {egui::Modifiers::NONE} else {egui::Modifiers::SHIFT};
    for (key,direction) in [(egui::Key::ArrowLeft,-1),(egui::Key::ArrowRight,1)] {
        if (!gif && input.consume_key(egui::Modifiers::CTRL,key)) || (paused && input.consume_key(legacy,key)) {
            return direction;
        }
    }
    0
}
fn frame_timeout(ended:bool)->Duration { Duration::from_secs(if ended{2}else{8}) }
fn network_video_stalled(since_frame:Duration,ended:bool,duration:f64,decoded:f64)->bool {
    if media_end_reached(decoded,Some(duration)){return false;}
    since_frame>=frame_timeout(ended)
}
fn media_end_reached(position:f64,end:Option<f64>)->bool{
    // Container/HLS durations may extend slightly beyond the final packets.
    end.is_some_and(|end|end.is_finite()&&end>0.0&&position.is_finite()&&position>=end-2.0_f64.min(end*0.05))
}
fn audio_eof_error(any:bool,network:bool,position:f64,end:Option<f64>)->Option<&'static str>{
    if media_end_reached(position,end){return None;}
    if !any{return Some("音频解码没有输出，请检查格式或解码器。");}
    network.then_some("Audio stream ended before its expected end.")
}
impl Iterator for ProgressAudio {
    type Item=i16;
    fn next(&mut self)->Option<i16>{
        let sample=self.source.next()?;
        self.peaks[self.channel].fetch_max((sample as i32).unsigned_abs(),Ordering::Relaxed);
        self.channel^=1;
        self.samples.fetch_add(1,Ordering::Relaxed);
        // Apply gain at output, including PCM queued before a volume or mute change.
        let gain=f32::from_bits(self.volume.load(Ordering::Relaxed));
        Some((sample as f32 * gain).round() as i16)
    }
}
impl rodio::Source for ProgressAudio {
    fn current_frame_len(&self)->Option<usize>{rodio::Source::current_frame_len(&self.source)}
    fn channels(&self)->u16{2}
    fn sample_rate(&self)->u32{48000}
    fn total_duration(&self)->Option<Duration>{rodio::Source::total_duration(&self.source)}
}
enum PlaybackFrame {Rgba(egui::ColorImage),Yuv(Arc<crate::render_system::video::Frame>)}
fn present_playback_frame(texture:&mut Option<egui::TextureHandle>,yuv:&mut Option<Arc<crate::render_system::video::Frame>>,frame:PlaybackFrame,gpu:bool,ctx:&egui::Context){
    match frame {
        PlaybackFrame::Yuv(frame)=>{*yuv=Some(frame);*texture=None;},
        PlaybackFrame::Rgba(frame)=>{if gpu&&crate::render_system::available(){*yuv=Some(Arc::new(crate::render_system::video::Frame::from_image(frame)));*texture=None;return;}*yuv=None;if let Some(texture)=texture{texture.set(frame,egui::TextureOptions::LINEAR);}else{*texture=Some(ctx.load_texture("media_frame",frame,egui::TextureOptions::LINEAR));}}
    }
}
struct Playback { notice:Mutex<buffering::Notice>, control:Arc<Control>, frames:mpsc::Receiver<(usize,PlaybackFrame)>, errors:mpsc::Receiver<String>, done:Arc<AtomicBool> }

impl Drop for Playback {
    fn drop(&mut self) {
        self.control.stop.store(true,Ordering::Relaxed);
        let children=std::mem::take(&mut *self.control.children.lock().unwrap());
        std::thread::spawn(move|| {for mut child in children {let _=child.kill();let _=child.wait();}});
    }
}
fn remote_input(path:&Path,input:Option<&NetworkInput>)->bool {
    input.map_or_else(||crate::remote_file::is_hls(path),|input|!input.local && crate::network_video::playback_url(&input.path).is_some())
}
fn spawn_decoder(control:&Arc<Control>,ffmpeg:&Path,path:&Path,position:f64,realtime:bool,hardware:Option<&str>,args:&[String],input:Option<&NetworkInput>)->Result<std::process::ChildStdout,String> {
    spawn_decoder_stamped(control,ffmpeg,path,position,realtime,hardware,args,input,None)
}
fn spawn_decoder_stamped(control:&Arc<Control>,ffmpeg:&Path,path:&Path,position:f64,realtime:bool,hardware:Option<&str>,args:&[String],input:Option<&NetworkInput>,stamps:Option<mpsc::Sender<Result<timing::Stamp,String>>>)->Result<std::process::ChildStdout,String> {
    let mut cmd=command(ffmpeg);
    let fallback=NetworkInput::new(path.to_owned());
    let original=input.unwrap_or(&fallback);
    let buffered=if control.network_buffer {control.stream_buffer.input(original,position,args.iter().any(|arg|arg=="-vn"),control.receive_rate.clone(),&stream_buffer::decoder_user_agent(ffmpeg),control.stream_duration)}else{None};
    if buffered.is_some(){control.stream_buffer_used.store(true,Ordering::Relaxed);}
    let path=buffered.as_ref().map_or(path,|input|input.path.as_path());
    let input=buffered.as_ref().or(input);
    let meter=control.receive_rate.as_ref().filter(|_|buffered.is_none()&&remote_input(path,input)).cloned();
    if meter.is_some()||stamps.is_some(){cmd.args(["-nostdin","-v","info","-nostats"]);}else{cmd.args(["-nostdin","-v","error"]);}
    if meter.is_some(){cmd.arg("-dump");}
    if control.network_buffer&&remote_input(path,input)&&buffering::packet_prefetch_supported(ffmpeg){cmd.args(["-thread_queue_size","512"]);}
    if realtime {cmd.arg("-re");}
    if path.extension().is_some_and(|extension|extension.eq_ignore_ascii_case("gif")) {cmd.args(["-ignore_loop","1"]);}
    if let Some(mode)=hardware {cmd.args(["-hwaccel",mode]);}
    // The project has already probed this media. Reopening a known remote
    // stream for a seek must not scan the default five seconds again.
    // Keep normal probing for startup/live/local inputs and preserve accurate
    // seeking: audio/video must share the same requested timestamp.
    if position > 0.0 && control.network_buffer && remote_input(path,input) && !crate::network_video::is_realtime(path) {
        cmd.args(["-analyzeduration", "1000000", "-probesize", "1048576"]);
    }
    if position>0.0 {cmd.args(["-ss",&position.to_string()]);}
    if let Some(input) = input { input.options(&mut cmd); } else { hls_input_options(&mut cmd, path); }
    // Input decoder threads must be set before -i; the output -threads flag
    // only limited raw-video encoding and left the decoder using all cores.
    cmd.args(["-threads","4","-filter_threads","2"]);
    let mut child=cmd.arg("-i").arg(path)
        .args(args).args(["-threads","2","pipe:1"]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e|e.to_string())?;
    let stdout=child.stdout.take().ok_or("无法读取解码输出")?;
    if let Some(stderr)=child.stderr.take(){
        let diagnostics=control.clone();
        std::thread::spawn(move||{
            let meter=meter.unwrap_or_else(||Arc::new(receive_rate::Meter::default()));
            meter.read_packets_with(stderr,|line|{
                let lower=line.to_ascii_lowercase();
                if ["error", "failed", "not found", "invalid", "timed out", "forbidden"].iter().any(|word|lower.contains(word)) {
                    let mut errors=diagnostics.decoder_errors.lock().unwrap();
                    errors.push(line.trim_end().chars().take(2048).collect());
                    if errors.len()>8 { errors.remove(0); }
                }
                if let Some(sender)=&stamps {
                    if let Some(stamp)=timing::parse(line){let _=sender.send(stamp);}
                }
            });
        });
    }
    let mut children=control.children.lock().unwrap();
    if control.stop.load(Ordering::Relaxed) {let _=child.kill();let _=child.wait();return Err("播放已停止".into());}
    children.push(child);Ok(stdout)
}
fn start(info:&Info,path:&Path,position:f64,speed:f64,stream_buffer:Arc<stream_buffer::Pool>,first_frame:usize,volume:f32,mode:&str,audio_track:Option<u64>,info_frame_times:Option<Arc<Vec<f64>>>,cache:Arc<Mutex<FrameCache>>,subtitle:Option<crate::subtitle_player::Render>,preview_end:Option<f64>,gpu_video:bool,editing:bool,audio_override:Option<&edit_audio::Source>,ctx:PlaybackWake)->Playback {
    stream_buffer.position(position);
    let audio_override=audio_override.filter(|_|editing);
    let audio_track=audio_override.map(|source|source.index).or(audio_track);
    let track_rate=remote_input(path,info.network_video.as_ref()) || info.network_audio.as_ref().is_some_and(|input|remote_input(&input.path,Some(input)));
    let control=Arc::new(Control {audio_peaks:Arc::new([AtomicU32::new(0),AtomicU32::new(0)]),stream_duration:info.duration,stream_buffer_used:AtomicBool::new(false),stream_buffer:stream_buffer.clone(),decoder_errors:Mutex::new(Vec::new()),speed,recovery:Mutex::new(Default::default()),buffering:AtomicBool::new(track_rate&&!editing),network_buffer:track_rate&&!editing,video_fps:info.fps,video_queue:Arc::new(Default::default()),audio_queue:Arc::new(Default::default()),audio_written:std::sync::atomic::AtomicU64::new(0),live_subtitle:Mutex::new(None),stop:AtomicBool::new(false),volume:Arc::new(AtomicU32::new(volume.to_bits())),children:Mutex::new(Vec::new()),clock:Mutex::new(None),video_ready:AtomicBool::new(info.video.is_none()),paused:AtomicBool::new(false),pause_at:Mutex::new((track_rate&&!editing).then(Instant::now)),receive_rate:track_rate.then(||Arc::new(receive_rate::Meter::default())),audio_samples:audio_track.map(|_|Arc::new(std::sync::atomic::AtomicU64::new(0))),audio_ended:AtomicBool::new(false),video_progress:Mutex::new(0.0),video_ended:AtomicBool::new(false),network_video:remote_input(path,info.network_video.as_ref())&&info.video.is_some(),last_video:Mutex::new(Instant::now())});
    if control.network_buffer{control.recovery.lock().unwrap().start(Instant::now(),true);}
    let (frame_tx,frames)=mpsc::sync_channel(2);let (error_tx,errors)=mpsc::channel();
    let done=Arc::new(AtomicBool::new(false));
    let remaining=Arc::new(AtomicU32::new(u32::from(info.video.is_some())+u32::from(audio_track.is_some())));
    if let Some(original_size)=info.video {
        let video_end=preview_end.or((info.duration>0.0).then_some(info.duration));
        // Decode at source resolution; display scaling belongs to the renderer.
        let size=original_size;
        let gpu=gpu_video&&crate::render_system::available();
        let yuv=gpu&&matches!(info.pixel_format.as_str(),"yuv420p"|"nv12"|"yuvj420p"|"yuv422p"|"yuv444p"|"yuvj422p"|"yuvj444p"|"yuyv422"|"uyvy422")&&!info.video_details.iter().any(|(label,value)|label=="色域原色"&&value=="bt2020")&&info.dynamic_range!="HDR (PQ)"&&info.dynamic_range!="HDR (HLG)";
        let matrix=info.video_details.iter().find(|(label,_)|label=="颜色空间").map(|(_,value)|value.as_str());
        let matrix=match matrix {Some("bt709")=>"bt709",Some("bt470bg"|"smpte170m")=>"bt601",Some("smpte240m")=>"smpte240m",Some("fcc")=>"fcc",_=>if original_size[1]>=720{"bt709"}else{"bt601"}};
        let range=if info.pixel_format.starts_with("yuvj")||info.video_details.iter().any(|(label,value)|label=="颜色范围"&&value=="pc"){"pc"}else{"tv"};
        let input = info.network_video.clone();
        let video_map = input.as_ref().and_then(|input| input.stream).map_or_else(|| "0:V:0".into(), |index| format!("0:{index}"));
        let cache_frames = !gpu && size==original_size && info.network_video.is_none() && !crate::remote_file::is_hls(path);
        let control=control.clone();let path=path.to_owned();let ffmpeg=info.ffmpeg.clone();let ctx=ctx.clone();let errors=error_tx.clone();let done=done.clone();let mode=mode.to_owned();
        let remaining=remaining.clone();
        let only_video=audio_track.is_none();let fps=info.fps;let frame_times=info_frame_times.clone();let cache=cache.clone();
        std::thread::spawn(move|| {
            let result=(|| {
                let color=if yuv{format!(":in_color_matrix={matrix}:out_color_matrix=bt709:in_range={range}:out_range=tv:out_h_chr_pos=128:out_v_chr_pos=128")}else{String::new()};let scaler=if yuv{"lanczos+accurate_rnd"}else{"bilinear"};let base=format!("scale={}:{}:flags={scaler}{color}",size[0],size[1]);let filter=subtitle.as_ref().map_or(base.clone(),|s|s.filter(position,&base));
                let pixel=if yuv{"yuv420p"}else{"rgba"};
                // Stamp after all filters and pixel conversion, so each raw frame
                // and its timestamp describe the exact same presentation output.
                let filter=format!("{filter},format=pix_fmts={pixel},showinfo@playback=checksum=0");
                let (stamp_tx,stamp_rx)=mpsc::channel();
                let reader=spawn_decoder_stamped(&control,&ffmpeg,&path,position,false,Some(&mode),&["-map".into(),video_map,"-an".into(),"-vf".into(),filter,"-fps_mode".into(),"passthrough".into(),"-pix_fmt".into(),pixel.into(),"-f".into(),"rawvideo".into()], input.as_ref(),Some(stamp_tx))?;
                let byte_len=if yuv{crate::render_system::video::Frame::byte_len(size)}else{size[0]*size[1]*4};
                let mut direct=Some(reader);
                let ahead=if control.network_buffer { Some(buffering::ReadAhead::start(direct.take().unwrap(), byte_len, buffering::video_capacity(byte_len, fps), control.video_queue.clone(),control.clone())) } else { None };
                let mut bytes=vec![0u8;byte_len];let mut any=false;let mut decoded=0;
                while !control.stop.load(Ordering::Relaxed) {
                    if let Some(ahead)=&ahead {
                        loop {
                            if control.stop.load(Ordering::Relaxed){return Ok(());}
                            control.refill();
                            match ahead.next()? {
                                buffering::Chunk::Data(data) => { if data.len()!=byte_len { return Err("视频帧数据不完整".into()); } bytes=data; break; }
                                buffering::Chunk::End => { bytes.clear(); break; }
                                buffering::Chunk::Pending => { control.begin_buffering(&ctx); std::thread::sleep(Duration::from_millis(5)); }
                            }
                        }
                        if bytes.is_empty(){break;}
                    } else {
                        match direct.as_mut().unwrap().read_exact(&mut bytes) {Ok(())=>{},Err(e) if e.kind()==std::io::ErrorKind::UnexpectedEof=>break,Err(e)=>return Err(e.to_string())}
                    }
                    let stamp=timing::next(&stamp_rx,&control,decoded)?;
                    let timestamp=position+stamp.seconds;
                    let index=timing::frame_index(frame_times.as_deref().map(Vec::as_slice),timestamp,first_frame+decoded);
                    decoded+=1;
                    if preview_end.is_some_and(|end|timestamp>=end){break}
                    any=true;
                    control.video_ready.store(true,Ordering::Relaxed);
                    if only_video {control.clock.lock().unwrap().get_or_insert_with(Instant::now);}
                    let target=stamp.seconds.max(0.0);
                    *control.video_progress.lock().unwrap()=target.max(0.0);
                    loop {
                        if control.stop.load(Ordering::Relaxed){return Ok(());}
                        control.refill();
                        if control.suspended(){std::thread::sleep(Duration::from_millis(5));continue;}
                        let clock=*control.clock.lock().unwrap();
                        if clock.is_some()&&control.elapsed()>=target.max(0.0){break;}
                        std::thread::sleep(Duration::from_millis(2));
                    }
                    let clock=*control.clock.lock().unwrap();
                    if clock.is_some()&&control.elapsed()-target>0.15{continue;}
                    let image=if gpu {
                        PlaybackFrame::Yuv(Arc::new(crate::render_system::video::Frame{size,format:if yuv{crate::render_system::video::Format::Yuv420}else{crate::render_system::video::Format::RgbaStraight},bytes:std::mem::replace(&mut bytes,vec![0;byte_len])}))
                    }else{
                        let image=egui::ColorImage::new(size, bytes.chunks_exact(4).map(|p|crate::asset_viewer::preview_color([p[0],p[1],p[2],p[3]])).collect());
                        if cache_frames {cache.lock().unwrap().insert(index,image.clone());}
                        PlaybackFrame::Rgba(image)
                    };
                    if frame_tx.send((index,image)).is_err() {break;}*control.last_video.lock().unwrap()=Instant::now();ctx.request_repaint();
                }
                if !any && !control.stop.load(Ordering::Relaxed) && !media_end_reached(position,video_end) {return Err(control.decode_error("视频解码没有输出，请检查格式或解码器。"));}Ok(())
            })();
            control.video_ended.store(true,Ordering::Relaxed);
            if let Err(error)=result {if !control.stop.load(Ordering::Relaxed) {let _=errors.send(error);}}
            if remaining.fetch_sub(1,Ordering::Relaxed)==1 {done.store(true,Ordering::Relaxed);}ctx.request_repaint();
        });
    }
    if let Some(audio_track)=audio_track {
        let audio_end=preview_end.or_else(||if editing||info.duration<=0.0{None}else{info.audio_tracks.iter().find(|track|track.index==audio_track).and_then(|track|track.end)})
            .or((info.duration>0.0).then_some(info.duration));
        let timeline_duration=(editing && info.video.is_some()).then_some((preview_end.unwrap_or(info.duration)-position).max(0.0));
        let input = if audio_override.is_some(){None}else{info.network_audio.clone().or_else(|| info.network_video.clone())};
        let control=control.clone();let path=audio_override.map_or_else(||input.as_ref().map_or_else(|| path.to_owned(), |input| input.path.clone()),|source|source.path.clone());let ffmpeg=info.ffmpeg.clone();let ctx=ctx.clone();let done=done.clone();let remaining=remaining.clone();
        std::thread::spawn(move|| {
            let result=(|| {
                let (_stream,handle)=rodio::OutputStream::try_default().map_err(|e|e.to_string())?;
                let sink=rodio::Sink::try_new(&handle).map_err(|e|e.to_string())?;
                sink.pause();
                let mut args=audio_decode_args(Some(audio_track),2,48000,timeline_duration.map(|duration|duration/speed),true);
                if speed != 1.0 {
                    if let Some(index)=args.iter().position(|arg|arg=="-af") {
                        args[index+1].push_str(&tempo_filter(speed));
                    }
                }
                let reader=spawn_decoder(&control,&ffmpeg,&path,position,false,None,&args,input.as_ref())?;
                let mut direct=Some(reader);
                let ahead=if control.network_buffer {Some(buffering::ReadAhead::start(direct.take().unwrap(),19200,40,control.audio_queue.clone(),control.clone()))}else{None};
                let mut bytes=vec![0u8;19200];let mut any=false;
                let mut subtitle_resampler=crate::live_subtitle::Resampler::default();
                let mut audio_frames=0u64;
                let mut remaining_frames = preview_end.map(|end| ((end-position).max(0.0)*48000.0/speed).floor() as usize);
                    loop {
                    if remaining_frames == Some(0) { break; }
                    if control.stop.load(Ordering::Relaxed) {sink.stop();return Ok(());}
                    while (sink.len()>=if control.network_buffer{40}else{3} || control.paused.load(Ordering::Relaxed) || control.wait_for_video()) && !control.stop.load(Ordering::Relaxed) {if control.suspended()||control.wait_for_video(){sink.pause();}else{sink.play();}control.refill_audio(&ctx);std::thread::sleep(Duration::from_millis(5));}
                    // Accumulate an aligned PCM block; pipe reads can split samples.
                    let mut count=0;
                    if let Some(ahead)=&ahead {
                        let mut empty_since=None;
                        loop {
                            if control.stop.load(Ordering::Relaxed){sink.stop();return Ok(());}
                            control.refill_audio(&ctx);
                            if control.suspended()||control.wait_for_video(){sink.pause();}else{sink.play();}
                            match ahead.next()? {
                                buffering::Chunk::Data(data)=>{ count=data.len(); bytes=data; break; }
                                buffering::Chunk::End=>break,
                                buffering::Chunk::Pending=>{
                                    if control.audio_reserve()<0.1 {control.begin_buffering(&ctx);sink.pause();}
                                    // A silent pipe may never send EOF. Count only uninterrupted
                                    // starvation, including when the player window is minimized.
                                    if !control.network_video && control.buffering.load(Ordering::Relaxed)
                                        && !control.paused.load(Ordering::Relaxed) {
                                        if empty_since.get_or_insert_with(Instant::now).elapsed()>=Duration::from_secs(20) {
                                            return Err(control.decode_error("Network audio read timed out."));
                                        }
                                    } else { empty_since=None; }
                                    std::thread::sleep(Duration::from_millis(5));
                                }
                            }
                        }
                    } else {
                        while count<bytes.len() {let n=direct.as_mut().unwrap().read(&mut bytes[count..]).map_err(|e|e.to_string())?;if n==0 {break;}count+=n;}
                    }
                    if control.stop.load(Ordering::Relaxed){sink.stop();return Ok(());}
                    if count==0 {break;}any=true;
                    let frames = remaining_frames.map_or(count/4, |remaining| remaining.min(count/4));
                    if let Some(remaining) = &mut remaining_frames { *remaining -= frames; }
                    let samples:Vec<i16>=bytes[..frames*4].chunks_exact(2).map(|b|i16::from_le_bytes([b[0],b[1]])).collect();
                    let tap=control.live_subtitle.lock().unwrap().clone();
                    if let Some(tap)=tap {let mono=subtitle_resampler.convert(&samples);tap.send(position+audio_frames as f64/48000.0*speed,&mono);}
                    audio_frames+=frames as u64;
                    control.audio_written.fetch_add((frames*2) as u64,Ordering::Relaxed);
                    sink.append(ProgressAudio{volume:control.volume.clone(),peaks:control.audio_peaks.clone(),channel:0,source:rodio::buffer::SamplesBuffer::new(2,48000,samples),samples:control.audio_samples.as_ref().unwrap().clone()});
                    while !control.video_ready.load(Ordering::Relaxed) && !control.stop.load(Ordering::Relaxed){std::thread::sleep(Duration::from_millis(2));}
                    if control.stop.load(Ordering::Relaxed){sink.stop();return Ok(());}
                    control.clock.lock().unwrap().get_or_insert_with(Instant::now);
                    control.refill_audio(&ctx);
                    if control.suspended()||control.wait_for_video(){sink.pause();}else{sink.play();}
                }
                if let Some(tap)=control.live_subtitle.lock().unwrap().as_ref() {tap.send(position+audio_frames as f64/48000.0*speed,&[]);}
                let decoded_position=position+audio_frames as f64/48000.0*speed;
                let eof_error=audio_eof_error(any,control.network_buffer,decoded_position,audio_end);
                // Report after queued audio is consumed so recovery resumes
                // at the heard position instead of skipping that reserve.
                while !sink.empty() && !control.stop.load(Ordering::Relaxed) {control.refill_audio(&ctx);if control.suspended()||control.wait_for_video(){sink.pause();}else{sink.play();}std::thread::sleep(Duration::from_millis(20));}
                if !control.stop.load(Ordering::Relaxed){if let Some(error)=eof_error{return Err(control.decode_error(&format!("{error} origin={position:.3}s decoded={decoded_position:.3}s expected_end={audio_end:?} speed={speed}")));}}
                let elapsed=control.elapsed();
                *control.clock.lock().unwrap()=Instant::now().checked_sub(Duration::from_secs_f64(elapsed/control.speed));
                control.audio_ended.store(true,Ordering::Relaxed);
                sink.stop();Ok(())
            })();
            if let Err(error)=result {if !control.stop.load(Ordering::Relaxed) {crate::error_log::error("media_preview/audio",format!("{} track={audio_track} position={position}: {error}",path.display()));let _=error_tx.send(error);}}
            if remaining.fetch_sub(1,Ordering::Relaxed)==1 {done.store(true,Ordering::Release);}ctx.request_repaint();
        });
    }
    Playback {notice:Mutex::new(Default::default()),control,frames,errors,done}
}

fn preview_poster(frame:&egui::ColorImage)->egui::ColorImage {
    let [width,height]=frame.size;
    let scale=(1024.0/width.max(height) as f32).min(1.0);
    let size=[(width as f32*scale).round().max(1.0) as usize,(height as f32*scale).round().max(1.0) as usize];
    if size==frame.size{return frame.clone();}
    let mut pixels=Vec::with_capacity(size[0]*size[1]);
    for y in 0..size[1]{for x in 0..size[0]{pixels.push(frame.pixels[(y*height/size[1])*width+x*width/size[0]]);}}
    egui::ColorImage::new(size, pixels)
}
const FRAME_CACHE_LIMIT:usize=128*1024*1024;
#[derive(Default)]
struct FrameCache {frames:std::collections::VecDeque<(usize,egui::ColorImage)>,bytes:usize}
impl FrameCache {
    fn insert(&mut self,index:usize,frame:egui::ColorImage){self.insert_bounded(index,frame,FRAME_CACHE_LIMIT);}
    fn insert_bounded(&mut self,index:usize,frame:egui::ColorImage,limit:usize){
        let bytes=frame.pixels.len()*std::mem::size_of::<egui::Color32>();
        if bytes>limit{return;}
        if let Some(i)=self.frames.iter().position(|(id,_)|*id==index){let (_,old)=self.frames.remove(i).unwrap();self.bytes-=old.pixels.len()*4;}
        while self.bytes+bytes>limit {if let Some((_,old))=self.frames.pop_front(){self.bytes-=old.pixels.len()*4;}else{break;}}
        self.bytes+=bytes;self.frames.push_back((index,frame));
    }
    fn get(&mut self,index:usize)->Option<egui::ColorImage>{let i=self.frames.iter().position(|(id,_)|*id==index)?;let entry=self.frames.remove(i)?;let frame=entry.1.clone();self.frames.push_back(entry);Some(frame)}
}

#[derive(Clone,Copy)]
struct VolumePreference {volume:f32,remembered:f32,dirty:bool}
fn volume_preference()->&'static Mutex<VolumePreference> {
    static VALUE:std::sync::OnceLock<Mutex<VolumePreference>>=std::sync::OnceLock::new();
    VALUE.get_or_init(|| {
        let mut value=VolumePreference {volume:0.8,remembered:0.8,dirty:false};
        if let Some(path)=crate::last_open_dir_config_path().map(|path|path.with_file_name("media_volume.txt")) {
            if let Ok(text)=std::fs::read_to_string(path) {let numbers=text.split_whitespace().filter_map(|part|part.parse::<f32>().ok()).collect::<Vec<_>>();
                if numbers.len()==2 && numbers.iter().all(|n|n.is_finite() && (0.0..=1.0).contains(n)) && numbers[1]>0.0 {value.volume=numbers[0];value.remembered=numbers[1];}
            }
        }
        Mutex::new(value)
    })
}
fn persist_volume() {
    let mut preference=volume_preference().lock().unwrap();
    if !preference.dirty{return;}
    if let Some(path)=crate::last_open_dir_config_path().map(|path|path.with_file_name("media_volume.txt")) {
        if let Some(parent)=path.parent(){let _=std::fs::create_dir_all(parent);}
        if std::fs::write(path,format!("{} {}",preference.volume,preference.remembered)).is_ok(){preference.dirty=false;}
    }
}
struct VideoGesture {origin:egui::Pos2,last:egui::Pos2,dragging:bool}
impl VideoGesture {
    fn move_to(&mut self,point:egui::Pos2)->egui::Vec2 {
        // Latch dragging so returning to the press position never becomes a click.
        let was_dragging=self.dragging;
        self.dragging|=point.distance(self.origin)>=5.0;
        let delta=if was_dragging{point-self.last}else if self.dragging{point-self.origin}else{egui::Vec2::ZERO};
        self.last=point;delta
    }
}
/// Owns only a freshly created, private sequence cache.
pub struct SequenceSource {root:PathBuf,pub path:PathBuf,export_dir:PathBuf,info:Option<Info>,frame_count:usize,first_frame:Option<egui::ColorImage>}
impl SequenceSource {
    pub fn new(export_dir:PathBuf)->Result<Self,String>{
        static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
        let root=std::env::temp_dir().join(format!("unity-sequence-video-{}-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos(),NEXT.fetch_add(1,Ordering::Relaxed)));
        std::fs::create_dir(&root).map_err(|e|e.to_string())?;
        Ok(Self{path:root.join("sequence.mkv"),root,export_dir,info:None,frame_count:0,first_frame:None})
    }
    pub fn fps(&self)->u32{self.info.as_ref().map_or(10,|i|i.fps.round().clamp(1.,100.) as u32)}
    pub fn export_directory(&self)->&Path{&self.export_dir}
    pub fn contains_output(&self,path:&Path)->bool {path.parent().and_then(|p|std::fs::canonicalize(p).ok()).zip(std::fs::canonicalize(&self.root).ok()).is_some_and(|(parent,root)|parent.starts_with(root))}
    pub fn frame_path(&self,index:usize)->PathBuf{self.root.join(format!("frame_{index:06}.png"))}
    fn read_frame(&self,index:usize)->Result<egui::ColorImage,String>{
        let path=self.frame_path(index);let image=image::ImageReader::open(&path).map_err(|e|format!("{}: {e}",path.display()))?.decode().map_err(|e|e.to_string())?.to_rgba8();
        if let Some(size)=self.info.as_ref().and_then(|i|i.video){if image.dimensions()!=(size[0] as u32,size[1] as u32){return Err("Sequence frame dimensions changed".into())}}
        Ok(egui::ColorImage::new([image.width() as usize,image.height() as usize], image.pixels().map(|p|crate::asset_viewer::preview_color(p.0)).collect()))
    }
    fn times(&self)->Vec<f64>{(0..self.frame_count).map(|i|i as f64/self.fps() as f64).collect()}
    pub fn finish(mut self,fps:u32)->Result<Arc<Self>,String>{
        if fps==0||fps>100{return Err("Invalid sequence frame rate".into())}
        while self.frame_path(self.frame_count).is_file(){self.frame_count+=1;if self.frame_count>4096{return Err("Sequence exceeds 4096 frames".into())}}
        if self.frame_count==0{return Err("No cached sequence frames".into())}
        self.first_frame=Some(self.read_frame(0)?);

        let ffmpeg=find_tool("ffmpeg").ok_or("FFmpeg unavailable")?;
        let output=command(&ffmpeg).args(["-nostdin","-v","error","-n","-framerate",&fps.to_string(),"-start_number","0","-i"]).arg(self.root.join("frame_%06d.png")).args(["-an","-c:v","ffv1","-level","3","-pix_fmt","bgra"]).arg(&self.path).output().map_err(|e|e.to_string())?;
        if !output.status.success(){return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());}
        let mut info=probe(&self.path, None, None, false)?;info.fps=fps as f64;info.duration=self.frame_count as f64/fps as f64;self.info=Some(info);Ok(Arc::new(self))
    }
}
impl Drop for SequenceSource {fn drop(&mut self){let _=std::fs::remove_dir_all(&self.root);}}
pub fn open_sequence_editor(source:Arc<SequenceSource>,ctx:&egui::Context){
    let Some(info)=source.info.clone()else{return};let path=source.path.clone();
    let mut player=Preview::default();player.trim.open(info.duration);player.frame_times=Some(Arc::new(source.times()));player.position=0.;player.current_frame=Some(0);
    if let Some(frame)=source.first_frame.clone(){player.poster=Some(frame.clone());player.cache.lock().unwrap().insert(0,frame.clone());present_playback_frame(&mut player.texture,&mut player.video_frame,PlaybackFrame::Rgba(frame),player.gpu_video,ctx);}
    player.trim.keep_sequence_source(source);player.info=Some(info);
    TRIM_EDITORS.with(|editors|{editors.borrow_mut().insert(path.clone(),TrimEditor::new(path.clone(), player));});
    crate::native_window::wake(ctx,egui::Id::new(("media_trim",path)));ctx.request_repaint();
}

mod project;
pub(crate) use project::{is_project,show_tab as show_project_tab};

thread_local! {
    static TRIM_EDITORS: std::cell::RefCell<std::collections::HashMap<PathBuf,TrimEditor>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

struct TrimEditor {
    players: Vec<(PathBuf, Preview)>,
    queue: crate::media_edit_queue::Panel,
    pending: Option<mpsc::Receiver<Result<(PathBuf, Info, Option<egui::ColorImage>), String>>>,
    project_assets: Option<Arc<project::Assets>>,
    project_save: Option<mpsc::Receiver<Result<PathBuf, String>>>,
    saved_edit_state: Option<Vec<u8>>,
    saving_edit_state: Option<Vec<u8>>,
    confirm_discard: bool,
    removed_items: Vec<(usize,PathBuf,Preview,crate::media_edit_queue::Item)>,
}

impl TrimEditor {
    fn new(path: PathBuf, player: Preview) -> Self {
        let thumbnail = player.texture.clone();
        let mut queue = crate::media_edit_queue::Panel::default();
        queue.merge_settings.set_initial_size(player.info.as_ref().and_then(|info| info.video));
        queue.items.push(crate::media_edit_queue::Item { path: path.clone(), thumbnail, enabled:true });
        Self { players: vec![(path, player)], queue, pending: None, project_assets: None, project_save: None, saved_edit_state:None,saving_edit_state:None,confirm_discard:false,removed_items:vec![] }
    }

    fn show(&mut self, ctx: &egui::Context, root: &Path) -> bool {
        self.poll_project_save(ctx);
        if let Some(receiver) = &self.pending {
            loop {
                match receiver.try_recv() {
                    Ok(Ok((path, info, thumbnail))) => {
                        if self.players.iter().any(|(existing, _)| *existing == path) { continue; }
                        let thumbnail = thumbnail.map(|image| ctx.load_texture(format!("queue-{}", path.display()), image, egui::TextureOptions::LINEAR));
                        let player = Preview::trim_player(info);
                        self.players.push((path.clone(), player));
                        self.queue.items.push(crate::media_edit_queue::Item { path, thumbnail, enabled:true });
                    }
                    Ok(Err(error)) => self.queue.error = Some(error),
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => { self.pending = None; self.queue.loading = false; break; }
                }
            }
        }
        if self.queue.loading { ctx.request_repaint_after(Duration::from_millis(100)); }
        for (path, player) in &mut self.players {
            player.trim.prepare_queue(path, player.selected_audio, ctx, player.has_video());
            if let Some(info) = player.info.as_ref().filter(|info|info.video.is_none()) {
                player.trim.prepare_audio(&info.ffmpeg,path,info.duration,player.selected_audio.unwrap_or(0),info.source_channels as usize,ctx);
            }
        }
        let active = self.queue.active;
        self.queue.can_undo_remove=!self.removed_items.is_empty();
        if self.saved_edit_state.is_none() { self.saved_edit_state=self.edit_fingerprint(); }
        let (path, player) = &mut self.players[active];
        if self.queue.items[active].thumbnail.is_none() {
            self.queue.items[active].thumbnail = player.poster.as_ref().map(|poster|ctx.load_texture(format!("editor-thumbnail:{}",path.display()),preview_poster(poster),egui::TextureOptions::LINEAR)).or_else(||player.texture.clone());
        }
        let mut host=egui::Ui::new(ctx.clone(),egui::Id::new(("trim_host",root)),egui::UiBuilder::new().max_rect(ctx.content_rect()));
        player.show_trim_editor(&mut host, path, root, &mut self.queue);
        if !player.trim.is_open() {
            player.trim.keep_open();
            let current=self.edit_fingerprint();
            if current.is_none() || current!=self.saved_edit_state || self.queue.loading || self.project_save.is_some() {
                self.confirm_discard=true;
            } else { return false; }
        }
        if self.confirm_discard {
            if self.queue.discard_confirmed {return false;}
            self.queue.confirm_discard=true;
            self.confirm_discard=false;
            ctx.request_repaint();
        }
        if self.queue.discard_confirmed {return false;}

        if std::mem::take(&mut self.queue.undo_remove) {
            if let Some((index,path,player,item))=self.removed_items.pop() {
                self.players[self.queue.active].1.deactivate();
                let index=index.min(self.players.len());
                self.players.insert(index,(path,player));
                self.queue.items.insert(index,item);
                self.queue.active=index;
            }
        }

        if let Some(index) = self.queue.select.take().filter(|index| *index < self.players.len()) {
            self.players[active].1.deactivate();
            self.queue.active = index;
        }
        if let Some((from, to)) = self.queue.reorder.take() {
            let active_path = self.players[self.queue.active].0.clone();
            let player = self.players.remove(from);
            self.players.insert(to, player);
            let item = self.queue.items.remove(from);
            self.queue.items.insert(to, item);
            self.queue.active = self.players.iter().position(|(path, _)| *path == active_path).unwrap_or_default();
        }
        if let Some(index) = self.queue.remove.take().filter(|_| self.players.len() > 1) {
            let active_path = self.players[self.queue.active].0.clone();
            let (path,mut player)=self.players.remove(index);
            player.deactivate();
            let item=self.queue.items.remove(index);
            self.removed_items.push((index,path,player,item));
            if self.removed_items.len()>100 {self.removed_items.remove(0);}
            self.queue.active = self.players.iter().position(|(path, _)| *path == active_path).unwrap_or_else(|| index.min(self.players.len()-1));
            if !self.queue.items.iter().any(|item|item.enabled) {self.queue.items[self.queue.active].enabled=true;}
        }
        if !self.queue.add.is_empty() && self.pending.is_none() {
            let paths = std::mem::take(&mut self.queue.add);
            let video = self.players[0].1.has_video();
            let (sender, receiver) = mpsc::channel();
            self.pending = Some(receiver);
            self.queue.loading = true;
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                for path in paths {
                    let result = (|| {
                        let path = std::fs::canonicalize(path).map_err(|error| error.to_string())?;
                        let info = probe(&path, None, None, false)?;
                        if info.video.is_some() != video { return Err(crate::localization::tr("请添加同类音频或视频文件。").into()); }
                        let thumbnail = if video {
                            crate::media_tools::video_thumbnail_png(&info.ffmpeg, &path, 240, 240)
                                .and_then(|png| image::load_from_memory(&png).ok())
                                .map(|image| { let image = image.to_rgba8(); egui::ColorImage::from_rgba_unmultiplied([image.width() as usize, image.height() as usize], image.as_raw()) })
                        } else { None };
                        Ok((path, info, thumbnail))
                    })();
                    if sender.send(result).is_err() { break; }
                    ctx.request_repaint_of(egui::ViewportId::ROOT);
                }
            });
        }
        if std::mem::take(&mut self.queue.save_project) { self.save_project(ctx); }
        if std::mem::take(&mut self.queue.export) {
            if self.queue.loading || !self.queue.add.is_empty() {
                self.queue.error = Some(crate::localization::tr("请等待列表文件加载完成。").into());
                return true;
            }
            if !self.queue.items.iter().any(|item|item.enabled) {
                self.queue.error=Some(crate::localization::tr("请至少勾选一个导出条目。").into());return true;
            }
            let plans = self.players.iter().zip(&self.queue.items).filter(|(_,item)|item.enabled).map(|((path, player),_)| {
                let info = player.info.as_ref().ok_or_else(|| crate::localization::tr("正在读取媒体信息…").to_owned())?;
                player.trim.export_plan(path, &info.ffmpeg, info.duration, info.video.is_some(), player.selected_audio, self.queue.merge)
            }).collect::<Result<Vec<_>, String>>();
            match plans {
                Ok(plans) => match crate::media_trim::export_queue(ctx, plans, self.queue.merge.then(|| self.queue.merge_settings.clone())) {
                    Ok(()) => self.queue.error = None,
                    Err(error) => self.queue.error = Some(error),
                },
                Err(error) => self.queue.error = Some(error),
            }
        }
        true
    }
}

pub(crate) fn trim_files_in_use() -> Vec<PathBuf> {
    let mut files:Vec<PathBuf>=TRIM_EDITORS.with(|editors| {
        editors.borrow().values().flat_map(|editor| editor.players.iter().flat_map(|(path, player)| {
            let mut paths = vec![path.clone()];
            if let Some(clip) = &player.edit_clip { paths.push(clip.path.clone()); }
            if let Some(source) = player.trim.sequence_source() { paths.push(source.path.clone()); }
            paths
        })).collect()
    });
    files.extend(subtitle_editor::files_in_use());files
}

/// Pump independent editors from the application, rather than the selected tab.
pub fn show_trim_windows(ctx:&egui::Context) {
    pump_recorded_video_editors(ctx);
    project::pump(ctx);
    TRIM_EDITORS.with(|editors| { editors.borrow_mut().retain(|path, editor| editor.show(ctx, path)); });
    subtitle_editor::show(ctx);
}

thread_local! {
    static RECORDED_VIDEO_OPENS:std::cell::RefCell<Vec<(PathBuf,mpsc::Receiver<Result<Info,String>>)>>=const {std::cell::RefCell::new(Vec::new())};
    static RECORDED_VIDEO_ERROR:std::cell::RefCell<Option<String>>=const {std::cell::RefCell::new(None)};
}

pub(crate) fn open_recorded_video_editor(path:PathBuf,ctx:&egui::Context) {
    let path=std::fs::canonicalize(&path).unwrap_or(path);
    let (sender,receiver)=mpsc::channel();
    RECORDED_VIDEO_OPENS.with(|opens|opens.borrow_mut().push((path.clone(),receiver)));
    let ctx=ctx.clone();
    std::thread::spawn(move||{let result=probe(&path,None,None,false);let _=sender.send(result);ctx.request_repaint();});
}

fn pump_recorded_video_editors(ctx:&egui::Context) {
    RECORDED_VIDEO_OPENS.with(|opens|opens.borrow_mut().retain(|(path,receiver)|{
        let result=match receiver.try_recv() {
            Ok(result)=>result,
            Err(mpsc::TryRecvError::Empty)=>{ctx.request_repaint_after(Duration::from_millis(100));return true;},
            Err(mpsc::TryRecvError::Disconnected)=>Err(crate::localization::tr("录屏任务意外中断").into()),
        };
        match result {
            Ok(info)=>{
                let player=Preview::trim_player(info);
                TRIM_EDITORS.with(|editors|{editors.borrow_mut().entry(path.clone()).or_insert_with(||TrimEditor::new(path.clone(),player));});
                crate::native_window::wake(ctx,egui::Id::new(("media_trim",path)));
            },
            Err(error)=>RECORDED_VIDEO_ERROR.with(|state|*state.borrow_mut()=Some(error)),
        }
        false
    }));
    RECORDED_VIDEO_ERROR.with(|state|{
        let mut state=state.borrow_mut();let mut open=state.is_some();
        if let Some(error)=state.as_ref(){egui::Window::new(crate::localization::tr("进入视频编辑")).id(egui::Id::new("recorded_video_error")).open(&mut open).show(ctx,|ui|{ui.label(error);});}
        if !open {*state=None;}
    });
}

// TVBox can move between the tab and a floating viewport during a request.
// Workers must wake the window that currently owns the player.
#[derive(Clone)]
struct PlaybackWake {
    ctx: egui::Context,
    viewport: Option<Arc<Mutex<egui::ViewportId>>>,
}
impl PlaybackWake {
    fn request_repaint(&self) {
        if let Some(viewport)=&self.viewport {
            let id=*viewport.lock().unwrap();
            self.ctx.request_repaint_of(id);
        } else {
            self.ctx.request_repaint();
        }
    }
}
struct ProbeWake(PlaybackWake);
impl Drop for ProbeWake {
    fn drop(&mut self) { self.0.request_repaint(); }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum EpisodeRetry {
    Resume,
    Seek(f64),
    Fraction(f64),
}

// The far right edge is a seek to the last frame, not a completed history entry.
fn episode_seek_time(position: f64, duration: f64) -> f64 {
    if !duration.is_finite() || duration <= 0.0 { return 0.0; }
    position.clamp(0.0, (duration - 0.001).max(0.0))
}

#[derive(Default)]
struct EpisodeTransport {
    viewport: Arc<Mutex<egui::ViewportId>>,
    resolution_failed: bool,
    resolution_error: Option<String>,
    different_episode: bool,
    target: Option<EpisodeRetry>,
    retry: Option<EpisodeRetry>,
    initial_fraction: Option<f64>,
    drag_fraction: Option<f64>,
}

struct TransportInput {
    body: egui::Rect,
    position: f64,
    video_clicked: bool,
    wave_finished: bool,
    previous_volume: (f32, f32),
    television_volume_changed: bool,
    controls_visible: bool,
}

pub struct Preview { pub(crate) audio_mini:audio_mini::State, lyrics:lyrics::Lyrics, unresolved:bool, subtitle_overlay_revision:Option<u64>,subtitle_overlay:subtitle_overlay::Overlay,refreshing_info:bool,network_refresh_pending:bool,stream_buffer:Arc<stream_buffer::Pool>, episode_controls:bool, episode:EpisodeTransport, playback_speed:f64, network_recovery:buffering::RetryBudget,inactive:Option<(Instant,bool,bool)>,gpu_video:bool,video_frame:Option<Arc<crate::render_system::video::Frame>>,yuv_error:Arc<Mutex<Option<String>>>,live_subtitle:crate::live_subtitle::Live, subtitle_translation:crate::subtitle_translation::Translator, auto_subtitle:crate::auto_subtitle::Generator, subtitles:crate::subtitle_player::Subtitles,subtitle_revision:u64,gif_loop:crate::gif_playback::State,edit_clip:Option<Arc<crate::audio_edit::Clip>>,trim:crate::media_trim::Trim,trim_preview_end:Option<f64>,trim_preview_next:Option<(f64,f64)>,trim_scrub:Option<f64>,trim_manual_position:bool,overlay_interactive:bool,sidebar_width:f32,overlay_rect:Option<egui::Rect>,canvas_rect:Option<egui::Rect>,sidebar_rect:Option<egui::Rect>,playlist_mode:bool,playlist_previous:bool,playlist_previous_available:bool,playlist_sources:Option<(usize,Vec<(usize,String)>)>,playlist_source_pick:Option<usize>,playlist_next:bool,playlist_ended:bool,initial_seek:Option<f64>,history_file:Option<(PathBuf,crate::media_history::Identity)>,history_error:Option<String>,autoplay_pending:bool,meter_trails:[f32;2],video_gesture:Option<VideoGesture>,info:Option<Info>,probe:Option<mpsc::Receiver<Result<Info,String>>>,network:Option<(NetworkInput,Option<NetworkInput>)>,discover_network:bool,network_tab:bool,initial_audio:Option<usize>,playback:Option<Playback>,texture:Option<egui::TextureHandle>,poster:Option<egui::ColorImage>,error:Option<String>,position:f64,started:Option<Instant>,volume:f32,remembered_volume:f32,volume_hover:Option<Instant>,
    waveform:Option<Vec<Vec<f32>>>,wave_job:Option<WaveJob>,wave_error:Option<String>,scale_mode:String,display_aspect:u8,zoom:Option<f32>,pan:egui::Vec2,flip_x:bool,flip_y:bool,decoder:String,
    frame_times:Option<Arc<Vec<f64>>>,index_job:Option<IndexJob>,index_error:Option<String>,frame_job:Option<FrameJob>,current_frame:Option<usize>,selected_audio:Option<u64>,edit_audio:Option<edit_audio::Source>,edit_audio_muted:bool,edit_subtitle:Option<edit_audio::Source>,seek_drag:Option<(f64,bool)>,cache:Arc<Mutex<FrameCache>>,playback_origin:f64,resume_position:Option<f64>,keyboard_seek:Option<f64>,keyboard_seek_hint:Option<(f64,Instant)>,keyboard_volume_hint:Option<Instant> }
impl Default for Preview {fn default()->Self {let preference=*volume_preference().lock().unwrap();Self {audio_mini:Default::default(),lyrics:Default::default(),unresolved:false,subtitle_overlay_revision:None,subtitle_overlay:Default::default(),refreshing_info:false,network_refresh_pending:false,stream_buffer:Arc::new(Default::default()),episode_controls:false,episode:Default::default(),playback_speed:1.0,network_recovery:Default::default(),inactive:None,gpu_video:true,video_frame:None,yuv_error:Arc::new(Mutex::new(None)),live_subtitle:Default::default(),subtitle_translation:Default::default(),auto_subtitle:Default::default(),subtitles:Default::default(),subtitle_revision:0,gif_loop:Default::default(),edit_clip:None,trim:crate::media_trim::Trim::default(),trim_preview_end:None,trim_preview_next:None,trim_scrub:None,trim_manual_position:false,overlay_interactive:false,sidebar_width:0.0,overlay_rect:None,canvas_rect:None,sidebar_rect:None,playlist_mode:false,playlist_previous:false,playlist_previous_available:false,playlist_sources:None,playlist_source_pick:None,playlist_next:false,playlist_ended:false,initial_seek:None,history_file:None,history_error:None,autoplay_pending:false,meter_trails:[0.0;2],video_gesture:None,info:None,probe:None,network:None,discover_network:false,network_tab:false,initial_audio:None,playback:None,texture:None,poster:None,error:None,position:0.0,started:None,volume:preference.volume,remembered_volume:preference.remembered,volume_hover:None,waveform:None,wave_job:None,wave_error:None,scale_mode:"fit".into(),display_aspect:0,zoom:None,pan:egui::Vec2::ZERO,flip_x:false,flip_y:false,decoder:"auto".into(),frame_times:None,index_job:None,index_error:None,frame_job:None,current_frame:None,selected_audio:None,edit_audio:None,edit_audio_muted:false,edit_subtitle:None,seek_drag:None,cache:Arc::new(Mutex::new(FrameCache::default())),playback_origin:0.0,resume_position:None,keyboard_seek:None,keyboard_seek_hint:None,keyboard_volume_hint:None}}}
impl Preview {
    fn burned_subtitle(&self)->Option<crate::subtitle_player::Render>{
        if self.trim.is_open(){self.subtitles.render()}else{None}
    }
    fn refresh_subtitles(&mut self,ctx:&egui::Context,path:&Path){
        let Some(info)=&self.info else{return;};
        if info.video.is_none()||info.gif.is_some(){return;}
        self.subtitles.video_size(info.video,ctx);
        let language=info.audio_tracks.iter().find(|track|Some(track.index)==self.selected_audio).and_then(|track|track.language_name);
        if self.trim.is_open(){self.subtitles.poll_editor_preview(ctx);}
        else {self.subtitles.poll(&info.subtitles,language,(!self.network_tab).then_some(path),ctx);}
        self.subtitles.style_window(ctx,path);
        if !self.trim.is_open() {
            if self.subtitle_overlay_revision!=Some(self.subtitles.revision) {
                self.subtitle_overlay.set_source(self.subtitles.render());
                self.subtitle_overlay_revision=Some(self.subtitles.revision);
                ctx.request_repaint();
            }
            self.subtitle_revision=self.subtitles.revision;return;
        }
        if self.subtitle_overlay_revision.take().is_some(){self.subtitle_overlay.suspend();}
        if self.subtitle_revision!=self.subtitles.revision {
            let playing=self.is_playing();let position=self.position_now();let duration=info.duration;
            // Hold the last displayed frame until the new subtitle decoder delivers a frame.
            self.stop_playback();self.frame_job=None;
            self.cache=Arc::new(Mutex::new(FrameCache::default()));self.position=position;
            if !playing&&duration>0.0&&position>=duration{self.initial_seek=Some(duration);}
            self.subtitle_revision=self.subtitles.revision;
            if playing{self.play(ctx,path);}else if self.frame_times.is_some(){self.seek_frame(ctx,path);}
            else if let Some(info)=&self.info {
                let target=(position*info.fps).round() as usize;
                self.frame_job=Some(decode_frame(info,path,target,None,self.cache.clone(),&self.decoder,self.burned_subtitle(),ctx));
            }
        }
    }
    pub fn new(path: &Path) -> Self {
        let mut preview = Self::default();
        preview.autoplay_pending = true;
        if crate::remote_file::is_hls(path) { return preview; }
        let identity = crate::media_history::Identity::read(path);
        let position = identity.as_ref().map_or(0.0, |identity| crate::media_history::load(path, identity));
        preview.history_file = identity.map(|identity| (path.to_owned(), identity));
        preview.initial_seek = (position > 0.0).then_some(position);
        preview.position = position;
        preview
    }
    /// Playlist sessions never read or write the ordinary file history.
    pub(crate) fn for_unresolved_episode(previous:Option<&Self>)->Self{let mut preview=Self::for_playlist(0.0,false);preview.unresolved=true;preview.network_tab=true;preview.episode_controls=true;if let Some(previous)=previous{preview.volume=previous.volume;preview.remembered_volume=previous.remembered_volume;preview.playback_speed=previous.playback_speed;}preview}
    pub(crate) fn is_unresolved_episode(&self)->bool{self.unresolved}
    pub(crate) fn set_unresolved_error(&mut self,error:Option<String>) {
        if self.unresolved {
            self.error=error;
        } else {
            // A failed URL lookup can leave the last decoded frame and its metadata intact.
            self.episode.resolution_error=error.filter(|_|self.episode.resolution_failed);
        }
    }
    fn playback_error(&self)->Option<&String> {
        self.episode.resolution_error.as_ref().or(self.error.as_ref())
    }
    pub fn for_playlist(position:f64,autoplay:bool)->Self {
        let mut preview=Self::default();
        preview.playlist_mode=true;
        preview.position=if position.is_finite(){position.max(0.0)}else{0.0};
        preview.initial_seek=(preview.position>0.0).then_some(preview.position);
        preview.autoplay_pending=autoplay;
        preview
    }
    pub(crate) fn set_playlist_network(&mut self, path: &Path) {
        self.network_recovery=Default::default();
        self.network=Some((NetworkInput::new(path.to_owned()),None));
    }
    pub fn set_overlay_interactive(&mut self,visible:bool){self.overlay_interactive=visible;}
    pub fn set_sidebar_width(&mut self,width:f32){self.sidebar_width=width.max(0.0);}
    pub fn overlay_rect(&self)->Option<egui::Rect>{self.overlay_rect}
    pub fn canvas_rect(&self)->Option<egui::Rect>{self.canvas_rect}
    pub fn sidebar_rect(&self)->Option<egui::Rect>{self.sidebar_rect}
    pub fn playlist_position(&self)->f64 {self.position_now()}
    pub(crate) fn playback_speed(&self)->f64 {self.playback_speed}
    pub(crate) fn inherit_playback_speed(&mut self, speed:f64){self.playback_speed=if speed.is_finite(){speed.clamp(1.0,4.0)}else{1.0};}
    pub(crate) fn set_lyrics(&mut self,source:Option<&str>,ctx:&egui::Context){self.lyrics.update(source,ctx);}
    pub(crate) fn set_cached_lyrics(&mut self,path:&Path,ctx:&egui::Context){self.lyrics.update_local(path,ctx);}
    pub(crate) fn is_audio_presentation(&self)->bool{self.audio_only_codec().is_some()||self.audio_mini.known_audio}
    pub fn playlist_duration(&self)->Option<f64> {self.info.as_ref().map(|i|i.duration)}
    pub(crate) fn audio_only_codec(&self)->Option<String>{
        let info=self.info.as_ref()?;
        if info.video.is_some()||!info.audio{return None;}
        info.audio_tracks.iter().find(|track|Some(track.index)==self.selected_audio).or_else(||info.audio_tracks.first()).map(|track|track.codec.clone())
    }
    pub fn playlist_playing(&self)->bool {self.is_playing()}
    pub fn playlist_failed(&self)->bool {self.error.is_some()}
    pub(crate) fn take_episode_retry(&mut self) -> Option<EpisodeRetry> {
        self.episode.retry.take()
    }
    fn playback_wake(&self,ctx:&egui::Context)->PlaybackWake {
        PlaybackWake {ctx:ctx.clone(),viewport:self.episode_controls.then(||self.episode.viewport.clone())}
    }
    pub(crate) fn set_episode_resolution(&mut self, pending: bool, failed: bool, different_episode: bool, target: Option<EpisodeRetry>) {
        self.network_refresh_pending = pending;
        self.episode.resolution_failed = failed;
        self.episode.different_episode = different_episode;
        self.episode.target = target;
    }
    fn needs_episode_retry(&self) -> bool {
        self.episode_controls && (self.unresolved || self.error.is_some()
            || self.network_refresh_pending || self.episode.resolution_failed)
    }
    fn episode_seek_pending(&self) -> bool {
        self.needs_episode_retry() || (self.episode_controls && (self.probe.is_some() || self.refreshing_info))
    }
    fn transport_loading(&self) -> bool {
        self.network_refresh_pending || self.probe.is_some() || self.playback.as_ref().is_some_and(|job|
            job.control.buffering.load(Ordering::Relaxed) && !job.control.paused.load(Ordering::Relaxed))
    }
    fn episode_audio_waiting(&self) -> bool {
        self.episode_controls && (self.episode_seek_pending() || self.playback.as_ref()
            .is_some_and(|job|job.control.buffering.load(Ordering::Relaxed)))
    }
    fn transport_duration(&self) -> f64 {
        if self.episode.different_episode {0.0} else {self.playlist_duration().unwrap_or(0.0)}
    }
    pub(crate) fn episode_scrubbing(&self) -> bool {
        self.episode_controls && (self.seek_drag.is_some() || self.episode.drag_fraction.is_some() || self.keyboard_seek.is_some())
    }
    fn cancel_episode_scrub(&mut self) {
        if self.episode_controls {
            self.seek_drag=None;
            self.episode.drag_fraction=None;
            self.keyboard_seek=None;
        }
    }
    pub(crate) fn prepare_episode_fraction(&mut self, fraction: f64) {
        self.episode.initial_fraction = Some(fraction.clamp(0.0, 1.0));
        self.autoplay_pending = true;
    }
    fn apply_probe_position(&mut self, duration: f64) {
        self.position = if let Some(fraction) = self.episode.initial_fraction.take() {
            episode_seek_time(fraction * duration, duration)
        } else if self.playlist_mode && duration <= 0.0 {
            0.0
        } else {
            crate::media_history::restore_position(self.position, duration)
        };
    }
    fn finish_episode_seek(&mut self,ctx:&egui::Context,position:f64) {
        let drag=self.seek_drag.take();
        let duration=self.transport_duration();
        if let Some(fraction)=self.episode.drag_fraction.take() {
            self.seek_episode(ctx,EpisodeRetry::Fraction(fraction));
        } else if duration>0.0 {
            let target=drag.map_or(position,|drag|drag.0);
            self.seek_episode(ctx,EpisodeRetry::Seek(episode_seek_time(target,duration)));
        }
    }
    // While the fresh URL is being probed, update its starting point in place.
    // An expired or unresolved URL belongs to the episode resolver instead.
    fn seek_episode(&mut self, ctx: &egui::Context, target: EpisodeRetry) {
        if self.needs_episode_retry() {
            self.episode.retry = Some(target);
        } else {
            match target {
                EpisodeRetry::Seek(position) => self.prepare_network_resume(position, true),
                EpisodeRetry::Fraction(fraction) => self.prepare_episode_fraction(fraction),
                EpisodeRetry::Resume => self.autoplay_pending = true,
            }
        }
        ctx.request_repaint();
    }
    pub(crate) fn prepare_network_resume(&mut self, position: f64, playing: bool) {
        self.stop_playback();
        self.position = if position.is_finite() { position.max(0.0) } else { 0.0 };
        self.initial_seek = (self.position > 0.0).then_some(self.position);
        self.autoplay_pending = playing;
    }

    pub fn set_playlist_previous_available(&mut self,available:bool){self.playlist_previous_available=available;}
    pub(crate) fn enable_episode_controls(&mut self,previous:bool){self.episode_controls=true;self.playlist_mode=true;self.playlist_previous_available=previous;}
    pub fn take_playlist_previous(&mut self)->bool {std::mem::take(&mut self.playlist_previous)}
    pub(crate) fn set_playlist_sources(&mut self,sources:Option<(usize,Vec<(usize,String)>)>){self.playlist_sources=sources;}
    pub(crate) fn take_playlist_source(&mut self)->Option<usize>{self.playlist_source_pick.take()}
    fn television_keyboard(&mut self,ui:&egui::Ui)->bool{
        if self.playlist_sources.is_none() || text_input_active(ui.ctx()) || egui::Popup::is_any_open(ui.ctx()) || !ui.input(|input|input.focused){return false;}
        let mut channel=0;let mut source=0;let mut volume=0;
        ui.input_mut(|input|input.events.retain(|event|{
            let egui::Event::Key{key,pressed:true,modifiers,repeat,..}=event else{return true;};
            if *modifiers==egui::Modifiers::NONE{
                match key{
                    egui::Key::ArrowLeft=>{if !repeat{channel=-1;}},
                    egui::Key::ArrowRight=>{if !repeat{channel=1;}},
                    egui::Key::ArrowUp=>volume+=1,
                    egui::Key::ArrowDown=>volume-=1,
                    _=>return true,
                }
                false
            }else if modifiers.ctrl && !modifiers.alt && !modifiers.shift && !modifiers.mac_cmd && matches!(key,egui::Key::ArrowLeft|egui::Key::ArrowRight){
                if !repeat{source=if *key==egui::Key::ArrowLeft{-1}else{1};}false
            }else{true}
        }));
        self.keyboard_seek=None;self.keyboard_seek_hint=None;
        if channel<0 && self.playlist_previous_available{self.playlist_previous=true;}
        if channel>0{self.playlist_next=true;}
        if source!=0{if let Some((selected,sources))=&self.playlist_sources{self.playlist_source_pick=cycled_source(*selected,sources,source);}}
        if volume!=0{
            self.volume=(self.volume+volume as f32*0.05).clamp(0.0,1.0);if self.volume>0.0{self.remembered_volume=self.volume;}
            self.keyboard_volume_hint=Some(Instant::now()+Duration::from_millis(200));
            let mut preference=volume_preference().lock().unwrap();preference.volume=self.volume;preference.remembered=self.remembered_volume;preference.dirty=true;
            if let Some(job)=&self.playback{job.control.volume.store(self.volume.to_bits(),Ordering::Relaxed);}
        }
        if ui.input(|input|input.key_down(egui::Key::ArrowUp)||input.key_down(egui::Key::ArrowDown)) && self.keyboard_volume_hint.is_some(){self.keyboard_volume_hint=Some(Instant::now()+Duration::from_millis(200));}
        volume!=0
    }
    #[cfg(test)]
    pub(crate) fn test_probe_pending(&mut self)->impl std::any::Any{
        let (sender,receiver)=mpsc::channel::<Result<Info,String>>();self.probe=Some(receiver);self.info=None;self.error=None;sender
    }
    #[cfg(test)]
    pub(crate) fn test_probe_error(&mut self){self.probe=None;self.info=None;self.error=Some("Test source: HTTP 404".into());}
    fn source_menu_width(&self)->f32{
        if self.playlist_sources.is_some(){56.0}else{0.0}
    }
    fn source_menu(&mut self,ui:&mut egui::Ui){
        if let Some((selected,sources))=&self.playlist_sources{
            let ordinal=sources.iter().position(|(index,_)|index==selected).unwrap_or(0)+1;
            let label=crate::localization::tr("源{0}").replace("{0}",&ordinal.to_string());
            ui.allocate_ui_with_layout(egui::vec2(56.0,28.0),egui::Layout::centered_and_justified(egui::Direction::LeftToRight),|ui|{
                egui::menu::MenuButton::from_button(egui::Button::new(label).min_size(egui::vec2(56.0,28.0)).truncate()).config(egui::menu::MenuConfig::default().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)).ui(ui, |ui|{
                crate::theme::menu_no_wrap(ui);
                for (ordinal,(index,address)) in sources.iter().enumerate(){
                    if ui.selectable_label(index==selected,crate::localization::tr("源{0}").replace("{0}",&(ordinal+1).to_string())).on_hover_text(address).clicked(){self.playlist_source_pick=Some(*index);ui.close();}
                }
                });
            });
        }
    }
    fn video_regions(&mut self,bounds:egui::Rect,fullscreen:bool)->egui::Rect{
        let body=egui::Rect::from_min_max(bounds.min,egui::pos2(bounds.right(),
            (bounds.bottom()-if fullscreen{0.0}else{32.0}).max(bounds.top()+1.0)));
        let width=self.sidebar_width.min((body.width()-100.0).max(0.0));
        let canvas=egui::Rect::from_min_max(body.min,egui::pos2(body.right()-width,body.bottom()));
        self.canvas_rect=Some(canvas);
        self.sidebar_rect=(width>6.0).then(||egui::Rect::from_min_max(egui::pos2(canvas.right()+6.0,body.top()),body.max));
        self.overlay_rect=self.playlist_mode.then(||egui::Rect::from_center_size(
            egui::pos2(canvas.right()-12.0,canvas.center().y),egui::vec2(24.0,60.0)));
        canvas
    }
    fn pending_video(&mut self,ui:&mut egui::Ui,path:&Path,fullscreen:bool,loading:bool){
        if self.episode_controls&&!fullscreen {
            let id=ui.id().with("episode_metadata_height");
            let height=ui.ctx().data(|d|d.get_temp::<f32>(id))
                .unwrap_or(2.0*(ui.spacing().interact_size.y+ui.spacing().item_spacing.y));
            ui.add_space(height.min((ui.available_height()-64.0).max(0.0)));
        }
        let bounds=ui.available_rect_before_wrap();
        let canvas=self.video_regions(bounds,fullscreen);
        ui.allocate_rect(canvas,egui::Sense::hover());
        let mut video_clicked=false;
        if loading && self.episode_controls {
            let label=if self.network_refresh_pending {"正在获取播放地址…"} else {"正在加载…"};
            ui.painter().with_clip_rect(canvas).text(canvas.center(),egui::Align2::CENTER_CENTER,
                crate::localization::tr(label),egui::FontId::proportional(14.0),ui.visuals().weak_text_color());
        } else if loading {
            let rect=egui::Rect::from_center_size(canvas.center(),egui::vec2(32.0,32.0));
            ui.put(rect,egui::Spinner::new());
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }else if self.episode_controls {
            let side=128.0_f32.min(canvas.width().min(canvas.height())).max(1.0);
            let rect=egui::Rect::from_center_size(canvas.center(),egui::Vec2::splat(side));
            let button=ui.interact(rect,ui.make_persistent_id("video_initial_play"),egui::Sense::click());
            video_clicked=button.clicked();
            paint_large_play(ui,rect,if button.hovered(){ui.visuals().selection.bg_fill}else{ui.visuals().text_color()});
        }
        if self.episode_controls {
            self.show_transport(ui,path,TransportInput {
                body:canvas, position:self.position, video_clicked, wave_finished:false,
                previous_volume:(self.volume,self.remembered_volume), television_volume_changed:false,
                controls_visible:!fullscreen || fullscreen_controls_visible(ui.ctx()),
            });
        } else {
            self.pending_source_controls(ui,fullscreen);
        }
        ui.allocate_rect(bounds,egui::Sense::hover());
    }
    fn pending_source_controls(&mut self,ui:&mut egui::Ui,fullscreen:bool){
        if !self.network_tab&&self.playlist_sources.is_none(){return;}
        if fullscreen&&!fullscreen_controls_visible(ui.ctx()){return;}
        let bounds=ui.available_rect_before_wrap();
        let rect=egui::Rect::from_min_size(egui::pos2(bounds.left(),bounds.bottom()-32.0),egui::vec2(bounds.width(),32.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)),|ui|{
            if fullscreen||floating::is_window(ui.ctx()){floating::style_controls(ui);}
            let compact=floating::is_window(ui.ctx())&&ui.available_width()<520.0;
            if compact{ui.spacing_mut().item_spacing.x=3.0;}
            ui.add_enabled_ui(false,|ui|{
                if self.playlist_mode{transport_button(ui,crate::icons::Icon::Previous,crate::localization::tr("上一项"));}
                transport_button(ui,crate::icons::Icon::Play,crate::localization::tr("播放"));
                transport_button(ui,if self.playlist_mode{crate::icons::Icon::Next}else{crate::icons::Icon::Stop},crate::localization::tr("下一项"));
                volume_control(ui,Path::new("pending-video"),&mut self.volume,&mut self.remembered_volume,&mut self.volume_hover,None);
                let _=ui.button(format!("{}x",self.playback_speed));
                let spacing=ui.spacing().item_spacing.x;
                let reserved=self.source_menu_width()+2.0*(28.0+spacing)+if compact{0.0}else{96.0};
                let (timeline,_)=ui.allocate_exact_size(egui::vec2((ui.available_width()-reserved).max(1.0),28.0),egui::Sense::hover());
                ui.painter().rect_filled(timeline,3.0,ui.visuals().extreme_bg_color);
                ui.painter().with_clip_rect(timeline).text(timeline.center(),egui::Align2::CENTER_CENTER,format!("{} / —",time(self.position)),egui::FontId::proportional(13.0),ui.visuals().weak_text_color());
                if !compact{receive_rate_label(ui,"↓ — KB/s");}
            });
            self.source_menu(ui);floating::mode_buttons(ui);
        });
    }
    pub fn take_playlist_next(&mut self)->bool {std::mem::take(&mut self.playlist_next)}
    pub fn take_playlist_end(&mut self)->bool {std::mem::take(&mut self.playlist_ended)}
    pub fn playlist_seek(&mut self,ctx:&egui::Context,path:&Path,position:f64){
        let playing=self.is_playing();self.stop_playback();self.frame_job=None;
        self.position=position;self.initial_seek=Some(position);self.current_frame=None;
        if playing{self.play(ctx,path);}else{self.seek_frame(ctx,path);}
    }
    fn sync_output_volume(&self) {
        if let Some(job) = &self.playback {
            job.control.volume.store(self.volume.to_bits(), Ordering::Relaxed);
        }
        let mut preference = volume_preference().lock().unwrap();
        if preference.volume != self.volume || preference.remembered != self.remembered_volume {
            preference.volume = self.volume;
            preference.remembered = self.remembered_volume;
            preference.dirty = true;
        }
    }
    pub fn request_playback(&mut self) { self.autoplay_pending = true; }
    fn save_position(&mut self) {
        if self.info.is_none() { return; }
        if let Some((path, identity)) = &self.history_file {
            let position = self.position_now();
            let position = self.info.as_ref().filter(|info| info.duration.is_finite() && info.duration > 0.0)
                .map_or(position, |info| position.min(info.duration));
            self.history_error = crate::media_history::save(path, identity, position).err();
            if let Some(error) = &self.history_error { crate::media_history::report_error(error); }
        }
    }
    pub fn retry_missing_decoder(&mut self) {
        if self.info.is_none() && self.error.is_some(){self.error=None;self.probe=None;}
    }
    pub fn has_video(&self)->bool {self.info.as_ref().is_some_and(|info|info.video.is_some())}
    pub(crate) fn native_video_size(&self)->Option<egui::Vec2>{
        let [w,h]=self.info.as_ref()?.video?;
        (w>0&&h>0).then_some(egui::vec2(w as f32,h as f32))
    }
    pub fn stream_title(&self) -> Option<&str> {
        self.info.as_ref()?.stream_title.as_deref()
    }
    pub(crate) fn for_network(inputs: Option<(NetworkInput, Option<NetworkInput>)>,
        discover: bool, previous: Option<&Self>) -> Self {
        let mut preview = Self::default();
        preview.network_tab = true;
        preview.network = inputs;
        preview.discover_network = discover;
        preview.position = previous.map_or(0.0, Self::position_now);
        preview.initial_seek = (preview.position > 0.0).then_some(preview.position);
        preview.autoplay_pending = previous.is_none_or(|previous| previous.autoplay_pending || previous.is_playing());
        if let Some(previous) = previous {
            // Same-media URL refresh keeps presentation while fresh metadata is probed.
            preview.episode.initial_fraction=previous.episode.initial_fraction;
            if previous.episode_controls {
                preview.zoom=previous.zoom;
                preview.pan=previous.pan;
                preview.flip_x=previous.flip_x;
                preview.flip_y=previous.flip_y;
            }
            preview.audio_mini=previous.audio_mini.clone();preview.audio_mini.pick=None;preview.audio_mini.mode_changed=false;
            preview.info=previous.info.clone();preview.refreshing_info=preview.info.is_some();
            if let Some(info)=&mut preview.info {
                info.network_video=preview.network.as_ref().map(|(video,_)|video.clone());
                info.network_audio=preview.network.as_ref().and_then(|(_,audio)|audio.clone());
                info.variants=Default::default();
            }
            preview.texture=previous.texture.clone();preview.video_frame=previous.video_frame.clone();
            preview.poster=previous.poster.clone();preview.current_frame=previous.current_frame;
            preview.selected_audio=previous.selected_audio;
            preview.initial_audio = previous.info.as_ref().and_then(|info| info.audio_tracks.iter().position(|track| Some(track.index) == previous.selected_audio));
            preview.volume = previous.volume;
            preview.remembered_volume = previous.remembered_volume;
            preview.playback_speed = previous.playback_speed;
            preview.decoder = previous.decoder.clone();
            preview.scale_mode = previous.scale_mode.clone();
            preview.display_aspect = previous.display_aspect;
        }
        preview
    }

    pub(crate) fn playback_address(&self, path: &Path) -> String {
        self.info.as_ref().and_then(|info| info.network_video.as_ref())
            .or_else(|| self.network.as_ref().map(|(video, _)| video))
            .map_or(path, |video| video.path.as_path())
            .to_string_lossy().into_owned()
    }
    pub(crate) fn playback_starting(&self) -> bool { self.network_tab && self.autoplay_pending && (self.info.is_none() || self.probe.is_some() || self.refreshing_info) && self.error.is_none() }
    pub(crate) fn for_network_episode(inputs:Option<(NetworkInput,Option<NetworkInput>)>,discover:bool,previous:Option<&Self>)->Self{
        let mut preview=Self::for_network(inputs,discover,previous);preview.info=None;preview.refreshing_info=false;preview.texture=None;preview.video_frame=None;preview.poster=None;preview.current_frame=None;preview.selected_audio=None;preview.position=0.0;preview.initial_seek=None;preview.autoplay_pending=true;
        preview.episode.initial_fraction=None;
        preview.zoom=None;preview.pan=egui::Vec2::ZERO;preview.flip_x=false;preview.flip_y=false;
        if let Some(previous)=previous{preview.volume=previous.volume;preview.remembered_volume=previous.remembered_volume;}
        preview
    }

    pub(crate) fn has_media_info(&self) -> bool { self.info.is_some() }

    pub(crate) fn network_variants(&self) -> Option<&(Vec<NetworkFormat>,Vec<NetworkFormat>)> {
        self.info.as_ref().map(|info| &info.variants)
    }
    pub(crate) fn keep_music_switch(&self,ui:&mut egui::Ui,keep:&mut bool) {
        if self.has_video() { *keep=false; }
        else if self.is_audio_presentation() && !floating::is_window(ui.ctx()) {
            crate::theme::small_toggle_switch(ui,crate::localization::tr("保持运行"),keep);
        }
    }
    pub fn header_controls(&mut self,ui:&mut egui::Ui,path:&Path) {
        if !self.info.as_ref().is_some_and(|info|info.video.is_some()){return;}
        if let Some(metadata)=self.info.as_ref().and_then(|info|info.gif) {self.gif_loop.controls(ui,metadata);}
        let previous=self.decoder.clone();
        crate::theme::video_decoder_selector(ui,&mut self.decoder);
        self.scale_controls(ui);
        if !self.network_tab { self.frame_index_status(ui); }
        if previous!=self.decoder {let playing=self.is_playing();self.stop_playback();self.cache=Arc::new(Mutex::new(FrameCache::default()));if playing{self.play(ui.ctx(),path);}else{self.error=None;}}
    }
    pub(crate) fn error_controls(&mut self,ui:&mut egui::Ui,path:&Path) {
        let popup=egui::Id::new(("playback_error_details",ui.ctx().viewport_id(),path));
        let Some(error)=self.playback_error().cloned() else {
            if egui::Popup::is_id_open(ui.ctx(), popup){egui::Popup::close_all(ui.ctx());}
            return;
        };
        let red=egui::Color32::from_rgb(235,65,65);
        let response=ui.add(egui::Button::new(egui::RichText::new(crate::localization::tr("发生错误")).color(red))
            .wrap_mode(egui::TextWrapMode::Extend).stroke(egui::Stroke::new(1.0_f32,red)));
        if response.clicked(){egui::Popup::toggle_id(ui.ctx(), popup);}
        crate::egui_compat::popup_below_widget(ui,popup,&response,egui::PopupCloseBehavior::CloseOnClickOutside,|ui|{
            let width=(ui.ctx().content_rect().width()-32.0).clamp(100.0,640.0);
            ui.set_max_width(width);
            egui::ScrollArea::vertical().max_height(240.0).show(ui,|ui|{
                let mut text=egui::text::LayoutJob::simple(compact_error(&error),egui::TextStyle::Body.resolve(ui.style()),ui.visuals().warn_fg_color,ui.available_width().min(width));
                text.halign=egui::Align::Min;text.justify=false;
                // Label rewrites LayoutJob alignment from the parent layout. A galley
                // preserves the left-aligned, non-justified layout for long URLs.
                let galley=ui.fonts_mut(|fonts|fonts.layout_job(text));
                ui.add(egui::Label::new(galley));
            });
            ui.horizontal(|ui|{
                if ui.button(crate::localization::tr("重试")).clicked(){self.retry_error(path);ui.close();}
                if ui.button(crate::localization::tr("前往第三方支持")).clicked(){crate::third_party::request_open(ui.ctx());ui.close();}
            });
        });
    }
    fn retry_error(&mut self,path:&Path) {
        if self.episode_controls {self.episode.retry=Some(EpisodeRetry::Resume);return;}
        self.network_recovery=Default::default();self.stop_playback();
        if self.network.is_some() || crate::remote_file::is_hls(path) {self.autoplay_pending=true;}
        self.cache=Arc::new(Mutex::new(FrameCache::default()));self.error=None;self.poster=None;self.texture=None;self.video_frame=None;self.info=None;self.wave_job=None;self.waveform=None;self.wave_error=None;self.frame_times=None;self.index_job=None;self.index_error=None;self.frame_job=None;self.current_frame=None;
    }
    pub fn frame_index_status(&self, ui: &mut egui::Ui) {
        if self.index_job.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.add(egui::Label::new(crate::localization::tr("正在索引视频帧…"))
                    .wrap_mode(egui::TextWrapMode::Extend));
            });
        }
    }
    fn scale_controls(&mut self,ui:&mut egui::Ui) {
        let previous_scale=self.scale_mode.clone();
        let overlay=is_fullscreen(ui.ctx())||floating::is_window(ui.ctx());
        let background=if overlay{floating::backdrop(ui.visuals().window_fill)}else{egui::Color32::TRANSPARENT};
        if overlay{crate::theme::video_scale_selector_with_alpha(ui,&mut self.scale_mode,166);}else{crate::theme::video_scale_selector(ui,&mut self.scale_mode);}
        let aspect=match self.display_aspect{1=>"16:9",2=>"4:3",_=>crate::localization::tr("原始比例")};
        egui::Frame::new()
            .fill(background)
            .stroke(ui.visuals().widgets.inactive.bg_stroke)
            .corner_radius(3)
            .inner_margin(egui::Margin::symmetric(5,1))
            .show(ui,|ui|ui.small(aspect)).response.on_hover_text(crate::localization::tr("显示比例"));
        if previous_scale!=self.scale_mode {
            self.video_gesture=None;
            self.pan=egui::Vec2::ZERO;
            if self.scale_mode=="native"{self.zoom=Some(1.0);}
            if self.scale_mode=="fit"{self.zoom=None;}
        }
        let mirror=match (self.flip_x,self.flip_y){(false,false)=>"无镜像",(true,false)=>"左右镜像",(false,true)=>"上下镜像",(true,true)=>"上下左右镜像"};
        egui::Frame::new()
            .fill(background)
            .stroke(ui.visuals().widgets.inactive.bg_stroke)
            .corner_radius(3)
            .inner_margin(egui::Margin::symmetric(5, 1))
            .show(ui, |ui| ui.small(crate::localization::tr(mirror)));
        if let Some(zoom)=self.zoom {if overlay{egui::Frame::NONE.fill(background).inner_margin(egui::Margin::symmetric(5,1)).corner_radius(3).show(ui,|ui|{ui.small(format!("{:.1}%",zoom*100.0));});}else{ui.small(format!("{:.1}%",zoom*100.0));}}
    }
    pub(crate) fn display_aspect(&self)->u8 {self.display_aspect}
    pub(crate) fn set_display_aspect(&mut self,aspect:u8){self.display_aspect=aspect.min(2);}
    pub fn file_size(&self)->Option<u64> {self.info.as_ref().map(|info|info.file_size)}
    pub fn trim_entry_button(&mut self,ui:&mut egui::Ui,path:&Path) {
        if !self.network_tab {self.lyrics.update_local(path,ui.ctx());}
        let duration=self.info.as_ref().map_or(0.0,|info|info.duration);
        let label=if self.info.as_ref().is_some_and(|info|info.video.is_some()){"视频编辑"}else{"音频编辑"};
        if ui.add_enabled(duration>0.0,egui::Button::new(crate::localization::tr(label))).clicked() {
            self.open_trim_editor(ui,path,duration);
        }
        if !self.has_video(){self.lyrics.tabs(ui);}
    }
    fn open_trim_editor(&mut self,ui:&egui::Ui,path:&Path,duration:f64) {
            self.autoplay_pending=false;self.initial_seek=None;self.stop_playback();
            self.playlist_ended=false;self.playlist_next=false;
            let key=std::fs::canonicalize(path).unwrap_or_else(|_|path.to_owned());
            TRIM_EDITORS.with(|editors| {
                let mut editors=editors.borrow_mut();
                editors.entry(key.clone()).or_insert_with(|| {
                    TrimEditor::new(key.clone(), self.detached_trim_player(duration))
                });
            });
            crate::native_window::wake(ui.ctx(),egui::Id::new(("media_trim",&key)));
    }
    fn detached_trim_player(&self,duration:f64)->Self {
        let mut player=Self::default();
        player.info=self.info.clone();player.selected_audio=self.selected_audio;
        player.waveform=self.waveform.clone();player.volume=self.volume;player.remembered_volume=self.remembered_volume;
        player.trim.open(duration);
        player
    }
    fn trim_player(info:Info)->Self {
        let mut player=Self::default();
        player.trim.open(info.duration);
        player.selected_audio=info.audio_tracks.iter().find(|track|track.default)
            .or_else(||info.audio_tracks.first()).map(|track|track.index);
        player.info=Some(info);
        player
    }
    fn is_playing(&self)->bool {self.playback.as_ref().is_some_and(|job|!job.control.paused.load(Ordering::Relaxed))}
    fn position_now(&self)->f64 {
        let position=if self.is_playing(){self.playback_origin+self.playback.as_ref().map_or(0.0,|job|job.control.elapsed())}else{self.position};
        self.stream_buffer.position(position);position
    }
    pub fn pause(&mut self) {
        if !self.is_playing(){return;}
        self.position=self.position_now();self.started=None;
        if let Some(job)=&self.playback {job.control.suspend(Some(true),None);*job.notice.lock().unwrap()=Default::default();}
        if let Some(time)=self.current_frame.and_then(|i|self.frame_times.as_ref()?.get(i).copied()){self.position=time;}
        self.resume_position=Some(self.position);
    }
    fn retry_without_stream_buffer(&mut self,ctx:&egui::Context,path:&Path)->bool {
        if !self.playback.as_ref().is_some_and(|job|job.control.stream_buffer_used.load(Ordering::Relaxed)){return false;}
        if !self.stream_buffer.disable(){return false;}
        let playing=self.is_playing();let position=self.position_now();
        self.stop_playback();self.position=position;self.error=None;
        crate::error_log::error("media_preview/hls_bridge","Buffered input failed; retrying original input at the same media position");
        if playing{self.play(ctx,path);}else{self.initial_seek=(position>0.0).then_some(position);}
        true
    }
    fn recover_network(&mut self,ctx:&egui::Context,path:&Path) {
        let Some(job)=self.playback.as_ref().filter(|job|(job.control.network_video || job.control.network_buffer)&&!job.control.paused.load(Ordering::Relaxed)) else{return;};
        if !job.control.network_video {
            // The worker publishes its error before done. Leave it queued during
            // backoff so pausing or replacing this job also cancels the retry.
            if !job.done.load(Ordering::Acquire) || job.control.audio_ended.load(Ordering::Relaxed) {return;}
            let delay=self.network_recovery.audio_delay(self.position_now());
            if !delay.is_zero(){ctx.request_repaint_after(delay);return;}
        }
        let error=job.errors.try_recv().ok();
        let stalled=self.info.as_ref().is_some_and(|info|job.control.network_stalled(info.duration,self.playback_origin));
        if error.is_none()&&!stalled{return;}
        let video_ready=job.control.video_ready.load(Ordering::Relaxed);
        let started=if job.control.network_video {video_ready}else{self.playback_origin>0.0 || job.control.elapsed()>0.0};
        if self.retry_without_stream_buffer(ctx,path){return;}
        // Initial unsupported-codec/open failures should keep their original
        // error instead of repeatedly opening a source that never decoded.
        if error.is_some()&&!started{self.error=error;self.stop_playback();return;}
        let position=self.position_now();
        let retry=self.network_recovery.allow(position);
        self.stop_playback();self.position=position;
        if retry {
            if self.info.as_ref().is_some_and(|info|info.duration<=0.0){self.position=0.0;}
            self.play(ctx,path);
        }else{
            let message=crate::localization::tr("网络播放读取停滞，自动重连已达上限，请重试或切换线路。");
            self.error=Some(error.map_or_else(||message.to_owned(),|error|format!("{message}\n{error}")));
        }
    }
    fn stop_playback(&mut self){self.live_subtitle.reset();self.finish_playback();}
    fn finish_playback(&mut self){self.pause();self.playback=None;self.started=None;self.resume_position=None;}
    fn stop_and_rewind(&mut self){
        self.stop_playback();self.position=0.0;self.initial_seek=None;
        self.trim_preview_next=None;self.trim_preview_end=None;
    }
    pub(crate) fn suspend_tab(&mut self) {
        if self.inactive.is_some(){return;}
        self.cancel_episode_scrub();
        let resume=self.is_playing()||self.autoplay_pending;
        self.autoplay_pending=false;self.pause();self.save_position();
        self.inactive=Some((Instant::now(),resume,false));
    }
    pub(crate) fn expire_inactive(&mut self,ctx:&egui::Context) {
        if let Some((since,resume,false))=self.inactive {
            let remaining=Duration::from_secs(300).saturating_sub(since.elapsed());
            if remaining.is_zero(){self.deactivate();self.inactive=Some((since,resume,true));}
            else{ctx.request_repaint_after(remaining);}
        }
    }
    fn resume_tab(&mut self,ctx:&egui::Context,path:&Path) {
        self.expire_inactive(ctx);
        if let Some((since,resume,_))=self.inactive.take(){
            let closed=self.playback.as_ref().is_some_and(|job|job.done.load(Ordering::Relaxed)||job.errors.try_recv().is_ok());
            if self.episode_controls && resume && (closed || since.elapsed()>=Duration::from_secs(60) || self.error.is_some()) {
                let position=self.position_now();self.stop_playback();self.position=position;
                self.error=None;self.autoplay_pending=false;self.episode.retry=Some(EpisodeRetry::Resume);
                return;
            }
            if closed {self.playback=None;self.resume_position=None;}
            if resume {self.autoplay_pending=true;if self.info.is_some(){self.autoplay_pending=false;self.play(ctx,path);}}
        }
    }
    pub fn deactivate(&mut self) {
        self.subtitle_overlay.suspend();
        self.inactive=None;
        self.keyboard_seek = None;
        self.keyboard_seek_hint = None;
        self.keyboard_volume_hint = None;
        self.autoplay_pending = false;
        self.meter_trails=[0.0;2];
        self.video_gesture=None;
        self.stop_playback();
        self.save_position();
        if let Some(frame)=self.current_frame.and_then(|index|self.cache.lock().unwrap().get(index)){self.poster=Some(frame.clone());}
        self.texture=None;self.video_frame=None;self.wave_job=None;self.index_job=None;self.frame_job=None;self.cache=Arc::new(Mutex::new(FrameCache::default()));}
    pub(crate) fn pause_floating(&mut self) {
        self.autoplay_pending=false;
        self.keyboard_seek=None;
        self.keyboard_seek_hint=None;
        self.keyboard_volume_hint=None;
        self.video_gesture=None;
        self.pause();
        self.save_position();
    }
    pub(crate) fn pause_for_boss(&mut self)->bool{let resume=self.is_playing()||self.autoplay_pending;self.pause_floating();resume}
    fn show_trim_editor(&mut self,ui:&mut egui::Ui,path:&Path,window_path:&Path,queue:&mut crate::media_edit_queue::Panel) {
        let render_error=self.yuv_error.lock().unwrap().take();
        if render_error.is_some(){let playing=self.is_playing();self.position=self.position_now();self.gpu_video=false;self.video_frame=None;self.resume_position=None;if playing{self.play(ui.ctx(),path);}else if let Some(info)=&self.info{let target=self.current_frame.unwrap_or((self.position*info.fps).round() as usize);self.frame_job=Some(decode_frame(info,path,target,self.frame_times.clone(),self.cache.clone(),&self.decoder,self.burned_subtitle(),ui.ctx()));}}
        self.refresh_subtitles(ui.ctx(),path);
        self.subtitles.status(ui);
        if let Some(info)=&self.info {
            if info.video.is_none() {
                self.trim.prepare_audio(&info.ffmpeg,path,info.duration,self.selected_audio.unwrap_or(0),info.source_channels as usize,ui.ctx());
            }
        }
        if let Some(clip)=self.trim.clip() {
            if self.edit_clip.as_ref().is_none_or(|old|old.path!=clip.path){
                self.stop_playback();self.trim_preview_end=None;self.frame_job=None;self.wave_job=None;
                self.waveform=None;self.wave_error=None;self.error=None;
                self.position=self.position.min(clip.duration);self.selected_audio=Some(0);
                if let Some(info)=&mut self.info{info.duration=clip.duration;}
                self.edit_clip=Some(clip);
            }
        }
        let playback_path=self.edit_clip.as_ref().map_or_else(||path.to_owned(),|clip|clip.path.clone());
        if let Some(info)=self.info.as_ref().filter(|info|info.video.is_some()) {
            if self.frame_times.is_none() && self.index_job.is_none() && self.index_error.is_none(){self.index_job=Some(index_frames(info,path,ui.ctx()));}
        }

        if let Some(job)=&self.index_job {match job.receiver.try_recv(){
            Ok(result)=>{self.index_job=None;match result {
                Ok(times)=>{
                    self.frame_times=Some(Arc::new(times));
                    if !self.is_playing() {
                        if let Some(position) = self.initial_seek {
                            self.frame_job = None;
                            self.cache = Arc::new(Mutex::new(FrameCache::default()));
                            self.current_frame = None;
                            let dragging = self.trim_scrub.is_some();
                            self.preview_trim_position(ui.ctx(), &playback_path, position, dragging);
                        }
                    }
                },Err(error)=>self.index_error=Some(error)}},
            Err(mpsc::TryRecvError::Disconnected)=>{self.index_job=None;self.index_error=Some("视频帧索引失败".into());},Err(mpsc::TryRecvError::Empty)=>{}
        }}
        if let Some(job)=&self.frame_job {match job.receiver.try_recv(){
            Ok(result)=>{self.frame_job=None;match result {Ok((index,frame))=>{self.poster=Some(frame.clone());self.video_frame=None;self.current_frame=Some(index);self.position=self.initial_seek.unwrap_or_else(||self.frame_times.as_ref().and_then(|times|times.get(index)).copied().unwrap_or(self.position));present_playback_frame(&mut self.texture,&mut self.video_frame,PlaybackFrame::Rgba(frame),self.gpu_video,ui.ctx());},Err(error)=>{self.trim_scrub=None;self.error=Some(error);}}},
            Err(mpsc::TryRecvError::Disconnected)=>{self.frame_job=None;self.trim_scrub=None;self.error=Some("逐帧解码失败".into());},Err(mpsc::TryRecvError::Empty)=>{}
        }}

        if let Some(position) = self.trim_scrub.filter(|_| self.frame_job.is_none()) {
            self.preview_trim_position(ui.ctx(), &playback_path, position, true);
        }
        if self.index_job.is_some() || self.frame_job.is_some(){ui.ctx().request_repaint_after(Duration::from_millis(50));}
        if !self.is_playing() && self.error.is_none() && self.texture.is_none() && self.video_frame.is_none() && self.frame_job.is_none() && self.frame_times.is_some(){self.seek_frame(ui.ctx(),path);}
        self.recover_network(ui.ctx(),path);
        let mut failed=false;
        if let Some(job)=&self.playback {
            self.started=if job.control.paused.load(Ordering::Relaxed){None}else{*job.control.clock.lock().unwrap()};
            while !job.control.suspended() {let Ok((index,frame))=job.frames.try_recv() else{break};if self.trim_preview_end.is_some_and(|end|self.frame_times.as_ref().and_then(|times|times.get(index)).is_some_and(|time|*time>=end)){continue}self.current_frame=Some(index);present_playback_frame(&mut self.texture,&mut self.video_frame,frame,self.gpu_video,ui.ctx());}
            if let Ok(error)=job.errors.try_recv(){self.error=Some(error);failed=true;}
            job.control.volume.store(self.volume.to_bits(),Ordering::Relaxed);
            if job.done.load(Ordering::Relaxed) && self.error.is_none() {
                self.stop_playback();self.position=self.info.as_ref().map_or(0.0,|info|info.duration);
            }
        }
        if failed && !self.retry_without_stream_buffer(ui.ctx(),path) {self.stop_playback();}
        if self.playback.is_some(){ui.ctx().request_repaint_after(Duration::from_millis(16));}
        if let Some(info)=&self.info {
            let audio=self.edit_audio.as_ref().map(|source|source.index).or(self.selected_audio);
            if !self.edit_audio_muted && audio.is_some() && self.waveform.is_none() && self.wave_job.is_none() && self.wave_error.is_none() {
                let source=self.edit_audio.as_ref().map_or(playback_path.as_path(),|source|source.path.as_path());
                self.wave_job=Some(waveform_track(info,source,audio,ui.ctx()));
            }
        }
        if let Some(job)=&self.wave_job {match job.receiver.try_recv(){
            Ok(result)=>{self.wave_job=None;match result{Ok(wave)=>self.waveform=Some(wave),Err(error)=>self.wave_error=Some(error)}},
            Err(mpsc::TryRecvError::Disconnected)=>{self.wave_job=None;self.wave_error=Some("波形生成失败".into());},
            Err(mpsc::TryRecvError::Empty)=>{ui.ctx().request_repaint_after(Duration::from_millis(50));}
        }}
        if let Some(end)=self.trim_preview_end {
            if self.position_now()>=end {
                self.stop_playback();
                if let Some((start,next_end))=self.trim_preview_next.take(){self.position=start;self.trim_preview_end=Some(next_end);self.play(ui.ctx(),&playback_path);}
                else {
                    self.trim_preview_end=None;
                    self.trim_manual_position=false;
                    if self.has_video() { self.seek_exclusive_end(ui.ctx(),&playback_path,end); }
                    else { self.position=end; self.initial_seek=None; }
                }
            }
        }
        if let Some(info)=&self.info {
            let position=self.position_now();
            let description=format!("{} Hz · {} bit · {} ch",info.sample_rate,info.bits,info.source_channels);
            let view=crate::media_trim::AudioView {audio_preview_disabled:self.edit_audio_muted,edit_subtitle:self.edit_subtitle.as_ref(),edit_audio:self.edit_audio.as_ref(),audio_tracks:&info.audio_tracks,frame_times:self.frame_times.as_deref().map(Vec::as_slice),fps:info.fps,video_size:info.video,video_texture:self.texture.as_ref(),video_frame:self.video_frame.as_ref(),video_render_error:self.yuv_error.clone(),wave:self.waveform.as_deref(),wave_error:self.wave_error.as_deref(),playing:self.is_playing(),volume:self.volume,playback_error:self.error.as_deref(),description};
            let previous_ranges = self.trim.playback_ranges();
            let action=self.trim.show(ui,path,window_path,queue,&info.ffmpeg,info.duration,position,info.video.is_some(),self.selected_audio,view);
            if let Some(track)=action.audio_track {
                let playing=self.is_playing();
                self.position=self.position_now();
                self.stop_playback();
                if let Some(source)=&track {
                    if edit_audio::same_path(&source.path,path) {self.selected_audio=Some(source.index);}
                }
                self.edit_audio_muted=track.is_none();
                self.edit_audio=track;
                self.wave_job=None;self.waveform=None;self.wave_error=None;
                if playing {self.play(ui.ctx(),&playback_path);}
            }
            if let Some(source)=action.subtitle_track {
                let track=source.as_ref().and_then(|source|source.subtitle_index(self.trim.preview_tracks()))
                    .and_then(|index|self.trim.preview_tracks().get(index)).cloned();
                self.edit_subtitle=source;
                self.subtitles.editor_preview(track.as_ref(),ui.ctx());
                ui.ctx().request_repaint();
            }
            if let Some(volume)=action.volume {
                self.volume=volume;if volume>0.0{self.remembered_volume=volume;}

            }
            if action.trim_playback_changed { self.trim_manual_position = false; }
            if action.manual_seek { self.trim_manual_position = true; }
            if action.frame_step!=0 && !self.is_playing() && self.frame_job.is_none() {
                if let Some(times)=self.frame_times.as_ref().filter(|times|!times.is_empty()) {
                    let base=self.current_frame.unwrap_or_else(||times.partition_point(|time|*time<=position).saturating_sub(1));
                    let target=base.saturating_add_signed(action.frame_step).min(times.len()-1);
                    let target_position=times[target];
                    self.trim_manual_position=true;
                    self.trim_preview_next=None;self.trim_preview_end=None;
                    self.preview_trim_position(ui.ctx(),&playback_path,target_position,false);
                }
            }
            if let Some(position)=action.seek {
                if !action.manual_seek { self.trim_manual_position = false; }
                self.trim_scrub = None;
                self.trim_preview_next=None;self.trim_preview_end=None;
                if self.info.as_ref().is_some_and(|info|info.video.is_some())&&(position-self.trim.preview_range().1).abs()<1e-9{self.seek_exclusive_end(ui.ctx(),&playback_path,position);}
                else if self.has_video() && !self.is_playing() { self.preview_trim_position(ui.ctx(), &playback_path, position, false); }
                else{self.playlist_seek(ui.ctx(),&playback_path,position);}
            }
            if let Some(position) = action.scrub {
                self.trim_preview_next = None;
                self.trim_preview_end = None;
                self.preview_trim_position(ui.ctx(), &playback_path, position, true);
            }
            if action.toggle {
                self.trim_scrub = None;
                self.trim_preview_next=None;
                if self.is_playing(){self.pause();}else{
                    self.trim_preview_end=None;
                    if self.info.as_ref().is_some_and(|info|self.position>=info.duration){
                        self.position=0.;
                        self.trim_manual_position=false;
                    }
                    if let Some(ranges) = self.trim.playback_ranges() {
                        if ranges.is_empty() { self.stop_playback(); }
                        else {
                            let position = self.position;
                            let manual = !self.trim.interval_playback() && self.trim_manual_position;
                            if let Some((index, (_, end), target)) = trim_playback_segment(&ranges, position, manual) {
                                self.position=target;
                                self.trim_preview_end=Some(end);
                                self.trim_preview_next=ranges.get(index+1).copied();
                            }
                            self.play(ui.ctx(),&playback_path);
                        }
                    } else { self.play(ui.ctx(),&playback_path); }
                }
            }
            if action.stop {
                self.trim_manual_position=false;
                self.trim_scrub=None;self.trim_preview_next=None;self.trim_preview_end=None;
                if action.rewind {
                    self.stop_and_rewind();
                    let start = self.trim.playback_ranges().and_then(|ranges| ranges.first().copied()).map_or(0.0, |range| range.0);
                    if self.has_video() { self.preview_trim_position(ui.ctx(), &playback_path, start, false); }
                    else { self.position = start; }
                } else { self.stop_playback(); }
            }
            if let Some((start,end))=action.audition {
                self.stop_playback();self.position=start;self.trim_preview_next=action.audition_tail;self.trim_preview_end=Some(end);self.play(ui.ctx(),&playback_path);
            }
            // Do not reselect a segment as the playback clock crosses its end.
            // The endpoint handler above owns stopping and advancing to the next range.
            if self.is_playing() && (action.trim_playback_changed
                || action.seek.is_some() || action.scrub.is_some()
                || previous_ranges != self.trim.playback_ranges()) {
                let position = self.position_now();
                let ranges = self.trim.playback_ranges();
                let manual = !self.trim.interval_playback() && self.trim_manual_position;
                let segment = ranges.as_ref().and_then(|ranges| trim_playback_segment(ranges, position, manual));
                let end = segment.map(|(_, range, _)| range.1);
                let target = segment.map_or(position, |(_, _, target)| target);
                let restart = action.trim_playback_changed || self.trim_preview_end != end || target != position;
                self.trim_preview_end = end;
                self.trim_preview_next = segment.and_then(|(index, _, _)| ranges.as_ref()?.get(index + 1).copied());
                if restart {
                    self.stop_playback();
                    self.position = target;
                    self.play(ui.ctx(), &playback_path);
                }
            } else if action.trim_playback_changed {
                self.trim_preview_end = None;
                self.trim_preview_next = None;
            }

        }
    }
    fn poll_media_probe(&mut self,ctx:&egui::Context,path:&Path) {
        if (self.info.is_none() || self.refreshing_info) && self.probe.is_none() && self.error.is_none()
            && !self.network_refresh_pending && !self.episode.resolution_failed {
            self.refreshing_info=false;
            let (tx,rx)=mpsc::channel();self.probe=Some(rx);let path=path.to_owned();
            let wake=ProbeWake(self.playback_wake(ctx));
            let (video, audio) = self.network.clone().map_or((None,None), |(video,audio)| (Some(video),audio));
            let discover = self.discover_network;
            let allow_live = self.playlist_mode && self.network.is_some();
            std::thread::spawn(move || {
                let _wake=wake;
                let sender=tx;
                let result = probe_with_live(&path, video, audio, discover, allow_live);
                let _ = sender.send(result);
            });
        }
        if let Some(receiver)=self.probe.as_ref().filter(|_|!self.episode_scrubbing() && !self.network_refresh_pending && !self.episode.resolution_failed) {match receiver.try_recv() {
            Ok(result)=>{self.probe=None;let result=result.and_then(|info|if self.episode_controls&&placeholder_video(&info){Err(crate::localization::tr("播放地址返回占位图片，未取得有效视频").to_owned())}else{Ok(info)});match result {Ok(info)=>{self.apply_probe_position(info.duration);self.selected_audio=self.initial_audio.take().and_then(|index|info.audio_tracks.get(index)).or_else(||info.audio_tracks.iter().find(|t|t.default)).or_else(||info.audio_tracks.first()).map(|t|t.index);if info.stream_title.is_some() { ctx.request_repaint(); }self.info=Some(info);if self.autoplay_pending && !(self.discover_network && self.info.as_ref().is_some_and(|info| !info.variants.0.is_empty())) {self.autoplay_pending=false;self.play(ctx,path);}},Err(error)=>self.error=Some(error)}},
            Err(mpsc::TryRecvError::Disconnected)=>{self.probe=None;self.error=Some("媒体信息读取失败".into());},Err(mpsc::TryRecvError::Empty)=>{}
        }}
    }

    fn poll_transport(&mut self,ctx:&egui::Context,path:&Path) {
        if self.autoplay_pending && self.probe.is_none() && self.info.is_some() && self.error.is_none() && !self.needs_episode_retry() {
            self.autoplay_pending = false;
            if self.info.as_ref().is_some_and(|info| info.duration > 0.0 && self.position >= info.duration) { self.position = 0.0; }
            self.play(ctx, path);
        }
        self.recover_network(ctx,path);
        let mut failed=false;
        if let Some(job)=&self.playback {
            self.started=if job.control.paused.load(Ordering::Relaxed){None}else{*job.control.clock.lock().unwrap()};
            if !job.control.paused.load(Ordering::Relaxed){if let Some((index,frame))=job.frames.try_iter().last(){self.current_frame=Some(index);present_playback_frame(&mut self.texture,&mut self.video_frame,frame,self.gpu_video,ctx);}}
            // Only recover_network consumes remote audio errors. A failure arriving
            // between polling and EOF handling must never advance the playlist.
            let remote_audio=job.control.network_buffer && !job.control.network_video;
            if !remote_audio && let Ok(error)=job.errors.try_recv() {self.error=Some(error);failed=true;}
            let unexpected_video_end=job.control.network_video&&job.control.video_ended.load(Ordering::Relaxed)
                && self.info.as_ref().is_some_and(|info|!media_end_reached(self.playback_origin+*job.control.video_progress.lock().unwrap(),Some(info.duration)));
            let finished = !unexpected_video_end && job.done.load(Ordering::Acquire) && self.error.is_none()
                && (!remote_audio || job.control.audio_ended.load(Ordering::Relaxed))
                && !job.control.paused.load(Ordering::Relaxed)
                && self.info.as_ref().is_none_or(|info| info.gif.is_none() || info.duration <= 0.0 || self.position_now() >= info.duration);
            if finished {
                // Keep the last presented image. Cancel any stale still-frame request
                // rather than replacing successful EOF with a late decode error.
                self.frame_job=None;
                // Let recognition finish the final audio packet after normal playback EOF.
                self.finish_playback();
                let repeat = self.info.as_ref().and_then(|info|info.gif.filter(|_|info.duration>0.0)).is_some_and(|metadata|self.gif_loop.finish(metadata));
                if repeat {self.position=0.0;self.current_frame=None;self.play(ctx,path);}
                else {self.playlist_ended=true;if let Some(info)=&self.info {self.position=info.duration;}}
            }
        }
        if failed && !self.retry_without_stream_buffer(ctx,path) {self.stop_playback();}
    }

    pub(crate) fn background_audio(&mut self,ctx:&egui::Context,path:&Path) {
        if self.unresolved || self.has_video() {return;}
        if !self.network_tab && desktop_lyrics::owner(ctx).is_some(){self.lyrics.update_local(path,ctx);}
        if self.episode_scrubbing(){self.cancel_episode_scrub();}
        self.poll_media_probe(ctx,path);
        if !self.has_video(){self.poll_transport(ctx,path);}
    }

    pub fn show(&mut self,ui:&mut egui::Ui,path:&Path) {
        self.show_with_video_actions(ui,path,None);
    }

    pub(crate) fn show_with_video_actions(&mut self,ui:&mut egui::Ui,path:&Path,mut video_actions:Option<&mut dyn FnMut(&mut egui::Ui)>) {
        if self.episode_controls {
            let id=ui.ctx().viewport_id();
            *self.episode.viewport.lock().unwrap()=id;
            if self.episode_scrubbing() && ui.input(|input|!input.focused && !input.pointer.any_released()) {
                self.cancel_episode_scrub();
                ui.ctx().request_repaint();
            }
        }
        if !self.network_tab {self.lyrics.update_local(path,ui.ctx());}
        if self.unresolved{
            if self.network_refresh_pending && self.audio_mini.known_audio && floating::is_window(ui.ctx()) && !is_fullscreen(ui.ctx()) {
                audio_mini::render(self,ui,path);
                return;
            }
            let position=ui.available_rect_before_wrap().min;
            egui::Area::new(egui::Id::new(("unresolved_error_overlay",ui.ctx().viewport_id(),path)))
                .order(egui::Order::Foreground).fixed_pos(position).show(ui.ctx(),|ui|self.error_controls(ui,path));
            self.pending_video(ui,path,is_fullscreen(ui.ctx())||floating::is_window(ui.ctx()),self.network_refresh_pending);return;
        }

        self.resume_tab(ui.ctx(),path);
        if let Some(source)=self.subtitles.take_editor_request(){
            self.pause();
            if let Err(error)=subtitle_editor::open(ui.ctx(),&source,path,self){self.error=Some(error);}
        }
        let yuv_error=self.yuv_error.lock().unwrap().take();
        if yuv_error.is_some(){let playing=self.is_playing();self.position=self.position_now();self.gpu_video=false;self.video_frame=None;self.resume_position=None;if playing{self.play(ui.ctx(),path);}else if let Some(info)=&self.info{let target=self.current_frame.unwrap_or((self.position*info.fps).round() as usize);self.frame_job=Some(decode_frame(info,path,target,self.frame_times.clone(),self.cache.clone(),&self.decoder,self.burned_subtitle(),ui.ctx()));}}
        let hls = self.network.is_some() || crate::remote_file::is_hls(path);
        if let Some(playback)=&self.playback {
            if self.selected_audio.is_some() && playback.control.speed == 1.0 {if let Some(info)=&self.info {
                let input=info.network_audio.as_ref().or(info.network_video.as_ref());
                let source=input.map_or(path,|i|i.path.as_path());
                self.live_subtitle.attach(&playback.control.live_subtitle,ui.ctx(),playback.done.load(Ordering::Relaxed),source,input,info.duration,self.selected_audio.unwrap_or(0),info.subtitle_cache_identity.as_deref(),self.position_now(),&info.ffmpeg);
            }}
            else {self.live_subtitle.reset();*playback.control.live_subtitle.lock().unwrap()=None;}
        } else {self.live_subtitle.poll();}
        self.live_subtitle.tick_translation(ui.ctx());
        if let Some((subtitle, track)) = self.auto_subtitle.poll(path) {
            let language = self.info.as_ref().and_then(|info| info.audio_tracks.iter()
                .find(|audio| Some(audio.index) == self.selected_audio)).and_then(|audio| audio.language_name);
            self.subtitles.generated(path, subtitle, language, Some(track) == self.selected_audio, ui.ctx());
        }
        if let Some(subtitle)=self.subtitle_translation.poll(path){self.subtitles.load_external(subtitle,ui.ctx());}
        if !hls { self.refresh_subtitles(ui.ctx(),path); }
        self.canvas_rect=None;self.sidebar_rect=None;self.overlay_rect=None;
        let floating=floating::is_window(ui.ctx());
        let floating_fit=floating && !is_fullscreen(ui.ctx());
        let fullscreen=is_fullscreen(ui.ctx()) || floating;
        let external_exclusion=ui.ctx().data(|data|data.get_temp::<egui::Rect>(egui::Id::new("media_overlay_exclusion")));
        let mut overlay_exclusion=external_exclusion;
        let controls_visible=!fullscreen||self.info.as_ref().is_some_and(|info|info.video.is_none()&&info.audio)||fullscreen_controls_visible(ui.ctx());
        if fullscreen&&!controls_visible{ui.ctx().set_cursor_icon(egui::CursorIcon::None);}
        let previous_volume=(self.volume,self.remembered_volume);
        let television_volume_changed=self.television_keyboard(ui);
        if let Some(error) = &self.history_error {
            ui.colored_label(ui.visuals().warn_fg_color, crate::lf!("播放位置记录保存失败：{0}", error));
        }
        self.poll_media_probe(ui.ctx(),path);
        if self.probe.is_some() && self.info.is_none() {
            if floating&&self.audio_mini.known_audio{audio_mini::render(self,ui,path);}else{self.pending_video(ui,path,fullscreen,true);}
            return;
        }
        self.poll_transport(ui.ctx(),path);
        if self.playback_error().is_none() {
            let popup=egui::Id::new(("playback_error_details",ui.ctx().viewport_id(),path));
            if egui::Popup::is_id_open(ui.ctx(), popup){egui::Popup::close_all(ui.ctx());}
        }
        if !self.network_tab && !fullscreen {self.error_controls(ui,path);}
        if self.info.is_none(){
            if fullscreen && self.playback_error().is_some() {
                let position=ui.available_rect_before_wrap().left_top()+egui::vec2(8.0,8.0);
                egui::Area::new(egui::Id::new(("media_error_overlay",ui.ctx().viewport_id(),path))).order(egui::Order::Foreground).fixed_pos(position).show(ui.ctx(),|ui|self.error_controls(ui,path));
            }
            self.pending_video(ui,path,fullscreen,false);return;
        }
        if floating && self.audio_only_codec().is_some(){audio_mini::render(self,ui,path);return;}
        let Some(info)=&self.info else{return};let duration=info.duration;
        if !hls && info.video.is_some() && self.texture.is_none() && self.video_frame.is_none() && !self.is_playing() {
            if let Some(poster)=&self.poster {present_playback_frame(&mut self.texture,&mut self.video_frame,PlaybackFrame::Rgba(poster.clone()),self.gpu_video,ui.ctx());}
            else if self.frame_job.is_none() && self.error.is_none() {
                let target = (self.position * info.fps).round() as usize;
                self.frame_job=Some(decode_frame(info,path,target,self.frame_times.clone(),self.cache.clone(),&self.decoder,self.burned_subtitle(),ui.ctx()));
            }
        }
        if !hls && info.video.is_some() && self.frame_times.is_none() && self.index_job.is_none() && self.index_error.is_none() {self.index_job=Some(index_frames(info,path,ui.ctx()));}
        let mut indexed_now=false;
        if let Some(job)=&self.index_job {match job.receiver.try_recv(){
            Ok(result)=>{self.index_job=None;match result {Ok(times)=>{self.frame_times=Some(Arc::new(times));indexed_now=true;},Err(error)=>self.index_error=Some(error)}},
            Err(mpsc::TryRecvError::Disconnected)=>{self.index_job=None;self.index_error=Some("视频帧索引失败".into());},Err(mpsc::TryRecvError::Empty)=>{}
        }}
        if let Some(job)=&self.frame_job {match job.receiver.try_recv(){
            Ok(result)=>{self.frame_job=None;match result {Ok((index,frame))=>{self.poster=Some(frame.clone());self.video_frame=None;self.current_frame=Some(index);self.position=self.initial_seek.unwrap_or_else(||self.frame_times.as_ref().and_then(|times|times.get(index)).copied().unwrap_or(self.position));present_playback_frame(&mut self.texture,&mut self.video_frame,PlaybackFrame::Rgba(frame),self.gpu_video,ui.ctx());},Err(error)=>self.error=Some(error)}},
            Err(mpsc::TryRecvError::Disconnected)=>{self.frame_job=None;self.error=Some("逐帧解码失败".into());},Err(mpsc::TryRecvError::Empty)=>{}
        }}
        if !self.network_tab && !self.lyrics.selected() && !self.lyrics.resolving() && !hls && info.video.is_none() && self.waveform.is_none() && self.wave_job.is_none() && self.wave_error.is_none() {
            if duration>0.0 {self.wave_job=Some(waveform(info,path,ui.ctx()));}else{self.wave_error=Some("媒体时长未知，无法生成完整波形。".into());}
        }
        if let Some(job)=&self.wave_job {match job.receiver.try_recv(){
            Ok(result)=>{self.wave_job=None;match result{Ok(wave)=>self.waveform=Some(wave),Err(error)=>self.wave_error=Some(error)}},
            Err(mpsc::TryRecvError::Disconnected)=>{self.wave_job=None;self.wave_error=Some("波形生成失败".into());},Err(mpsc::TryRecvError::Empty)=>{}
        }}
        if indexed_now && self.is_playing() {let position=self.position_now();self.stop_playback();self.cache=Arc::new(Mutex::new(FrameCache::default()));self.position=position;self.current_frame=None;self.play(ui.ctx(),path);}
        if indexed_now && !self.is_playing() {
            if let Some(position) = self.initial_seek.take() {
                self.frame_job = None;
                self.position = crate::media_history::restore_position(position, duration);
                self.seek_frame(ui.ctx(), path);
            }
        }
        let previous_audio=self.selected_audio;
        let mut edit_video=false;
        let mut position=self.seek_drag.map_or(self.position_now(),|seek|seek.0);if duration>0.0 {position=position.min(duration);}
        let metadata_top=ui.cursor().top();
        if !fullscreen {if let Some(info)=&self.info {if let Some([w,h])=info.video {
            ui.horizontal_wrapped(|ui| {
                let tr=crate::localization::tr;
                let fps=info.reported_fps.map_or_else(||tr("未知").to_owned(),|fps|format!("{fps:.2} fps"));
                ui.small(format!("{}: {} · {w} × {h} · {fps}",tr("视频信息"),info.video_codec));
                if let Some(frame)=&self.video_frame{ui.small(if frame.format==crate::render_system::video::Format::Yuv420{"YUV · GPU"}else{"RGBA · GPU"});}
                ui.push_id("video_header_details",|ui|details_menu(ui,info));
                self.subtitles.header(ui,&info.subtitles);
                if let Some(actions)=video_actions.as_mut(){
                    edit_video=ui.add_enabled(duration>0.0,egui::Button::new(tr("视频编辑"))).clicked();
                    actions(ui);
                }
            });
            if info.gif.is_none() {ui.horizontal_wrapped(|ui| {
                let tr=crate::localization::tr;
                ui.small(format!("{}:",tr("音频信息")));
                if let Some(track)=info.audio_tracks.iter().find(|track|Some(track.index)==self.selected_audio) {
                    let language=track.language_name.map(tr).unwrap_or(tr("未知"));
                    let rate=if track.rate>0 {format!("{} Hz",track.rate)}else{tr("未知").to_owned()};
                    let channels=if track.channels>0 {format!("{} ch",track.channels)}else{tr("未知").to_owned()};
                    ui.small(format!("{}. {language} · {} · {rate} · {channels}",track.ordinal,track.codec)).on_hover_text(&track.label);
                }else {ui.small(tr(if info.audio_tracks.is_empty(){"没有音轨"}else{"关闭音频"}));}
                ui.push_id("audio_header_details",|ui|details_menu(ui,info));
                if !hls && !self.network_tab && path.is_file() {
                    if let Some(track) = self.selected_audio.or_else(|| info.audio_tracks.iter()
                        .find(|track| track.default).or_else(|| info.audio_tracks.first()).map(|track| track.index)) {
                        if let Some(subtitle) = self.auto_subtitle.show(ui, path, &info.ffmpeg, track) {
                            if subtitle == path.with_extension("srt") {
                                self.subtitles.load_external(subtitle, ui.ctx());
                            } else {
                                let language = info.audio_tracks.iter().find(|audio| audio.index == track)
                                    .and_then(|audio| audio.language_name);
                                self.subtitles.generated(path, subtitle, language, true, ui.ctx());
                            }
                        }
                    }
                    self.subtitle_translation.show(ui,path,&info.ffmpeg,self.subtitles.translation_source());
                }
                self.live_subtitle.show(ui,self.selected_audio.is_some());
                self.live_subtitle.status(ui);
            });}
        }else if info.audio {
            let tr=crate::localization::tr;
            let unknown=tr("未知");
            if let Some(track)=info.audio_tracks.iter().find(|track|Some(track.index)==self.selected_audio) {
                let rate=if track.rate>0 {format!("{} Hz",track.rate)}else{unknown.to_owned()};
                let channels=match track.channels {0=>unknown.to_owned(),1=>tr("单声道").to_owned(),2=>tr("双声道").to_owned(),n=>format!("{n} ch")};
                let depth=track.depth.map(|bits|format!(" · {bits} bit")).unwrap_or_default();
                let bitrate=if track.bit_rate>0 {format!("{:.0} kb/s",track.bit_rate as f64/1000.0)}else{unknown.to_owned()};
                ui.small(format!("{} · {rate} · {channels} · {}{depth} · {}: {bitrate}",track.codec,tr(&track.layout),tr("码率")));
            }else {ui.small(tr("关闭音频"));}
            ui.horizontal_wrapped(|ui| {
                let duration=if info.duration>0.0 {format!("{:.3} s",info.duration)}else{unknown.to_owned()};
                ui.small(format!("{}: {} · {}: {duration} · {}: {}",tr("容器格式"),info.container,tr("时长"),tr("音轨数量"),info.audio_tracks.len()));
                audio_menu(ui,info,&mut self.selected_audio,self.network_tab);
            });
        }}}
        if self.episode_controls&&!fullscreen {
            let id=ui.id().with("episode_metadata_height");
            let minimum=2.0*(ui.spacing().interact_size.y+ui.spacing().item_spacing.y);
            let height=(ui.cursor().top()-metadata_top).max(minimum);
            ui.add_space((height-(ui.cursor().top()-metadata_top)).max(0.0));
            ui.ctx().data_mut(|d|d.insert_temp(id,height));
        }
        if edit_video {self.open_trim_editor(ui,path,duration);}
        if !fullscreen && !self.network_tab && !self.playlist_mode && self.audio_only_codec().is_some(){ui.horizontal(|ui|self.trim_entry_button(ui,path));}
        if let Some(job)=&self.playback {
            job.control.volume.store(self.volume.to_bits(),Ordering::Relaxed);
            if self.episode_controls && job.control.network_video {
                // A decoded frame wakes this viewport. The only timer needed while
                // waiting for data is the watchdog for a silent connection.
                if !job.control.paused.load(Ordering::Relaxed) {
                    ui.ctx().request_repaint_after(job.control.next_network_check());
                }
            } else if !self.episode_controls || (!self.episode_audio_waiting() && !job.control.paused.load(Ordering::Relaxed)) {
                let fps=self.info.as_ref().map_or(30.0,|i|i.fps);
                ui.ctx().request_repaint_after(Duration::from_secs_f64((0.5/fps).clamp(0.001,0.03)));
            }
        }
        if self.info.as_ref().is_some_and(|i|i.video.is_none()) {
            if self.network_tab {
                let mut peaks=[0.;2];
                if let Some(playback)=&self.playback {for (i,peak) in peaks.iter_mut().enumerate(){*peak=playback.control.audio_peaks[i].swap(0,Ordering::Relaxed) as f32/32768.;}}
                let channels=self.info.as_ref().map_or(2,|info|info.channels);
                let wave=if channels==1 {vec![vec![peaks[0].max(peaks[1])]]}else{vec![vec![peaks[0]],vec![peaks[1]]]};
                if self.episode_audio_waiting(){self.meter_trails=[0.0;2];}
                paint_level_meter(ui,Some(&wave),0.,1.,&mut self.meter_trails);
            } else if self.waveform.is_some(){paint_level_meter(ui,self.waveform.as_deref(),position,duration,&mut self.meter_trails);}
        }
        if self.info.as_ref().is_some_and(|i|i.video.is_some()) {
            let mut step=0i32;
            let gif=self.info.as_ref().is_some_and(|info| info.gif.is_some());
            let enabled=self.frame_times.as_ref().is_some_and(|times|!times.is_empty()) && self.frame_job.is_none();
            if enabled && !ui.ctx().egui_wants_keyboard_input() && !egui::Popup::is_any_open(ui.ctx()) && ui.input(|i|i.focused) {
                step=ui.input_mut(|input|frame_step_key(input,gif,!self.is_playing()));
            }
            if step!=0 {
                self.stop_playback();
                self.keyboard_seek=None;
                self.keyboard_seek_hint=None;
                let times=self.frame_times.as_ref().unwrap();
                let base=self.current_frame.unwrap_or_else(||times.partition_point(|time|*time<self.position).min(times.len()-1));
                let target=(base as i64+step as i64).clamp(0,times.len() as i64-1) as usize;
                self.display_frame(ui.ctx(),path,target);
            }
            if self.index_job.is_some() || self.frame_job.is_some(){ui.ctx().request_repaint_after(Duration::from_millis(50));}
            if !fullscreen {if let Some(error)=&self.index_error {ui.small(error);}}

        }
        let available_body=ui.available_rect_before_wrap();
        let canvas=self.video_regions(available_body,fullscreen);
        let body=egui::Rect::from_min_max(canvas.min,egui::pos2(available_body.right(),canvas.bottom()));
        if self.playlist_mode&&self.overlay_interactive{overlay_exclusion=self.overlay_rect;}
        let (video_clicked,previous_audio,wave_seek)=ui.scope_builder(egui::UiBuilder::new().max_rect(canvas),|ui|{
            ui.set_clip_rect(canvas.intersect(ui.clip_rect()));
        let show_lyrics=self.lyrics.selected()&&!self.has_video();
        let wave_seek=if show_lyrics{None}else{self.waveform.as_ref().and_then(|wave|ui.push_id(path,|ui|paint_waveform(ui,wave,position,duration,self.is_playing())).inner)};
        if let Some(gesture)=&wave_seek {
            if gesture.started {self.pause();self.frame_job=None;self.seek_drag=Some((gesture.position,true));}
            position=gesture.position;
            if let Some(drag)=&mut self.seek_drag {drag.0=position;drag.1=true;}
        }
        if self.wave_job.is_some() {ui.spinner();ui.label(crate::localization::tr("正在生成音频波形…"));ui.ctx().request_repaint_after(Duration::from_millis(100));}
        if let Some(error)=&self.wave_error {ui.small(error);}
        let mut video_clicked=false;
        let waiting=self.transport_loading();
        let hold_frame=self.episode_controls && (waiting || self.needs_episode_retry());
        if self.texture.is_some()||self.video_frame.is_some() {
            let uv=egui::Rect::from_min_max(egui::pos2(if self.flip_x{1.0}else{0.0},if self.flip_y{1.0}else{0.0}),egui::pos2(if self.flip_x{0.0}else{1.0},if self.flip_y{0.0}else{1.0}));
            let available=egui::vec2(ui.available_width(),ui.available_height().max(1.0));
            // New metadata can arrive before a replacement frame, even at a different resolution.
            let pixels=if self.episode_controls {
                self.video_frame.as_ref().map(|frame|frame.size).or_else(||self.texture.as_ref().map(|texture|texture.size()))
            } else {self.info.as_ref().and_then(|info|info.video)};
            let pixels=pixels.map_or_else(||self.texture.as_ref().map_or(egui::vec2(1.0,1.0),|texture|texture.size_vec2()),|[w,h]|egui::vec2(w as f32,h as f32));
            let native=display_size(pixels,if floating_fit{0}else{self.display_aspect});
            let free=!floating_fit && self.scale_mode=="free";
            let (canvas,response)=ui.allocate_exact_size(available,if free{egui::Sense::drag()}else{egui::Sense::click()});
            let mut zoom=if floating_fit{fit_scale(native,canvas.size())}else{match self.scale_mode.as_str(){
                "native"=>1.0,
                "free"=>self.zoom.unwrap_or_else(||fit_scale(native,canvas.size()).clamp(0.01,64.0)),
                _=>fit_scale(native,canvas.size()),
            }};
            if !floating_fit && self.zoom!=Some(zoom){self.zoom=Some(zoom);ui.ctx().request_repaint();}
            if !free && !floating_fit{self.pan=egui::Vec2::ZERO;}
            if free {
                for event in ui.input(|input|input.events.clone()) {
                    match event {
                        egui::Event::PointerButton {pos,button:egui::PointerButton::Primary,pressed:true,..}=>{
                            if response.contains_pointer() && canvas.intersect(ui.clip_rect()).contains(pos) && !overlay_exclusion.is_some_and(|rect|rect.contains(pos)) && !external_exclusion.is_some_and(|rect|rect.contains(pos)) {
                                self.video_gesture=Some(VideoGesture {origin:pos,last:pos,dragging:false});
                            }
                        },
                        egui::Event::PointerMoved(pos)=>if let Some(gesture)=&mut self.video_gesture {self.pan+=gesture.move_to(pos);},
                        egui::Event::PointerButton {pos,button:egui::PointerButton::Primary,pressed:false,..}=>{
                            if let Some(mut gesture)=self.video_gesture.take() {
                                self.pan+=gesture.move_to(pos);
                                video_clicked=!gesture.dragging && canvas.intersect(ui.clip_rect()).contains(pos) && !overlay_exclusion.is_some_and(|rect|rect.contains(pos)) && !external_exclusion.is_some_and(|rect|rect.contains(pos));
                            }
                        },
                        egui::Event::PointerGone|egui::Event::WindowFocused(false)=>self.video_gesture=None,
                        _=>{},
                    }
                }
            } else {self.video_gesture=None;}
            if free && response.hovered() {
                let scroll=ui.input_mut(|input|{let scroll=input.smooth_scroll_delta.y;input.smooth_scroll_delta=egui::Vec2::ZERO;input.smooth_scroll_delta=egui::Vec2::ZERO;scroll});
                if scroll!=0.0 {
                    let next=(zoom*(scroll*0.002).exp()).clamp(0.01,64.0);
                    if let Some(pointer)=response.hover_pos(){let relative=pointer-canvas.center();self.pan=relative-(relative-self.pan)*(next/zoom);}
                    zoom=next;self.zoom=Some(zoom);ui.ctx().request_repaint();
                }
            }
            let mut image_rect=egui::Rect::from_center_size(canvas.center()+if floating_fit{egui::Vec2::ZERO}else{self.pan},native*zoom);
            // Avoid blending adjacent texels just because centering lands between screen pixels.
            if fullscreen || (zoom-1.0).abs()<f32::EPSILON {
                let pixels_per_point=ui.ctx().pixels_per_point();
                let aligned=egui::pos2((image_rect.min.x*pixels_per_point).round()/pixels_per_point,(image_rect.min.y*pixels_per_point).round()/pixels_per_point);
                image_rect=egui::Rect::from_min_size(aligned,image_rect.size());
            }
            if !free {video_clicked=response.clicked_by(egui::PointerButton::Primary) && response.interact_pointer_pos().is_some_and(|point|canvas.intersect(ui.clip_rect()).contains(point)&&!overlay_exclusion.is_some_and(|rect|rect.contains(point)) && !external_exclusion.is_some_and(|rect|rect.contains(point)));}
            let painter=ui.painter().with_clip_rect(canvas.intersect(ui.clip_rect()));
            let visible=image_rect.intersect(canvas).intersect(ui.clip_rect());
            if visible.is_positive() {
                // Composite transparent playback frames over a checkerboard, never into decoded/exported pixels.
                painter.add(crate::static_preview::background_shape(visible,"",[0;3]));
            }
            if let Some(frame)=&self.video_frame{
                if visible.is_positive(){painter.add(crate::render_system::video::callback(image_rect,visible,frame.clone(),[self.flip_x,self.flip_y],self.yuv_error.clone()));}
            }else if let Some(texture)=&self.texture{painter.image(texture.id(),image_rect,uv,egui::Color32::WHITE);}
            if !self.trim.is_open() {
                let media_position=self.current_frame.map(|index|self.frame_times.as_ref().and_then(|times|times.get(index).copied()).unwrap_or_else(||index as f64/self.info.as_ref().map_or(25.0,|info|info.fps).max(1.0)));
                if let Some(info)=&self.info {
                    if let Some(error)=self.subtitle_overlay.paint(ui,&info.ffmpeg,info.video.unwrap_or([1280,720]),info.fps,media_position.unwrap_or(position),image_rect,visible,uv) {self.subtitles.report_render_error(error);}
                }
            }
            self.live_subtitle.paint(ui,visible,!hold_frame);
            if free && response.dragged_by(egui::PointerButton::Primary){ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);}
            if let Some(info)=&self.info {response.context_menu(|ui|{crate::theme::menu_no_wrap(ui);display_menu(ui,&mut self.display_aspect,&mut self.flip_x,&mut self.flip_y);audio_menu(ui,info,&mut self.selected_audio,self.network_tab);self.live_subtitle.show(ui,self.selected_audio.is_some());self.live_subtitle.status(ui);if !hls && info.gif.is_none(){self.subtitles.menu(ui,&info.subtitles);}});}
        }
        else if self.info.as_ref().is_some_and(|info|info.video.is_some()) {
            let size=egui::vec2(ui.available_width(),ui.available_height().max(1.0));
            let (canvas,response)=ui.allocate_exact_size(size,egui::Sense::hover());
            if self.episode_controls && (self.is_playing() || waiting) {
                ui.painter().with_clip_rect(canvas).text(canvas.center(),egui::Align2::CENTER_CENTER,
                    crate::localization::tr("正在加载…"),egui::FontId::proportional(14.0),ui.visuals().weak_text_color());
            } else if self.is_playing() {
                // Only show loading on an empty canvas when no preview is available.
                let spinner=egui::Rect::from_center_size(canvas.center(),egui::vec2(24.0,24.0));
                ui.put(spinner,egui::Spinner::new());
            } else if floating_fit || self.scale_mode!="free" {
            let diameter=128.0_f32.min(size.x.min(size.y)).max(1.0);
            let button_rect=egui::Rect::from_center_size(canvas.center(),egui::vec2(diameter,diameter));
            let button=ui.interact(button_rect,ui.make_persistent_id("video_initial_play"),egui::Sense::click());
            let color=if button.hovered(){ui.visuals().selection.bg_fill}else{ui.visuals().text_color()};
            paint_large_play(ui,button_rect,color);
            video_clicked=button.clicked();
            }
            if let Some(info)=&self.info {response.context_menu(|ui|{crate::theme::menu_no_wrap(ui);display_menu(ui,&mut self.display_aspect,&mut self.flip_x,&mut self.flip_y);audio_menu(ui,info,&mut self.selected_audio,self.network_tab);self.live_subtitle.show(ui,self.selected_audio.is_some());self.live_subtitle.status(ui);if !hls && info.gif.is_none(){self.subtitles.menu(ui,&info.subtitles);}});}
        }
        else if show_lyrics {self.lyrics.show(ui,position);}
        else if self.waveform.is_none() {
            ui.label(crate::localization::tr("音频播放"));
            if let Some(info)=&self.info {
                if let Some(title)=&info.stream_title {ui.heading(title);}
                for (label,value) in &info.audio_tags {ui.label(format!("{}: {}",crate::localization::tr(label),value));}
            }
        }
        if fullscreen && self.playback_error().is_some() {
            egui::Area::new(egui::Id::new(("media_error_overlay",ui.ctx().viewport_id(),path))).order(egui::Order::Foreground).fixed_pos(canvas.left_top()+egui::vec2(8.0,8.0)).show(ui.ctx(),|ui|self.error_controls(ui,path));
        }
        if waiting && !self.episode_controls {
            let spinner=egui::Rect::from_center_size(canvas.center(),egui::vec2(32.0,32.0));
            ui.painter().circle_filled(canvas.center(),24.0,egui::Color32::from_black_alpha(140));
            ui.put(spinner,egui::Spinner::new().size(32.0).color(egui::Color32::WHITE));
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        }
        if let Some(job)=self.playback.as_ref().filter(|job|job.control.network_buffer && !self.episode_seek_pending()) {
            let now=Instant::now();
            let mut state=job.notice.lock().unwrap();
            let notice=state.update(now,job.control.buffering.load(Ordering::Relaxed),job.control.paused.load(Ordering::Relaxed));
            if let Some(delay)=state.next_change(now) {ui.ctx().request_repaint_after(delay);}
            drop(state);
            if notice {
                let color=egui::Color32::from_rgb(255,150,135);
                let text=ui.painter().layout_job(egui::text::LayoutJob::simple(crate::localization::tr("当前视频源加载较慢，建议更换其他视频源。").into(),egui::FontId::proportional(16.0),color,(canvas.width()-32.0).clamp(80.0,340.0)));
                let rect=egui::Rect::from_center_size(canvas.center()+egui::vec2(0.0,56.0),text.size()+egui::vec2(20.0,12.0));
                let painter=ui.painter().with_clip_rect(canvas.intersect(ui.clip_rect()));
                painter.rect_filled(rect,6.0,egui::Color32::from_black_alpha(210));
                painter.galley(rect.min+egui::vec2(10.0,6.0),text,color);
            }
        }
            (video_clicked,previous_audio,wave_seek)
        }).inner;
        ui.allocate_rect(body,egui::Sense::hover());
        if previous_audio!=self.selected_audio {if let Some(info)=&self.info{let language=info.audio_tracks.iter().find(|track|Some(track.index)==self.selected_audio).and_then(|track|track.language_name);self.subtitles.follow_audio(language,&info.subtitles,ui.ctx());}let playing=self.is_playing();let position=self.position_now();self.stop_playback();self.position=position;if playing{self.play(ui.ctx(),path);}}
        self.show_transport(ui,path,TransportInput {
            body, position, video_clicked, wave_finished:wave_seek.is_some_and(|gesture|gesture.finished),
            previous_volume, television_volume_changed, controls_visible,
        });
    }

    fn show_transport(&mut self, ui:&mut egui::Ui, path:&Path, input:TransportInput) {
        let TransportInput {body, mut position, video_clicked, wave_finished, previous_volume, television_volume_changed, controls_visible}=input;
        let floating=floating::is_window(ui.ctx());
        let fullscreen=is_fullscreen(ui.ctx()) || floating;
        let floating_fit=floating && !is_fullscreen(ui.ctx());
        let hls=self.network.is_some() || crate::remote_file::is_hls(path);
        let duration=self.transport_duration();
        if self.episode.different_episode {position=0.0;}
        if self.seek_drag.is_none() {
            if let Some(EpisodeRetry::Seek(target))=self.episode.target {position=target;}
        }
        let fraction_seek=duration<=0.0 && self.episode_seek_pending();
        let placeholder=self.episode_controls && self.info.is_none();
        // Keep transport controls below the preview, with a full-width timeline.
        if !fullscreen {let spare=(ui.available_height()-28.0-ui.spacing().item_spacing.y).max(0.0);ui.add_space(spare);}
        let space_toggle=!ui.ctx().egui_wants_keyboard_input() && ui.input_mut(|input|{
            let pressed=input.events.iter().any(|event|matches!(event,egui::Event::Key {key:egui::Key::Space,pressed:true,repeat:false,modifiers,..} if *modifiers==egui::Modifiers::NONE));
            let consumed=input.consume_key(egui::Modifiers::NONE,egui::Key::Space);
            pressed && consumed
        });
        let mut keyboard_target = None;
        let mut keyboard_volume_changed = television_volume_changed;
        let keyboard_editing=if self.playlist_sources.is_some(){text_input_active(ui.ctx())}else{ui.ctx().egui_wants_keyboard_input()};
        if !keyboard_editing && ui.input(|input| input.focused)
            && !(self.playlist_sources.is_some() && egui::Popup::is_any_open(ui.ctx()))
            && (placeholder || self.info.as_ref().is_some_and(|info| info.gif.is_none()))
        {
            let (seek_steps, volume_steps, seeking, adjusting_volume) = ui.input_mut(|input| {
                let mut seek_steps = 0;
                let mut volume_steps = 0;
                input.events.retain(|event| {
                    match event {
                        egui::Event::Key { key, pressed: true, modifiers, .. }
                            if *modifiers == egui::Modifiers::NONE =>
                        {
                            match key {
                                egui::Key::ArrowLeft if duration > 0.0 => seek_steps -= 1,
                                egui::Key::ArrowRight if duration > 0.0 => seek_steps += 1,
                                egui::Key::ArrowUp => volume_steps += 1,
                                egui::Key::ArrowDown => volume_steps -= 1,
                                _ => return true,
                            }
                            false
                        }
                        _ => true,
                    }
                });
                let seeking = input.key_down(egui::Key::ArrowLeft) || input.key_down(egui::Key::ArrowRight);
                let adjusting_volume = input.key_down(egui::Key::ArrowUp) || input.key_down(egui::Key::ArrowDown);
                (seek_steps, volume_steps, seeking, adjusting_volume)
            });
            if volume_steps != 0 {
                keyboard_volume_changed = true;
                self.keyboard_volume_hint = Some(Instant::now() + Duration::from_millis(200));
                self.volume = (self.volume + volume_steps as f32 * 0.05).clamp(0.0, 1.0);
                if self.volume > 0.0 {
                    self.remembered_volume = self.volume;
                }
            }
            if adjusting_volume && self.keyboard_volume_hint.is_some() {
                self.keyboard_volume_hint = Some(Instant::now() + Duration::from_millis(200));
            }
            if seek_steps != 0 {
                self.keyboard_volume_hint = None;
                let origin = self.keyboard_seek.unwrap_or(position);
                self.keyboard_seek = Some((origin + f64::from(seek_steps) * 5.0).clamp(0.0, duration));
                self.keyboard_seek_hint = None;
            }
            if !seeking {
                keyboard_target = self.keyboard_seek.take();
            }
        } else {
            self.keyboard_seek = None;
            self.keyboard_seek_hint = None;
            self.keyboard_volume_hint = None;
        }
        let previous_speed=self.playback_speed;
        let mut toggle=video_clicked || space_toggle;let mut stop=false;let mut previous=false;let mut next=false;let mut seek=wave_finished;
        let screen=ui.clip_rect();
        if fullscreen && controls_visible && !floating_fit && !placeholder {
            egui::Area::new(egui::Id::new(("fullscreen_video_scale",ui.ctx().viewport_id()))).order(egui::Order::Foreground).anchor(egui::Align2::CENTER_TOP,egui::vec2(screen.center().x-ui.ctx().content_rect().center().x,screen.top()+if floating && !is_fullscreen(ui.ctx()){44.0}else{12.0})).show(ui.ctx(),|ui|{
                floating::style_controls(ui);
                egui::Frame::NONE.inner_margin(8.0).corner_radius(6.0).show(ui,|ui|{ui.horizontal(|ui|{self.scale_controls(ui);});});
            });
        }
        let transport_enabled=self.episode_controls || (!self.network_refresh_pending&&!self.refreshing_info&&self.probe.is_none());
        let mut transport=|ui:&mut egui::Ui| {ui.add_enabled_ui(transport_enabled,|ui|ui.horizontal(|ui| {
            if fullscreen{floating::style_controls(ui);}
            let compact=floating && ui.available_width()<520.0;
            if compact{ui.spacing_mut().item_spacing.x=3.0;}
            let playing=self.is_playing();
            if self.playlist_mode{previous=ui.add_enabled_ui(self.playlist_previous_available,|ui|transport_button(ui,crate::icons::Icon::Previous,crate::localization::tr("上一项"))).inner;}
            toggle|=transport_button(ui,if playing{crate::icons::Icon::Pause}else{crate::icons::Icon::Play},crate::localization::tr(if playing{"暂停"}else{"播放"}));
            if self.playlist_mode{next=transport_button(ui,crate::icons::Icon::Next,crate::localization::tr("下一项"));}
            else{stop=transport_button(ui,crate::icons::Icon::Stop,crate::localization::tr("停止"));}
            if self.info.as_ref().is_none_or(|info|info.gif.is_none()) {
                volume_control(ui,path,&mut self.volume,&mut self.remembered_volume,&mut self.volume_hover,Some(keyboard_volume_changed));
            }
            if placeholder || (self.has_video() && self.info.as_ref().is_some_and(|info|info.gif.is_none())) {
                ui.add_enabled_ui(!self.trim.is_open(), |ui| {
                    let popup=ui.id().with("playback_speed_menu");
                    let response=ui.button(format!("{}x", self.playback_speed))
                        .on_hover_text(crate::localization::tr("播放速率"));
                    if response.clicked(){egui::Popup::toggle_id(ui.ctx(), popup);}
                    crate::egui_compat::popup_above_or_below_widget(ui,popup,&response,crate::egui_compat::AboveOrBelow::Above,
                        egui::PopupCloseBehavior::CloseOnClickOutside,|ui| {
                        ui.set_min_width(52.0);
                        for speed in [1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0] {
                            if ui.selectable_value(&mut self.playback_speed, speed, format!("{speed}x")).clicked() {
                                egui::Popup::close_all(ui.ctx());
                            }
                        }
                    });
                });
            }
            if let Some(job)=&self.playback {job.control.volume.store(self.volume.to_bits(),Ordering::Relaxed);}

            let video=placeholder || self.has_video();
            let mode_buttons=2.0;
            let transport_spacing=ui.spacing().item_spacing.x;
            let show_rate=!compact && self.playback.as_ref().is_some_and(|job|job.control.receive_rate.is_some());
            if show_rate {ui.spacing_mut().item_spacing.x=4.0;}
            let (rect,response)=ui.allocate_exact_size(egui::vec2((ui.available_width()-if video||self.info.as_ref().is_some_and(|info|info.audio){mode_buttons*(28.0+transport_spacing)}else{0.0}-if self.playlist_sources.is_some(){self.source_menu_width()+transport_spacing}else{0.0}-if show_rate{88.0+8.0-transport_spacing}else{0.0}).max(1.0),28.0),egui::Sense::click_and_drag());
            if fullscreen && duration>0.0 {
                // Paint disjoint regions so the played section does not stack two translucent fills.
                let split=rect.left()+rect.width()*(position/duration).clamp(0.0,1.0) as f32;
                let played=egui::Rect::from_min_max(rect.min,egui::pos2(split,rect.bottom()));
                let remaining=egui::Rect::from_min_max(egui::pos2(split,rect.top()),rect.max);
                ui.painter().with_clip_rect(played.intersect(ui.clip_rect())).rect_filled(rect,3.0,ui.visuals().selection.bg_fill);
                ui.painter().with_clip_rect(remaining.intersect(ui.clip_rect())).rect_filled(rect,3.0,ui.visuals().extreme_bg_color);
            }else{ui.painter().rect_filled(rect,3.0,ui.visuals().extreme_bg_color);}
            if duration>0.0 {if !fullscreen{let mut fill=rect;fill.max.x=rect.left()+rect.width()*(position/duration) as f32;ui.painter().rect_filled(fill,3.0,ui.visuals().selection.bg_fill);}
                if response.drag_started(){let playing=self.is_playing();self.pause();self.frame_job=None;self.seek_drag=Some((self.position,playing));}
                if response.clicked() || response.dragged() || response.drag_stopped(){if let Some(pointer)=response.interact_pointer_pos(){position=((pointer.x-rect.left())/rect.width()).clamp(0.0,1.0) as f64*duration;if let Some(drag)=&mut self.seek_drag {drag.0=position;}if !response.dragged() || response.drag_stopped(){seek=true;}}}
                if response.drag_stopped(){seek=true;}
            } else if fraction_seek {
                if response.clicked() || response.dragged() || response.drag_stopped() {
                    if let Some(pointer)=response.interact_pointer_pos() {
                        self.episode.drag_fraction=Some(((pointer.x-rect.left())/rect.width()).clamp(0.0,1.0) as f64);
                    }
                    seek=response.clicked() || response.drag_stopped();
                }
            }
            let gif = self.info.as_ref().and_then(|info|info.gif);
            if gif.is_some() && duration>0.0 {
                if let Some(times)=&self.frame_times {
                    let mut previous_x=rect.left()-4.0;
                    for &timestamp in times.iter().step_by((times.len() / rect.width().ceil().max(1.0) as usize).max(1)) {
                        let x=rect.left()+rect.width()*(timestamp/duration) as f32;
                        if x-previous_x>=4.0 {ui.painter().line_segment([egui::pos2(x,rect.bottom()-4.0),egui::pos2(x,rect.bottom())],egui::Stroke::new(1.0_f32,ui.visuals().weak_text_color()));previous_x=x;}
                    }
                }
            }
            let time_label=if fraction_seek {
                let target=match self.episode.target {Some(EpisodeRetry::Fraction(f))=>Some(f), _=>self.episode.initial_fraction};
                if let Some(fraction)=self.episode.drag_fraction.or(target) {
                    let mut fill=rect;
                    fill.max.x=rect.left()+rect.width()*fraction as f32;
                    ui.painter().rect_filled(fill,3.0,ui.visuals().selection.bg_fill);
                    format!("{:.1}% / —",fraction*100.0)
                } else {format!("{} / —",time(position))}
            }else if let Some(metadata)=gif {
                let times=self.frame_times.as_deref().map(|times|times.as_slice()).unwrap_or(&[]);
                let frame=if times.is_empty(){self.current_frame.unwrap_or(0)}else{crate::gif_playback::frame_at(times,position)};
                let total=if times.is_empty(){metadata.frames}else{times.len()};
                let delay=crate::gif_playback::frame_duration(times,frame,duration);
                if times.is_empty(){gif_progress_label(position,duration,(frame+1).min(total),total,None)}
                else {gif_progress_label(position,duration,frame+1,total,Some(delay))}
            } else if !hls && self.info.as_ref().is_some_and(|info|info.video.is_some()) {
                let current=self.current_frame.map_or(0,|frame|frame+1);
                let total=self.frame_times.as_ref().map_or_else(||"—".to_owned(),|times|times.len().to_string());
                format!("{}(f{current}) / {}(f{total})",time(position),time(duration))
            }else if self.playlist_mode && self.network.is_some() && duration<=0.0 {
                format!("{} · {}",crate::localization::tr("网络流（时长未知）"),time(position))
            }else{format!("{} / {}",time(position),time(duration))};
            ui.painter().with_clip_rect(rect).text(rect.center(),egui::Align2::CENTER_CENTER,time_label,egui::FontId::proportional(13.0),ui.visuals().text_color());
            if gif.is_some() {
                if let (Some(pointer),Some(times))=(response.hover_pos(),self.frame_times.as_ref()) {
                    let hovered=((pointer.x-rect.left())/rect.width()).clamp(0.0,1.0) as f64*duration;
                    let frame=crate::gif_playback::frame_at(times,hovered);
                    let delay=crate::gif_playback::frame_duration(times,frame,duration);
                    response.on_hover_text(gif_progress_label(hovered,duration,frame+1,times.len(),Some(delay)));
                }
            } else {response.on_hover_text(crate::localization::tr("点击或拖动跳转"));}
            if let Some(meter)=self.playback.as_ref().filter(|_|!compact).and_then(|job|job.control.receive_rate.as_ref()) {
                receive_rate_label(ui,&format!("↓ {}",meter.label()))
                    .on_hover_text(crate::localization::tr("媒体接收速率：最近 3 秒读取的编码媒体数据，合计音视频接收进程；不含协议开销，不代表整机网速。"));
            }
            ui.spacing_mut().item_spacing.x=transport_spacing;
            self.source_menu(ui);
            if video {floating::mode_buttons(ui);}
            else if self.info.as_ref().is_some_and(|info|info.audio) {
                if !self.network_tab && !self.playlist_mode {floating::set_source(ui.ctx(),path);}
                desktop_lyrics::button(ui,path);
                if floating::is_window(ui.ctx()){floating::return_button(ui);}else{floating::button(ui);}
            }
        }));};
        if fullscreen {
            if controls_visible {egui::Area::new(egui::Id::new(("fullscreen_video_transport",ui.ctx().viewport_id()))).order(egui::Order::Foreground).fixed_pos(egui::pos2(screen.left()+6.0,screen.bottom()-34.0)).show(ui.ctx(),|ui|{
                egui::Frame::NONE.inner_margin(0.0).corner_radius(6.0).show(ui,|ui|{ui.set_width((screen.width()-12.0).max(100.0));transport(ui);});
            });}
        }else{transport(ui);}
        // A floating window can hide its controls before the pointer is released,
        // and toggling fullscreen changes the widget id mid-gesture.
        if self.episode_controls && (self.seek_drag.is_some() || self.episode.drag_fraction.is_some())
            && !ui.input(|input|input.pointer.primary_down()) {
            seek=true;
        }
        if self.playback_speed != previous_speed {
            let playing = self.is_playing();
            self.position = self.position_now();
            self.stop_playback();
            if playing { self.play(ui.ctx(), path); }
        }
        if seek || stop || next || toggle {
            self.keyboard_seek = None;
            self.keyboard_seek_hint = None;
            self.keyboard_volume_hint = None;
        } else if let Some(target) = keyboard_target {
            position = target;
            seek = true;
            self.keyboard_seek_hint = Some((target, Instant::now() + Duration::from_millis(200)));
        }
        let lingering_target = self.keyboard_seek_hint.and_then(|(target, until)| {
            let remaining = until.saturating_duration_since(Instant::now());
            if remaining.is_zero() { return None; }
            ui.ctx().request_repaint_after(remaining);
            Some(target)
        });
        if lingering_target.is_none() { self.keyboard_seek_hint = None; }
        let volume_hint = self.keyboard_volume_hint.is_some_and(|until| {
            let remaining = until.saturating_duration_since(Instant::now());
            if remaining.is_zero() { return false; }
            ui.ctx().request_repaint_after(remaining);
            true
        });
        if !volume_hint { self.keyboard_volume_hint = None; }
        let hint = if volume_hint {
            Some(crate::lf!("音量:{0}%", (self.volume * 100.0).round() as u32))
        } else {
            self.keyboard_seek.or(lingering_target).map(|target| format!("{} / {}", time_seconds(target), time_seconds(duration)))
        };
        if let Some(label) = hint {
            let painter = ui.painter().with_clip_rect(body.intersect(ui.clip_rect()));
            let text = painter.layout_no_wrap(label, egui::FontId::proportional(28.0), egui::Color32::WHITE);
            let background = egui::Rect::from_center_size(body.center(), text.size() + egui::vec2(24.0, 16.0));
            painter.rect_filled(background, 6.0, if fullscreen{floating::backdrop(egui::Color32::BLACK)}else{egui::Color32::from_black_alpha(190)});
            painter.galley(body.center() - text.size() * 0.5, text, egui::Color32::WHITE);
        }
        if self.episode_controls && (previous || next) {
            self.cancel_episode_scrub();
        } else if seek && self.episode_seek_pending() {
            self.finish_episode_seek(ui.ctx(),position);
        } else if seek {self.initial_seek=None;let drag=self.seek_drag.take();let playing=drag.map_or(self.is_playing(),|seek|seek.1);if let Some(drag)=drag{position=drag.0;}self.stop_playback();self.position=position;self.current_frame=None;if playing {
            let cached=self.frame_times.as_ref().map(|times|times.partition_point(|t|*t<=self.position).saturating_sub(1).min(times.len()-1)).filter(|target|self.cache.lock().unwrap().frames.iter().any(|(index,_)|index==target));
            if let Some(target)=cached{self.display_frame(ui.ctx(),path,target);}
            self.play(ui.ctx(),path);
        }else if hls {self.stop_playback();}else{self.seek_frame(ui.ctx(),path);}}
        if toggle {self.toggle_playback(ui.ctx(),path);}
        if previous {self.playlist_previous=true;}
        if next {self.playlist_next=true;}
        if stop {self.gif_loop.completed=0;self.initial_seek=None;self.stop_playback();self.position=0.0;self.current_frame=None;self.frame_job=None;if hls {self.texture=None;self.video_frame=None;self.cache=Arc::new(Mutex::new(FrameCache::default()));}else if self.frame_times.is_some(){self.seek_frame(ui.ctx(),path);}else if let Some(info)=self.info.as_ref().filter(|info|info.video.is_some()){self.frame_job=Some(decode_frame(info,path,0,None,self.cache.clone(),&self.decoder,self.burned_subtitle(),ui.ctx()));}}
        if previous_volume!=(self.volume,self.remembered_volume) {
            self.sync_output_volume();
        }
        if !ui.input(|input|input.pointer.any_down()){persist_volume();}
    }
    fn preview_trim_position(&mut self, ctx: &egui::Context, path: &Path, position: f64, dragging: bool) {
        if dragging && self.error.is_some() && self.initial_seek == Some(position) { return; }
        self.stop_playback();
        self.initial_seek = Some(position);
        self.trim_scrub = dragging.then_some(position);
        let target = if let Some(times) = self.frame_times.as_ref().filter(|times| !times.is_empty()) {
            times.partition_point(|time| *time <= position).saturating_sub(1)
        } else {
            let Some(info) = &self.info else { return; };
            let last = (info.duration * info.fps).ceil().max(1.0) as usize - 1;
            ((position * info.fps).floor() as usize).min(last)
        };
        if !dragging || self.frame_job.is_none() {
            if self.current_frame != Some(target) || (self.texture.is_none()&&self.video_frame.is_none()) {
                self.error = None;
                self.display_frame(ctx, path, target);
            } else {
                self.trim_scrub = None;
                if !dragging { self.frame_job = None; }
            }
        }
        self.position = position;
    }

    fn display_frame(&mut self,ctx:&egui::Context,path:&Path,target:usize) {
        let target=if let Some(source)=self.trim.sequence_source(){target.min(source.frame_count.saturating_sub(1))}
            else if let Some(info)=&self.info{bounded_frame_index(target,self.frame_times.as_deref().map(Vec::as_slice),info.duration,info.fps)}else{target};
        self.frame_job=None;
        if let Some(frame)=self.cache.lock().unwrap().get(target) {
            self.current_frame=Some(target);self.position=self.frame_times.as_ref().and_then(|times|times.get(target)).copied().unwrap_or(self.position);
            self.video_frame=None;
            present_playback_frame(&mut self.texture,&mut self.video_frame,PlaybackFrame::Rgba(frame),self.gpu_video,ctx);
        }else if let Some(source)=self.trim.sequence_source(){self.frame_job=Some(decode_sequence_frame(source,target,self.cache.clone(),ctx));}
        else if let Some(info)=&self.info {self.frame_job=Some(decode_frame(info,path,target,self.frame_times.clone(),self.cache.clone(),&self.decoder,self.burned_subtitle(),ctx));}
    }
    fn seek_exclusive_end(&mut self,ctx:&egui::Context,path:&Path,end:f64){
        self.stop_playback();self.frame_job=None;self.initial_seek=Some(end);
        let target=self.frame_times.as_ref().and_then(|times|frame_before_end(times,end)).unwrap_or_else(||self.info.as_ref().map_or(0,|info|(end*info.fps).ceil().max(1.) as usize-1));
        self.display_frame(ctx,path,target);self.position=end;
    }
    fn seek_frame(&mut self,ctx:&egui::Context,path:&Path) {if let Some(times)=self.frame_times.as_ref().filter(|times|!times.is_empty()){let target=times.partition_point(|t|*t<=self.position).saturating_sub(1).min(times.len()-1);self.display_frame(ctx,path,target);}}
    pub(crate) fn toggle_playback(&mut self,ctx:&egui::Context,path:&Path) {
        if self.is_playing(){self.pause();return;}
        let duration=self.transport_duration();
        if duration>0.0 && self.position>=duration {self.position=0.0;self.gif_loop.completed=0;}
        self.play(ctx,path);
    }

    #[cfg(windows)]
    pub(crate) fn tray_controls(&self, list:bool)->Option<crate::tray::Controls> {
        if !self.is_audio_presentation() || self.trim.is_open() {return None;}
        Some(crate::tray::Controls{playing:self.is_playing(),previous:list && self.playlist_previous_available,next:list})
    }

    #[cfg(windows)]
    pub(crate) fn tray_action(&mut self,ctx:&egui::Context,path:&Path,action:crate::tray::Action) {
        use crate::tray::Action;
        match action {
            Action::Toggle=>self.toggle_playback(ctx,path),
            Action::Previous=>self.playlist_previous=true,
            Action::Next=>self.playlist_next=true,
            _=>return,
        }
        self.playback_wake(ctx).request_repaint();
    }

    fn play(&mut self,ctx:&egui::Context,path:&Path) {
        if self.needs_episode_retry(){self.episode.retry=Some(EpisodeRetry::Resume);ctx.request_repaint();return;}
        if self.probe.is_some() || self.refreshing_info {self.autoplay_pending=true;return;}
        if self.episode_controls {ctx.request_repaint();}
        self.playlist_ended=false;
        self.initial_seek = None;
        self.frame_job=None;self.error=None;
        if self.resume_position.is_some_and(|position|(position-self.position).abs()<0.000001) {
            if let Some(job)=&self.playback {if !job.done.load(Ordering::Relaxed) {
                job.control.suspend(Some(false),None);self.started=*job.control.clock.lock().unwrap();self.resume_position=None;ctx.request_repaint();return;
            }}
        }
        self.stop_playback();
        // Keep the visible preview until the first decoded frame replaces it.
        if self.playlist_mode && self.network.is_some() && self.info.as_ref().is_some_and(|info| info.duration<=0.0) {
            self.position=0.0;
        }
        let source = path;
        if let Some(info)=&self.info {let first=self.frame_times.as_ref().map_or_else(||(self.position*info.fps).round() as usize,|times|times.partition_point(|time|*time<self.position));self.playback_origin=self.position;self.playback=Some(if let Some(source)=self.trim.sequence_source(){start_sequence_playback(source,self.position,first,self.cache.clone(),self.trim_preview_end,ctx)}else{start(info,source,self.position,if self.trim.is_open(){1.0}else{self.playback_speed},self.stream_buffer.clone(),first,self.volume,&self.decoder,self.selected_audio.filter(|_|!self.trim.is_open()||!self.edit_audio_muted),self.frame_times.clone(),self.cache.clone(),self.burned_subtitle(),self.trim_preview_end,self.gpu_video,self.trim.is_open(),self.edit_audio.as_ref().filter(|_|!self.edit_audio_muted),self.playback_wake(ctx))});self.started=None;}
    }

}
impl Drop for Preview {fn drop(&mut self){self.save_position();self.stop_playback();persist_volume();}}
fn trim_playback_segment(ranges: &[(f64, f64)], position: f64, manual: bool) -> Option<(usize, (f64, f64), f64)> {
    if manual {
        return ranges.first().copied().filter(|(_, end)| position < *end)
            .map(|range| (0, range, position));
    }
    let (index, range) = ranges.iter().enumerate()
        .find(|(_, (start, end))| position >= *start && position < *end)
        .or_else(|| ranges.iter().enumerate().find(|(_, (start, _))| *start > position))
        .or_else(|| ranges.first().map(|range| (0, range)))?;
    let target = if position < range.0 || position >= range.1 { range.0 } else { position };
    Some((index, *range, target))
}

fn display_menu(ui:&mut egui::Ui,aspect:&mut u8,flip_x:&mut bool,flip_y:&mut bool) {
    ui.menu_button(crate::localization::tr("比例"),|ui|{
        crate::theme::menu_no_wrap(ui);
        for (value,label) in [(0,crate::localization::tr("原始")),(1,"16:9"),(2,"4:3")] {
            if ui.selectable_value(aspect,value,label).clicked(){ui.close();}
        }
    });
    ui.menu_button(crate::localization::tr("镜像"),|ui| {
        crate::theme::menu_no_wrap(ui);
        ui.checkbox(flip_x,crate::localization::tr("左右镜像"));
        ui.checkbox(flip_y,crate::localization::tr("上下镜像"));
        if ui.button(crate::localization::tr("无镜像")).clicked(){*flip_x=false;*flip_y=false;ui.close();}
    });
}
fn color_information(ui:&mut egui::Ui,info:&Info) {
    if let Some(gif)=info.gif {
        let count=if gif.palette_colors>0 {gif.palette_colors.to_string()}else{crate::localization::tr("未知").to_owned()};
        ui.small(format!("{}: {count}",crate::localization::tr("调色板容量（最大）")))
            .on_hover_text(crate::localization::tr("全局及局部调色板的最大条目数，不是实际使用颜色数；不同帧可使用不同调色板。"));

    }
}

fn details_menu(ui:&mut egui::Ui,info:&Info) {
    ui.menu_button(crate::localization::tr("详细信息"),|ui| {
        crate::theme::menu_no_wrap(ui);
        let tr=crate::localization::tr;
        let unknown=tr("未知");
        let bitrate=|value:u64|if value>0 {format!("{:.0} kb/s",value as f64/1000.0)}else{unknown.to_owned()};
        ui.menu_button(tr("文件信息"),|ui| {
            crate::theme::menu_no_wrap(ui);
            ui.label(format!("{}: {}",tr("容器格式"),info.container));
            ui.label(format!("{}: {}",tr("文件大小"),if info.file_size>0 {format!("{} ({} B)",crate::app_cache::format_size(info.file_size),info.file_size)}else{unknown.to_owned()}));
            ui.label(format!("{}: {}",tr("时长"),if info.duration>0.0 {format!("{:.3} s",info.duration)}else{unknown.to_owned()}));
            ui.label(format!("{}: {}",tr("音轨数量"),info.audio_tracks.len()));
            ui.label(format!("{}: {}",tr("内嵌字幕"),info.subtitle_count));
            for (label,value) in &info.audio_tags {ui.label(format!("{}: {}",tr(label),value));}
        });
        if info.video.is_some() {ui.menu_button(tr("视频信息"),|ui| {
            crate::theme::menu_no_wrap(ui);
            egui::ScrollArea::vertical().id_salt("media_video_details").max_height((ui.ctx().content_rect().height()-80.0).max(40.0)).show(ui,|ui| {
            ui.label(format!("{}: {}",tr("视频编码"),info.video_codec));
            for (label,value) in &info.video_details {ui.label(format!("{}: {}",tr(label),tr(value)));}
            ui.label(format!("{}: {}",tr("平均帧率"),info.reported_fps.map_or_else(||unknown.to_owned(),|fps|format!("{fps:.3} fps"))));
            ui.label(format!("{}: {}",tr("视频码率"),bitrate(info.bit_rate)));
            ui.label(format!("{}: {}",tr("像素格式"),info.pixel_format));
            ui.label(format!("{}: {}",tr("位深"),info.video_bits.map_or_else(||unknown.to_owned(),|bits|format!("{bits} bit"))));
            ui.label(format!("{}: {}",tr("像素宽高比"),tr(&info.sample_aspect)));
            ui.label(format!("{}: {}",tr("动态范围"),tr(&info.dynamic_range)));
            ui.label(format!("{}: {}",tr("传递特性"),if info.color_transfer=="unknown" {unknown}else{&info.color_transfer}));
            color_information(ui,info);
            });
        });}
        ui.menu_button(tr("音频信息"),|ui| {
            crate::theme::menu_no_wrap(ui);
            if info.audio_tracks.is_empty() {ui.label(tr("没有音轨"));}
            egui::ScrollArea::vertical().id_salt("media_audio_details").max_height((ui.ctx().content_rect().height()-80.0).max(40.0)).show(ui,|ui| {
                for track in &info.audio_tracks {
                    ui.label(&track.label);
                    ui.label(format!("{}: {}",tr("音频编码"),track.codec));
                    ui.label(format!("{}: {}",tr("编码配置"),tr(&track.profile)));
                    ui.label(format!("{}: {}",tr("采样率"),if track.rate>0 {format!("{} Hz",track.rate)}else{unknown.to_owned()}));
                    ui.label(format!("{}: {}",tr("声道布局"),tr(&track.layout)));
                    ui.label(format!("{}: {}",tr("采样格式"),tr(&track.sample_format)));
                    ui.label(format!("{}: {}",tr("位深"),track.depth.map_or_else(||unknown.to_owned(),|bits|format!("{bits} bit"))));
                    ui.label(format!("{}: {}",tr("默认音轨"),tr(if track.default {"是"}else{"否"})));
                    ui.label(format!("{}: {}",tr("音频码率"),bitrate(track.bit_rate)));
                    ui.separator();
                }
            });
        });
        ui.menu_button(tr("字幕"),|ui| {
            crate::theme::menu_no_wrap(ui);
            if info.subtitles.is_empty() {ui.label(tr("没有内嵌字幕"));}
            egui::ScrollArea::vertical().id_salt("media_subtitle_details").max_height((ui.ctx().content_rect().height()-80.0).max(40.0)).show(ui,|ui| {
                for source in &info.subtitles {
                    ui.label(&source.label);
                    ui.label(tr(if source.text {"文字字幕"}else{"当前不支持显示此字幕编码"}));
                    ui.separator();
                }
            });
        });
    });
}
fn audio_menu(ui:&mut egui::Ui,info:&Info,selected:&mut Option<u64>,network_tab:bool) {
    details_menu(ui,info);
    if info.gif.is_some() { return; }
    let tracks: Vec<_> = info.audio_tracks.iter().collect();
    if network_tab && tracks.len() <= 1 { return; }
    ui.menu_button(crate::localization::tr("音轨 / 语言"),|ui| {
        crate::theme::menu_no_wrap(ui);
        for track in tracks {if ui.selectable_label(*selected==Some(track.index),track.display_label()).on_hover_text(&track.label).clicked(){*selected=Some(track.index);ui.close();}}
        if info.audio_tracks.is_empty(){ui.label(crate::localization::tr("没有音轨"));}
    });
}
fn paint_rounded_play(ui:&egui::Ui,rect:egui::Rect,color:egui::Color32,radius:f32) {
    let vertices=[rect.left_top(),rect.left_bottom(),rect.right_center()];
    let mut outline=Vec::with_capacity(27);
    for index in 0..3 {
        let vertex=vertices[index];let previous=vertices[(index+2)%3];let next=vertices[(index+1)%3];
        let entry=vertex+(previous-vertex).normalized()*radius;
        let exit=vertex+(next-vertex).normalized()*radius;
        for step in 0..=8 {
            let t=step as f32/8.0;
            let point=entry.to_vec2()*(1.0-t).powi(2)+vertex.to_vec2()*2.0*(1.0-t)*t+exit.to_vec2()*t*t;
            outline.push(point.to_pos2());
        }
    }
    ui.painter().add(egui::Shape::convex_polygon(outline,color,egui::Stroke::NONE));
}
pub(crate) fn volume_control(ui:&mut egui::Ui,path:&Path,volume:&mut f32,remembered:&mut f32,hover:&mut Option<Instant>, keyboard_adjustment:Option<bool>) {
            let volume_response=ui.add_sized([28.0,28.0],egui::Button::new(""));
            paint_volume_icon(ui,volume_response.rect.shrink(5.0),*volume);
            let popup_id=ui.make_persistent_id(("media_volume",path));
            if volume_response.clicked(){if (*volume)>0.0 {(*remembered)=*volume;(*volume)=0.0;}else{(*volume)=(*remembered).max(0.01);}}
            let pointer_moved = ui.input(|input| input.pointer.delta() != egui::Vec2::ZERO);
            if keyboard_adjustment == Some(true) {
                egui::Popup::close_id(ui.ctx(), popup_id);
                *hover = None;
            } else if (volume_response.hovered()
                && (keyboard_adjustment.is_none() || hover.is_some() || pointer_moved || volume_response.clicked()))
                || (keyboard_adjustment.is_none() && volume_response.has_focus())
            {
                *hover = Some(Instant::now());
                egui::Popup::open_id(ui.ctx(), popup_id);
            }
            if keyboard_adjustment.is_some() && volume_response.clicked() {
                volume_response.surrender_focus();
            }
            let mut popup_active=false;
            let volume_response=volume_response.on_hover_text(crate::localization::tr("音量"));
            crate::egui_compat::popup_above_or_below_widget(ui,popup_id,&volume_response,crate::egui_compat::AboveOrBelow::Above,egui::PopupCloseBehavior::CloseOnClickOutside,|ui| {
                ui.horizontal(|ui| {
                    let (rect,response)=ui.allocate_exact_size(egui::vec2(18.0,120.0),egui::Sense::click_and_drag());
                    if response.clicked() || response.dragged(){if let Some(pointer)=response.interact_pointer_pos(){(*volume)=((rect.bottom()-pointer.y)/rect.height()).clamp(0.0,1.0);}}
                    if keyboard_adjustment.is_none() && response.has_focus(){ui.input(|input| {if input.key_pressed(egui::Key::ArrowUp){(*volume)=((*volume)+0.01).min(1.0);}if input.key_pressed(egui::Key::ArrowDown){(*volume)=((*volume)-0.01).max(0.0);}});}
                    if response.clicked(){
                        if keyboard_adjustment.is_none() { response.request_focus(); }
                        else { response.surrender_focus(); }
                    }
                    popup_active=response.hovered() || response.dragged() || response.has_focus();
                    if (*volume)>0.0 {(*remembered)=*volume;}
                    let inner=rect.shrink(1.0);let mut fill=inner;fill.min.y=inner.bottom()-inner.height()*(*volume);
                    ui.painter().rect_filled(fill,0.0,ui.visuals().selection.bg_fill);
                    ui.painter().rect_stroke(rect,0.0,egui::Stroke::new(1.0_f32,ui.visuals().widgets.noninteractive.fg_stroke.color),egui::StrokeKind::Inside);
                });
                popup_active|=ui.rect_contains_pointer(ui.min_rect());
            });
            if popup_active {(*hover)=Some(Instant::now());}
            if egui::Popup::is_id_open(ui.ctx(), popup_id) {
                if (*hover).is_some_and(|last|last.elapsed()>Duration::from_millis(250)) {egui::Popup::close_all(ui.ctx());(*hover)=None;}
                else {ui.ctx().request_repaint_after(Duration::from_millis(50));}
            }
}

pub(crate) fn paint_volume_icon(ui:&egui::Ui,rect:egui::Rect,volume:f32) {
    let percent=(volume.clamp(0.0,1.0)*100.0).round() as u32;
    let width=rect.width()/9.0;
    for index in 0..5 {
        let height=rect.height()*(0.3+index as f32*0.175);
        let center=egui::pos2(rect.left()+width*(0.5+index as f32*2.0),rect.center().y);
        let tick = egui::Rect::from_center_size(center, egui::vec2(width, height));
        let fill = (percent as f32 / 20.0 - index as f32).clamp(0.0, 1.0);
        ui.painter().rect_filled(tick, width * 0.5, ui.visuals().weak_text_color().gamma_multiply(0.45));
        if fill > 0.0 {
            let mut clip = tick;
            clip.min.y = tick.bottom() - height * fill;
            ui.painter().with_clip_rect(ui.clip_rect().intersect(clip))
                .rect_filled(tick, width * 0.5, ui.visuals().text_color());
        }
    }
    if percent==0 {
        let radius=rect.width().min(rect.height())*0.48;
        let stroke=egui::Stroke::new(1.5_f32,ui.visuals().text_color());
        ui.painter().circle_stroke(rect.center(),radius,stroke);
        let offset=egui::vec2(radius*0.7,-radius*0.7);
        ui.painter().line_segment([rect.center()-offset,rect.center()+offset],stroke);
    }
}
pub(crate) fn paint_large_play(ui:&egui::Ui,rect:egui::Rect,color:egui::Color32) {
    let diameter=rect.width().min(rect.height());
    ui.painter().circle_stroke(rect.center(),diameter*0.48,egui::Stroke::new(2.0_f32,color));
    let size=egui::vec2(diameter*0.44,diameter*0.52);
    let triangle=egui::Rect::from_center_size(rect.center()+egui::vec2(size.x/6.0,0.0),size);
    paint_rounded_play(ui,triangle,color,diameter*0.025);
}

pub(crate) fn transport_button(ui:&mut egui::Ui,icon:crate::icons::Icon,label:&str)->bool {
    let response=ui.add_sized([28.0,28.0],egui::Button::new(""));
    crate::icons::paint(ui,icon,response.rect.shrink(5.0),ui.visuals().text_color());
    let clicked=response.clicked();response.on_hover_text(label);clicked
}
fn time_seconds(seconds:f64)->String{let seconds=seconds.max(0.0) as u64;format!("{:02}:{:02}:{:02}",seconds/3600,seconds/60%60,seconds%60)}
pub(crate) fn time(seconds:f64)->String {let ms=(seconds.max(0.0)*1000.0).round() as u64;let seconds=ms/1000;format!("{:02}:{:02}:{:02}.{:03}",seconds/3600,seconds/60%60,seconds%60,ms%1000)}

struct WaveJob {control:Arc<Control>,receiver:mpsc::Receiver<Result<Vec<Vec<f32>>,String>>}
struct IndexJob {control:Arc<Control>,receiver:mpsc::Receiver<Result<Vec<f64>,String>>}
struct FrameJob {control:Arc<Control>,receiver:mpsc::Receiver<Result<(usize,egui::ColorImage),String>>}
fn frame_control()->Arc<Control> {Arc::new(Control {audio_peaks:Arc::new([AtomicU32::new(0),AtomicU32::new(0)]),stream_duration:0.0,stream_buffer_used:AtomicBool::new(false),stream_buffer:Arc::new(Default::default()),decoder_errors:Mutex::new(Vec::new()),speed:1.0,recovery:Mutex::new(Default::default()),buffering:AtomicBool::new(false),network_buffer:false,video_fps:25.0,video_queue:Arc::new(Default::default()),audio_queue:Arc::new(Default::default()),audio_written:std::sync::atomic::AtomicU64::new(0),live_subtitle:Mutex::new(None),stop:AtomicBool::new(false),volume:Arc::new(AtomicU32::new(0)),children:Mutex::new(Vec::new()),clock:Mutex::new(None),video_ready:AtomicBool::new(true),paused:AtomicBool::new(false),pause_at:Mutex::new(None),receive_rate:None,audio_samples:None,audio_ended:AtomicBool::new(false),video_progress:Mutex::new(0.0),video_ended:AtomicBool::new(false),network_video:false,last_video:Mutex::new(Instant::now())})}
fn cancel_frame_task(control:&Control) {
    control.stop.store(true,Ordering::Relaxed);
    let children=std::mem::take(&mut *control.children.lock().unwrap());
    std::thread::spawn(move||{for mut child in children {let _=child.kill();let _=child.wait();}});
}
impl Drop for IndexJob {fn drop(&mut self){cancel_frame_task(&self.control);}}
impl Drop for FrameJob {fn drop(&mut self){cancel_frame_task(&self.control);}}
fn index_frames(info:&Info,path:&Path,ctx:&egui::Context)->IndexJob {
    let control=frame_control();let worker=control.clone();let ffprobe=info.ffprobe.clone();let start_time=info.start_time;let path=path.to_owned();let ctx=ctx.clone();let (tx,receiver)=mpsc::channel();
    std::thread::spawn(move|| {
        let result=(|| {
            let cache=crate::video_frame_index::key(&path,start_time);
            if let Some(times)=cache.as_deref().and_then(crate::video_frame_index::load) {
                if crate::video_frame_index::key(&path,start_time)==cache { return Ok(times); }
            }
            let mut child=command(ffprobe).args(["-v","error","-select_streams","V:0","-show_frames","-show_entries","frame=best_effort_timestamp_time","-of","csv=p=0"]).arg(&path).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e|e.to_string())?;
            let stdout=child.stdout.take().ok_or("无法读取视频帧索引")?;let mut children=worker.children.lock().unwrap();if worker.stop.load(Ordering::Relaxed){let _=child.kill();let _=child.wait();return Err("Cancelled".into());}children.push(child);drop(children);
            let mut times=Vec::new();
            for line in std::io::BufReader::new(stdout).lines() {
                if worker.stop.load(Ordering::Relaxed){return Err("Cancelled".into());}
                let line=line.map_err(|e|e.to_string())?;
                if line.trim().is_empty(){continue;}
                let time=line.split(',').next().and_then(|s|s.parse::<f64>().ok()).filter(|t|t.is_finite()).ok_or("视频帧缺少有效时间戳，无法精确逐帧定位")?;
                if times.last().is_some_and(|previous|time-start_time<*previous){return Err("视频时间戳不连续，无法精确逐帧定位".into());}
                times.push(time-start_time);
                if times.len()>crate::video_frame_index::MAX_FRAMES {return Err("视频帧索引超过 1,000,000 帧预算".into());}
            }
            let mut child=worker.children.lock().unwrap().pop().ok_or("Cancelled")?;
            let status=child.wait().map_err(|error|error.to_string())?;
            if !status.success() || times.is_empty(){return Err("没有可索引的视频帧".into());}
            if let Some(cache)=cache.filter(|cache| !worker.stop.load(Ordering::Relaxed)
                && crate::video_frame_index::key(&path,start_time).as_ref()==Some(cache)) {
                crate::video_frame_index::save(&cache,&times);
            }
            Ok(times)
        })();let _=tx.send(result);ctx.request_repaint();
    });IndexJob {control,receiver}
}
fn frame_before_end(times:&[f64],end:f64)->Option<usize>{times.partition_point(|time|*time<end).checked_sub(1)}
fn cached_sequence_frame(source:&SequenceSource,index:usize,cache:&Arc<Mutex<FrameCache>>)->Result<egui::ColorImage,String>{
    if index>=source.frame_count{return Err("Sequence frame out of range".into())}
    let cached={cache.lock().unwrap().get(index)};if let Some(frame)=cached{return Ok(frame)}
    let frame=source.read_frame(index)?;cache.lock().unwrap().insert(index,frame.clone());Ok(frame)
}
fn decode_sequence_frame(source:Arc<SequenceSource>,index:usize,cache:Arc<Mutex<FrameCache>>,ctx:&egui::Context)->FrameJob{
    let control=frame_control();let worker=control.clone();let ctx=ctx.clone();let (tx,receiver)=mpsc::channel();
    std::thread::spawn(move||{if worker.stop.load(Ordering::Relaxed){return}let result=cached_sequence_frame(&source,index,&cache).map(|frame|(index,frame));if !worker.stop.load(Ordering::Relaxed){let _=tx.send(result);ctx.request_repaint();}});
    FrameJob{control,receiver}
}
fn start_sequence_playback(source:Arc<SequenceSource>,position:f64,first:usize,cache:Arc<Mutex<FrameCache>>,preview_end:Option<f64>,ctx:&egui::Context)->Playback{
    let control=frame_control();let worker=control.clone();let done=Arc::new(AtomicBool::new(false));let finished=done.clone();
    let (tx,frames)=mpsc::sync_channel(2);let (error_tx,errors)=mpsc::channel();let ctx=ctx.clone();
    std::thread::spawn(move||{
        let result=(||->Result<(),String>{
            for index in first.min(source.frame_count.saturating_sub(1))..source.frame_count{
                if worker.stop.load(Ordering::Relaxed)||preview_end.is_some_and(|end|index as f64/source.fps() as f64>=end){break}
                let image=cached_sequence_frame(&source,index,&cache)?;
                worker.clock.lock().unwrap().get_or_insert_with(Instant::now);
                let target=(index as f64/source.fps() as f64-position).max(0.);
                loop{if worker.stop.load(Ordering::Relaxed){return Ok(())}if worker.paused.load(Ordering::Relaxed){std::thread::sleep(Duration::from_millis(5));continue}
                    if worker.clock.lock().unwrap().is_some_and(|clock|clock.elapsed().as_secs_f64()>=target){break}std::thread::sleep(Duration::from_millis(2));}
                if tx.send((index,PlaybackFrame::Rgba(image))).is_err(){return Ok(())}ctx.request_repaint();
            }
            // Keep the final frame visible for its full frame duration.
            let end=(preview_end.unwrap_or(f64::INFINITY).min(source.frame_count as f64/source.fps() as f64)-position).max(0.);
            loop{if worker.stop.load(Ordering::Relaxed)||worker.clock.lock().unwrap().is_none(){break}if !worker.paused.load(Ordering::Relaxed)&&worker.clock.lock().unwrap().is_some_and(|clock|clock.elapsed().as_secs_f64()>=end){break}std::thread::sleep(Duration::from_millis(2));}
            Ok(())
        })();if let Err(error)=result{let _=error_tx.send(error);}finished.store(true,Ordering::Relaxed);ctx.request_repaint();
    });Playback{notice:Mutex::new(Default::default()),control,frames,errors,done}
}

// Media duration is an exclusive endpoint, not another decoded frame.
fn bounded_frame_index(index:usize,times:Option<&[f64]>,duration:f64,fps:f64)->usize{
    let count=times.filter(|times|!times.is_empty()).map(|times|times.len()).unwrap_or_else(||{
        if duration.is_finite()&&fps.is_finite()&&duration>0.0&&fps>0.0{(duration*fps).ceil().max(1.0) as usize}else{index.saturating_add(1)}
    });
    index.min(count.saturating_sub(1))
}

fn decode_frame(info:&Info,path:&Path,index:usize,times:Option<Arc<Vec<f64>>>,cache:Arc<Mutex<FrameCache>>,mode:&str,subtitle:Option<crate::subtitle_player::Render>,ctx:&egui::Context)->FrameJob {
    let fps = info.fps;
    let times=times.filter(|times|!times.is_empty());
    let index=bounded_frame_index(index,times.as_deref().map(Vec::as_slice),info.duration,fps);
    let control=frame_control();let worker=control.clone();let ffmpeg=info.ffmpeg.clone();let path=path.to_owned();let size=info.video.unwrap();let mode=mode.to_owned();let ctx=ctx.clone();let (tx,receiver)=mpsc::channel();
    std::thread::spawn(move|| {
        let result=(|| {
            // Accurate input seeking decodes only the prefix from a nearby keyframe.
            // Prefetch neighbouring frames within the shared bounded cache.
            let first=if times.is_some() { index.saturating_sub(2) } else { index };
            let timestamp=times.as_ref().and_then(|times|times.get(first)).copied().unwrap_or_else(|| first as f64 / fps);
            let count=times.as_ref().map_or(1,|times|8.min(times.len().saturating_sub(first)));
            let base=format!("scale={}:{}:flags=bilinear",size[0],size[1]);let filter=subtitle.as_ref().map_or(base.clone(),|s|s.filter((timestamp-0.000001).max(0.0),&base));
            let mut reader=spawn_decoder(&worker,&ffmpeg,&path,(timestamp-0.000001).max(0.0),false,Some(&mode),&["-map".into(),"0:V:0".into(),"-an".into(),"-vf".into(),filter,"-frames:v".into(),count.to_string(),"-fps_mode".into(),"passthrough".into(),"-pix_fmt".into(),"rgba".into(),"-f".into(),"rawvideo".into()], None)?;
            let mut bytes=vec![0u8;size[0]*size[1]*4];let mut target=None;
            for offset in 0..count {
                if worker.stop.load(Ordering::Relaxed){return Err("Cancelled".into());}
                if let Err(error)=reader.read_exact(&mut bytes){if target.is_some() && error.kind()==std::io::ErrorKind::UnexpectedEof{break;}return Err(format!("逐帧解码失败: {error}"));}
                let frame=egui::ColorImage::new(size, bytes.chunks_exact(4).map(|p|crate::asset_viewer::preview_color([p[0],p[1],p[2],p[3]])).collect());
                if first+offset==index{target=Some(frame.clone());}
                cache.lock().unwrap().insert(first+offset,frame);
            }
            Ok((index,target.ok_or("未找到目标视频帧")?))
        })();let _=tx.send(result);ctx.request_repaint();
    });FrameJob {control,receiver}
}
impl Drop for WaveJob {fn drop(&mut self){
    self.control.stop.store(true,Ordering::Relaxed);
    let children=std::mem::take(&mut *self.control.children.lock().unwrap());
    std::thread::spawn(move||{for mut child in children {let _=child.kill();let _=child.wait();}});
}}
fn waveform(info:&Info,path:&Path,ctx:&egui::Context)->WaveJob {
    waveform_track(info,path,None,ctx)
}
// Match timestamps by inserting/removing samples, without stretching sound to fit the video.
fn tempo_filter(speed: f64) -> String {
    // Chain factors <= 2 to avoid atempo dropping samples at larger factors.
    if speed <= 2.0 { format!(",atempo={speed}") }
    else { format!(",atempo=2,atempo={}", speed/2.0) }
}
fn audio_decode_args(audio:Option<u64>,channels:usize,rate:u32,timeline_duration:Option<f64>,pad_tail:bool)->Vec<String> {
    let mut args=vec!["-map".into(),audio.map_or_else(||"0:a:0".into(),|index|format!("0:{index}")),"-vn".into(),"-ac".into(),channels.to_string(),"-ar".into(),rate.to_string(),"-f".into(),"s16le".into()];
    let duration=timeline_duration.filter(|duration|duration.is_finite() && *duration>0.0);
    let filter=format!("aresample={rate}:async=1:first_pts=0{}",if pad_tail&&duration.is_some(){",apad"}else{""});
    args.extend(["-af".into(),filter]);
    if let Some(duration)=duration {args.extend(["-t".into(),duration.to_string()]);}
    args
}
fn waveform_track(info:&Info,path:&Path,audio:Option<u64>,ctx:&egui::Context)->WaveJob {
    let control=frame_control();
    let timeline_duration=info.video.is_some().then_some(info.duration);
    let worker=control.clone();let channels=if info.video.is_some(){2}else{info.channels};let duration=info.duration;let ffmpeg=info.ffmpeg.clone();let path=path.to_owned();let ctx=ctx.clone();
    let (tx,receiver)=mpsc::channel();
    std::thread::spawn(move|| {
        let result=(|| {
            if !duration.is_finite() || duration<=0.0 {return Err("无法读取媒体时长".into());}
            let args=audio_decode_args(audio,channels,8000,timeline_duration,false);
            let mut reader=spawn_decoder(&worker,&ffmpeg,&path,0.0,false,None,&args, None)?;
            let bins=(duration*8000.0).ceil().clamp(2048.0,4_000_000.0) as usize;
            let mut peaks=vec![vec![0.0f32;bins];channels];let mut bytes=vec![0u8;16000*channels];let mut sample=0usize;
            loop {
                if worker.stop.load(Ordering::Relaxed){return Err("Cancelled".into());}
                let mut count=0;while count<bytes.len(){let n=reader.read(&mut bytes[count..]).map_err(|e|e.to_string())?;if n==0{break;}count+=n;}
                if count==0{break;}
                for frame in bytes[..count-count%(channels*2)].chunks_exact(channels*2) {
                    let column=(sample as f64/(duration*8000.0)*bins as f64) as usize;
                    if column>=bins {sample+=1;continue;}
                    for channel in 0..channels {let offset=channel*2;let value=i16::from_le_bytes([frame[offset],frame[offset+1]]) as f32/32768.0;peaks[channel][column]=peaks[channel][column].max(value.abs());}
                    sample+=1;
                }
            }
            if sample==0 {return Err("音频波形解码没有输出".into());}Ok(peaks)
        })();
        let _=tx.send(result);ctx.request_repaint();
    });
    WaveJob{control,receiver}
}
// The meter uses the source waveform envelope; it is not an output-device meter.
pub(crate) fn paint_level_meter(ui:&mut egui::Ui,wave:Option<&[Vec<f32>]>,position:f64,duration:f64,trails:&mut [f32;2]) {
    paint_level_meter_layout(ui,wave,position,duration,trails,false);
}
fn paint_level_meter_layout(ui:&mut egui::Ui,wave:Option<&[Vec<f32>]>,position:f64,duration:f64,trails:&mut [f32;2],compact:bool) {
    let decay=ui.input(|input|input.stable_dt.clamp(0.0,0.1))*(5.0/60.0);
    let channels=wave.map_or(1,|wave|wave.len());
    for channel in 0..channels {
        ui.horizontal(|ui| {
            if compact {ui.spacing_mut().item_spacing.x=5.;}
            let label_width=if compact {if channels==1{35.}else{10.}}else{36.};
            let (label_rect,_)=ui.allocate_exact_size(egui::vec2(label_width,18.0),egui::Sense::hover());
            ui.painter().text(label_rect.left_center(),egui::Align2::LEFT_CENTER,if channels==1{"Mono"}else if channel==0{"L"}else{"R"},egui::FontId::proportional(13.0),ui.visuals().text_color());
            let peak=wave.and_then(|wave|wave.get(channel)).and_then(|peaks| {
                let index=if duration>0.0{((position/duration).clamp(0.0,1.0)*peaks.len() as f64) as usize}else{0};
                peaks.get(index.min(peaks.len().saturating_sub(1))).copied()
            });
            let db=peak.filter(|p|*p>0.0).map(|p|20.0*p.log10());
            let label=if wave.is_none(){"— dBFS".to_owned()}else{db.map_or_else(||"−∞ dBFS".into(),|db|format!("{db:.1} dBFS"))};
            let readout=if compact {
                let font=egui::TextStyle::Small.resolve(ui.style());
                ui.painter().layout_no_wrap("−99.9 dBFS".into(),font,ui.visuals().text_color()).size().x+ui.spacing().item_spacing.x
            }else{86.};
            let (rect,response)=ui.allocate_exact_size(egui::vec2((ui.available_width()-readout).max(20.0),18.0),egui::Sense::hover());
            let painter=ui.painter_at(rect);painter.rect_filled(rect,2.0,ui.visuals().extreme_bg_color);
            let level=db.map_or(0.0,|db|((db+60.0)/60.0).clamp(0.0,1.0));
            for segment in 0..100 {
                let fraction=segment as f32/100.0;
                if fraction>=level {break;}
                let color=if fraction<0.75{egui::Color32::from_rgb(35,200,35)}else if fraction<0.9{egui::Color32::from_rgb(230,195,25)}else{egui::Color32::from_rgb(235,50,35)};
                let bar=egui::Rect::from_min_max(egui::pos2(rect.left()+rect.width()*fraction,rect.top()),egui::pos2(rect.left()+rect.width()*((segment+1) as f32/100.0).min(level),rect.bottom()));
                painter.rect_filled(bar,0.0,color);
            }
            for db in [-60.0_f32,-30.0,-12.0,-6.0,0.0] {
                let x=rect.left()+rect.width()*(db+60.0)/60.0;
                painter.line_segment([egui::pos2(x,rect.bottom()-4.0),egui::pos2(x,rect.bottom())],egui::Stroke::new(1.0_f32,ui.visuals().text_color()));
            }
            if wave.is_some() {
                trails[channel]=level.max(trails[channel]-decay);
                if trails[channel]>level {ui.ctx().request_repaint_after(Duration::from_millis(16));}
                let pixels_per_point=ui.ctx().pixels_per_point();let width=2.0/pixels_per_point;
                let x=((rect.left()+rect.width()*trails[channel])*pixels_per_point).round()/pixels_per_point;
                let x=x.clamp(rect.left(),(rect.right()-width).max(rect.left()));
                painter.rect_filled(egui::Rect::from_min_size(egui::pos2(x,rect.top()),egui::vec2(width,rect.height())),0.0,if ui.visuals().dark_mode {egui::Color32::WHITE} else {egui::Color32::from_rgb(64,64,64)});
            } else {trails[channel]=0.0;}
            response.on_hover_text(crate::localization::tr("dBFS 为源音频近似峰值，不受播放音量影响"));
            ui.small(label);
        });
    }
}

#[derive(Clone,Copy,Default)]
struct WaveViewport { offset:f64, span:f64, total:f64 }
impl WaveViewport {
    fn follow(&mut self,position:f64){self.offset=(position-self.span*0.5).clamp(0.0,(self.total-self.span).max(0.0));}
    fn zoom(&mut self,scroll:f64,anchor:f64,minimum:f64){
        let span=(self.span*(-scroll*0.005).exp()).clamp(minimum,self.total);
        self.offset=(self.offset+anchor.clamp(0.0,1.0)*(self.span-span)).clamp(0.0,self.total-span);
        self.span=span;
    }
}

fn wave_view<T>(ui:&mut egui::Ui,wave:&[Vec<f32>],position:f64,duration:f64,follow_playback:bool,gutter:f32,video_frames:Option<(f64, Option<&[f64]>)>,paint:impl FnOnce(&mut egui::Ui,&[Vec<f32>],f64,f64,f64)->Option<T>)->Option<(T,f64)> {
    if duration<=0.0{return None;}
    let id=ui.make_persistent_id(("audio_wave_viewport",ui.ctx().viewport_id()));
    let navigation_id=id.with("last_navigation");
    let now=ui.input(|input|input.time);
    let mut last_navigation=ui.ctx().data_mut(|data|data.get_temp::<f64>(navigation_id));
    let mut view=ui.ctx().data_mut(|data|data.get_temp::<WaveViewport>(id)).unwrap_or_default();
    if view.total!=duration||view.span<=0.0 {view=WaveViewport{offset:0.0,span:duration,total:duration};last_navigation=None;}
    let rect=ui.available_rect_before_wrap();
    let left=rect.left()+gutter.min(rect.width()*0.3);
    let width=(rect.right()-left).max(1.0);
    let minimum=video_frames.map_or(width as f64/90.0*0.01, |(frame_duration, _)| width as f64/12.0*frame_duration).max(f64::EPSILON).min(duration);
    if video_frames.is_some() && view.span<minimum{view.span=minimum;view.offset=view.offset.clamp(0.0,(duration-minimum).max(0.0));}
    if ui.is_enabled(){ui.input_mut(|input|{
        if let Some(pointer)=input.pointer.hover_pos().filter(|p|rect.contains(*p)){
            let scroll=input.smooth_scroll_delta.y;
            if scroll!=0.0 {
                let anchor=((pointer.x-left)/width).clamp(0.0,1.0) as f64;
                view.zoom(scroll as f64,anchor,minimum);
                last_navigation=Some(now);
                input.smooth_scroll_delta=egui::Vec2::ZERO;
            }
        }
    });}
    let zoomed=view.span<duration-0.000001;
    if let Some((frame_duration, frames)) = video_frames.filter(|_| zoomed && ui.is_enabled()) {
        let focused = ui.memory(|memory| memory.focused());
        if !focused.is_some_and(|id| egui::TextEdit::load_state(ui.ctx(), id).is_some()) {
            let steps = ui.input_mut(|input| {
                let left = input.count_and_consume_key(egui::Modifiers::CTRL, egui::Key::ArrowLeft);
                let right = input.count_and_consume_key(egui::Modifiers::CTRL, egui::Key::ArrowRight);
                5 * (right as isize - left as isize)
            });
            if steps != 0 {
                let shift = if let Some(times) = frames.filter(|times| times.len() > 1) {
                    let first = times.partition_point(|time| *time <= view.offset + 1e-9).saturating_sub(1);
                    let target = first.saturating_add_signed(steps).min(times.len() - 1);
                    times[target] - times[first]
                } else {
                    steps as f64 * frame_duration
                };
                view.offset = (view.offset + shift).clamp(0.0, duration - view.span);
                last_navigation = Some(now);
            }
        }
    }
    if follow_playback&&zoomed {
        if let Some(last)=last_navigation {
            if now-last>=0.1&&!ui.input(|input|input.pointer.any_down()) {view.follow(position);}
            else {ui.ctx().request_repaint_after(Duration::from_secs_f64((0.1-(now-last)).max(0.001)));}
        }
    }
    let plot=egui::Rect::from_min_max(rect.min,egui::pos2(rect.right(),(rect.bottom()-if zoomed{18.0}else{0.0}).max(rect.top()+1.0)));
    let columns=(width*ui.ctx().pixels_per_point()).ceil() as usize;
    // Aggregate original fine-grained peaks into screen pixels, never stretch the overview bins.
    let visible:Vec<Vec<f32>>=wave.iter().map(|peaks|(0..columns).map(|column|{
        let first=(((view.offset+view.span*column as f64/columns as f64)/duration)*peaks.len() as f64).floor() as usize;
        let last=(((view.offset+view.span*(column+1) as f64/columns as f64)/duration)*peaks.len() as f64).ceil() as usize;
        peaks.get(first..last.max(first+1).min(peaks.len())).unwrap_or(&[]).iter().copied().fold(0.0_f32,f32::max)
    }).collect()).collect();
    let result=ui.scope_builder(egui::UiBuilder::new().max_rect(plot),|ui|paint(ui,&visible,position-view.offset,view.span,view.offset)).inner.map(|value|(value,view.offset));
    if zoomed {
        let track=egui::Rect::from_min_max(egui::pos2(left,rect.bottom()-14.0),rect.max);
        let response=timeline_pan_bar(ui,track,id.with("scroll"),&mut view.offset,view.span,duration);
        if response.clicked()||response.dragged(){
            last_navigation=Some(now);
        }
    }
    ui.ctx().data_mut(|data|data.insert_temp(id,view));
    ui.ctx().data_mut(|data|{if let Some(last)=last_navigation{data.insert_temp(navigation_id,last);}else{data.remove::<f64>(navigation_id);}});
    ui.allocate_rect(rect,egui::Sense::hover());
    result
}

/// Shared proportional panning thumb for video, audio and subtitle timelines.
fn timeline_pan_bar(ui: &mut egui::Ui, track: egui::Rect, id: egui::Id, offset: &mut f64, span: f64, duration: f64) -> egui::Response {
    let maximum = (duration - span).max(0.0);
    *offset = offset.clamp(0.0, maximum);
    let thumb_width = (track.width() * (span / duration.max(f64::EPSILON)) as f32).max(20.0).min(track.width());
    let travel = (track.width() - thumb_width).max(1.0);
    let thumb_at = |offset: f64| egui::Rect::from_min_size(
        egui::pos2(track.left() + travel * (offset / maximum.max(f64::EPSILON)) as f32, track.top()),
        egui::vec2(thumb_width, track.height()));
    let thumb = thumb_at(*offset);
    let response = ui.interact(track, id, egui::Sense::click_and_drag());
    let grab_id = id.with("grab");
    if response.drag_started() {
        if let Some(press) = ui.input(|input| input.pointer.press_origin()) {
            let grab = if thumb.contains(press) { press.x - thumb.left() } else { thumb_width * 0.5 };
            ui.ctx().data_mut(|data| data.insert_temp(grab_id, grab));
        }
    }
    if response.dragged() || response.clicked() {
        if let Some(pointer) = response.interact_pointer_pos() {
            let grab = if response.clicked() {
                if thumb.contains(pointer) { pointer.x - thumb.left() } else { thumb_width * 0.5 }
            } else { ui.ctx().data(|data| data.get_temp::<f32>(grab_id)).unwrap_or(thumb_width * 0.5) };
            *offset = ((pointer.x - track.left() - grab) / travel).clamp(0.0, 1.0) as f64 * maximum;
            ui.ctx().request_repaint();
        }
    }
    if response.drag_stopped() { ui.ctx().data_mut(|data| data.remove::<f32>(grab_id)); }
    ui.painter().rect_filled(track, 4.0, ui.visuals().extreme_bg_color);
    ui.painter().rect_filled(thumb_at(*offset), 4.0, ui.visuals().widgets.inactive.fg_stroke.color);
    response.on_hover_text(crate::localization::tr("横向浏览"))
}

pub(crate) fn paint_trim_waveform(ui:&mut egui::Ui,wave:&[Vec<f32>],position:f64,duration:f64,start:&mut f64,end:&mut f64,interval:bool,playing:bool,locks:[bool;2])->Option<f64> {
    wave_view(ui,wave,position,duration,playing,62.0,None,|ui,wave,position,span,origin|{
        let mut a=*start-origin;let mut b=*end-origin;
        let before=(a,b);
        let seek=paint_trim_waveform_local(ui,wave,position,span,&mut a,&mut b,interval,origin,locks);
        if a!=before.0{*start=(a+origin).clamp(0.0,duration);}
        if b!=before.1{*end=(b+origin).clamp(0.0,duration);}
        seek
    }).map(|(seek,origin)|seek+origin)
}

pub(crate) struct TimelineAudio<'a> {
    pub tracks:&'a [edit_audio::Choice],
    pub selected:&'a mut Option<edit_audio::Source>,
    pub wave:Option<&'a [Vec<f32>]>,
    pub error:Option<&'a str>,
}
pub(crate) struct TimelineSubtitles<'a> {
    pub tracks:&'a [edit_audio::Choice],
    pub selected:&'a mut Option<edit_audio::Source>,
}
fn preview_track_selector(ui:&mut egui::Ui,rect:egui::Rect,id:&str,tracks:&[edit_audio::Choice],selected:&mut Option<edit_audio::Source>,kind:&str,off:&str){
    use crate::localization::tr;
    let track=tracks.iter().find(|track|selected.as_ref()==Some(&track.source));
    let label=track.map_or_else(||tr(off).to_owned(),|track|crate::export_tracks::numbered_label(kind=="字幕",track.ordinal));
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect),|ui|{
        ui.set_max_width(rect.width());
        egui::ComboBox::from_id_salt(id).width(rect.width()).truncate().selected_text(label).show_ui(ui,|ui|{
            ui.set_width(280.0_f32.min((ui.ctx().content_rect().width()-24.0).max(1.0)));
            ui.style_mut().wrap_mode=Some(egui::TextWrapMode::Truncate);
            ui.selectable_value(selected,None,tr(off));
            for track in tracks {
                ui.add_enabled_ui(track.available,|ui|{
                    ui.selectable_value(selected,Some(track.source.clone()),&track.label).on_hover_text(&track.details);
                });
            }
        }).response.on_hover_text(track.map_or(tr(off),|track|track.details.as_str()));
    });
}
pub(crate) fn paint_video_edit_timeline(ui:&mut egui::Ui,position:f64,duration:f64,start:&mut f64,end:&mut f64,playing:bool,fps:f64,frames:Option<&[f64]>,locks:[bool;2],audio:TimelineAudio<'_>,subtitles:TimelineSubtitles<'_>)->Option<(f64,bool)> {
    use crate::localization::tr;
    if playing{ui.ctx().request_repaint_after(Duration::from_millis(16));}
    let frame_duration=frames.filter(|f|f.len()>1).map(|f|(f[f.len()-1]-f[0])/(f.len()-1) as f64).filter(|value|value.is_finite()&&*value>0.0).unwrap_or(1.0/fps.max(1.0));
    let gutter=96.0_f32;
    wave_view(ui,audio.wave.unwrap_or(&[]),position,duration,playing,gutter,Some((frame_duration, frames)),|ui,wave,position,span,origin|{
        let rect=ui.available_rect_before_wrap();
        let plot=egui::Rect::from_min_max(egui::pos2(rect.left()+gutter.min(rect.width()*0.3),rect.top()),rect.max);
        let x=|time:f64|plot.left()+((time-origin)/span) as f32*plot.width();
        let painter=ui.painter_at(plot);
        painter.rect_filled(plot,3.0,ui.visuals().extreme_bg_color);
        let range_padding=(plot.height()-40.0).max(0.0)*0.25;
        let range_top=plot.top()+20.0+range_padding;
        let range_bottom=plot.bottom()-20.0-range_padding;
        let in_range=|y:f32|y>=range_top && y<=range_bottom;
        let previous_audio=audio.selected.clone();
        let control_size=egui::vec2((plot.left()-rect.left()-4.0).max(1.0),20.0);
        let control=egui::Rect::from_min_size(egui::pos2(rect.left(),(range_top+range_bottom)*0.5-10.0),control_size);
        preview_track_selector(ui,control,"video_edit_audio_track",audio.tracks,audio.selected,"音轨","无音轨");
        let subtitle_control=egui::Rect::from_min_size(egui::pos2(rect.left(),plot.bottom()-20.0),control_size);
        preview_track_selector(ui,subtitle_control,"video_edit_subtitle_track",subtitles.tracks,subtitles.selected,"字幕","无字幕");
        ui.painter().text(egui::pos2(rect.left()+3.0,plot.top()+8.0),egui::Align2::LEFT_CENTER,"f",egui::FontId::proportional(11.0),ui.visuals().text_color());
        let desired=span/(plot.width()/110.0).max(1.0) as f64;
        let power=10.0_f64.powf(desired.max(0.000001).log10().floor());
        let step=[1.0,2.0,5.0,10.0].into_iter().map(|n|n*power).find(|n|*n>=desired).unwrap_or(power*10.0);
        let first=(origin/step).ceil()*step;
        for tick in 0..=((span/step).ceil() as usize+1).min(1000) {
            let time=first+tick as f64*step;
            if time>origin+span {break;}
            let px=x(time);
            painter.line_segment([egui::pos2(px,plot.top()),egui::pos2(px,plot.bottom())],egui::Stroke::new(1.0_f32,ui.visuals().widgets.noninteractive.bg_stroke.color));
            painter.text(egui::pos2(px+3.0,plot.bottom()-10.0),egui::Align2::LEFT_CENTER,self::time(time),egui::FontId::monospace(10.0),ui.visuals().text_color());
            if let Some(frames)=frames.filter(|frames|!frames.is_empty()){
                let index=frames.partition_point(|t|*t<=time).saturating_sub(1);
                painter.text(egui::pos2(px+3.0,plot.top()+8.0),egui::Align2::LEFT_CENTER,format!("{} f",index+1),egui::FontId::monospace(10.0),ui.visuals().weak_text_color());
            }
        }
        if let Some(frames)=frames {
            let a=frames.partition_point(|t|*t<origin);let b=frames.partition_point(|t|*t<=origin+span);
            if b-a<=(plot.width()/7.0).max(1.0) as usize {
                for frame in &frames[a..b] {let px=x(*frame);painter.line_segment([egui::pos2(px,plot.top()+14.0),egui::pos2(px,range_top)],egui::Stroke::new(1.0_f32,ui.visuals().weak_text_color()));}
            }
        }
        let response=ui.interact(plot,ui.id().with("video_edit_range"),egui::Sense::click_and_drag());
        let mut seek=None;
        let mut cursor_time=position+origin;
        let drag_id=ui.id().with("video_edit_drag_target");
        let cursor_id=ui.id().with("video_edit_drag_cursor");
        if ui.is_enabled(){
            if let Some(pointer)=response.interact_pointer_pos(){
                let raw_time=(origin+((pointer.x-plot.left())/plot.width()).clamp(0.0,1.0) as f64*span).clamp(0.0,duration);
                let mut time=raw_time;
                if let Some(frames)=frames.filter(|f|!f.is_empty()) {
                    if time<duration {time=frames[frames.partition_point(|t|*t<=time).saturating_sub(1)];}
                }
                if response.drag_started(){
                    let initial=pointer-response.drag_delta();
                    let target=if (initial.x-x(position+origin)).abs()<8.0||!in_range(initial.y){0}else if (initial.x-x(*start)).abs()<8.0{1}else if (initial.x-x(*end)).abs()<8.0{2}else if response.dragged_by(egui::PointerButton::Secondary){2}else{1};
                    ui.ctx().data_mut(|data|data.insert_temp(drag_id,target));
                }
                let clicked=response.clicked()||response.secondary_clicked();
                if clicked||response.dragged(){
                    let target=if response.dragged(){ui.ctx().data(|data|data.get_temp::<i32>(drag_id)).unwrap_or(0)}else if !in_range(pointer.y){0}else if response.secondary_clicked(){2}else{1};
                    match target {
                        1=>{if !locks[0]{*start=time.min(*end);}},2=>{if !locks[1]{*end=time.max(*start);}},_=>{
                            cursor_time=raw_time;
                            if response.dragged(){
                                ui.ctx().data_mut(|data|data.insert_temp(cursor_id,raw_time));
                                if !playing { seek = Some((raw_time, true)); }
                            }
                            else{seek=Some((raw_time, false));}
                        }
                    }
                }
            }
            if response.drag_stopped(){
                if ui.ctx().data(|data|data.get_temp::<i32>(drag_id))==Some(0){
                    let released = response.interact_pointer_pos().map(|pointer| {
                        (origin+((pointer.x-plot.left())/plot.width()).clamp(0.0,1.0) as f64*span).clamp(0.0,duration)
                    });
                    if let Some(time)=released.or_else(||ui.ctx().data(|data|data.get_temp::<f64>(cursor_id))){cursor_time=time;seek=Some((time,false));}
                }
                ui.ctx().data_mut(|data|{data.remove::<f64>(cursor_id);data.remove::<i32>(drag_id);});
            }
        }
        let removed=if ui.visuals().dark_mode{egui::Color32::from_rgb(48,56,68)}else{egui::Color32::from_rgb(239,242,247)};
        painter.rect_filled(egui::Rect::from_min_max(egui::pos2(plot.left(),range_top),egui::pos2(plot.right(),range_bottom)),2.0,removed);
        let track=egui::Rect::from_min_max(egui::pos2(x(*start).clamp(plot.left(),plot.right()),range_top),egui::pos2(x(*end).clamp(plot.left(),plot.right()),range_bottom));
        if track.is_positive(){painter.rect_filled(track,2.0,ui.visuals().selection.bg_fill);}
        if let Some(peaks)=wave.first().filter(|peaks|!peaks.is_empty() && audio.selected.is_some() && *audio.selected==previous_audio) {
            let center=(range_top+range_bottom)*0.5;
            let height=((range_bottom-range_top)*0.5-1.0).max(1.0);
            let color=if ui.visuals().dark_mode{egui::Color32::from_rgb(40,190,255)}else{egui::Color32::from_rgb(0,105,180)};
            let wave_painter=painter.with_clip_rect(egui::Rect::from_min_max(egui::pos2(plot.left(),range_top),egui::pos2(plot.right(),range_bottom)));
            for column in 0..peaks.len() {
                let peak=wave.iter().filter_map(|channel|channel.get(column)).copied().fold(0.0_f32,f32::max);
                if peak<=0.0 {continue;}
                let px=plot.left()+(column as f32+0.5)/peaks.len() as f32*plot.width();
                let amplitude=(peak.clamp(0.0,1.0)*height).max(0.5);
                wave_painter.line_segment([egui::pos2(px,center-amplitude),egui::pos2(px,center+amplitude)],egui::Stroke::new(1.0/ui.ctx().pixels_per_point(),color));
            }
        } else if !audio.tracks.is_empty() && audio.selected.is_some() {
            let label=audio.error.map_or(tr("正在生成波形…"),|_|tr("音轨解码失败"));
            painter.text(egui::pos2(plot.center().x,(range_top+range_bottom)*0.5),egui::Align2::CENTER_CENTER,label,egui::FontId::proportional(12.0),ui.visuals().weak_text_color());
        }
        for boundary in [*start,*end] {
            let px=x(boundary);
            painter.line_segment([egui::pos2(px,plot.top()),egui::pos2(px,plot.bottom())],egui::Stroke::new(2.0_f32,egui::Color32::LIGHT_GREEN));
        }
        let cursor=x(cursor_time);
        painter.line_segment([egui::pos2(cursor,plot.top()),egui::pos2(cursor,plot.bottom())],egui::Stroke::new(2.0_f32,egui::Color32::from_rgb(255,175,40)));
        painter.add(egui::Shape::convex_polygon(vec![
            egui::pos2(cursor-5.0,plot.top()),egui::pos2(cursor+5.0,plot.top()),egui::pos2(cursor,plot.top()+7.0),
        ],egui::Color32::from_rgb(255,175,40),egui::Stroke::NONE));
        paint_boundary_times(ui, plot, [(x(*start), *start), (x(*end), *end)], (range_top + range_bottom) * 0.5);
        if let Some(error)=audio.error {response.clone().on_hover_text(error);}
        response.on_hover_text(format!("{}\n{}", tr("滚轮缩放，底部横向浏览；刻度区跳转，选区左键设起点、右键设终点，拖动边界调整。"),
            tr("暂停时，左右方向键前后逐帧；缩放后，Ctrl+左右方向键每次平移 5 帧。")));
        seek
    }).map(|(seek,_)|seek)
}

fn paint_boundary_times(ui: &egui::Ui, plot: egui::Rect, boundaries: [(f32, f64); 2], center_y: f32) {
    let painter = ui.painter_at(plot);
    let font = egui::FontId::monospace(11.0);
    let color = ui.visuals().text_color();
    let left_label = painter.layout_no_wrap(time(boundaries[0].1), font.clone(), color);
    let right_label = painter.layout_no_wrap(time(boundaries[1].1), font, color);
    let left_width = left_label.size().x + 8.0;
    let right_width = right_label.size().x + 8.0;
    let gap = 4.0;
    if plot.width() >= left_width + right_width + 3.0 * gap {
        let left_limit = plot.left() + gap;
        let right_limit = plot.right() - gap - right_width;
        let left = (boundaries[0].0 - gap - left_width).clamp(left_limit, right_limit - left_width - gap);
        let right = (boundaries[1].0 + gap).clamp(left + left_width + gap, right_limit);
        for (label, left) in [(left_label, left), (right_label, right)] {
            let size = label.size();
            let bounds = egui::Rect::from_min_size(egui::pos2(left, center_y - (size.y + 2.0) * 0.5), size + egui::vec2(8.0, 2.0));
        painter.rect_filled(bounds, 2.0, ui.visuals().window_fill);
        painter.galley(bounds.min + egui::vec2(4.0, 1.0), label, color);
        }
    }
}

fn paint_trim_waveform_local(ui:&mut egui::Ui,wave:&[Vec<f32>],position:f64,duration:f64,start:&mut f64,end:&mut f64,interval:bool,origin:f64,locks:[bool;2])->Option<f64> {
    let rect=ui.available_rect_before_wrap();
    let left=rect.left()+62.0_f32.min(rect.width()*0.3);
    let width=(rect.right()-left).max(1.0);
    let bottom=(rect.bottom()-26.0).max(rect.top());
    let center=(rect.top()+bottom)*0.5;
    let background=ui.interact(egui::Rect::from_min_max(egui::pos2(left,rect.top()),egui::pos2(rect.right(),bottom)),ui.make_persistent_id("trim_range_click"),egui::Sense::click());
    let mut boundary_active=false;
    if duration>0.0 {
        for first in [true,false] {
            if locks[if first {0}else{1}] {continue;}
            let time=if first {*start}else{*end};
            if time<0.0||time>duration {continue;}
            let x=left+width*(time/duration) as f32;
            let hit=egui::Rect::from_min_max(egui::pos2(x-10.0,rect.top()),egui::pos2(x+10.0,bottom));
            let response=ui.interact(hit,ui.make_persistent_id(("trim_boundary",first)),egui::Sense::click_and_drag()).on_hover_text(crate::localization::tr(if interval {if first {"区间起点"}else{"区间终点"}}else if first {"保留起点"}else{"保留终点"})).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
            boundary_active|=ui.input(|input|input.pointer.hover_pos().is_some_and(|pos|hit.contains(pos)));
            boundary_active|=response.hovered() || response.is_pointer_button_down_on() || response.dragged() || response.drag_stopped();
            if response.dragged() || response.clicked() {
                if let Some(pointer)=response.interact_pointer_pos() {
                    let time=((pointer.x-left)/width).clamp(0.0,1.0) as f64*duration;
                    let gap=0.001_f64.min(duration);
                    if first {*start=if interval{time}else{time.clamp(0.0,(*end-gap).max(0.0))};}
                    else {*end=if interval{time}else{time.clamp((*start+gap).min(duration),duration)};}
                }
            }
        }
    }
    if duration>0.0 && !boundary_active {
        if let Some(pointer)=background.interact_pointer_pos() {
            let time=((pointer.x-left)/width).clamp(0.0,1.0) as f64*duration;
            let gap=0.001_f64.min(duration);
            let playhead=left+width*(position/duration) as f32;
            if !locks[0] && background.clicked_by(egui::PointerButton::Primary) && !(playhead-14.0..=playhead+30.0).contains(&pointer.x) {*start=if interval{time}else{time.clamp(0.0,(*end-gap).max(0.0))};}
            if !locks[1] && background.clicked_by(egui::PointerButton::Secondary) {*end=if interval{time}else{time.clamp((*start+gap).min(duration),duration)};}
        }
    }
    let ruler = ui.interact(
        egui::Rect::from_min_max(egui::pos2(left, bottom + 5.0), rect.max),
        ui.make_persistent_id("trim_ruler_seek"),
        egui::Sense::click(),
    ).on_hover_cursor(egui::CursorIcon::PointingHand);
    let ruler_seek = if duration > 0.0 && ruler.clicked_by(egui::PointerButton::Primary) {
        ruler.interact_pointer_pos().map(|pointer|
            ((pointer.x-left)/width).clamp(0.0,1.0) as f64 * duration)
    } else { None };
    let seek=paint_waveform_interactive(ui,wave,ruler_seek.unwrap_or(position),duration,!boundary_active,false,origin);
    if duration>0.0 {
        let x1=left+width*(*start/duration) as f32;
        let x2=left+width*(*end/duration) as f32;
        let painter=ui.painter_at(egui::Rect::from_min_max(egui::pos2(left,rect.top()),rect.max));
        let masks=if interval{vec![(x1.min(x2),x1.max(x2))]}else{vec![(left,x1),(x2,rect.right())]};
        for (a,b) in masks {
            if b>a {painter.rect_filled(egui::Rect::from_min_max(egui::pos2(a,rect.top()),egui::pos2(b,bottom)),0.0,egui::Color32::from_black_alpha(77));}
        }
        let color=egui::Color32::from_rgb(45,255,95);
        for x in [x1,x2] {
            painter.line_segment([egui::pos2(x,rect.top()),egui::pos2(x,bottom+5.0)],egui::Stroke::new(1.5_f32,color));
        }
        let plot = egui::Rect::from_min_max(egui::pos2(left, rect.top()), egui::pos2(rect.right(), bottom));
        paint_boundary_times(ui, plot, [(x1 - 6.0, *start + origin), (x2 + 6.0, *end + origin)], center);
    }
    ruler_seek.or_else(||seek.map(|seek|seek.position))
}

struct WaveSeek {position:f64,started:bool,finished:bool}
fn paint_waveform(ui:&mut egui::Ui,wave:&[Vec<f32>],position:f64,duration:f64,playing:bool)->Option<WaveSeek> {
    wave_view(ui,wave,position,duration,playing,62.0,None,|ui,wave,position,span,origin|paint_waveform_interactive(ui,wave,position,span,true,true,origin)).map(|(mut seek,origin)|{seek.position+=origin;seek})
}
fn paint_waveform_interactive(ui:&mut egui::Ui,wave:&[Vec<f32>],mut position:f64,duration:f64,allow_seek:bool,allow_background:bool,origin:f64)->Option<WaveSeek> {
    let height=ui.available_height().max(1.0);
    let (rect,response)=ui.allocate_exact_size(egui::vec2(ui.available_width(),height),egui::Sense::hover());
    // Anchor this explanation inside the waveform rather than below it,
    // where the transport controls sit. Preserve the normal hover delay.
    let mut tooltip = response;
    tooltip.rect = egui::Rect::from_min_size(rect.left_top() + egui::vec2(8.0, 8.0), egui::Vec2::ZERO);
    tooltip.on_hover_text(crate::localization::tr("dBFS 为源音频近似峰值，不受播放音量影响"));
    let painter=ui.painter_at(rect);painter.rect_filled(rect,4.0,ui.visuals().extreme_bg_color);
    let plot_left=rect.left()+62.0_f32.min(rect.width()*0.3);let plot_width=(rect.right()-plot_left).max(1.0);
    let wave_height=(height-26.0).max(1.0);
    let mut gesture=None;
    if duration>0.0 && allow_seek {
        let x=plot_left+(position/duration) as f32*plot_width;
        let handle_rect=egui::Rect::from_min_max(egui::pos2(x-14.0,rect.top()),egui::pos2(x+30.0,rect.top()+wave_height+5.0)).intersect(egui::Rect::from_min_max(egui::pos2(plot_left,rect.top()),rect.max));
        let handle=ui.interact(handle_rect,ui.make_persistent_id("waveform_playhead"),egui::Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
        // Disjoint hit regions: a press on the playhead cannot also become a
        // background seek, even when the drag leaves the handle's original area.
        for (side,left,right) in [(0,plot_left,handle_rect.left().clamp(plot_left,rect.right())),(1,handle_rect.right().clamp(plot_left,rect.right()),rect.right())] {
            if !allow_background {continue;}
            if right<=left{continue;}
            let area=egui::Rect::from_min_max(egui::pos2(left,rect.top()),egui::pos2(right,rect.bottom()));
            let click=ui.interact(area,ui.make_persistent_id(("waveform_seek_area",side)),egui::Sense::click());
            if allow_background && !handle.is_pointer_button_down_on() && !handle.dragged() && !handle.drag_stopped() && !handle.clicked() && click.clicked_by(egui::PointerButton::Primary) {
                if let Some(pointer)=click.interact_pointer_pos(){position=((pointer.x-plot_left)/plot_width).clamp(0.0,1.0) as f64*duration;gesture=Some(WaveSeek {position,started:true,finished:true});}
            }
        }
        if handle.drag_started() || handle.dragged() || handle.drag_stopped() || handle.clicked() {
            if let Some(pointer)=handle.interact_pointer_pos() {
                position=((pointer.x-plot_left)/plot_width).clamp(0.0,1.0) as f64*duration;
                gesture=Some(WaveSeek {position,started:handle.drag_started() || handle.clicked(),finished:handle.drag_stopped() || handle.clicked()});
            }
        }
    }
    for (channel,peaks) in wave.iter().enumerate() {
        let row_height=wave_height/wave.len() as f32;let top=rect.top()+row_height*channel as f32;let center=top+row_height*0.5;let full_height=row_height*0.4;
        let grid=ui.visuals().widgets.noninteractive.bg_stroke.color;
        painter.line_segment([egui::pos2(plot_left,center),egui::pos2(rect.right(),center)],egui::Stroke::new(1.0_f32,grid));
        // The waveform remains linear in amplitude: dB ticks are placed at
        // 10^(dB/20), rather than spacing dB values evenly on a linear plot.
        for db in [0.0_f32,-6.0,-12.0] {
            if db== -12.0 && row_height<120.0 {continue;}
            let offset=10.0_f32.powf(db/20.0)*full_height;
            for sign in [-1.0_f32,1.0] {
                let y=center+sign*offset;
                painter.line_segment([egui::pos2(plot_left,y),egui::pos2(rect.right(),y)],egui::Stroke::new(0.5_f32,grid));
                if row_height>=70.0 {painter.text(egui::pos2(plot_left-5.0,y),egui::Align2::RIGHT_CENTER,format!("{db:.0} dB"),egui::FontId::proportional(10.0),ui.visuals().weak_text_color());}
            }
        }
        if row_height>=100.0 {painter.text(egui::pos2(plot_left-5.0,center),egui::Align2::RIGHT_CENTER,"−∞",egui::FontId::proportional(10.0),ui.visuals().weak_text_color());}
        // A shared-edge triangle mesh avoids antialiased line fringes between columns.
        // Use physical pixel boundaries so fractional DPI does not introduce periodic gaps.
        let mut mesh=egui::Mesh::default();
        let scale=ui.ctx().pixels_per_point();
        for (index,peak) in peaks.iter().enumerate(){
            let left=wave_column_edge(plot_left,plot_width,index,peaks.len(),scale);
            let right=wave_column_edge(plot_left,plot_width,index+1,peaks.len(),scale);
            let amplitude=peak.clamp(0.0,1.0)*full_height;
            mesh.add_colored_rect(egui::Rect::from_min_max(egui::pos2(left,center-amplitude),egui::pos2(right,center+amplitude)),egui::Color32::from_rgb(45,125,250));
        }
        painter.add(egui::Shape::mesh(mesh));
        let channel_label=if wave.len()==1{"Mono"}else if channel==0{"L"}else{"R"};
        painter.text(egui::pos2(plot_left+8.0,top+3.0),egui::Align2::LEFT_TOP,channel_label,egui::FontId::proportional(12.0),ui.visuals().text_color());
    }
    // Disabling playhead input while a trim boundary is dragged must not hide
    // the ruler, grid or current playback cursor.
    if duration>0.0 {
        let ruler_top=rect.top()+wave_height;
        let color=ui.visuals().weak_text_color();
        painter.line_segment([egui::pos2(plot_left,ruler_top),egui::pos2(rect.right(),ruler_top)],egui::Stroke::new(1.0_f32,color));
        // Choose readable 1/2/5 intervals according to the available width.
        let target=duration/(plot_width as f64/90.0).max(1.0);
        let magnitude=10.0_f64.powf(target.log10().floor());
        let ratio=target/magnitude;
        let step=magnitude*if ratio<=1.0{1.0}else if ratio<=2.0{2.0}else if ratio<=5.0{5.0}else{10.0};
        let count=(duration/step).floor() as usize;
        for tick in 0..=count.min(100) {
            let seconds=tick as f64*step;let x=plot_left+(seconds/duration) as f32*plot_width;
            painter.line_segment([egui::pos2(x,rect.top()),egui::pos2(x,ruler_top)],egui::Stroke::new(0.5_f32,ui.visuals().widgets.noninteractive.bg_stroke.color));
            painter.line_segment([egui::pos2(x,ruler_top),egui::pos2(x,ruler_top+5.0)],egui::Stroke::new(1.0_f32,color));
            if tick==0 || rect.right()-x>75.0 {
                painter.text(egui::pos2(x,ruler_top+8.0),if tick==0{egui::Align2::LEFT_TOP}else{egui::Align2::CENTER_TOP},ruler_time(seconds+origin,step),egui::FontId::proportional(11.0),color);
            }
            for minor in 1..5 {let t=seconds+step*minor as f64/5.0;if t>=duration{break;}let x=plot_left+(t/duration) as f32*plot_width;
                painter.line_segment([egui::pos2(x,ruler_top),egui::pos2(x,ruler_top+3.0)],egui::Stroke::new(0.5_f32,color));}
        }
        if plot_width>=150.0 {painter.text(egui::pos2(rect.right(),ruler_top+8.0),egui::Align2::RIGHT_TOP,ruler_time(duration+origin,step),egui::FontId::proportional(11.0),color);}
        let painter=ui.painter_at(egui::Rect::from_min_max(egui::pos2(plot_left,rect.top()),rect.max));
        let x=plot_left+(position/duration) as f32*plot_width;
        let center_y=rect.top()+wave_height*0.5;
        let handle=egui::Rect::from_center_size(egui::pos2(x+2.0,center_y),egui::vec2(25.6,25.6));
        let stroke=egui::Stroke::new(1.5_f32,egui::Color32::from_rgb(255,175,40));
        // Match the triangle edges where the vertical cursor intersects the
        // triangle, rather than its rectangular bounds. Allow for stroke thickness.
        let triangle_left=handle.left()+handle.width()*2.0/24.0;
        let triangle_right=handle.left()+handle.width()*22.0/24.0;
        let fraction=((x-triangle_left)/(triangle_right-triangle_left)).clamp(0.0,1.0);
        let half_height=handle.height()*10.0/24.0*(1.0-fraction);
        let gap=2.0+stroke.width*0.5;
        let upper=center_y-half_height-gap;let lower=center_y+half_height+gap;
        if upper>rect.top(){paint_smooth_cursor(&painter,x,rect.top(),upper,stroke);}
        if lower<ruler_top+5.0{paint_smooth_cursor(&painter,x,lower,ruler_top+5.0,stroke);}
        let triangle_top=handle.top()+handle.height()*2.0/24.0;
        let triangle_bottom=handle.top()+handle.height()*22.0/24.0;
        painter.add(egui::Shape::convex_polygon(vec![egui::pos2(triangle_left,triangle_top),egui::pos2(triangle_left,triangle_bottom),egui::pos2(triangle_right,center_y)],stroke.color,egui::Stroke::NONE));
    }
    gesture
}

fn wave_column_edge(left:f32,width:f32,index:usize,count:usize,scale:f32)->f32 {
    ((left+width*index as f32/count.max(1) as f32)*scale).round()/scale
}

fn paint_smooth_cursor(painter:&egui::Painter,x:f32,top:f32,bottom:f32,stroke:egui::Stroke) {
    let half=stroke.width*0.5;
    // A filled polygon retains fractional positions; thin line primitives may
    // snap to physical pixels, making continuous motion look stepped.
    painter.add(egui::Shape::convex_polygon(vec![egui::pos2(x-half,top),egui::pos2(x-half,bottom),egui::pos2(x+half,bottom),egui::pos2(x+half,top)],stroke.color,egui::Stroke::NONE));
}
fn ruler_time(seconds:f64,step:f64)->String {
    let full=time(seconds);
    let clock=if seconds>=3600.0{&full[..8]}else{&full[3..8]};
    if step<1.0 {format!("{clock}.{}",&full[9..12])}else{clock.to_owned()}
}
fn cycled_source(selected:usize,sources:&[(usize,String)],direction:i32)->Option<usize>{
    if sources.len()<=1 || direction==0{return None;}
    let current=sources.iter().position(|(index,_)|*index==selected).unwrap_or(0);
    let next=if direction<0{if current==0{sources.len()-1}else{current-1}}else{(current+1)%sources.len()};
    Some(sources[next].0)
}
fn display_size(pixels:egui::Vec2,aspect:u8)->egui::Vec2 {
    match aspect {1=>egui::vec2(pixels.y*16.0/9.0,pixels.y),2=>egui::vec2(pixels.y*4.0/3.0,pixels.y),_=>pixels}
}
fn fit_scale(native:egui::Vec2,available:egui::Vec2)->f32 {(available.x/native.x).min(available.y/native.y)}
#[cfg(test)]
mod tests {
    #[test]
    fn episode_placeholder_keeps_canvas_and_sidebar_during_probe_error_and_resolution(){
        let ctx=egui::Context::default();let path=Path::new("placeholder-layout.m3u8");
        let mut preview=Preview::for_playlist(0.0,false);preview.network_tab=true;preview.episode_controls=true;preview.sidebar_width=218.0;
        preview.info=Some(subtitle_test_info());preview.frame_times=Some(Arc::new(vec![0.0]));
        preview.texture=Some(ctx.load_texture("layout-frame",egui::ColorImage::filled([2,2],egui::Color32::BLACK),Default::default()));
        let draw=|preview:&mut Preview|{let _=crate::egui_compat::run_headless(&ctx, egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(900.0,650.0))),..Default::default()},|ctx|{
            crate::egui_compat::CentralPanel::default().show(ctx,|ui|preview.show(ui,path));
        });(preview.canvas_rect.unwrap(),preview.sidebar_rect.unwrap())};
        let expected=draw(&mut preview);
        preview.info=None;preview.texture=None;preview.error=Some("unavailable".into());
        assert_eq!(draw(&mut preview),expected);
        preview.error=None;let (_tx,rx)=mpsc::channel();preview.probe=Some(rx);
        assert_eq!(draw(&mut preview),expected);
        preview.unresolved=true;preview.probe=None;preview.network_refresh_pending=true;
        assert_eq!(draw(&mut preview),expected);
        preview.network_refresh_pending=false;preview.error=Some("resolution failed".into());
        assert_eq!(draw(&mut preview),expected);
    }
    #[test]
    fn episode_placeholder_detection_does_not_reject_real_video_or_audio(){
        let mut info=subtitle_test_info();assert!(!placeholder_video(&info));
        info.video=Some([1,1]);info.video_codec="png".into();assert!(placeholder_video(&info));
        info.audio=true;assert!(!placeholder_video(&info));
        info.audio=false;info.video=Some([1920,1080]);assert!(!placeholder_video(&info));
    }
    fn subtitle_test_info()->Info {Info{subtitle_cache_identity:None,network_video:None,network_audio:None,variants:Default::default(),stream_title:None,audio_tags:Vec::new(),video_details:Vec::new(),reported_fps:Some(25.0),subtitles:Vec::new(),gif:None,ffmpeg:PathBuf::new(),ffprobe:PathBuf::new(),duration:1203.28,start_time:0.0,video:Some([16,9]),audio:false,channels:0,sample_rate:0,bits:0,source_channels:0,file_size:0,fps:25.0,audio_tracks:Vec::new(),video_codec:"h264".into(),pixel_format:"yuv420p".into(),container:String::new(),bit_rate:0,subtitle_count:0,sample_aspect:String::new(),video_bits:None,dynamic_range:String::new(),color_transfer:String::new()}}
    #[test]
    fn toggling_regular_subtitles_keeps_media_control_clock_and_position(){
        let ctx=egui::Context::default();let mut preview=Preview::default();preview.info=Some(subtitle_test_info());preview.position=123.45;
        let control=frame_control();let (_frames,frames)=mpsc::channel();let (_errors,errors)=mpsc::channel();
        preview.playback=Some(Playback{notice:Mutex::new(Default::default()),control:control.clone(),frames,errors,done:Arc::new(AtomicBool::new(false))});
        for enabled in [true,false,true] {
            if enabled {preview.subtitles.editor_render(crate::subtitle_player::Render::draft("[Script Info]\nScriptType: v4.00+\n").unwrap());}
            else {preview.subtitles=Default::default();}
            preview.refresh_subtitles(&ctx,Path::new("missing-subtitle-switch-test.mp4"));
            assert!(Arc::ptr_eq(&preview.playback.as_ref().unwrap().control,&control));
            assert!(!control.stop.load(Ordering::Relaxed));assert!(!control.paused.load(Ordering::Relaxed));
            assert_eq!(preview.position,123.45);assert!(preview.burned_subtitle().is_none());
        }
    }
    #[test]
    fn error_badge_stays_single_line_in_a_narrow_overlay(){
        let ctx=egui::Context::default();let mut preview=Preview::default();preview.error=Some("test error".into());
        let mut found=false;
        for _ in 0..3 {
            let output=crate::egui_compat::run_headless(&ctx, egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(400.0,300.0))),..Default::default()},|ctx|{
                egui::Area::new(egui::Id::new("narrow-error-test")).fixed_pos(egui::pos2(8.0,8.0)).default_size(egui::vec2(1.0,1.0)).show(ctx,|ui|{
                    ui.set_max_width(1.0);preview.error_controls(ui,Path::new("narrow-error-test"));
                });
            });
            for shape in output.shapes.clone() {if let egui::epaint::Shape::Text(text)=shape.shape {
                if text.galley.text()==crate::localization::tr("发生错误") {found=true;assert_eq!(text.galley.rows.len(),1);}
            }}
        }
        assert!(found);
    }
    #[test]
    fn error_details_are_collapsed_and_disappear_with_the_error(){
        let ctx=egui::Context::default();let path=Path::new("error-popup-test.m3u8");let mut preview=Preview::default();
        preview.error=Some("specific-error-marker".into());
        let draw=|preview:&mut Preview|crate::egui_compat::run_headless(&ctx, egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(800.0,600.0))),..Default::default()},|ctx|{crate::egui_compat::CentralPanel::default().show(ctx,|ui|preview.error_controls(ui,path));});
        let output=draw(&mut preview);
        let text=|output:&egui::FullOutput|output.shapes.iter().filter_map(|shape|if let egui::epaint::Shape::Text(text)=&shape.shape{Some(text.galley.text().to_owned())}else{None}).collect::<Vec<_>>().join("\n");
        assert!(text(&output).contains(crate::localization::tr("发生错误")));assert!(!text(&output).contains("specific-error-marker"));
        let popup=egui::Id::new(("playback_error_details",egui::ViewportId::ROOT,path));egui::Popup::open_id(&ctx, popup);
        let _=draw(&mut preview);let output=draw(&mut preview);assert!(text(&output).contains("specific-error-marker"));
        preview.error=None;let output=draw(&mut preview);assert!(!egui::Popup::is_id_open(&ctx, popup));assert!(!text(&output).contains(crate::localization::tr("发生错误")));
    }
    #[test]
    fn error_details_keep_natural_spacing_under_justified_parent(){
        let ctx=egui::Context::default();let path=Path::new("error-spacing-test.m3u8");let mut preview=Preview::default();
        let error=format!("https://example.invalid/{}.mp4: Server returned 404 Not Found","signed-video-id-".repeat(12));
        preview.error=Some(error.clone());
        let popup=egui::Id::new(("playback_error_details",egui::ViewportId::ROOT,path));
        egui::Popup::open_id(&ctx, popup);
        let mut found=false;
        for _ in 0..3 {
            let output=crate::egui_compat::run_headless(&ctx, egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(800.0,600.0))),..Default::default()},|ctx|{
                crate::egui_compat::CentralPanel::default().show(ctx,|ui|{
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min).with_cross_justify(true),|ui|preview.error_controls(ui,path));
                });
            });
            for shape in output.shapes.clone() {
                if let egui::epaint::Shape::Text(text)=shape.shape {
                    if text.galley.text()==error {
                        found=true;
                        assert_eq!(text.galley.job.halign,egui::Align::Min);
                        assert!(!text.galley.job.justify);
                        assert!(text.galley.rows.len()>1);
                        assert!(text.galley.size().x<=640.0);
                    }
                }
            }
        }
        assert!(found,"The expanded popup must render the full error text");
    }
    #[test]
    fn unresolved_episode_keeps_error_and_controls_without_launching_a_probe(){
        let ctx=egui::Context::default();let mut previous=Preview::default();previous.volume=0.2;previous.playback_speed=1.5;
        let mut preview=Preview::for_unresolved_episode(Some(&previous));preview.set_unresolved_error(Some("play address failed".into()));
        let output=crate::egui_compat::run_headless(&ctx, egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(800.0,600.0))),..Default::default()},|ctx|{crate::egui_compat::CentralPanel::default().show(ctx,|ui|preview.show(ui,Path::new("pending.player")));});
        assert!(preview.probe.is_none());assert!(preview.playback.is_none());assert!(preview.canvas_rect.is_some());assert!(preview.playlist_failed());assert_eq!(preview.volume,0.2);
        assert!(output.shapes.iter().any(|shape|matches!(&shape.shape,egui::epaint::Shape::Text(text) if text.galley.text().contains("1.5x"))));
    }
    #[test]
    fn episode_timeline_commits_only_on_release_and_preserves_the_frame() {
        let ctx=egui::Context::default();
        let mut preview=Preview::for_playlist(19.0,false);
        preview.network_tab=true;
        preview.set_playlist_network(Path::new("retry.m3u8"));
        preview.enable_episode_controls(true);
        preview.set_episode_resolution(true,false,false,Some(EpisodeRetry::Seek(19.0)));
        let mut info=subtitle_test_info();
        info.duration=240.0;
        preview.info=Some(info);
        preview.error=Some("expired".into());
        let frame=ctx.load_texture("last-good-frame",egui::ColorImage::filled([2,2],egui::Color32::BLACK),Default::default());
        preview.texture=Some(frame.clone());
        let draw=|preview:&mut Preview,events| {
            let input=egui::RawInput {
                screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(940.0,600.0))),
                focused:true,events,..Default::default()
            };
            crate::egui_compat::run_headless(&ctx,input,|ctx|{
                crate::egui_compat::CentralPanel::default().show(ctx,|ui|preview.show(ui,Path::new("retry.m3u8")));
            })
        };
        let output=draw(&mut preview,vec![]);
        let bar=output.shapes.iter().find(|shape|matches!(&shape.shape,egui::epaint::Shape::Text(text)
            if text.galley.text().contains("04:00.000"))).expect("timeline").clip_rect;
        let press=|pos,pressed|egui::Event::PointerButton {
            pos,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE,
        };
        let start=bar.center();
        let end=start+egui::vec2(bar.width()*0.25,0.0);
        draw(&mut preview,vec![egui::Event::PointerMoved(start),press(start,true)]);
        draw(&mut preview,vec![egui::Event::PointerMoved(end)]);
        assert!(preview.episode_scrubbing());
        assert_eq!(preview.take_episode_retry(),None);
        draw(&mut preview,vec![press(end,false)]);
        assert!(!preview.episode_scrubbing());
        assert!(matches!(preview.take_episode_retry(),Some(EpisodeRetry::Seek(t)) if (t-180.0).abs()<0.1));
        assert_eq!(preview.position,19.0);
        assert_eq!(preview.texture.as_ref().unwrap().id(),frame.id());
        assert!(preview.playback.is_none());
    }
    #[test]
    fn episode_seek_survives_unknown_duration_and_a_failed_reprobe() {
        let ctx=egui::Context::default();
        let mut preview=Preview::for_unresolved_episode(None);
        preview.episode.drag_fraction=Some(0.375);
        preview.finish_episode_seek(&ctx,0.0);
        assert_eq!(preview.take_episode_retry(),Some(EpisodeRetry::Fraction(0.375)));
        preview.prepare_episode_fraction(0.375);
        let mut retry=Preview::for_network(None,false,Some(&preview));
        retry.apply_probe_position(200.0);
        assert_eq!(retry.position,75.0);
        assert!(retry.episode.initial_fraction.is_none());
        let mut live=Preview::for_network(None,false,Some(&preview));
        live.apply_probe_position(0.0);
        assert_eq!(live.position,0.0);
        let changed=Preview::for_network_episode(None,false,Some(&preview));
        assert!(changed.episode.initial_fraction.is_none());
    }
    #[test]
    fn resolution_error_with_old_media_retries_and_reprobe_accepts_a_new_seek() {
        let ctx=egui::Context::default();
        let mut preview=Preview::for_playlist(25.0,false);
        preview.enable_episode_controls(true);
        preview.info=Some(subtitle_test_info());
        preview.set_episode_resolution(false,true,false,None);
        preview.set_unresolved_error(Some("lookup failed".into()));
        assert_eq!(preview.playback_error().map(String::as_str),Some("lookup failed"));
        preview.play(&ctx,Path::new("expired.m3u8"));
        assert_eq!(preview.take_episode_retry(),Some(EpisodeRetry::Resume));
        assert!(preview.playback.is_none());
        preview.set_episode_resolution(false,false,false,None);
        preview.set_unresolved_error(None);
        let (_tx,rx)=mpsc::channel();
        preview.probe=Some(rx);
        preview.finish_episode_seek(&ctx,1203.28);
        assert!(preview.position>1203.0 && preview.position<1203.28);
        assert!(preview.autoplay_pending && preview.probe.is_some());
        assert_eq!(preview.take_episode_retry(),None);
    }
    #[test]
    fn same_episode_reprobe_keeps_frame_and_transport_but_new_episode_starts_empty(){
        let ctx=egui::Context::default();let mut previous=Preview::default();
        previous.info=Some(subtitle_test_info());
        previous.position=728.704;previous.texture=Some(ctx.load_texture("previous-frame",egui::ColorImage::filled([2,2],egui::Color32::BLACK),Default::default()));
        previous.enable_episode_controls(true);
        previous.scale_mode="free".into();previous.zoom=Some(1.75);previous.pan=egui::vec2(8.0,13.0);
        previous.prepare_network_resume(728.704,true);
        let input=NetworkInput::new(PathBuf::from("https://example.invalid/fresh.m3u8"));
        let mut refreshed=Preview::for_network(Some((input.clone(),None)),false,Some(&previous));
        refreshed.enable_episode_controls(true);
        assert_eq!(refreshed.zoom,previous.zoom);assert_eq!(refreshed.pan,previous.pan);
        assert!(refreshed.playback_starting());assert!(refreshed.refreshing_info);assert_eq!(refreshed.texture.as_ref().unwrap().id(),previous.texture.as_ref().unwrap().id());
        assert_eq!(refreshed.info.as_ref().unwrap().network_video.as_ref().unwrap().path,input.path);
        let (_tx,rx)=mpsc::channel();refreshed.probe=Some(rx);refreshed.refreshing_info=false;
        let output=crate::egui_compat::run_headless(&ctx, egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(800.0,600.0))),..Default::default()},|ctx|{crate::egui_compat::CentralPanel::default().show(ctx,|ui|refreshed.show(ui,&input.path));});
        assert!(refreshed.canvas_rect.is_some());assert!(refreshed.texture.is_some());assert!(refreshed.probe.is_some());assert!(refreshed.playback.is_none());
        assert!(output.shapes.iter().any(|shape|matches!(&shape.shape,egui::epaint::Shape::Text(text) if text.galley.text().contains("12:08"))));
        let changed=Preview::for_network_episode(Some((input,None)),false,Some(&previous));
        assert!(changed.info.is_none());assert!(changed.texture.is_none());assert!(!changed.refreshing_info);assert_eq!(changed.position,0.0);
    }
    #[test]
    fn failed_episode_play_and_long_tab_resume_request_fresh_url_without_resetting_state(){
        let ctx=egui::Context::default();let mut preview=Preview::default();
        preview.enable_episode_controls(true);preview.position=762.645;preview.playback_speed=1.75;preview.volume=0.2;
        preview.error=Some("Invalid data found when processing input".into());
        preview.play(&ctx,Path::new("expired.m3u8"));
        assert_eq!(preview.take_episode_retry(),Some(EpisodeRetry::Resume));assert_eq!(preview.position,762.645);assert!(preview.error.is_some());
        preview.inactive=Some((Instant::now()-Duration::from_secs(61),true,false));
        preview.resume_tab(&ctx,Path::new("expired.m3u8"));
        assert_eq!(preview.take_episode_retry(),Some(EpisodeRetry::Resume));assert_eq!(preview.position,762.645);assert_eq!(preview.playback_speed,1.75);assert_eq!(preview.volume,0.2);
        assert!(!preview.autoplay_pending);assert!(preview.error.is_none());
    }
    #[test]
    fn queued_audio_follows_volume_mute_and_restore_during_same_track() {
        let volume = Arc::new(AtomicU32::new(1.0f32.to_bits()));
        let mut audio = ProgressAudio {
            volume: volume.clone(),
            peaks: Arc::new([AtomicU32::new(0), AtomicU32::new(0)]),
            channel: 0,
            source: rodio::buffer::SamplesBuffer::new(2, 48000, vec![12000i16,-12000,12000,-12000,12000,-12000]),
            samples: Default::default(),
        };
        assert_eq!(audio.next(), Some(12000));
        volume.store(0.25f32.to_bits(), Ordering::Relaxed);
        assert_eq!(audio.next(), Some(-3000));
        volume.store(0, Ordering::Relaxed);
        assert_eq!(audio.next(), Some(0));
        assert_eq!(audio.next(), Some(0));
        volume.store(0.25f32.to_bits(), Ordering::Relaxed);
        assert_eq!(audio.next(), Some(3000));
        assert_eq!(audio.next(), Some(-3000));
    }

    #[test]
    fn simultaneous_players_keep_their_volume_and_episode_reload_inherits_it(){
        let ctx=egui::Context::default();let mut a=Preview::default();let mut b=Preview::default();
        a.volume=0.2;a.remembered_volume=0.2;b.volume=0.7;b.remembered_volume=0.7;
        a.error=Some("test".into());b.error=Some("test".into());
        let _=crate::egui_compat::run_headless(&ctx, Default::default(),|ctx|{crate::egui_compat::CentralPanel::default().show(ctx,|ui|{a.show(ui,Path::new("a.mp4"));b.show(ui,Path::new("b.mp4"));});});
        assert_eq!((a.volume,b.volume),(0.2,0.7));
        let reloaded=Preview::for_network_episode(None,false,Some(&a));assert_eq!((reloaded.volume,reloaded.remembered_volume),(0.2,0.2));
    }
    #[test]
    fn cache_bridge_failure_keeps_paused_position_and_compacts_diagnostics(){
        let ctx=egui::Context::default();let mut preview=Preview::default();
        preview.position=119.816;preview.playback_speed=2.0;
        let mut control=frame_control();
        Arc::get_mut(&mut control).unwrap().stream_buffer=preview.stream_buffer.clone();
        control.stream_buffer_used.store(true,Ordering::Relaxed);control.paused.store(true,Ordering::Relaxed);
        let (_frames,rx)=mpsc::channel();let (_errors,error_rx)=mpsc::channel();
        preview.playback=Some(Playback{notice:Mutex::new(Default::default()),control,frames:rx,errors:error_rx,done:Arc::new(AtomicBool::new(false))});
        assert!(preview.retry_without_stream_buffer(&ctx,Path::new("ignored.m3u8")));
        assert_eq!(preview.position,119.816);assert_eq!(preview.playback_speed,2.0);assert!(!preview.is_playing());
        assert!(preview.playback.is_none());assert!(!preview.retry_without_stream_buffer(&ctx,Path::new("ignored.m3u8")));
        assert_eq!(compact_error("First\r\n\r\nSecond\n  \nThird\n"),"First\nSecond\nThird");
    }
    #[test]
    fn speed_clock_and_reparsed_source_keep_media_position_and_pause() {
        let mut control=frame_control();
        Arc::get_mut(&mut control).unwrap().speed=2.5;
        Arc::get_mut(&mut control).unwrap().audio_samples=Some(Arc::new(std::sync::atomic::AtomicU64::new(96000)));
        assert_eq!(control.elapsed(),2.5);
        assert_eq!(tempo_filter(4.0),",atempo=2,atempo=2");
        let mut previous=Preview::default();
        previous.playback_speed=2.5;
        for playing in [false,true] {
            previous.prepare_network_resume(728.704,playing);
            let restored=Preview::for_network(None,false,Some(&previous));
            assert_eq!(restored.position,728.704);
            assert_eq!(restored.initial_seek,Some(728.704));
            assert_eq!(restored.autoplay_pending,playing);
            assert_eq!(restored.playback_speed,2.5);
        }
        let next=Preview::for_network_episode(None,false,Some(&previous));
        assert_eq!(next.position,0.0);
        assert_eq!(next.playback_speed,2.5);
    }
    #[test]
    fn tab_retention_is_independent_expires_once_and_keeps_manual_pause(){
        let ctx=egui::Context::default();
        let mut a=Preview::default();let mut b=Preview::default();
        a.position=12.5;a.autoplay_pending=true;b.position=7.0;
        a.suspend_tab();b.suspend_tab();
        let first=a.inactive.unwrap();a.suspend_tab();assert_eq!(a.inactive.unwrap().0,first.0);
        assert!(first.1);assert!(!b.inactive.unwrap().1);
        a.inactive.as_mut().unwrap().0=Instant::now()-Duration::from_secs(301);
        a.expire_inactive(&ctx);assert!(a.inactive.unwrap().2);assert_eq!(a.position,12.5);
        assert!(!b.inactive.unwrap().2);
        b.resume_tab(&ctx,Path::new("manual.mp4"));assert!(!b.autoplay_pending);
        a.resume_tab(&ctx,Path::new("resume.mp4"));assert!(a.autoplay_pending);assert_eq!(a.position,12.5);
        assert!(a.inactive.is_none());assert!(b.inactive.is_none());
    }
    #[test]
    fn hidden_tab_keeps_decoder_until_its_own_deadline(){
        let ctx=egui::Context::default();let mut preview=Preview::default();
        let control=frame_control();
        let (_frames_tx,frames)=mpsc::channel();let (_errors_tx,errors)=mpsc::channel();
        preview.playback=Some(Playback{notice:Mutex::new(Default::default()),control:control.clone(),frames,errors,done:Arc::new(AtomicBool::new(false))});
        preview.suspend_tab();preview.expire_inactive(&ctx);
        assert!(control.paused.load(Ordering::Relaxed));
        assert!(!control.stop.load(Ordering::Relaxed));assert!(preview.playback.is_some());
        preview.inactive.as_mut().unwrap().0=Instant::now()-Duration::from_secs(301);
        preview.expire_inactive(&ctx);
        assert!(control.stop.load(Ordering::Relaxed));assert!(preview.playback.is_none());
        assert!(preview.inactive.unwrap().1);
    }
    #[test]
    fn expanded_floating_controls_do_not_reenter_the_context_write_lock() {
        let (sender,receiver)=std::sync::mpsc::channel();
        std::thread::spawn(move||{
            let ctx=eframe::egui::Context::default();
            for frame in 0..4 {
                let now=12.0+frame as f64;
                let _=crate::egui_compat::run_headless(&ctx, eframe::egui::RawInput{time:Some(now),..Default::default()},|ctx|{
                    super::keep_controls_visible(ctx);
                    let id=eframe::egui::Id::new(("media_last_motion",ctx.viewport_id()));
                    assert_eq!(ctx.data(|data|data.get_temp::<f64>(id)),Some(now));
                });
            }
            let _=sender.send(());
        });
        receiver.recv_timeout(std::time::Duration::from_secs(3)).expect("expanded floating controls blocked the UI context");
    }
    #[cfg(windows)]
    #[test]
    fn tray_navigation_uses_music_list_events_only_when_available(){
        use super::*;
        let mut preview=Preview::default();
        assert!(preview.tray_controls(true).is_none());
        preview.audio_mini.known_audio=true;
        let single=preview.tray_controls(false).unwrap();
        assert!(!single.previous && !single.next && !single.playing);
        preview.enable_episode_controls(true);
        let list=preview.tray_controls(true).unwrap();
        assert!(list.previous && list.next);
        let ctx=egui::Context::default();
        preview.tray_action(&ctx,Path::new("song.mp3"),crate::tray::Action::Next);
        assert!(preview.take_playlist_next());
        assert!(!preview.take_playlist_next());
        assert!(!preview.take_playlist_previous());
        preview.network_refresh_pending=true;
        let reconnecting=preview.tray_controls(true).unwrap();
        assert!(reconnecting.previous && reconnecting.next);
    }

    #[test]
    fn ctrl_arrows_step_video_and_plain_arrows_remain_available_for_seek(){
        use super::*;
        for (key,direction) in [(egui::Key::ArrowLeft,-1),(egui::Key::ArrowRight,1)] {
            for paused in [true,false] {
                for modifiers in [egui::Modifiers::CTRL,egui::Modifiers::NONE] {
                    let mut input=egui::InputState::default();
                    input.events.push(egui::Event::Key{key,physical_key:None,pressed:true,repeat:false,modifiers});
                    assert_eq!(frame_step_key(&mut input,false,paused),if modifiers.ctrl{direction}else{0});
                    assert_eq!(input.events.is_empty(),modifiers.ctrl);
                }
            }
        }
    }

    #[test]
    fn background_music_distinguishes_interruption_from_normal_end(){
        use super::*;
        for ended in [false,true] {
            let mut preview=Preview::default();
            let mut info=subtitle_test_info();
            info.video=None;
            info.audio=true;
            preview.info=Some(info);
            preview.playback_origin=42.0;
            let mut control=frame_control();
            let state=Arc::get_mut(&mut control).unwrap();
            state.network_buffer=true;
            state.audio_samples=Some(Arc::new(std::sync::atomic::AtomicU64::new(144000)));
            state.audio_ended.store(ended,Ordering::Relaxed);
            let (tx,errors)=mpsc::channel();
            if !ended {
                tx.send("I/O error".to_owned()).unwrap();
                // Exhaust retries without opening a real decoder.
                for _ in 0..3 {assert!(preview.network_recovery.allow(43.5));}
            }
            preview.playback=Some(Playback{notice:Default::default(),control,frames:mpsc::channel().1,errors,done:Arc::new(AtomicBool::new(true))});
            preview.background_audio(&egui::Context::default(),Path::new("song.mp3"));
            assert_eq!(preview.take_playlist_end(),ended);
            assert!(!preview.take_playlist_end());
            assert_eq!(preview.error.is_some(),!ended);
            if !ended {assert_eq!(preview.position,43.5);}
        }
    }

    #[test]
    fn audio_eof_distinguishes_tail_from_truncated_network_playback(){
        assert!(audio_eof_error(false,true,119.4,Some(120.0)).is_none());
        assert!(audio_eof_error(true,true,119.4,Some(120.0)).is_none());
        assert!(audio_eof_error(false,false,119.4,Some(120.0)).is_none());
        assert!(audio_eof_error(false,true,0.0,Some(1.0)).is_some());
        assert!(audio_eof_error(false,true,30.0,Some(120.0)).is_some());
        assert!(audio_eof_error(true,true,30.0,Some(120.0)).is_some());
        assert!(audio_eof_error(true,false,30.0,Some(120.0)).is_none());
        // A known shorter audio track is allowed to finish before the video.
        assert!(audio_eof_error(true,true,90.0,Some(90.0)).is_none());
        assert!(audio_eof_error(true,true,90.0,Some(120.0)).is_some());
        // A live stream has no normal known tail; a closed audio pipe is recoverable.
        assert!(audio_eof_error(true,true,90.0,None).is_some());
        assert!(!media_end_reached(0.0,Some(0.0)));
        assert!(!media_end_reached(0.0,Some(f64::NAN)));
    }
    #[test]
    fn audio_track_end_normalizes_stream_timestamps_and_accepts_duration_ticks(){
        assert_eq!(audio_track_end(&serde_json::json!({"start_time":"900.5","duration":"90"}),900.0),Some(90.5));
        assert_eq!(audio_track_end(&serde_json::json!({"duration_ts":480000,"time_base":"1/48000"}),900.0),Some(10.0));
        assert_eq!(audio_track_end(&serde_json::json!({"duration":"N/A"}),0.0),None);
        assert_eq!(audio_track_end(&serde_json::json!({"duration":-2}),0.0),None);
        assert_eq!(audio_track_end(&serde_json::json!({"duration_ts":480000,"time_base":"1/0"}),0.0),None);
    }
    #[test]
    fn consumed_audio_clock_does_not_advance_during_network_starvation() {
        use super::*;
        let mut control=frame_control();
        let samples=Arc::new(std::sync::atomic::AtomicU64::new(0));
        let state=Arc::get_mut(&mut control).unwrap();
        state.audio_samples=Some(samples.clone());state.network_video=true;
        *state.clock.lock().unwrap()=Some(Instant::now()-Duration::from_secs(30));
        let mut audio=ProgressAudio{volume:state.volume.clone(),peaks:Arc::new([AtomicU32::new(0),AtomicU32::new(0)]),channel:0,source:rodio::buffer::SamplesBuffer::new(2,48000,vec![0i16;48000]),samples};
        assert_eq!(state.elapsed(),0.0);
        for _ in 0..24000 {audio.next().unwrap();}
        assert!((state.elapsed()-0.25).abs()<0.0001);
        assert!(state.wait_for_video());
        *state.video_progress.lock().unwrap()=0.3;
        assert!(!state.wait_for_video());
        assert!(!network_video_stalled(Duration::from_secs(7),false,0.0,5.0));
        assert!(network_video_stalled(Duration::from_secs(8),false,0.0,5.0));
        assert!(network_video_stalled(Duration::from_secs(2),true,60.0,5.0));
        assert!(!network_video_stalled(Duration::from_secs(20),true,60.0,59.8));
    }
    #[test]
    fn eof_frame_request_uses_last_real_index_not_exclusive_count(){
        let times:Vec<_>=(0..792).map(|index|index as f64/24.0).collect();
        assert_eq!(bounded_frame_index(792,Some(&times),33.088,24.0),791);
        assert_eq!(bounded_frame_index(1000,Some(&times),33.088,24.0),791);
        assert_eq!(bounded_frame_index(790,Some(&times),33.088,24.0),790);
        assert_eq!(bounded_frame_index(24,None,1.0,24.0),23);
        assert_eq!(bounded_frame_index(24,Some(&[]),1.0,24.0),23);
    }
    #[test]
    fn normal_playback_preserves_audio_pts_without_infinite_tail_padding(){
        let args=audio_decode_args(Some(1),2,48000,None,true);
        let filter=args.windows(2).find(|pair|pair[0]=="-af").unwrap();
        assert_eq!(filter[1],"aresample=48000:async=1:first_pts=0");
        assert!(!args.iter().any(|arg|arg=="-t"||arg.contains("apad")));
        let bounded=audio_decode_args(Some(1),2,48000,Some(2.0),true);
        assert!(bounded.iter().any(|arg|arg=="aresample=48000:async=1:first_pts=0,apad"));
        assert!(bounded.windows(2).any(|pair|pair[0]=="-t"&&pair[1]=="2"));
        let wave=audio_decode_args(Some(1),2,8000,Some(2.0),false);
        assert!(wave.iter().any(|arg|arg=="aresample=8000:async=1:first_pts=0"));
        assert!(!wave.iter().any(|arg|arg.contains("apad")));
    }
    #[test]
    fn television_arrows_work_with_a_focused_card_and_do_not_seek(){
        let ctx=egui::Context::default();let mut preview=super::Preview::for_playlist(0.0,false);
        preview.set_playlist_sources(Some((2,vec![(2,"first".into()),(7,"second".into())])));
        let _=crate::egui_compat::run_headless(&ctx, egui::RawInput{focused:true,events:vec![egui::Event::Key{key:egui::Key::ArrowRight,physical_key:None,pressed:true,repeat:false,modifiers:egui::Modifiers::NONE}],..Default::default()},|ctx|{
            ctx.memory_mut(|memory|memory.request_focus(egui::Id::new("channel_card")));
            crate::egui_compat::CentralPanel::default().show(ctx,|ui|{preview.television_keyboard(ui);});
        });
        assert!(preview.take_playlist_next());assert!(preview.keyboard_seek.is_none());
        let _=crate::egui_compat::run_headless(&ctx, egui::RawInput{focused:true,events:vec![egui::Event::Key{key:egui::Key::ArrowLeft,physical_key:None,pressed:true,repeat:false,modifiers:egui::Modifiers::CTRL}],..Default::default()},|ctx|{
            crate::egui_compat::CentralPanel::default().show(ctx,|ui|{preview.television_keyboard(ui);});
        });
        assert_eq!(preview.take_playlist_source(),Some(7));
    }
    #[test]
    fn television_sources_cycle_in_both_directions_and_ignore_single_source(){
        let sources=vec![(2,"a".into()),(7,"b".into()),(11,"c".into())];
        assert_eq!(super::cycled_source(2,&sources,-1),Some(11));
        assert_eq!(super::cycled_source(11,&sources,1),Some(2));
        assert_eq!(super::cycled_source(7,&sources,1),Some(11));
        assert_eq!(super::cycled_source(7,&sources,-1),Some(2));
        assert_eq!(super::cycled_source(2,&sources[..1],1),None);
        assert_eq!(super::cycled_source(2,&[],1),None);
    }
    #[test]
    fn playlist_network_reuses_inputs_without_file_history_or_format_discovery() {
        let path=std::path::Path::new("https://example.org/channel.m3u8?token=a%2Fb&x=1+2");
        let mut preview=super::Preview::for_playlist(0.0,true);
        preview.set_playlist_network(path);
        let (input,audio)=preview.network.as_ref().unwrap();
        assert_eq!(input.path,path);assert!(input.hls);assert!(audio.is_none());
        assert!(preview.playlist_mode);assert!(!preview.discover_network);assert!(preview.history_file.is_none());
        assert!(preview.autoplay_pending);assert_eq!(preview.position,0.0);
        preview.set_playlist_previous_available(true);assert!(preview.playlist_previous_available);
        preview.playlist_previous=true;assert!(preview.take_playlist_previous());assert!(!preview.take_playlist_previous());
    }
    #[test]
    fn trim_playback_prioritizes_ranges_and_respects_manual_exceptions() {
        let keep = [(40.0, 60.0)];
        assert_eq!(super::trim_playback_segment(&keep, 0.0, false).unwrap().2, 40.0);
        assert_eq!(super::trim_playback_segment(&keep, 45.0, false).unwrap().2, 45.0);
        assert_eq!(super::trim_playback_segment(&keep, 60.0, false).unwrap().2, 40.0);
        assert_eq!(super::trim_playback_segment(&keep, 10.0, true).unwrap().2, 10.0);
        assert_eq!(super::trim_playback_segment(&keep, 70.0, true), None);
        let cut = [(0.0, 40.0), (60.0, 111.0)];
        assert_eq!(super::trim_playback_segment(&cut, 45.0, false), Some((1, (60.0, 111.0), 60.0)));
        assert_eq!(super::trim_playback_segment(&cut, 75.0, false).unwrap().2, 75.0);
    }

    #[test]
    fn hls_title_uses_container_or_unambiguous_program_metadata() {
        let mut data = serde_json::json!({
            "format": {"tags": {"TITLE": "  第241集  "}},
            "programs": [{"tags": {"title": "节目名称"}}],
            "streams": [{"tags": {"title": "音轨名称"}}]
        });
        assert_eq!(super::probe_stream_title(&data).as_deref(), Some("第241集"));
        data["format"]["tags"]["TITLE"] = serde_json::json!(" ");
        assert_eq!(super::probe_stream_title(&data).as_deref(), Some("节目名称"));
        data["programs"] = serde_json::json!([
            {"tags": {"title": "甲"}},
            {"tags": {"title": "乙"}}
        ]);
        assert_eq!(super::probe_stream_title(&data), None);
        data["programs"] = serde_json::json!([]);
        assert_eq!(super::probe_stream_title(&data), None);
    }
    #[test]
    fn waveform_follow_centers_playhead_and_clamps_at_both_ends(){
        let mut view=super::WaveViewport{offset:0.0,span:10.0,total:80.0};
        view.follow(23.0);assert_eq!(view.offset,18.0);
        view.follow(2.0);assert_eq!(view.offset,0.0);
        view.follow(79.0);assert_eq!(view.offset,70.0);
        view.span=80.0;view.follow(40.0);assert_eq!(view.offset,0.0);
    }
    #[test]
    fn stop_rewinds_and_clears_pending_trim_playback(){
        let mut player=super::Preview::default();
        player.position=13.457;player.initial_seek=Some(8.0);player.resume_position=Some(13.457);
        player.trim_preview_end=Some(20.0);player.trim_preview_next=Some((25.0,30.0));
        player.stop_and_rewind();
        assert_eq!(player.position_now(),0.0);
        assert!(!player.is_playing());
        assert!(player.initial_seek.is_none()&&player.resume_position.is_none());
        assert!(player.trim_preview_end.is_none()&&player.trim_preview_next.is_none());
    }
    #[test]
    fn waveform_columns_cover_fractional_dpi_without_gaps(){
        for scale in [1.0,1.25,1.5,2.0] {
            let count=(721.37_f32*scale).ceil() as usize;
            let edges:Vec<_>=(0..=count).map(|i|super::wave_column_edge(71.23,721.37,i,count,scale)).collect();
            for pair in edges.windows(2){
                assert!(pair[1]>=pair[0]);
                let pixels=(pair[1]-pair[0])*scale;
                assert!(pixels<=1.001 && (pixels-pixels.round()).abs()<0.001);
            }
        }
    }
    #[test]
    fn waveform_zoom_preserves_anchor_and_limits_visible_range(){
        let mut view=super::WaveViewport{offset:0.0,span:80.0,total:80.0};
        let anchor=0.37;
        let time=view.offset+view.span*anchor;
        view.zoom(120.0,anchor,0.1);
        assert!((view.offset+view.span*anchor-time).abs()<1e-10);
        view.zoom(100000.0,anchor,0.1);
        assert_eq!(view.span,0.1);
        assert!(view.offset>=0.0&&view.offset+view.span<=view.total);
        view.zoom(-100000.0,anchor,0.1);
        assert_eq!(view.span,80.0);assert_eq!(view.offset,0.0);
    }
    #[test]
    fn trim_end_is_exclusive_for_constant_and_variable_frame_rates(){
        let times:Vec<_>=(0..16).map(|i|i as f64/10.).collect();
        assert_eq!(super::frame_before_end(&times,1.5),Some(14));
        assert_eq!(super::frame_before_end(&times,1.6),Some(15));
        assert_eq!(super::frame_before_end(&times,1.45),Some(14));
        assert_eq!(super::frame_before_end(&times,0.),None);
        assert_eq!(super::frame_before_end(&[0.,0.06,0.14,0.29],0.14),Some(1));
    }
    #[test]
    fn sequence_playback_never_queues_a_frame_at_trim_end(){
        use super::*;
        let mut source=SequenceSource::new(std::env::temp_dir()).unwrap();source.frame_count=3;
        for index in 0..3{image::RgbaImage::from_pixel(2,2,image::Rgba([index as u8,40,80,255])).save(source.frame_path(index)).unwrap();}
        let ctx=egui::Context::default();let playback=start_sequence_playback(Arc::new(source),0.,0,Arc::new(Mutex::new(FrameCache::default())),Some(0.2),&ctx);
        assert_eq!(playback.frames.recv_timeout(Duration::from_secs(3)).unwrap().0,0);
        assert_eq!(playback.frames.recv_timeout(Duration::from_secs(3)).unwrap().0,1);
        assert!(playback.frames.recv_timeout(Duration::from_secs(3)).is_err());
    }
    #[test]
    fn sequence_png_cache_reads_alpha_and_plays_in_order_without_video_decoder(){
        use super::*;
        let mut source=SequenceSource::new(std::env::temp_dir()).unwrap();source.frame_count=3;
        for index in 0..3{image::RgbaImage::from_pixel(2,2,image::Rgba([40+index as u8,80,120,128])).save(source.frame_path(index)).unwrap();}
        assert_eq!(source.times(),vec![0.,0.1,0.2]);
        let source=Arc::new(source);let cache=Arc::new(Mutex::new(FrameCache::default()));
        let first=cached_sequence_frame(&source,0,&cache).unwrap();assert_eq!(first.pixels[0],crate::asset_viewer::preview_color([40,80,120,128]));
        let ctx=egui::Context::default();let playback=start_sequence_playback(source,0.,0,cache,None,&ctx);
        for expected in 0..3{let (index,frame)=playback.frames.recv_timeout(Duration::from_secs(3)).unwrap();assert_eq!(index,expected);let PlaybackFrame::Rgba(frame)=frame else{panic!("sequence playback must retain alpha")};assert_eq!(frame.pixels[0],crate::asset_viewer::preview_color([40+expected as u8,80,120,128]));}
    }
    #[test]
    fn missing_sequence_frame_is_reported_instead_of_silent_black_output(){
        use super::*;
        let mut source=SequenceSource::new(std::env::temp_dir()).unwrap();source.frame_count=2;
        image::RgbaImage::from_pixel(2,2,image::Rgba([255,0,0,255])).save(source.frame_path(0)).unwrap();
        let ctx=egui::Context::default();let playback=start_sequence_playback(Arc::new(source),0.,0,Arc::new(Mutex::new(FrameCache::default())),None,&ctx);
        assert_eq!(playback.frames.recv_timeout(Duration::from_secs(3)).unwrap().0,0);
        assert!(playback.errors.recv_timeout(Duration::from_secs(3)).unwrap().contains("frame_000001.png"));
    }
    #[test]
    fn detached_trim_has_independent_transport_and_waveform() {
        let mut source=super::Preview::default();
        source.position=23.0;source.autoplay_pending=true;source.playlist_mode=true;
        source.volume=0.35;source.waveform=Some(vec![vec![0.2,0.7]]);
        let mut editor=source.detached_trim_player(60.0);
        assert_eq!(editor.position,0.0);
        assert!(!editor.autoplay_pending && !editor.playlist_mode);
        assert!(editor.history_file.is_none() && editor.playback.is_none());
        assert!(editor.trim.is_open());
        editor.position=7.0;editor.volume=0.8;
        editor.waveform.as_mut().unwrap()[0][0]=0.9;
        assert_eq!(source.position,23.0);
        assert_eq!(source.volume,0.35);
        assert_eq!(source.waveform.as_ref().unwrap()[0][0],0.2);
    }
    #[test]
    fn multiple_trim_sessions_outlive_the_source_player() {
        let source=super::Preview::default();
        let a=std::path::PathBuf::from("trim-session-a.wav");
        let b=std::path::PathBuf::from("trim-session-b.wav");
        super::TRIM_EDITORS.with(|editors| {
            let mut editors=editors.borrow_mut();
            editors.insert(a.clone(),super::TrimEditor::new(a.clone(),source.detached_trim_player(10.0)));
            editors.insert(b.clone(),super::TrimEditor::new(b.clone(),source.detached_trim_player(20.0)));
        });
        drop(source);
        super::TRIM_EDITORS.with(|editors| {
            let mut editors=editors.borrow_mut();
            assert!(editors.get(&a).unwrap().players[0].1.trim.is_open());
            assert!(editors.get(&b).unwrap().players[0].1.trim.is_open());
            editors.remove(&a);
            assert!(editors.contains_key(&b));
            editors.remove(&b);
        });
    }

    use super::*;
    #[test]
    fn frame_cache_respects_budget_and_recent_access() {
        let mut cache=FrameCache::default();
        let frame=egui::ColorImage::filled([2,2],egui::Color32::BLACK);
        cache.insert_bounded(1,frame.clone(),32);cache.insert_bounded(2,frame.clone(),32);
        assert!(cache.get(1).is_some());cache.insert_bounded(3,frame.clone(),32);
        assert!(cache.get(2).is_none());assert!(cache.get(1).is_some());assert_eq!(cache.bytes,32);
        cache.insert_bounded(1,frame,32);assert_eq!(cache.bytes,32);
        cache.insert_bounded(9,egui::ColorImage::filled([4,4],egui::Color32::BLACK),32);
        assert!(cache.get(9).is_none());assert_eq!(cache.bytes,32);
    }
    #[test]
    fn mp4_header_recognizes_brands_and_rejects_text_and_images() {
        assert!(is_mp4_header(b"\0\0\0\x18ftypisom\0\0\0\0isommp42"));
        assert!(!is_mp4_header(b"ordinary text ftypisom"));
        assert!(!is_mp4_header(b"\0\0\0\x14ftypavif\0\0\0\0avif"));
        assert!(!is_mp4_header(b"\0\0\0\x18ftypisom"));
        assert!(is_mp4_header(b"\0\0\0\x08free\0\0\0\x18ftypisom\0\0\0\0isommp42"));
    }
    #[test]
    fn media_extensions_are_case_insensitive_and_do_not_capture_yaml() {
        for name in ["clip.MP4","audio.FLAC","sound.wav","movie.webm","animation.GIF"] {assert!(is_media(Path::new(name)));}
        assert!(!is_media(Path::new("scene.prefab")));
    }
    #[test]
    fn fit_fills_one_dimension_without_cropping_or_stretching() {
        let wide=egui::vec2(1920.0,1080.0);let bounds=egui::vec2(800.0,600.0);
        let size=wide*fit_scale(wide,bounds);assert_eq!(size,egui::vec2(800.0,450.0));
        let tall=egui::vec2(1080.0,1920.0);let size=tall*fit_scale(tall,bounds);
        assert!((size.y-600.0).abs()<0.001);assert!(size.x<800.0);
        assert_eq!(time(3661.123),"01:01:01.123");
    }
    #[test]
    fn display_aspect_composes_with_fit_and_preserves_free_zoom_and_pan(){
        let pixels=egui::vec2(720.0,576.0);
        assert_eq!(display_size(pixels,0),pixels);
        assert_eq!(display_size(pixels,1),egui::vec2(1024.0,576.0));
        assert_eq!(display_size(pixels,2),egui::vec2(768.0,576.0));
        let wide=display_size(pixels,1);assert_eq!(wide*fit_scale(wide,egui::vec2(800.0,600.0)),egui::vec2(800.0,450.0));
        let mut preview=Preview::default();preview.scale_mode="free".into();preview.zoom=Some(0.75);preview.pan=egui::vec2(20.0,-10.0);
        preview.set_display_aspect(1);assert_eq!(preview.scale_mode,"free");assert_eq!(preview.zoom,Some(0.75));assert_eq!(preview.pan,egui::vec2(20.0,-10.0));
        let replacement=Preview::for_network(None,false,Some(&preview));assert_eq!(replacement.display_aspect(),1);
    }
}

// GIF units deliberately stay invariant across all interface languages.
fn gif_progress_label(position:f64,duration:f64,current:usize,total:usize,delay:Option<f64>)->String{
    let stamp=|seconds|{let value=time(seconds);value.strip_prefix('0').unwrap_or(&value).to_owned()};
    let delay=delay.map(|value|format!("{value:.3}")).unwrap_or_else(||"—".into());
    format!("{}(f{current:02})/{}(f{total:02}) · {delay} s/f",stamp(position),stamp(duration))
}
fn receive_rate_label(ui:&mut egui::Ui,text:&str)->egui::Response{
    let background=ui.painter().add(egui::Shape::Noop);
    let response=ui.add_sized([88.0,28.0],egui::Label::new(egui::RichText::new(text).monospace()).halign(egui::Align::Max).truncate());
    ui.painter().set(background,egui::Shape::rect_filled(response.rect,ui.visuals().widgets.inactive.corner_radius,floating::backdrop(ui.visuals().widgets.inactive.bg_fill)));
    response
}
