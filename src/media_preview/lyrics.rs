//! Source-provided lyrics only; bounded loading and timestamp-driven scrolling.
use super::*;
#[derive(Default)]
pub(super) struct Lyrics {
    local_path:Option<PathBuf>,
    waveform_selected:bool,
    source:Option<String>,
    pending:Option<mpsc::Receiver<Result<String,String>>>,
    lines:Vec<(f64,String)>,
    plain:String,
    error:Option<String>,
    active:Option<usize>,
}
fn parse(text:&str)->(Vec<(f64,String)>,String){
    let stamp=regex::Regex::new(r"\[(\d{1,3}):(\d{2}(?:\.\d{1,3})?)\]").unwrap();
    let mut lines=Vec::new();
    let offset=regex::Regex::new(r"(?i)\[offset:([+-]?\d+)\]").unwrap().captures(text).and_then(|c|c[1].parse::<f64>().ok()).unwrap_or(0.)/1000.;
    for line in text.lines().take(10000) {
        let lyric=stamp.replace_all(line,"").trim().to_owned();
        for c in stamp.captures_iter(line){
            if let (Ok(m),Ok(s))=(c[1].parse::<f64>(),c[2].parse::<f64>()) {
                if s<60. {lines.push(((m*60.+s+offset).max(0.),lyric.clone()));}
            }
        }
    }
    lines.sort_by(|a,b|a.0.total_cmp(&b.0));
    let plain=if lines.is_empty(){text.trim().to_owned()}else{String::new()};
    (lines,plain)
}
pub(super) struct DesktopLines<'a> {
    pub slide_remaining: f32,
    pub current: std::borrow::Cow<'a, str>,
    pub before: &'a [(f64, String)],
    pub after: &'a [(f64, String)],
}

impl DesktopLines<'_> {
    pub(super) fn single(text: String) -> Self {
        Self { slide_remaining: 0., current: text.into(), before: &[], after: &[] }
    }
}

impl Lyrics {
    pub(super) fn show_compact(&mut self,ui:&mut egui::Ui,position:f64)->bool {
        if !self.available(){return false;}
        if self.lines.is_empty(){return self.show(ui,position);}
        let rect=ui.available_rect_before_wrap();
        let index=self.lines.partition_point(|(time,_)|*time<=position).saturating_sub(1);
        let single=rect.height()<100.;
        let animated=ui.ctx().animate_value_with_time(ui.id().with("mini_lyric_position"),index as f32,0.2);
        for (i,(_,text)) in self.lines.iter().enumerate(){
            if single&&i!=index{continue;}
            let y=rect.center().y+if single{0.}else{(i as f32-animated)*38.};
            if y<rect.top()-25.||y>rect.bottom()+25.{continue;}
            let current=i==index;let color=if current{ui.visuals().text_color()}else{ui.visuals().text_color().gamma_multiply(0.45)};
            let galley=ui.painter().layout(text.clone(),egui::FontId::proportional(if current{18.}else{14.}),color,rect.width());
            let position=egui::pos2(rect.center().x-galley.size().x*0.5,y-galley.size().y*0.5);
            let text_rect=egui::Rect::from_min_size(position,galley.size()).intersect(rect);
            let fade=(rect.height()*0.25).min(28.).max(1.);
            let mut top=text_rect.top();
            while top<text_rect.bottom(){
                let bottom=(top+2.).min(text_rect.bottom());let middle=(top+bottom)*0.5;
                let alpha=((middle-rect.top()).min(rect.bottom()-middle)/fade).clamp(0.,1.);
                let band=egui::Rect::from_min_max(egui::pos2(rect.left(),top),egui::pos2(rect.right(),bottom));
                ui.painter().with_clip_rect(band.intersect(ui.clip_rect())).galley_with_override_text_color(position,galley.clone(),color.gamma_multiply(alpha));
                top=bottom;
            }
        }
        true
    }
    pub(super) fn available(&self)->bool{!self.lines.is_empty()||!self.plain.is_empty()}
    pub(super) fn selected(&self)->bool{self.available()&&!self.waveform_selected}
    pub(super) fn resolving(&self)->bool{self.pending.is_some()}
    pub(super) fn tabs(&mut self,ui:&mut egui::Ui){
        if !self.available(){return;}
        let mut selected=if self.waveform_selected{"info"}else{"lyrics"}.to_owned();
        if crate::theme::small_selector(ui,&mut selected,[("info","波形"),("lyrics","歌词")]){
            self.waveform_selected=selected=="info";self.active=None;
        }
    }
    pub(super) fn update_local(&mut self,path:&Path,ctx:&egui::Context){
        if self.local_path.as_deref()!=Some(path){
            *self=Self::default();self.local_path=Some(path.to_owned());
            let path=path.to_owned();let (tx,rx)=mpsc::channel();self.pending=Some(rx);let ctx=ctx.clone();
            std::thread::spawn(move||{
                use std::io::Read;
                let result=(||{
                    let file=std::fs::File::open(path.with_extension("lrc")).or_else(|_|std::fs::File::open(path.with_extension("LRC"))).map_err(|e|e.to_string())?;
                    let mut bytes=Vec::new();file.take(1024*1024+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
                    if bytes.len()>1024*1024{return Err("Lyrics exceed 1 MiB".into());}
                    Ok(String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_owned())
                })();let _=tx.send(result);ctx.request_repaint();
            });
        }
        self.poll();
    }
    pub(super) fn update(&mut self,source:Option<&str>,ctx:&egui::Context){
        if self.source.as_deref()!=source {
            *self=Self::default();self.source=source.map(str::to_owned);
            if let Some(source)=source {
                let source=source.to_owned();let (tx,rx)=mpsc::channel();self.pending=Some(rx);let ctx=ctx.clone();
                std::thread::spawn(move||{
                    let result=load_text(&source);let _=tx.send(result);ctx.request_repaint();
                });
            }
        }
        self.poll();
    }
    pub(super) fn desktop_lines(&mut self, position:f64, title:&str)->DesktopLines<'_> {
        self.poll();
        if self.lines.is_empty() {
            let text=if self.plain.is_empty(){
                format!("{} · {}", title, crate::localization::tr("无歌词"))
            } else { self.plain.lines().map(str::trim).filter(|s|!s.is_empty()).collect::<Vec<_>>().join("   ") };
            return DesktopLines::single(text);
        }
        let i=self.lines.partition_point(|(time,_)|*time<=position).saturating_sub(1);
        let start = self.lines[i].0;
        // Drive a short handoff from the playback clock, then hold the line still.
        let slide_remaining = if i == 0 {
            0.
        } else {
            let duration = self.lines.get(i+1).map_or(0.36, |(end,_)| ((end-start)*0.45).min(0.36));
            let t = ((position-start)/duration.max(0.001)).clamp(0.,1.);
            (1. - t*t*(3. - 2.*t)) as f32
        };
        DesktopLines {
            slide_remaining,
            current: self.lines[i].1.as_str().into(),
            before: &self.lines[..i],
            after: &self.lines[i+1..],
        }
    }
    fn poll(&mut self){
        if let Some(result)=self.pending.as_ref().and_then(|rx|rx.try_recv().ok()) {
            self.pending=None;match result {Ok(text)=>{(self.lines,self.plain)=parse(&text);},Err(error)=>self.error=Some(error)}
        }
    }
    pub(super) fn show(&mut self,ui:&mut egui::Ui,position:f64)->bool {
        if self.lines.is_empty()&&self.plain.is_empty(){return false;}
        if !self.plain.is_empty(){egui::ScrollArea::vertical().id_salt("plain_lyrics").show(ui,|ui|{ui.label(&self.plain);});return true;}
        let active=self.lines.partition_point(|(time,_)|*time<=position).checked_sub(1);
        let changed=active!=self.active;self.active=active;
        let height=ui.available_height();
        egui::ScrollArea::vertical().id_salt("timed_lyrics").auto_shrink([false,false]).show(ui,|ui|{
            ui.add_space(height*0.4);
            for (i,(_,text)) in self.lines.iter().enumerate(){
                let current=active==Some(i);
                // Off-screen lyrics must not rasterize the entire song into the
                // shared atlas every frame. Keep the row for scrolling, and only
                // lay out visible text (or the current row when following a seek).
                let row = egui::Rect::from_min_size(ui.cursor().min,egui::vec2(ui.available_width(),46.));
                if !(changed && current) && !ui.is_rect_visible(row.expand(46.)) {
                    ui.allocate_space(row.size());
                    continue;
                }
                let color=if current{ui.visuals().selection.stroke.color}else{ui.visuals().text_color().gamma_multiply(0.6)};
                let label=egui::Label::new(egui::RichText::new(if text.is_empty(){" "}else{text}).size(if current{24.}else{19.}).color(color)).halign(egui::Align::Center).wrap();
                let response=ui.add_sized([ui.available_width(),46.],label);
                if changed&&current{response.scroll_to_me(Some(egui::Align::Center));}
            }
            ui.add_space(height*0.4);
        });true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_lyrics_follow_seeks_and_clear_on_track_change() {
        let mut lyrics = Lyrics::default();
        lyrics.lines = parse("[00:00]A\n[00:05]B\n[00:10]C").0;
        lyrics.waveform_selected = true;
        assert_eq!(lyrics.desktop_lines(2.5, "song").slide_remaining, 0.);
        let middle = lyrics.desktop_lines(5., "song");
        assert_eq!(middle.slide_remaining, 1.);
        assert_eq!(middle.current, "B");
        assert_eq!(middle.before[0].1, "A");
        assert_eq!(middle.after[0].1, "C");
        assert!((lyrics.desktop_lines(5.18, "song").slide_remaining - 0.5).abs() < 0.001);
        assert_eq!(lyrics.desktop_lines(5.4, "song").slide_remaining, 0.);
        assert_eq!(lyrics.desktop_lines(9.99, "song").slide_remaining, 0.);
        assert_eq!(lyrics.desktop_lines(10., "song").slide_remaining, 1.);
        let end = lyrics.desktop_lines(12., "song");
        assert_eq!(end.before.len(), 2);
        assert!(end.after.is_empty());
        let start = lyrics.desktop_lines(1., "song");
        assert!(start.before.is_empty());
        assert_eq!(start.after.len(), 2);
        lyrics.lines.clear();
        let empty = lyrics.desktop_lines(0., "new");
        assert_eq!(empty.current, format!("new · {}", crate::localization::tr("无歌词")));
        assert!(empty.before.is_empty() && empty.after.is_empty());
    }
    #[test] fn local_sidecar_defaults_to_lyrics_and_keeps_manual_waveform_choice(){
        let root=std::env::temp_dir().join(format!("utv-lyrics-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&root).unwrap();let audio=root.join("song.mp3");
        std::fs::write(root.join("song.lrc"),"[00:01.00]line").unwrap();
        let mut lyrics=Lyrics::default();let ctx=egui::Context::default();
        lyrics.update_local(&audio,&ctx);
        let deadline=Instant::now()+Duration::from_secs(2);
        while lyrics.resolving()&&Instant::now()<deadline{std::thread::sleep(Duration::from_millis(10));lyrics.update_local(&audio,&ctx);}
        assert!(lyrics.selected());lyrics.waveform_selected=true;lyrics.update_local(&audio,&ctx);assert!(!lyrics.selected());
        lyrics.update_local(&root.join("missing.mp3"),&ctx);
        let deadline=Instant::now()+Duration::from_secs(2);
        while lyrics.resolving()&&Instant::now()<deadline{std::thread::sleep(Duration::from_millis(10));lyrics.poll();}
        assert!(!lyrics.available());std::fs::remove_dir_all(root).unwrap();
    }
    #[test] fn timestamps_multiple_tags_offset_and_plain_text(){
        let (lines,plain)=parse("[offset:-500]\n[00:02.00][00:04.500]line\n[00:01.00]first");
        assert!(plain.is_empty());assert_eq!(lines,vec![(0.5,"first".into()),(1.5,"line".into()),(4.,"line".into())]);
        assert_eq!(parse("plain lyrics").1,"plain lyrics");
    }
}

pub(super) fn load_text(source:&str)->Result<String,String>{

                        if source.len()>1024*1024{return Err("Lyrics exceed 1 MiB".into());}
                        if source.starts_with("http://")||source.starts_with("https://") {
                            use std::io::Read;
                            let client=reqwest::blocking::Client::builder().timeout(Duration::from_secs(15)).build().map_err(|e|e.to_string())?;
                            let response=client.get(source).send().and_then(|r|r.error_for_status()).map_err(|e|e.to_string())?;
                            let mut bytes=Vec::new();response.take(1024*1024+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
                            if bytes.len()>1024*1024{return Err("Lyrics exceed 1 MiB".into());}
                            let text=String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_owned();
                            if text.trim_start().starts_with('<'){return Err("Lyrics response is not text".into());}
                            Ok(text)
                        }else{Ok(source.to_owned())}
}
