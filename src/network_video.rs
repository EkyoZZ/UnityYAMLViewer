use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

pub(crate) fn playback_url(path: &Path) -> Option<reqwest::Url> {
    let text=path.to_str()?;
    if text.chars().any(|ch|ch.is_whitespace() || ch.is_control()) { return None; }
    let url=reqwest::Url::parse(text).ok()?;
    if !matches!(url.scheme(),"http"|"https"|"rtp"|"rtsp") || url.host_str().is_none() { return None; }
    if url.scheme()=="rtp" && (url.port().is_none_or(|port|port==0) || !url.username().is_empty() || url.password().is_some()) { return None; }
    Some(url)
}

pub(crate) fn is_realtime(path: &Path) -> bool {
    playback_url(path).is_some_and(|url|matches!(url.scheme(),"rtp"|"rtsp"))
}

fn proxy_hls(path:&Path)->bool {
    playback_url(path).is_some_and(|url|matches!(url.scheme(),"http"|"https") && (url.path().trim_end_matches('/').rsplit('/').next().is_some_and(|part|part.eq_ignore_ascii_case("m3u8")) || url.as_str().to_ascii_lowercase().ends_with(".m3u8")))
}
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Input {
    pub path: PathBuf,
    pub headers: String,
    pub cookies: String,
    pub hls: bool,
    pub local: bool,
    pub stream: Option<u64>,
}

impl Input {
    pub fn new(path: PathBuf) -> Self {
        Self {
            hls: crate::remote_file::is_hls(&path) || proxy_hls(&path),
            path,
            headers: String::new(),
            cookies: String::new(),
            stream: None,
            local: false,
        }
    }

    fn cached(path: PathBuf) -> Self {
        Self {
            local: true,
            ..Self::new(path)
        }
    }

    pub fn options(&self, command: &mut Command) {
        if self.local {
            return;
        }
        if let Some(url)=playback_url(&self.path) {
            match url.scheme() {
                "rtp" => {
                    command.args(["-protocol_whitelist","rtp,udp","-rw_timeout","15000000","-timeout","15000000"]);
                    return;
                }
                "rtsp" => {
                    command.args(["-protocol_whitelist","rtsp,rtp,udp,tcp,http,https,tls,crypto",
                        "-rtsp_transport","tcp+udp+udp_multicast","-rtsp_flags","prefer_tcp",
                        "-rw_timeout","15000000","-timeout","15000000"]);
                    return;
                }
                _ => {}
            }
        }
        command.args([
            "-protocol_whitelist",
            "http,https,tcp,tls,crypto",
            "-rw_timeout",
            "15000000",
        ]);
        if self.hls || proxy_hls(&self.path) {
            remote_hls_options(command);
            command.args(["-f", "hls"]);
        }
        if !self.headers.is_empty() {
            command.arg("-headers").arg(&self.headers);
        }
        if !self.cookies.is_empty() {
            command.arg("-cookies").arg(&self.cookies);
        }
    }
}

// Remote playlists may serve actual media under image or extensionless URLs.
// Keep the caller's network-only protocol whitelist unchanged.
pub(crate) fn remote_hls_options(command: &mut Command) {
    use std::sync::{Mutex, OnceLock};
    static SUPPORT: OnceLock<Mutex<std::collections::HashMap<std::ffi::OsString, (bool,bool)>>> = OnceLock::new();
    let program = command.get_program().to_os_string();
    let support = SUPPORT.get_or_init(Default::default);
    let mut cached = support.lock().unwrap_or_else(|e| e.into_inner());
    let (picky,retry) = *cached.entry(program.clone()).or_insert_with(|| {
        let mut probe = Command::new(program);
        probe.args(["-hide_banner", "-h", "demuxer=hls"]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            probe.creation_flags(0x08000000);
        }
        probe.output().map(|output| {
            let help=format!("{}{}",String::from_utf8_lossy(&output.stdout),String::from_utf8_lossy(&output.stderr));
            (help.contains("extension_picky"),help.contains("seg_max_retry"))
        }).unwrap_or((false,false))
    });
    drop(cached);
    // Retry a failed segment a bounded number of times. Do not reconnect at
    // normal EOF: that would turn finite segment endings into endless reads.
    if retry {command.args(["-seg_max_retry","2"]);}
    command.args(["-allowed_extensions", "ALL"]);
    if picky {
        command.args(["-extension_picky", "0"]);
    }
}

#[derive(Clone)]
pub(crate) struct Format {
    pub id: String,
    pub label: String,
    pub input: Option<Input>,
    pub language: String,
    pub separate_audio: bool,
}

pub(crate) struct Source {
    pub lyrics: Option<String>,
    pub url: String,
    pub title: String,
    pub video: Vec<Format>,
    pub audio: Vec<Format>,
    pub selected_video: usize,
    pub selected_audio: usize,
}

pub(crate) fn url_title(path: &Path) -> String {
    path.to_str()
        .and_then(|value| reqwest::Url::parse(value).ok())
        .and_then(|url| {
            url.path_segments()?
                .filter(|part| !part.is_empty())
                .next_back()
                .map(str::to_owned)
        })
        .unwrap_or_else(|| crate::localization::tr("视频").to_owned())
}

pub(crate) fn language_key(language: &str) -> String {
    let base = language
        .trim()
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match base.as_str() {
        "und" | "unknown" | "—" => String::new(),
        "eng" => "en".into(),
        "zho" | "chi" | "cmn" => "zh".into(),
        "jpn" => "ja".into(),
        "kor" => "ko".into(),
        "deu" | "ger" => "de".into(),
        "fra" | "fre" => "fr".into(),
        "spa" => "es".into(),
        "por" => "pt".into(),
        "rus" => "ru".into(),
        _ => base,
    }
}

impl Source {
    pub fn direct(url: String, path: PathBuf, title: String) -> Self {
        Self {
            lyrics: None,
            url,
            title,
            video: vec![Format {
                id: String::new(),
                label: String::new(),
                input: Some(Input::new(path)),
                language: String::new(),
                separate_audio: false,
            }],
            audio: Vec::new(),
            selected_video: 0,
            selected_audio: 0,
        }
    }

    pub fn is_direct_default(&self) -> bool {
        let video = &self.video[self.selected_video];
        video.id.is_empty() && video.input.is_some()
    }

    pub fn selection(&self) -> Selection {
        let video = &self.video[self.selected_video];
        let audio = video
            .separate_audio
            .then(|| self.audio.get(self.selected_audio))
            .flatten();
        Selection {
            url: self.url.clone(),
            title: self.title.clone(),
            video: video.clone(),
            audio: audio.cloned(),
            direct_catalog: video
                .input
                .as_ref()
                .filter(|input| input.stream.is_some())
                .map(|input| DirectCatalog {
                    hls: input.hls,
                    video: self
                        .video
                        .iter()
                        .filter_map(StreamChoice::from_format)
                        .collect(),
                    audio: self
                        .audio
                        .iter()
                        .filter_map(StreamChoice::from_format)
                        .collect(),
                }),
        }
    }
}

#[derive(Clone)]
pub(crate) struct Selection {
    url: String,
    title: String,
    video: Format,
    audio: Option<Format>,
    direct_catalog: Option<DirectCatalog>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct StreamChoice {
    id: String,
    label: String,
    language: String,
    index: u64,
    separate_audio: bool,
}

impl StreamChoice {
    fn from_format(format: &Format) -> Option<Self> {
        Some(Self {
            id: format.id.clone(),
            label: format.label.clone(),
            language: format.language.clone(),
            index: format.input.as_ref()?.stream?,
            separate_audio: format.separate_audio,
        })
    }

    fn into_format(self, base: &Input) -> Format {
        let mut input = base.clone();
        input.stream = Some(self.index);
        Format {
            id: self.id,
            label: self.label,
            input: Some(input),
            language: self.language,
            separate_audio: self.separate_audio,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct DirectCatalog {
    hls: bool,
    video: Vec<StreamChoice>,
    audio: Vec<StreamChoice>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Record {
    title: String,
    video: String,
    video_label: String,
    audio: Option<String>,
    audio_label: Option<String>,
    audio_language: Option<String>,
    separate_audio: bool,
    downloaded: Option<PathBuf>,
    direct_catalog: Option<DirectCatalog>,
}

fn digest(value: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(value))
}

fn source_dir(url: &str) -> PathBuf {
    crate::app_cache::network_root()
        .join("video")
        .join(digest(url))
}

#[cfg(windows)]
fn rename_song_pair(old: &Path, new: &Path) -> Result<(), String> {
    let lyrics = old.with_extension("lrc");
    let target = new.with_extension("lrc");
    if new.try_exists().map_err(|e| e.to_string())? || target.try_exists().map_err(|e| e.to_string())? {
        return Ok(());
    }
    let paired = lyrics.try_exists().map_err(|e| e.to_string())?;
    if paired {
        crate::playlist::move_new(&lyrics, &target)?;
    }
    if let Err(error) = crate::playlist::move_new(old, new) {
        if paired {
            crate::playlist::move_new(&target, &lyrics)?;
        }
        return Err(error);
    }
    Ok(())
}

impl Selection {
    #[cfg(windows)]
    pub fn migrate_song(&self) {
        if self.split() || self.title.trim().is_empty() {
            return;
        }
        let Some(old) = self.track_cache(Track::Video) else { return };
        let Some(ext @ ("m4a" | "mp3" | "ogg" | "flac" | "wav" | "mka")) =
            old.extension().and_then(|e| e.to_str()) else { return };
        if old.file_stem().and_then(|s| s.to_str()) != Some(&format!("muxed-{}", digest(&self.video.id))) {
            return;
        }
        let Some(new) = self.track_file(Track::Video, ext) else { return };
        let _guard = crate::app_cache::mutation_guard();
        let Some(record) = read_record(&self.dir()) else { return };
        if record.video != self.video.id || record.separate_audio || record.title != self.title {
            return;
        }
        if let Err(error) = rename_song_pair(&old, &new) {
            log::warn!("Cannot rename cached audio: {error}");
        }
    }

    pub fn separate_pair(&self) -> bool {
        self.split() && self.audio.is_some()
    }

    fn named_cache(&self, kind: &str, key: &str, extension: &str) -> PathBuf {
        let title = self.title.rsplit_once(" · ").map(|(_, name)| name.trim())
            .filter(|name| !name.is_empty()).unwrap_or(&self.title);
        let title = crate::video_extract::filename(title);
        let dir = source_dir(&self.url).join("tracks");
        let tag = match kind { "picture" => "V-", "audio" => "A-", "muxed" => "", _ => kind };
        let suffix = format!(" [{tag}{}].{extension}", &key[..10]);
        let budget = 244usize.saturating_sub(dir.to_string_lossy().encode_utf16().count() + 16).clamp(8, 64);
        let mut name = String::new();
        let mut left = budget;
        for ch in title.chars() {
            if ch.len_utf16() > left { break; }
            name.push(ch);
            left -= ch.len_utf16();
        }
        dir.join(format!("{name}{suffix}"))
    }

    pub fn merged_file(&self, extension: &str) -> PathBuf {
        self.named_cache("AV-", &self.key(), extension)
    }

    pub fn merged_cache(&self) -> Option<PathBuf> {
        if !self.split() || self.audio.is_none() {
            return None;
        }
        ["mp4", "mkv"].into_iter().map(|ext| self.merged_file(ext)).find(|path| path.is_file())
    }

    pub fn inputs(&self) -> Option<(Input, Option<Input>)> {
        if let Some(path) = self.merged_cache() {
            return Some((Input::cached(path), None));
        }
        let video = self
            .track_cache(Track::Video)
            .map(Input::cached)
            .or_else(|| self.video.input.clone())?;
        let audio = match &self.audio {
            Some(audio) => Some(
                self.track_cache(Track::Audio)
                    .map(Input::cached)
                    .or_else(|| audio.input.clone())?,
            ),
            None => None,
        };
        Some((video, audio))
    }

    pub fn track_cache(&self, track: Track) -> Option<PathBuf> {
        let extensions: &[_] = match track {
            Track::Video => &["mp4", "mkv", "m4a", "mp3", "ogg", "flac", "wav", "mka"],
            Track::Audio => &["m4a", "mka"],
        };
        let (kind, key) = self.track_identity(track)?;
        let current = self.named_cache(kind, &key, "tmp");
        let legacy = source_dir(&self.url).join("tracks").join(format!("{kind}-{key}"));
        [current, legacy].into_iter().flat_map(|path| extensions.iter().map(move |ext| path.with_extension(ext)))
            .find(|path| path.is_file())
    }

    pub fn track_file(&self, track: Track, extension: &str) -> Option<PathBuf> {
        let (kind, key) = self.track_identity(track)?;
        Some(self.named_cache(kind, &key, extension))
    }

    fn track_identity(&self, track: Track) -> Option<(&'static str, String)> {
        let (kind, id) = match track {
            Track::Video => (
                if self.video.separate_audio {
                    "picture"
                } else {
                    "muxed"
                },
                &self.video.id,
            ),
            Track::Audio => ("audio", &self.audio.as_ref()?.id),
        };
        Some((kind, digest(id)))
    }

    pub fn split(&self) -> bool {
        self.video.separate_audio
    }
    pub fn fully_cached(&self) -> bool {
        self.merged_cache().is_some() || (self.track_cache(Track::Video).is_some()
            && (self.audio.is_none() || self.track_cache(Track::Audio).is_some()))
    }

    pub fn key(&self) -> String {
        digest(
            serde_json::to_vec(&(&self.video.id, self.audio.as_ref().map(|audio| &audio.id)))
                .unwrap(),
        )
    }

    fn dir(&self) -> PathBuf {
        source_dir(&self.url).join(self.key())
    }

    pub fn downloaded(&self) -> Option<PathBuf> {
        self.download_record().filter(|path| path.is_file())
    }

    pub fn download_record(&self) -> Option<PathBuf> {
        read_record(&self.dir()).and_then(|record| record.downloaded)
    }

    pub fn remember(&self, downloaded: Option<PathBuf>) -> Result<(), String> {
        let dir = self.dir();
        fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        let record = Record {
            title: self.title.clone(),
            video: self.video.id.clone(),
            video_label: self.video.label.clone(),
            audio: self.audio.as_ref().map(|audio| audio.id.clone()),
            audio_label: self.audio.as_ref().map(|audio| audio.label.clone()),
            audio_language: self.audio.as_ref().map(|audio| audio.language.clone()),
            separate_audio: self.video.separate_audio,
            direct_catalog: self.direct_catalog.clone(),
            downloaded: downloaded
                .or_else(|| read_record(&dir).and_then(|record| record.downloaded)),
        };
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let temporary = dir.join(format!(
            "record-{}-{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let bytes = serde_json::to_vec(&record).map_err(|error| error.to_string())?;
        let result = fs::write(&temporary, bytes)
            .map_err(|error| error.to_string())
            .and_then(|()| crate::playlist::replace(&temporary, &dir.join("record.json")));
        let _ = fs::remove_file(temporary);
        result
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Track {
    Video,
    Audio,
}

fn read_record(dir: &Path) -> Option<Record> {
    serde_json::from_slice(&fs::read(dir.join("record.json")).ok()?).ok()
}

pub(crate) fn cached_source(url: &str) -> Option<Source> {
    let mut records: Vec<_> = fs::read_dir(source_dir(url))
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let record = read_record(&entry.path())?;
            let modified = fs::metadata(entry.path().join("record.json"))
                .ok()?
                .modified()
                .ok()?;
            Some((modified, record))
        })
        .collect();
    records.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    let mut source = Source {
        lyrics: None,
        url: url.to_owned(),
        title: String::new(),
        video: Vec::new(),
        audio: Vec::new(),
        selected_video: 0,
        selected_audio: 0,
    };
    for (_, record) in records {
        let video = Format {
            id: record.video,
            label: record.video_label,
            input: None,
            language: String::new(),
            separate_audio: record.separate_audio,
        };
        let audio = record.audio.map(|id| Format {
            id,
            label: record.audio_label.unwrap_or_default(),
            input: None,
            language: record.audio_language.unwrap_or_default(),
            separate_audio: false,
        });
        let selection = Selection {
            url: url.to_owned(),
            title: record.title,
            video,
            audio,
            direct_catalog: None,
        };
        if selection.downloaded().is_none() && !selection.fully_cached() {
            continue;
        }
        if source.video.is_empty() {
            source.title = selection.title.clone();
            if let Some(catalog) = record
                .direct_catalog
                .filter(|catalog| !catalog.video.is_empty())
            {
                let mut base = Input::new(PathBuf::from(url));
                base.hls = catalog.hls;
                source.selected_video = catalog
                    .video
                    .iter()
                    .position(|format| format.id == selection.video.id)
                    .unwrap_or_default();
                source.selected_audio = selection
                    .audio
                    .as_ref()
                    .and_then(|audio| {
                        catalog
                            .audio
                            .iter()
                            .position(|format| format.id == audio.id)
                    })
                    .unwrap_or_default();
                source.video = catalog
                    .video
                    .into_iter()
                    .map(|format| format.into_format(&base))
                    .collect();
                source.audio = catalog
                    .audio
                    .into_iter()
                    .map(|format| format.into_format(&base))
                    .collect();
                return Some(source);
            }
        }
        if !source
            .video
            .iter()
            .any(|format| format.id == selection.video.id)
        {
            source.video.push(selection.video);
        }
        if let Some(audio) = selection.audio {
            if !source.audio.iter().any(|format| format.id == audio.id) {
                source.audio.push(audio);
            }
        }
    }
    (!source.video.is_empty()).then_some(source)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    #[test]
    fn song_rename_preserves_lyrics_and_skips_conflicts() {
        let dir = std::env::temp_dir().join(format!("uyv-song-{}-{}", std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&dir).unwrap();
        let old = dir.join("muxed-old.flac");
        let new = dir.join("歌名.flac");
        fs::write(&old, b"music").unwrap();
        fs::write(old.with_extension("lrc"), b"lyrics").unwrap();
        fs::write(new.with_extension("lrc"), b"other").unwrap();
        rename_song_pair(&old, &new).unwrap();
        assert!(old.is_file() && !new.exists());
        assert_eq!(fs::read(new.with_extension("lrc")).unwrap(), b"other");
        fs::remove_file(new.with_extension("lrc")).unwrap();
        rename_song_pair(&old, &new).unwrap();
        assert!(!old.exists() && !old.with_extension("lrc").exists());
        assert_eq!(fs::read(&new).unwrap(), b"music");
        assert_eq!(fs::read(new.with_extension("lrc")).unwrap(), b"lyrics");
        fs::remove_file(&new).unwrap();
        fs::remove_file(new.with_extension("lrc")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn extensionless_and_query_named_hls_sources_receive_the_hls_input_flags() {
        for address in ["http://127.0.0.1:60141/spider/a/3/proxy/a/m3u8?type=ts", "https://example.org/m.php?data=abc&xfy.m3u8"] {
            let input=Input::new(PathBuf::from(address));
            assert!(input.hls,"{address}");
            let mut command=Command::new("missing-test-ffprobe");
            input.options(&mut command);
            let args:Vec<_>=command.get_args().map(|arg|arg.to_string_lossy().into_owned()).collect();
            assert!(args.windows(2).any(|pair|pair==["-f","hls"]));
            assert!(args.windows(2).any(|pair|pair==["-allowed_extensions","ALL"]));
            assert!(args.windows(2).any(|pair|pair==["-protocol_whitelist","http,https,tcp,tls,crypto"]));
        }
        assert!(!Input::new(PathBuf::from("https://example.org/film.mp4")).hls);
    }

    #[test]
    fn rtp_rtsp_and_ipv6_use_their_own_protocol_options(){
        for address in ["rtp://239.94.0.31:5140","rtp://[ff15::1234]:5140","rtsp://example.org/channel.smil","rtsp://[2001:db8::1]:554/channel.smil"] {
            let path=PathBuf::from(address);assert!(is_realtime(&path));
            let input=Input::new(path);assert!(!input.hls);
            let mut command=Command::new("ffprobe");input.options(&mut command);
            let args:Vec<_>=command.get_args().map(|arg|arg.to_string_lossy().into_owned()).collect();
            assert!(args.windows(2).any(|pair|pair==["-timeout","15000000"]));
            if address.starts_with("rtp:"){assert!(args.windows(2).any(|pair|pair==["-protocol_whitelist","rtp,udp"]));}
            else{assert!(args.windows(2).any(|pair|pair==["-rtsp_transport","tcp+udp+udp_multicast"]));}
        }
        for invalid in ["rtp://239.94.0.31","rtp://239.94.0.31:0","rtsp://host/88888 ... file.smil","rtsp://host/\nfile","ftp://example.org/file"] {
            assert!(playback_url(Path::new(invalid)).is_none(),"{invalid}");
        }
        let mut command=Command::new("ffprobe");Input::new(PathBuf::from("https://[2001:db8::1]/live.m3u8")).options(&mut command);
        assert!(!command.get_args().any(|arg|arg=="-rtsp_transport"));
        assert!(playback_url(Path::new("https://[2001:db8::1]/live.m3u8")).is_some());
    }

    #[test]
    fn reuses_picture_across_languages_and_audio_across_resolutions() {
        let format = |id: &str, language: &str, separate_audio| Format {
            id: id.to_owned(),
            label: String::new(),
            input: None,
            language: language_key(language),
            separate_audio,
        };
        let mut source = Source {
            lyrics: None,
            url: "https://example.invalid/video".into(),
            title: "歌单 · 阿肆 - 现在立刻马上".into(),
            video: vec![format("720p", "", true), format("1080p", "", true)],
            audio: vec![
                format("en-128", "en-US", false),
                format("en-256", "eng", false),
                format("ja", "ja", false),
            ],
            selected_video: 0,
            selected_audio: 0,
        };
        let first = source.selection();
        let music = first.track_file(Track::Video, "flac").unwrap();
        assert!(music.file_name().unwrap().to_string_lossy().starts_with("阿肆 - 现在立刻马上 ["));
        assert_eq!(music.file_stem(), music.with_extension("lrc").file_stem());
        source.selected_audio = 2;
        let other_language = source.selection();
        assert_ne!(first.merged_file("mp4"), other_language.merged_file("mp4"));
        assert_ne!(first.key(), other_language.key());
        assert_eq!(
            first.track_file(Track::Video, "mp4"),
            other_language.track_file(Track::Video, "mp4")
        );
        assert_ne!(
            first.track_file(Track::Audio, "m4a"),
            other_language.track_file(Track::Audio, "m4a")
        );
        source.selected_video = 1;
        assert_eq!(
            other_language.track_file(Track::Audio, "m4a"),
            source.selection().track_file(Track::Audio, "m4a")
        );
    }
}
