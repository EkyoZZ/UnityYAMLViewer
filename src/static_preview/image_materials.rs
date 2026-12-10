//! Original compatible uGUI Image materials, prepared off the UI thread.
use super::*;
use crate::render_system::scene as rs;
use std::time::Instant;
use std::sync::atomic::{AtomicUsize,Ordering};
type Loaded=Result<(Arc<rs::Material>,Arc<rs::Texture>,Vec<String>),String>;
struct Entry {receiver:Option<mpsc::Receiver<Loaded>>,loaded:Option<Loaded>}
#[derive(Default)]
pub(super) struct Cache {
    entries:HashMap<(PathBuf,PathBuf,Option<SystemTime>,Option<SystemTime>),Entry>,
    last:Option<Instant>,elapsed:f32,
    bytes:Arc<AtomicUsize>,
}
impl Cache {
    pub(super) fn tick(&mut self,advance:bool){let now=Instant::now();let dt=self.last.replace(now).map_or(0.,|last|(now-last).as_secs_f32().min(0.1));if advance{self.elapsed+=dt;}}
    pub(super) fn item(&mut self,quad:&Quad,doc:&Document,catalog:&Arc<HashMap<String,PathBuf>>,ctx:&egui::Context,issues:&mut Vec<String>)->Option<canvas_particles::Item>{
        let material_reference=field(&doc.text,"m_Material")?;
        let guid=reference(material_reference,"guid")?;
        let Some(material_path)=catalog.get(&guid.to_ascii_lowercase()) else{issues.push(format!("Image {}: material is not indexed",doc.file_id));return None};
        let image_path=quad.path.as_ref()?;
        let stamp=|p:&PathBuf|std::fs::metadata(p).ok().and_then(|m|m.modified().ok());
        let key=(material_path.clone(),image_path.clone(),stamp(material_path),stamp(image_path));
        if !self.entries.contains_key(&key){
            if self.entries.values().filter(|e|e.receiver.is_some()).count()>=2{ctx.request_repaint_after(std::time::Duration::from_millis(33));return None;}
            if self.entries.len()>=64{issues.push("UI Image material preview exceeds 64 cached variants".into());return None;}
            let (sender,receiver)=mpsc::channel();let path=material_path.clone();let image=image_path.clone();let catalog=catalog.clone();let repaint=ctx.clone();let bytes=self.bytes.clone();
            std::thread::spawn(move||{let result=load(&path,&image,&catalog,&bytes);let _=sender.send(result);repaint.request_repaint();});
            self.entries.insert(key.clone(),Entry{receiver:Some(receiver),loaded:None});
        }
        let entry=self.entries.get_mut(&key).unwrap();
        if let Some(receiver)=&entry.receiver{match receiver.try_recv(){Ok(result)=>{entry.loaded=Some(result);entry.receiver=None;},Err(mpsc::TryRecvError::Disconnected)=>{entry.loaded=Some(Err("Image material preparation stopped".into()));entry.receiver=None;},Err(mpsc::TryRecvError::Empty)=>return None}}
        let (material,texture,warnings)=match entry.loaded.as_ref()?{Ok(value)=>value,Err(error)=>{issues.push(format!("Image {}: {error}",doc.file_id));return None}};
        issues.extend(warnings.iter().cloned());
        let rgba=quad.tint.to_srgba_unmultiplied().map(|v|v as f32/255.);
        let vertices=(0..4).map(|i|rs::Vertex{position:[quad.points[i][0] as f32,quad.points[i][1] as f32,0.],uv:[quad.uv[i].x,1.-quad.uv[i].y],uv2:[0.;2],color:rgba,normal:[0.,0.,-1.],tangent:[1.,0.,0.,1.]}).collect::<Vec<_>>();
        let draw=rs::Draw{strict_shader:true,component:Arc::from(doc.file_id.as_str()),vertices:vertices.into(),indices:Arc::from([0,1,2,0,2,3]),object_to_world:Matrix::identity().0.map(|r|r.map(|v|v as f32)),material:material.clone(),main_texture:texture.clone()};
        Some(canvas_particles::Item::image(draw,self.elapsed))
    }
}
fn load(path:&PathBuf,image_path:&PathBuf,catalog:&HashMap<String,PathBuf>,budget:&AtomicUsize)->Loaded{
    let (material,warnings)=world::ui_image_material(path,catalog)?;
    let mut material=(*material).clone();material.textures.remove("_MainTex");
    let (w,h)=image::image_dimensions(image_path).map_err(|e|e.to_string())?;
    let pixels=(w as usize).checked_mul(h as usize).ok_or("Invalid Image dimensions")?;
    if pixels>16_777_216{return Err("Image material source exceeds 16 megapixels".into());}
    let bytes=pixels*4+material.textures.values().map(|t|t.rgba.len()).sum::<usize>();
    budget.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|n|n.checked_add(bytes).filter(|n|*n<=128*1024*1024)).map_err(|_|"UI Image material textures exceed 128 MiB")?;
    let result=(||{
    let reader=image::ImageReader::open(image_path).map_err(|e|e.to_string())?.with_guessed_format().map_err(|e|e.to_string())?;
    let mut reader=reader;let mut limits=image::Limits::default();limits.max_alloc=Some(64*1024*1024);reader.limits(limits);
    let mut image=reader.decode().map_err(|e|e.to_string())?.into_rgba8();image::imageops::flip_vertical_in_place(&mut image);let size=[image.width(),image.height()];
    if size[0] as usize*size[1] as usize>16_777_216{return Err("Image material source exceeds 16 megapixels".into());}
        let meta=std::fs::read_to_string(format!("{}.meta",image_path.display())).unwrap_or_default();
    let wrap=|key:&str|meta.lines().find_map(|line|line.trim().strip_prefix(&format!("{key}:")).and_then(|v|v.trim().parse::<i32>().ok()));
    let fallback=wrap("wrapMode").unwrap_or(0);let modes=["wrapU","wrapV"].map(|key|wrap(key).filter(|v|*v>=0).unwrap_or(fallback));
    if modes.iter().any(|v|!matches!(v,0|1)){return Err("Mirror texture wrapping is not implemented".into());}
    let texture=Arc::new(rs::Texture{size,rgba:image.into_raw().into(),repeat:modes.map(|v|v==0),revision:1});
    material.textures.insert("_MainTex".into(),texture.clone());
    Ok((Arc::new(material),texture,warnings))
    })();if result.is_err(){budget.fetch_sub(bytes,Ordering::Relaxed);}result
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    #[ignore="Requires UNITY_REMAINING_EFFECTS_CATALOG and the local g003 project"]
    fn real_image_distortion_material_preserves_uv_speeds_and_auxiliary_texture(){
        let path=std::env::var("UNITY_REMAINING_EFFECTS_CATALOG").unwrap();
        let catalog:HashMap<String,PathBuf>=serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let material=PathBuf::from("C:/Git/g003_client/Assets/Res/Materials/Effect/ui_water_07_ab_01.mat");
        let text=std::fs::read_to_string(&material).unwrap();
        let re=regex::Regex::new(r"(?s)- _MainTex:\s+m_Texture: \{fileID: \d+, guid: ([0-9a-f]+)").unwrap();
        let guid=&re.captures(&text).unwrap()[1];let source=&catalog[guid];let budget=AtomicUsize::new(0);
        let (material,texture,_)=load(&material,source,&catalog,&budget).unwrap();
        assert_eq!(material.uniforms.get("_MainTex_Vspeed"),Some(&rs::Uniform::Float(-0.4)));
        assert_eq!(material.uniforms.get("_R_Uspeed"),Some(&rs::Uniform::Float(-0.3)));
        assert!(material.textures.contains_key("_DistortionTex"));
        assert!(Arc::ptr_eq(&texture,&material.textures["_MainTex"]));
        assert!(material.program.vertex.contains("_Time")||material.program.fragment.contains("_Time"));
        assert!(budget.load(Ordering::Relaxed)>0);
    }
}
