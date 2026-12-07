//! Libass subtitle composition on a separate, bounded FFmpeg stream.
//! The worker never opens the media or owns its playback clock.
use super::*;
use std::sync::atomic::AtomicBool;

struct Frame {time:f64,image:Option<egui::ColorImage>}
struct Worker {
    child:Option<std::process::Child>,
    stop:Arc<AtomicBool>,
    frames:mpsc::Receiver<Frame>,
    errors:mpsc::Receiver<String>,
    size:[usize;2],
}
impl Drop for Worker {
    fn drop(&mut self){
        self.stop.store(true,Ordering::Relaxed);
        if let Some(mut child)=self.child.take(){std::thread::spawn(move||{let _=child.kill();let _=child.wait();});}
    }
}
#[derive(Default)]
pub(super) struct Overlay {
    source:Option<crate::subtitle_player::Render>,worker:Option<Worker>,
    pending:Option<Frame>,texture:Option<egui::TextureHandle>,
    last_position:Option<f64>,frame_time:Option<f64>,failed:bool,
}
fn size_for([width,height]:[usize;2])->[usize;2]{
    let scale=(1920.0/width.max(1) as f64).min(1080.0/height.max(1) as f64).min(1.0);
    [((width.max(1) as f64*scale).round() as usize).max(1),((height.max(1) as f64*scale).round() as usize).max(1)]
}
impl Overlay {
    pub fn set_source(&mut self,source:Option<crate::subtitle_player::Render>){self.suspend();self.source=source;self.failed=false;}
    pub fn suspend(&mut self){self.worker=None;self.pending=None;self.texture=None;self.last_position=None;self.frame_time=None;}
    fn start(&mut self,ctx:&egui::Context,ffmpeg:&Path,size:[usize;2],fps:f64,position:f64)->Result<(),String>{
        let Some(render)=self.source.clone() else{return Ok(());};
        let mut cmd=command(ffmpeg);
        cmd.args(["-nostdin","-v","error","-f","lavfi","-i"])
            .arg(format!("color=c=black@0.0:s={}x{}:r={fps},format=rgba,settb=AVTB",size[0],size[1]))
            .args(["-an","-vf"]).arg(render.overlay_filter(position))
            .args(["-filter_threads","1","-threads","1","-fps_mode","passthrough","-pix_fmt","rgba","-f","rawvideo","pipe:1"])
            .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child=cmd.spawn().map_err(|error|error.to_string())?;
        let mut stdout=child.stdout.take().ok_or("Subtitle renderer stdout unavailable")?;
        let stderr=child.stderr.take();let stop=Arc::new(AtomicBool::new(false));let cancelled=stop.clone();
        let (tx,frames)=mpsc::sync_channel(2);let (error_tx,errors)=mpsc::channel();
        let diagnostics=Arc::new(Mutex::new(String::new()));let error_text=diagnostics.clone();
        if let Some(stderr)=stderr{std::thread::spawn(move||{
            let mut reader=std::io::BufReader::new(stderr);let mut line=String::new();
            // ffmpeg -v error emits only diagnostics; bound retained data.
            while reader.read_line(&mut line).unwrap_or(0)>0 {
                *error_text.lock().unwrap()=line.chars().take(2048).collect();line.clear();
            }
        });}
        let ctx=ctx.clone();let viewport=ctx.viewport_id();
        std::thread::spawn(move||{
            let _asset=render;let mut index=0u64;let mut rgba=vec![0u8;size[0]*size[1]*4];
            while !cancelled.load(Ordering::Relaxed){
                if stdout.read_exact(&mut rgba).is_err(){
                    if !cancelled.load(Ordering::Relaxed){let _=error_tx.send(diagnostics.lock().unwrap().clone());ctx.request_repaint_of(viewport);}break;
                }
                if cancelled.load(Ordering::Relaxed){break;}
                // Libass blends onto transparent black, yielding premultiplied RGBA.
                let image=rgba.chunks_exact(4).any(|pixel|pixel[3]!=0).then(||egui::ColorImage::from_rgba_premultiplied(size,&rgba));
                if tx.send(Frame{time:position+index as f64/fps,image}).is_err(){break;}
                index+=1;ctx.request_repaint_of(viewport);
            }
        });
        self.worker=Some(Worker{child:Some(child),stop,frames,errors,size});Ok(())
    }
    pub fn paint(&mut self,ui:&egui::Ui,ffmpeg:&Path,video_size:[usize;2],fps:f64,position:f64,rect:egui::Rect,clip:egui::Rect,uv:egui::Rect)->Option<String>{
        if self.source.is_none() || self.failed || !position.is_finite() || !clip.is_positive(){return None;}
        let size=size_for(video_size);let fps=if fps.is_finite(){fps.clamp(1.0,30.0)}else{25.0};
        let jumped=self.last_position.is_some_and(|last|position<last-0.05 || position>last+0.5);
        if jumped || self.worker.as_ref().is_some_and(|worker|worker.size!=size){self.suspend();}
        self.last_position=Some(position);
        if self.worker.is_none(){if let Err(error)=self.start(ui.ctx(),ffmpeg,size,fps,position){self.failed=true;return Some(format!("{}: {error}",crate::localization::tr("字幕绘制失败")));}}
        let worker=self.worker.as_ref()?;
        if let Ok(error)=worker.errors.try_recv(){self.worker=None;self.texture=None;self.failed=true;crate::error_log::error("subtitle/overlay",&error);return Some(crate::localization::tr("字幕绘制失败").into());}
        let mut latest=None;
        for _ in 0..8 {
            let frame=if let Some(frame)=self.pending.take(){frame}else{match worker.frames.try_recv(){Ok(frame)=>frame,Err(_)=>break}};
            if frame.time>position+0.000_001 {self.pending=Some(frame);break;}
            latest=Some(frame);
        }
        if let Some(frame)=latest {
            self.frame_time=Some(frame.time);
            if let Some(image)=frame.image {
                if let Some(texture)=&mut self.texture{texture.set(image,egui::TextureOptions::LINEAR);}else{self.texture=Some(ui.ctx().load_texture("subtitle-overlay",image,egui::TextureOptions::LINEAR));}
            }else{self.texture=None;}
        }
        // Do not show a stale cue if the subtitle worker temporarily falls behind.
        if self.frame_time.is_some_and(|time|(position-time).abs()<=0.25){
            if let Some(texture)=&self.texture{ui.painter().with_clip_rect(clip).image(texture.id(),rect,uv,egui::Color32::WHITE);}
        }
        if self.frame_time.is_none(){ui.ctx().request_repaint_after(Duration::from_millis(30));}
        None
    }
}
#[cfg(test)]mod tests {
    use super::*;
    #[test]fn overlay_size_is_bounded_and_preserves_video_aspect(){
        assert_eq!(size_for([3840,2160]),[1920,1080]);assert_eq!(size_for([1280,720]),[1280,720]);assert_eq!(size_for([0,0]),[1,1]);
    }
}
