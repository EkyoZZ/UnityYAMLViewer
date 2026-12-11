//! Bounded, deterministic scene/Prefab particle preview; no Unity scripts run.
use std::sync::Arc;
use crate::{animation_curves::ScalarSampler,gradient_property::GradientSampler,render_system::scene::{Draw,Vertex},static_preview::Matrix};
mod dynamics;
pub(crate) const MAX_PARTICLES:usize=4096;
pub(crate) fn section<'a>(text:&'a str,key:&str)->Option<&'a str>{
    let mut offset=0;let mut start=None;let mut indent=0;
    for line in text.split_inclusive('\n') {
        let trimmed=line.trim();let depth=line.len()-line.trim_start().len();
        if let Some(start)=start {if !trimmed.is_empty() && depth<=indent && !trimmed.starts_with('-'){return Some(&text[start..offset]);}}
        else if trimmed.strip_prefix(key).is_some_and(|v|v.starts_with(':')){start=Some(offset);indent=depth;}
        offset+=line.len();
    }start.map(|start|&text[start..])
}
fn value<'a>(text:&'a str,key:&str)->Option<&'a str>{section(text,key)?.lines().next()?.trim().split_once(':').map(|(_,v)|v.trim())}
fn num(text:&str,key:&str,default:f64)->Result<f64,String>{let v=value(text,key).map_or(Ok(default),|v|v.parse::<f64>().map_err(|_|format!("Invalid particle {key}")))?;if !v.is_finite(){return Err(format!("Non-finite particle {key}"));}Ok(v)}
fn enabled(text:&str)->bool{value(text,"enabled")==Some("1")}
// First scalar from Unity's seeded xorshift128 state. Native 2022.3 probes
// confirm this sample controls Start Delay; it must not depend on fileID.
fn start_delay_random(seed:u32)->f64{
    native_random_float(native_random_next(&mut native_random_state(seed)))
}
fn native_random_state(seed:u32)->[u32;4]{let mut state=[seed;4];for i in 1..4{state[i]=state[i-1].wrapping_mul(1812433253).wrapping_add(1);}state}
fn native_random_next(state:&mut [u32;4])->u32{let t=state[0]^(state[0]<<11);let next=state[3]^(state[3]>>19)^t^(t>>8);*state=[state[1],state[2],state[3],next];next}
fn native_random_float(value:u32)->f64{(value&0x7fffff) as f64/8388607.}
// Size-module stream offset verified against 296 native seeds at three ages
// and independent 006 exports. Other modules must not reuse this offset.
fn native_size_random(seed:u32)->f64{start_delay_random(seed.wrapping_add(0x8d2c8431))}
// Independently checked against native lifetime Color32 and controlled gradients.
fn native_color_random(seed:u32)->f64{start_delay_random(seed.wrapping_add(0x591bc05c))}
// Noise Size Amount has its own stream, independently measured using paired
// constant/random amount probes; it must not reuse lifetime-size randomness.
fn native_noise_size_random(seed:u32)->f64{start_delay_random(seed.wrapping_add(0x38683aaf))}
#[derive(Clone)]
struct InitialRandom {lanes:[[u32;4];4],lane:usize}
struct InitialSample {seed:u32,life:f64,size:[f64;3],rotation:f64,color:[f64;4]}
impl InitialRandom {
    fn new(seed:u32)->Self{Self{lanes:std::array::from_fn(|i|native_random_state(seed.wrapping_add(367*i as u32))),lane:0}}
    fn sample(&mut self,t:f64,life:&Scalar,size:&Scalar,size_axes:Option<[&Scalar;2]>,rotation:&Scalar,color:&Color)->InitialSample{
        let state=&mut self.lanes[self.lane];self.lane=(self.lane+1)%4;
        let seed=native_random_next(state);
        let scalar=|s:&Scalar,state:&mut [u32;4]|s.at(t,if matches!(s.mode,2|3){native_random_float(native_random_next(state))}else{0.});
        // Start Speed belongs to shape/velocity sampling, not this stream.
        let life=scalar(life,state);let x=scalar(size,state);
        let size=size_axes.map_or([x;3],|axes|[x,scalar(axes[0],state),scalar(axes[1],state)]);
        let rotation=scalar(rotation,state);
        let color=color.at(t,if matches!(color.mode,2|3){native_random_float(native_random_next(state))}else{0.});
        InitialSample{seed,life,size,rotation,color}
    }
}
fn list_items(text:&str)->Vec<&str>{let mut entries=Vec::new();let mut offset=0;for line in text.split_inclusive('\n'){if line.trim_start().starts_with("- serializedVersion:"){entries.push((offset,line.len()-line.trim_start().len()));}offset+=line.len();}let Some(indent)=entries.iter().map(|e|e.1).min() else{return Vec::new();};let starts=entries.iter().filter(|e|e.1==indent).map(|e|e.0).collect::<Vec<_>>();starts.iter().enumerate().map(|(i,start)|&text[*start..starts.get(i+1).copied().unwrap_or(text.len())]).collect()}
#[derive(Clone)]
struct Scalar {mode:u8,max:f64,min:f64,upper:Option<Arc<ScalarSampler>>,lower:Option<Arc<ScalarSampler>>}
impl Scalar {
    fn parse(text:Option<&str>,default:f64)->Result<Self,String>{let text=text.unwrap_or("");let mode=num(text,"minMaxState",0.0)? as u8;if mode>3{return Err("Unsupported particle MinMaxCurve mode".into());}let curve=|key|section(text,key).and_then(ScalarSampler::parse).map(Arc::new);let result=Self{mode,max:num(text,"scalar",default)?,min:num(text,"minScalar",default)?,upper:curve("maxCurve"),lower:curve("minCurve")};if (mode==1 || mode==2) && (result.upper.is_none() || (mode==2 && result.lower.is_none())){return Err("Particle curve data unavailable".into());}Ok(result)}
    fn is_constant(&self,value:f64)->bool{match self.mode{0=>self.max==value,3=>self.max==value&&self.min==value,1|2=>value==0.&&self.max==0.,_=>false}}
    fn at(&self,t:f64,r:f64)->f64{match self.mode{1=>self.max*self.upper.as_ref().unwrap().at(t),2=>{let a=self.lower.as_ref().unwrap().at(t)*self.max;let b=self.upper.as_ref().unwrap().at(t)*self.max;a+(b-a)*r},3=>self.min+(self.max-self.min)*r,_=>self.max}}
}
#[derive(Clone)]
struct Color {mode:u8,max:[f64;4],min:[f64;4],upper:Option<Arc<GradientSampler>>,lower:Option<Arc<GradientSampler>>}
impl Color {
    fn parse(text:Option<&str>)->Result<Self,String>{let text=text.unwrap_or("");let mode=num(text,"minMaxState",0.0)? as u8;if mode>3{return Err("Particle random-color gradient is not implemented".into());}let rgba=|key|value(text,key).and_then(|v|crate::inline_vector(v,&["r","g","b","a"])).map(|v|std::array::from_fn(|i|v[i])).unwrap_or([1.0;4]);let result=Self{mode,max:rgba("maxColor"),min:rgba("minColor"),upper:section(text,"maxGradient").and_then(GradientSampler::parse).map(Arc::new),lower:section(text,"minGradient").and_then(GradientSampler::parse).map(Arc::new)};if (mode==1||mode==3)&&(result.upper.is_none()||(mode==3&&result.lower.is_none())){return Err("Particle color gradient unavailable".into());}Ok(result)}
    fn at(&self,t:f64,r:f64)->[f64;4]{match self.mode{1=>self.upper.as_ref().unwrap().at(t),2=>std::array::from_fn(|i|self.min[i]+(self.max[i]-self.min[i])*r),3=>{let a=self.lower.as_ref().unwrap().at(t);let b=self.upper.as_ref().unwrap().at(t);std::array::from_fn(|i|a[i]+(b[i]-a[i])*r)},_=>self.max}}
}
#[derive(Clone)]
struct Sheet {x:u32,y:u32,single:bool,row:u32,random_row:bool,cycles:f64,fps:Option<f64>,frame:Scalar,start:Scalar}
impl Sheet {
    fn parse(text:&str)->Result<Self,String>{
        if num(text,"mode",0.)?!=0. || !matches!(num(text,"timeMode",0.)?,0.|2.) {return Err("Particle sprite-list / speed texture animation is not implemented".into());}
        let x=num(text,"tilesX",1.)?;let y=num(text,"tilesY",1.)?;
        if x<1.||y<1.||x>1024.||y>1024.||x.fract()!=0.||y.fract()!=0.{return Err("Invalid particle texture sheet grid".into());}
        let animation=num(text,"animationType",0.)?;let row_mode=num(text,"rowMode",if value(text,"randomRow")==Some("1"){1.}else{0.})?;
        if ![0.,1.].contains(&animation)||![0.,1.].contains(&row_mode){return Err("Particle mesh-index texture row is not implemented".into());}
        let mask=num(text,"uvChannelMask",-1.)? as i32;if mask&1==0{return Err("Particle texture animation does not target UV0".into());}
        Ok(Self{x:x as u32,y:y as u32,single:animation==1.,row:(num(text,"rowIndex",0.)?.max(0.) as u32).min(y as u32-1),random_row:row_mode==1.,cycles:num(text,"cycles",1.)?.max(0.),fps:if num(text,"timeMode",0.)?==2.{Some(num(text,"fps",30.)?.max(0.))}else{None},frame:Scalar::parse(section(text,"frameOverTime"),0.)?,start:Scalar::parse(section(text,"startFrame"),0.)?})
    }
    fn uv(&self,t:f64,r:f64,uv:[f32;2])->[f32;2]{self.uv_at(t,t,r,uv)}
    fn uv_at(&self,t:f64,age:f64,r:f64,uv:[f32;2])->[f32;2]{
        let count=if self.single{self.x}else{self.x*self.y};
        let cycle=t*self.cycles;let sample=if cycle>0. && cycle.fract()==0.{1.}else{cycle.fract()};
        let phase=(self.fps.map_or_else(||self.frame.at(sample,r),|fps|age*fps/count as f64)+self.start.at(0.,r)).rem_euclid(1.);
        let frame=((phase*count as f64).floor() as u32).min(count-1);
        let row=if self.single{if self.random_row{((r*self.y as f64) as u32).min(self.y-1)}else{self.row}}else{frame/self.x};
        // Unity starts at the top-left; source quad UVs use bottom-left.
        [(frame%self.x) as f32/self.x as f32+uv[0]/self.x as f32,(self.y-1-row) as f32/self.y as f32+uv[1]/self.y as f32]
    }
}
#[derive(Clone)]
struct Burst {time:f64,count:Scalar,cycles:usize,interval:f64,probability:f64}
#[derive(Clone)] struct Particle {birth:f64,life:f64,position:[f64;3],velocity:[f64;3],size:[f64;3],rotation:f64,rotation_xy:[f64;2],color:[f64;4],random:f64,native_seed:Option<u32>,trajectory:Option<Arc<Vec<dynamics::Sample>>>}
#[derive(Clone)]
struct Shape {kind:i32,radius:f64,length:f64,angle:f64,position:[f64;3],rotation:[f64;3],scale:[f64;3],thickness:f64,arc:f64,spread:f64}
#[derive(Clone)]
struct Trail {lifetime:Scalar,width:Scalar,color_life:Color,color_trail:Color,ratio:f64,inherit:bool,size_width:bool,size_lifetime:bool,die:bool}
impl Trail{
    fn parse(text:&str)->Result<Self,String>{
        if num(text,"mode",0.)?!=0.||!matches!(num(text,"textureMode",0.)?,0.|2.){return Err("Ribbon trails and tiled / per-segment-repeat trail textures are not implemented".into());}
        Ok(Self{lifetime:Scalar::parse(section(text,"lifetime"),1.)?,width:Scalar::parse(section(text,"widthOverTrail"),1.)?,color_life:Color::parse(section(text,"colorOverLifetime"))?,color_trail:Color::parse(section(text,"colorOverTrail"))?,ratio:num(text,"ratio",1.)?.clamp(0.,1.),inherit:num(text,"inheritParticleColor",1.)?!=0.,size_width:num(text,"sizeAffectsWidth",1.)?!=0.,size_lifetime:num(text,"sizeAffectsLifetime",0.)?!=0.,die:num(text,"dieWithParticles",1.)?!=0.})
    }
}
#[derive(Clone)]
struct WarmState {native_initial:Option<InitialRandom>,time:f64,remaining:f64,fraction:f64,seed:u64,started:bool,particles:Vec<Particle>,dead_trails:Vec<Particle>}
#[derive(Clone)]
pub(crate) struct Emitter {
    pub id:String,pub warnings:Vec<String>,native_initial:Option<InitialRandom>,sheet:Option<Sheet>,matrix:Matrix,duration:f64,delay:f64,speed:f64,looping:bool,max:usize,seed:u64,initial_seed:u64,
    lifetime:Scalar,start_speed:Scalar,size:Scalar,size_y:Option<Scalar>,size_z:Option<Scalar>,rotation:Scalar,rotation_x:Option<Scalar>,rotation_y:Option<Scalar>,color:Color,gravity:Scalar,rate:Scalar,bursts:Vec<Burst>,shape:Option<Shape>,size_life:Option<Scalar>,size_life_y:Option<Scalar>,size_life_z:Option<Scalar>,color_life:Option<Color>,rotation_life:Option<Scalar>,rotation_life_xy:Option<[Scalar;2]>,force:Option<dynamics::Force>,velocity_life:Option<([Scalar;3],bool)>,stretch:Option<[f64;2]>,limit:Option<dynamics::Limit>,noise:Option<dynamics::Noise>,orbital:Option<dynamics::Orbit>,speed_modifier:Option<Scalar>,
    time:f64,playback_elapsed:f64,remaining:f64,emission_fraction:f64,particles:Vec<Particle>,dead_trails:Vec<Particle>,trail:Option<Trail>,started:bool,scale_size:bool,local_scale:Option<[f64;3]>,mesh_mode:bool,mesh_local:bool,billboard_alignment:u8,vertical_billboard:bool,pivot:[f64;3],active:bool,warm:Option<WarmState>,
}
impl Emitter {
    /// A thumbnail has a smaller simulation budget than the full preview.
    pub(crate) fn limit_thumbnail_particles(&mut self, limit: usize) {
        self.max = self.max.min(limit);
        self.particles.truncate(self.max);
        self.dead_trails.truncate(self.max);
        if let Some(warm) = &mut self.warm { warm.particles.truncate(self.max); warm.dead_trails.truncate(self.max); }
    }
    pub(crate) fn restart_finished_thumbnail(&mut self) {
        if !self.looping && self.time>self.delay+self.duration && self.particles.is_empty() && self.dead_trails.is_empty(){self.restart();}
    }
    pub(crate) fn set_damping_reference_step(&mut self,step:f64){
        if !step.is_finite()||!(0.001..=1.).contains(&step){return;}
        if let Some(limit)=&mut self.limit{if limit.reference_step!=step{limit.reference_step=step;self.rebuild_trajectories();}}
    }
    fn random_value(&self,base:f64,channel:u64)->f64{
        // Keep accepted mesh sampling stable while separating billboard properties.
        if self.mesh_mode{return base;}
        let mut v=base.to_bits().wrapping_add(channel.wrapping_mul(0x9e3779b97f4a7c15));
        v=(v^(v>>30)).wrapping_mul(0xbf58476d1ce4e5b9);v=(v^(v>>27)).wrapping_mul(0x94d049bb133111eb);v^=v>>31;
        (v>>11) as f64/(1u64<<53) as f64
    }
    pub(crate) fn draw_trails(&self,template:&Draw,axes:[[f32;3];2])->Draw{
        let mut vertices=Vec::new();let mut indices=Vec::new();
        if let Some(trail)=&self.trail{
            for p in self.particles.iter().chain(self.dead_trails.iter()).filter(|p|p.random<trail.ratio){
                let age=(self.time-p.birth).max(0.);let size=self.particle_size(p,(age/p.life).clamp(0.,1.));
                let duration=(trail.lifetime.at(0.,p.random)*p.life*if trail.size_lifetime{size[0]}else{1.}).clamp(0.,120.);
                let start=(age-duration).max(0.);let end=age.min(p.life);if end<=start{continue;}
                if vertices.len()+130>262144{break;}
                let point=|time:f64|{let offset=self.motion(p,time).0;std::array::from_fn::<_,3,_>(|i|self.matrix.0[i][3]+offset[i])};
                let first=point(start);let last=point(end);
                if (0..3).map(|i|(last[i]-first[i]).powi(2)).sum::<f64>()<1e-12{continue;}
                let normal=cross(axes[0].map(f64::from),axes[1].map(f64::from));let base=vertices.len() as u32;
                let count=((end-start)*60.).ceil().clamp(1.,64.) as usize;
                for i in 0..=count{
                    let u=i as f64/count as f64;let time=start+(end-start)*u;let center=point(time);let direction=self.motion(p,time).1;
                    let side=cross(normal,direction);let length=side.iter().map(|v|v*v).sum::<f64>().sqrt();let side=if length>1e-12{side.map(|v|v/length)}else{axes[0].map(f64::from)};
                    let width=trail.width.at(1.-u,p.random).max(0.)*if trail.size_width{size[0]*self.draw_scale()[0]}else{1.};
                    let life_color=trail.color_life.at((age/p.life).clamp(0.,1.),p.random);let along=trail.color_trail.at(1.-u,p.random);
                    let color=std::array::from_fn(|a|(life_color[a]*along[a]*if trail.inherit{p.color[a]*self.color_life_at(p,(age/p.life).clamp(0.,1.))[a]}else{1.}).clamp(0.,1.) as f32);
                    for (sign,v) in [(-0.5,0.),(0.5,1.)]{vertices.push(Vertex{position:std::array::from_fn(|a|(center[a]+side[a]*width*sign) as f32),uv:[u as f32,v],uv2:[0.;2],color,normal:normal.map(|v|v as f32),tangent:[1.,0.,0.,1.]});}
                    if i>0{let j=base+(i*2) as u32;indices.extend([j-2,j-1,j,j-1,j+1,j]);}
                }
            }
        }
        Draw{vertices:vertices.into(),indices:indices.into(),object_to_world:Matrix::identity().0.map(|r|r.map(|v|v as f32)),..template.clone()}
    }
    pub(crate) fn set_local_scale(&mut self,scale:[f64;3]){if self.local_scale.is_some(){let next=Some(scale.map(f64::abs));if next!=self.local_scale{self.local_scale=next;self.rebuild_trajectories();}}}
    fn draw_scale(&self)->[f64;3]{if !self.scale_size{[1.;3]}else{self.local_scale.unwrap_or_else(||std::array::from_fn(|a|(0..3).map(|i|self.matrix.0[i][a].powi(2)).sum::<f64>().sqrt()))}}
    fn transform_offset(&self,p:[f64;3])->[f64;3]{
        std::array::from_fn(|i|(0..3).map(|j|{let scale=self.local_scale.map_or(1.,|local|{let length=(0..3).map(|i|self.matrix.0[i][j].powi(2)).sum::<f64>().sqrt();if length>1e-12{local[j]/length}else{0.}});self.matrix.0[i][j]*p[j]*scale}).sum())
    }
    fn motion(&self,p:&Particle,age:f64)->([f64;3],[f64;3]){
        if let Some(samples)=&p.trajectory {
            let at=(age/p.life).clamp(0.,1.)*(samples.len()-1) as f64;
            let i=(at.floor() as usize).min(samples.len()-2);let fraction=(at-i as f64).clamp(0.,1.);
            let a=samples[i];let b=samples[i+1];
            let interpolate=|a:[f32;3],b:[f32;3]|std::array::from_fn(|j|a[j] as f64+(b[j] as f64-a[j] as f64)*fraction);
            return (interpolate(a.position,b.position),interpolate(a.velocity,b.velocity));
        }
        let mut offset=self.transform_offset(std::array::from_fn(|i|p.position[i]+p.velocity[i]*age));
        let mut velocity=self.transform_offset(p.velocity);
        if let Some((curves,world))=&self.velocity_life {
            let t=(age/p.life).clamp(0.,1.);
            let current=std::array::from_fn(|i|curves[i].at(t,p.random));
            let integral=std::array::from_fn(|i|if matches!(curves[i].mode,0|3){current[i]*age}else{(0..16).map(|j|curves[i].at(t*(j as f64+0.5)/16.,p.random)*age/16.).sum()});
            let (current,integral)=if *world{(current,integral)}else{(self.transform_offset(current),self.transform_offset(integral))};
            for i in 0..3{offset[i]+=integral[i];velocity[i]+=current[i];}
        }
        let gravity=9.81*self.gravity.at(0.,self.random_value(p.random,15));
        offset[1]-=0.5*gravity*age*age;velocity[1]-=gravity*age;
        (offset,velocity)
    }
    fn rotate_offset(&self,v:[f64;3])->[f64;3]{
        std::array::from_fn(|i|(0..3).map(|j|{let length=(0..3).map(|k|self.matrix.0[k][j].powi(2)).sum::<f64>().sqrt().max(1e-12);self.matrix.0[i][j]/length*v[j]}).sum())
    }
    fn unrotate(&self,v:[f64;3])->[f64;3]{
        std::array::from_fn(|j|{let length=(0..3).map(|k|self.matrix.0[k][j].powi(2)).sum::<f64>().sqrt().max(1e-12);(0..3).map(|i|self.matrix.0[i][j]/length*v[i]).sum()})
    }
    fn particle_size(&self,p:&Particle,t:f64)->[f64;3]{
        let factor=self.noise_appearance(p,t*p.life).1;let size=self.particle_size_without_noise(p,t);std::array::from_fn(|i|size[i]*factor[i])
    }
    fn noise_appearance(&self,p:&Particle,age:f64)->(f64,[f64;3]){
        let Some(noise)=&self.noise else{return (0.,[1.;3]);};
        // Appearance is simulated once per step, then interpolated. Re-sampling
        // the spatial field while drawing can cross several noise cells between
        // snapshots and create extra size/rotation flashes.
        if let Some(samples)=&p.trajectory{
            let at=(age/p.life).clamp(0.,1.)*(samples.len()-1) as f64;
            let i=(at.floor() as usize).min(samples.len()-2);let fraction=(at-i as f64).clamp(0.,1.);
            let a=samples[i].appearance;let b=samples[i+1].appearance;
            return (a[0] as f64+(b[0] as f64-a[0] as f64)*fraction,std::array::from_fn(|i|a[i+1] as f64+(b[i+1] as f64-a[i+1] as f64)*fraction));
        }
        noise.appearance(p,age,self.motion(p,age).0,self.size_y.is_some())
    }
    fn color_life_at(&self,p:&Particle,t:f64)->[f64;4]{
        self.color_life.as_ref().map_or([1.;4],|color|color.at(t,p.native_seed.map_or_else(||self.random_value(p.random,10),native_color_random)))
    }
    fn particle_size_without_noise(&self,p:&Particle,t:f64)->[f64;3]{
        let main=self.size_life.as_ref();let curves=[main,self.size_life_y.as_ref().or(main),self.size_life_z.as_ref().or(main)];
        std::array::from_fn(|i|p.size[i]*curves[i].map_or(1.,|c|c.at(t,p.native_seed.map_or_else(||self.random_value(p.random,11+if self.size_life_y.is_some(){i as u64}else{0}),native_size_random))).max(0.))
    }
    fn draw_mesh(&self,template:&Draw)->Draw{
        let mut vertices=Vec::new();let mut indices=Vec::new();let scale=self.draw_scale();
        // Mesh particle size is a scale factor. Renderer pivot is relative to
        // the resulting physical mesh width/height/depth, not a unit quad.
        // Renderer depth pivot uses the opposite direction to mesh-local Z;
        let mut min=[f64::INFINITY;3];let mut max=[f64::NEG_INFINITY;3];
        for v in template.vertices.iter(){for i in 0..3{min[i]=min[i].min(v.position[i] as f64);max[i]=max[i].max(v.position[i] as f64);}}
        let pivot: [f64;3]=std::array::from_fn(|i|if min[i].is_finite()&&max[i].is_finite(){self.pivot[i]*(max[i]-min[i])*if i==2{-1.}else{1.}}else{0.});
        for p in &self.particles{
            if vertices.len()+template.vertices.len()>262144||indices.len()+template.indices.len()>1572864{break;}
            let age=(self.time-p.birth).max(0.);let t=(age/p.life).clamp(0.,1.);
            let size=self.particle_size(p,t);let center=self.motion(p,age).0;
            let rotation=p.rotation+self.noise_appearance(p,age).0+self.rotation_life.as_ref().map_or(0.,|c|{let step=t/16.;(0..16).map(|i|c.at((i as f64+0.5)*step,p.random)*step*p.life).sum::<f64>()});
            let euler=self.mesh_euler(p,rotation);
            let orient=|v:[f64;3]|{if self.mesh_local{std::array::from_fn(|i|(0..3).map(|j|{let length=(0..3).map(|k|self.matrix.0[k][j].powi(2)).sum::<f64>().sqrt();self.matrix.0[i][j]/length.max(1e-12)*v[j]}).sum())}else{v}};
            let color=self.color_life_at(p,t);let start=vertices.len() as u32;
            for v in template.vertices.iter(){
                let rotated=rotate(std::array::from_fn(|i|(v.position[i] as f64+pivot[i])*size[i]),euler);
                let offset=orient(std::array::from_fn(|i|rotated[i]*scale[i]));
                let rotated_normal=rotate(std::array::from_fn(|i|v.normal[i] as f64/size[i].abs().max(1e-12)),euler);
                let n=orient(std::array::from_fn(|i|rotated_normal[i]/scale[i].abs().max(1e-12)));let length=n.iter().map(|v|v*v).sum::<f64>().sqrt().max(1e-12);
                let rotated_tangent=rotate(std::array::from_fn(|i|v.tangent[i] as f64*size[i]),euler);
                let tangent=orient(std::array::from_fn(|i|rotated_tangent[i]*scale[i]));
                let tangent_length=tangent.iter().map(|v|v*v).sum::<f64>().sqrt().max(1e-12);let tangent=tangent.map(|v|v/tangent_length);
                vertices.push(Vertex{position:std::array::from_fn(|i|(self.matrix.0[i][3]+center[i]+offset[i]) as f32),
                    uv:self.sheet.as_ref().map_or(v.uv,|sheet|sheet.uv_at(t,age,p.random,v.uv)),uv2:v.uv2,color:std::array::from_fn(|i|v.color[i]*(p.color[i]*color[i]).clamp(0.,1.) as f32),normal:n.map(|v|(v/length) as f32),tangent:[tangent[0] as f32,tangent[1] as f32,tangent[2] as f32,v.tangent[3]]});
            }
            indices.extend(template.indices.iter().map(|i|start+i));
        }
        Draw{vertices:vertices.into(),indices:indices.into(),object_to_world:Matrix::identity().0.map(|r|r.map(|v|v as f32)),..template.clone()}
    }
    fn mesh_euler(&self,p:&Particle,z:f64)->[f64;3]{
        // Native Mesh BakeMesh uses positive Euler angles. Billboard's clockwise
        // Z convention must not be applied to Mesh geometry.
        let xy=self.rotation_life_xy_at(p,(self.time-p.birth).max(0.));
        if self.rotation_x.is_some(){[p.rotation_xy[0]+xy[0],p.rotation_xy[1]+xy[1],z]}else{[xy[0],xy[1],z]}
    }
    fn rotation_life_xy_at(&self,p:&Particle,age:f64)->[f64;2]{
        self.rotation_life_xy.as_ref().map_or([0.;2],|curves|{
            let t=(age/p.life).clamp(0.,1.);let step=t/16.;
            curves.each_ref().map(|c|(0..16).map(|i|c.at((i as f64+0.5)*step,p.random)*step*p.life).sum())
        })
    }
    pub(crate) fn canvas_transform(&mut self, matrix: Matrix) {
        let changed=self.matrix.0!=matrix.0||!self.scale_size;
        self.matrix = matrix;
        self.scale_size = true;
        if changed{self.rebuild_trajectories();}
    }

    pub(crate) fn stop(&mut self) { self.restart();self.active = false; self.particles.clear(); }
    pub(crate) fn playback_elapsed(&self)->f32{self.playback_elapsed as f32}

    pub(crate) fn elapsed(&self) -> f32 { self.time as f32 }
    pub(crate) fn is_playing(&self) -> bool { self.active }
    pub(crate) fn particle_count(&self) -> usize { self.particles.len() }

    pub fn bounds_radius(&self)->f64{let maximum=|s:&Scalar|(0..=8).flat_map(|i|[s.at(i as f64/8.0,0.0).abs(),s.at(i as f64/8.0,1.0).abs()]).fold(0.0,f64::max);let shape=self.shape.as_ref().map_or(0.0,|s|s.radius+s.position.iter().map(|v|v.abs()).sum::<f64>()+s.scale.iter().map(|v|v.abs()).fold(0.0,f64::max));(maximum(&self.size)+(maximum(&self.start_speed)+self.velocity_life.as_ref().map_or(0.,|(axes,_)|axes.iter().map(|axis|maximum(axis)).sum::<f64>()))*maximum(&self.lifetime).min(120.0)+shape+self.noise.as_ref().map_or(0.,|noise|noise.travel_bound(maximum(&self.lifetime).min(120.)))+self.force.as_ref().map_or(0.,|force|force.travel_bound(maximum(&self.lifetime).min(120.)))).clamp(1.0,10000.0)}
    pub fn parse(id:String,text:&str,renderer:&str,matrix:Matrix)->Result<Self,String>{
        let mode=num(renderer,"m_RenderMode",0.0)?;let alignment=num(renderer,"m_RenderAlignment",0.0)?;if !((matches!(mode,0.0|1.0|3.0)&&matches!(alignment,0.0|1.0|2.0))||(mode==4.0&&matches!(alignment,1.0|2.0))){return Err("Particle preview supports View/World/Local Billboard, basic Stretched / Vertical Billboard or World/Local Mesh rendering".into());}
        if num(renderer,"m_UseCustomVertexStreams",0.0)?!=0.0{return Err("Particle Custom Vertex Streams are not implemented".into());}
        if num(text,"ringBufferMode",0.0)?!=0.0{return Err("Particle ring buffer is not implemented".into());}
        if num(text,"moveWithTransform",0.0)?==2.0{return Err("Custom particle simulation transform is not implemented".into());}
        let scaling=num(text,"scalingMode",0.0)?;if !matches!(scaling,0.0|1.0|2.0){return Err("Invalid particle scaling mode".into());}
        let initial=section(text,"InitialModule").ok_or("Missing particle InitialModule")?;
        let rotation3d=num(initial,"rotation3D",0.)?!=0.;if rotation3d&&mode!=4.{return Err("3D start rotation currently requires Mesh particle rendering".into());}
        let duration=num(text,"lengthInSec",5.0)?;if duration<0.001 || duration>3600.0{return Err("Particle duration outside preview range 0.001..3600 seconds".into());}
        if mode==1. && (num(renderer,"m_FreeformStretching",0.)?!=0. || num(renderer,"m_CameraVelocityScale",0.)?!=0.){return Err("Freeform / camera-motion particle stretching is not implemented".into());}
        let mut warnings=Vec::new();
        let limit=section(text,"ClampVelocityModule").filter(|v|enabled(v)).map(dynamics::Limit::parse).transpose()?;
        let force=section(text,"ForceModule").filter(|v|enabled(v)).map(dynamics::Force::parse).transpose()?;
        let noise=section(text,"NoiseModule").filter(|v|enabled(v)).map(dynamics::Noise::parse).transpose()?;
        if limit.is_some()||noise.is_some(){warnings.push(format!("Particle {id}: damping / curl noise use deterministic preview approximations; native Unity trajectories may differ"));}
        let orbital=section(text,"VelocityModule").filter(|v|enabled(v)).map(dynamics::Orbit::parse).transpose()?.flatten();
        let speed_modifier=section(text,"VelocityModule").filter(|v|enabled(v)).map(|v|Scalar::parse(section(v,"speedModifier"),1.)).transpose()?.filter(|v|!v.is_constant(1.));
        let velocity_life=section(text,"VelocityModule").filter(|v|enabled(v)).and_then(|v|{
            let parse=(||->Result<_,String>{
                Ok(([Scalar::parse(section(v,"x"),0.)?,Scalar::parse(section(v,"y"),0.)?,Scalar::parse(section(v,"z"),0.)?],num(v,"inWorldSpace",0.)?!=0.))
            })();match parse{Ok(v)=>Some(v),Err(e)=>{warnings.push(format!("Particle {id}: {e}"));None}}
        });
        for line in text.lines().filter(|l|l.starts_with("  ") && !l.starts_with("   ") && l.trim().ends_with("Module:")) {let key=line.trim().trim_end_matches(':');if !matches!(key,"InitialModule"|"EmissionModule"|"ShapeModule"|"SizeModule"|"ColorModule"|"RotationModule"|"UVModule"|"TrailModule"|"VelocityModule"|"ClampVelocityModule"|"NoiseModule"|"ForceModule") && section(text,key).is_some_and(enabled){warnings.push(format!("Particle {id}: {key} is not reproduced"));}}
        let trail=section(text,"TrailModule").filter(|v|enabled(v)).and_then(|v|match Trail::parse(v){Ok(trail)=>Some(trail),Err(error)=>{warnings.push(format!("Particle {id}: {error}"));None}});
        if trail.is_some(){warnings.push(format!("Particle {id}: Trails follow simulated particle motion; scripted emitter movement is not reproduced"));}
        let sheet=section(text,"UVModule").filter(|v|enabled(v)).and_then(|v|match Sheet::parse(v){Ok(sheet)=>Some(sheet),Err(error)=>{warnings.push(format!("Particle {id}: {error}"));None}});
        let emission=section(text,"EmissionModule").filter(|v|enabled(v)).unwrap_or("");
        if Scalar::parse(section(emission,"rateOverDistance"),0.0)?.at(0.0,0.5)!=0.0{warnings.push(format!("Particle {id}: rate over distance requires emitter motion and is not reproduced"));}
        let mut bursts=Vec::new();
        if let Some(list)=section(emission,"m_Bursts") {for block in list_items(list){if bursts.len()>=64{return Err("Particle burst count exceeds 64".into());}let time=num(block,"time",0.0)?;let cycles=num(block,"cycleCount",1.0)? as usize;let interval=num(block,"repeatInterval",0.01)?;if time<0.0 || cycles>256 || interval<=0.0{return Err("Particle burst schedule exceeds preview limits".into());}bursts.push(Burst{time,count:Scalar::parse(section(block,"countCurve"),1.0)?,cycles,interval,probability:num(block,"probability",1.0)?.clamp(0.0,1.0)});}}
        let vector=|text:&str,key:&str,default:[f64;3]|->Result<[f64;3],String>{let result=value(text,key).and_then(|v|crate::inline_vector(v,&["x","y","z"])).map(|v|[v[0],v[1],v[2]]).unwrap_or(default);if result.iter().any(|v|!v.is_finite()){return Err(format!("Invalid particle vector {key}"));}Ok(result)};
        let shape=if let Some(shape)=section(text,"ShapeModule").filter(|v|enabled(v)){let kind=num(shape,"type",0.0)? as i32;if !matches!(kind,0|2|4|5|8|10|18){return Err(format!("Particle shape {kind} is not implemented"));}if num(shape,"alignToDirection",0.0)?!=0.0{return Err("Particle shape direction alignment is not implemented".into());}Some(Shape{kind,length:num(shape,"length",1.0)?.max(0.0),radius:if value(shape,"radius")==Some(""){let radius=section(shape,"radius").unwrap();if num(radius,"mode",0.0)?!=0.0{return Err("Animated particle shape radius is not implemented".into());}num(radius,"value",1.0)?.max(0.0)}else{num(shape,"radius",1.0)?.max(0.0)},angle:num(shape,"angle",25.0)?.to_radians(),position:vector(shape,"m_Position",[0.0;3])?,rotation:vector(shape,"m_Rotation",[0.0;3])?.map(f64::to_radians),scale:vector(shape,"m_Scale",[1.0;3])?,thickness:num(shape,"radiusThickness",1.0)?.clamp(0.0,1.0),arc:num(section(shape,"arc").unwrap_or(""),"value",360.)?.to_radians(),spread:num(section(shape,"arc").unwrap_or(""),"spread",0.)?})}else{None};
        if let Some(shape)=section(text,"ShapeModule").filter(|v|enabled(v)){if let Some(arc)=section(shape,"arc"){if num(arc,"mode",0.0)?!=0.0 || !(0.0..=360.0).contains(&num(arc,"value",360.0)?) || !(0.0..=1.0).contains(&num(arc,"spread",0.0)?){return Err("Animated or invalid particle shape arc is not implemented".into());}}for key in ["randomDirectionAmount","sphericalDirectionAmount","randomPositionAmount"]{if num(shape,key,0.0)?!=0.0{return Err(format!("Particle shape {key} is not implemented"));}}}
        let rotation_life_xy=section(text,"RotationModule").filter(|v|enabled(v)&&value(v,"separateAxes")==Some("1")).map(|v|Ok::<_,String>([Scalar::parse(section(v,"x"),0.)?,Scalar::parse(section(v,"y"),0.)?])).transpose()?;
        let module_scalar=|module,key|section(text,module).filter(|v|enabled(v)).map(|v|Scalar::parse(section(v,key),1.0)).transpose();
        let separate_size=section(text,"SizeModule").filter(|v|enabled(v)).is_some_and(|v|value(v,"separateAxes")==Some("1"));
        let gravity=Scalar::parse(section(initial,"gravityModifier"),0.0)?;if !matches!(gravity.mode,0|3){return Err("Particle gravity curves are not implemented".into());}
        let delay=Scalar::parse(section(text,"startDelay"),0.0)?;if !matches!(delay.mode,0|3){return Err("Curve-based particle start delay is not implemented".into());}
        let seed=num(text,"randomSeed",1.0)?.max(1.0) as u64;
        let delay_random=start_delay_random(seed as u32);
        let delay=delay.at(0.,delay_random).max(0.);
        let max=num(initial,"maxNumParticles",1000.0)?;if max<0.0{return Err("Invalid particle maximum count".into());}if max>MAX_PARTICLES as f64{warnings.push(format!("Particle {id}: max particles capped at {MAX_PARTICLES}"));}
        if num(text,"autoRandomSeed",0.0)?!=0.0{warnings.push(format!("Particle {id}: preview uses a fixed seed for repeatable replay"));}
        let speed=num(text,"simulationSpeed",1.0)?;if !(0.0..=2.0).contains(&speed){return Err("Particle simulation speed outside preview range 0..2".into());}
        let mut emitter=Self{id,warnings,native_initial:None,sheet,matrix,duration,delay,speed,looping:num(text,"looping",1.0)?!=0.0,max:(max as usize).min(MAX_PARTICLES),seed,initial_seed:seed,lifetime:Scalar::parse(section(initial,"startLifetime"),5.0)?,start_speed:Scalar::parse(section(initial,"startSpeed"),5.0)?,size:Scalar::parse(section(initial,"startSize"),1.0)?,size_y:if num(initial,"size3D",0.0)?!=0.0 {Some(Scalar::parse(section(initial,"startSizeY"),1.0)?)}else{None},size_z:if num(initial,"size3D",0.)?!=0.{Some(Scalar::parse(section(initial,"startSizeZ"),1.)?)}else{None},rotation:Scalar::parse(section(initial,"startRotation"),0.0)?,rotation_x:if rotation3d{Some(Scalar::parse(section(initial,"startRotationX"),0.)?)}else{None},rotation_y:if rotation3d{Some(Scalar::parse(section(initial,"startRotationY"),0.)?)}else{None},color:Color::parse(section(initial,"startColor"))?,gravity,rate:Scalar::parse(section(emission,"rateOverTime"),0.0)?,bursts,shape,size_life:module_scalar("SizeModule","curve")?,size_life_y:if separate_size{module_scalar("SizeModule","y")?}else{None},size_life_z:if separate_size{module_scalar("SizeModule","z")?}else{None},color_life:section(text,"ColorModule").filter(|v|enabled(v)).map(|v|Color::parse(section(v,"gradient"))).transpose()?,rotation_life:module_scalar("RotationModule","curve")?,rotation_life_xy,force,velocity_life,limit,noise,orbital,speed_modifier,stretch:if mode==1.{Some([num(renderer,"m_LengthScale",2.)?.max(0.),num(renderer,"m_VelocityScale",0.)?.max(0.)])}else{None},time:0.0,playback_elapsed:0.0,remaining:0.0,emission_fraction:0.0,particles:Vec::new(),dead_trails:Vec::new(),trail,started:false,scale_size:scaling!=2.0,local_scale:if scaling==1.{Some([1.;3])}else{None},mesh_mode:mode==4.,mesh_local:alignment==2.,billboard_alignment:alignment as u8,vertical_billboard:mode==3.,pivot:vector(renderer,"m_Pivot",[0.0;3])?,active:num(text,"playOnAwake",1.0)?!=0.0,warm:None};
        // Initial-property sampling does not depend on the lifetime size module.
        // Native probes cover uniform, unflipped Billboard particles.
        if !emitter.mesh_mode && !rotation3d && !separate_size && num(initial,"randomizeRotationDirection",0.)?==0. {emitter.native_initial=Some(InitialRandom::new(seed as u32));}
        if num(text,"prewarm",0.0)?!=0.0 && emitter.looping {
            if emitter.speed<=0.0 || emitter.duration>60.0 || emitter.duration*60.0*emitter.max as f64>2_000_000.0{return Err("Particle prewarm exceeds 60-second / 2,000,000 particle-step budget".into());}
            let active=emitter.active;emitter.active=true;
            for _ in 0..=(emitter.duration*60.0).ceil() as usize {if emitter.time+1e-8>=emitter.duration{break;}emitter.advance((1.0/60.0)/emitter.speed);}
            emitter.warm=Some(WarmState{native_initial:emitter.native_initial.clone(),time:emitter.time,remaining:emitter.remaining,fraction:emitter.emission_fraction,seed:emitter.seed,started:emitter.started,particles:emitter.particles.clone(),dead_trails:emitter.dead_trails.clone()});
            emitter.active=active;if !active{emitter.particles.clear();emitter.time=0.0;emitter.remaining=0.0;emitter.emission_fraction=0.0;emitter.started=false;emitter.seed=emitter.initial_seed;}
        }
        emitter.playback_elapsed=0.0;
        Ok(emitter)
    }
    pub fn restart(&mut self){self.dead_trails.clear();self.playback_elapsed=0.0;if let Some(warm)=&self.warm{self.native_initial=warm.native_initial.clone();self.time=warm.time;self.remaining=warm.remaining;self.emission_fraction=warm.fraction;self.seed=warm.seed;self.started=warm.started;self.particles=warm.particles.clone();self.dead_trails=warm.dead_trails.clone();self.active=true;return;}self.time=0.0;self.remaining=0.0;self.emission_fraction=0.0;self.started=false;self.particles.clear();self.dead_trails.clear();self.seed=self.initial_seed;if self.native_initial.is_some(){self.native_initial=Some(InitialRandom::new(self.initial_seed as u32));}self.active=true;}
    fn random(&mut self)->f64{self.seed^=self.seed<<13;self.seed^=self.seed>>7;self.seed^=self.seed<<17;(self.seed>>11) as f64/(1u64<<53) as f64}
    fn spawn(&mut self,birth:f64){if self.particles.len()>=self.max{return;}let r=self.random();let t=((birth-self.delay)/self.duration).rem_euclid(1.0);let native=self.native_initial.as_mut().map(|rng|rng.sample(t,&self.lifetime,&self.size,self.size_y.as_ref().map(|y|[y,self.size_z.as_ref().unwrap_or(&self.size)]),&self.rotation,&self.color));let life=native.as_ref().map_or_else(||self.lifetime.at(t,self.random_value(r,1)),|s|s.life).clamp(0.0,120.0);if life<=0.0{return;}let mut position=[0.0;3];let mut direction=[0.0,0.0,1.0];let fraction=self.random();let a=self.shape.as_ref().map_or(fraction*std::f64::consts::TAU,|shape|{if !matches!(shape.kind,4|8|10){return fraction*std::f64::consts::TAU;}let fraction=if shape.spread>0.{(fraction/shape.spread).floor()*shape.spread}else{fraction};fraction*shape.arc});let v=self.random();let w=self.random();
        if let Some(shape)=&self.shape {let radius=shape.radius*((1.0-shape.thickness).powi(2)+(1.0-(1.0-shape.thickness).powi(2))*v).sqrt();match shape.kind{0|2=>{let z=if shape.kind==2{v}else{2.0*v-1.0};let xy=(1.0-z*z).sqrt();direction=[a.cos()*xy,a.sin()*xy,z];position=direction.map(|d|d*shape.radius*((1.0-shape.thickness).powi(3)+(1.0-(1.0-shape.thickness).powi(3))*w).cbrt());},4|8=>{let z=if shape.kind==8 {let tan=shape.angle.tan();if tan.abs()<1e-9{shape.length*w}else{let top=shape.radius+shape.length*tan;((shape.radius.powi(3)+w*(top.powi(3)-shape.radius.powi(3))).cbrt()-shape.radius)/tan}}else{0.0};let outer=shape.radius+z*shape.angle.tan();let radius=outer*((1.0-shape.thickness).powi(2)+(1.0-(1.0-shape.thickness).powi(2))*v).sqrt();position=[a.cos()*radius,a.sin()*radius,z];let radial=((1.0-shape.thickness).powi(2)+(1.0-(1.0-shape.thickness).powi(2))*v).sqrt();direction=cone_direction(a,shape.angle,radial);},5=>position=[r-0.5,v-0.5,w-0.5],10=>{position=[a.cos()*radius,a.sin()*radius,0.0];direction=[a.cos(),a.sin(),0.0];},18=>position=[r-0.5,v-0.5,0.0],_=>{}}position=rotate(std::array::from_fn(|i|position[i]*shape.scale[i]),shape.rotation);for i in 0..3{position[i]+=shape.position[i];}direction=rotate(direction,shape.rotation);}
        let speed=self.start_speed.at(t,self.random_value(r,2));let velocity=direction.map(|v|v*speed);self.particles.push(Particle{birth,life,position,velocity,size:[self.size.at(t,self.random_value(r,3)).max(0.0),self.size_y.as_ref().map_or_else(||self.size.at(t,self.random_value(r,3)),|s|s.at(t,self.random_value(r,4))).max(0.0),self.size_z.as_ref().map_or_else(||self.size.at(t,self.random_value(r,3)),|s|s.at(t,self.random_value(r,5))).max(0.0)],rotation:self.rotation.at(t,r),rotation_xy:[self.rotation_x.as_ref().map_or(0.,|v|v.at(t,r)),self.rotation_y.as_ref().map_or(0.,|v|v.at(t,r))],color:self.color.at(t,self.random_value(r,9)),random:r,native_seed:native.as_ref().map(|s|s.seed),trajectory:None});
        if let Some(sample)=native{let p=self.particles.last_mut().unwrap();p.size=sample.size.map(|v|v.max(0.));p.rotation=sample.rotation;p.color=sample.color;}
        if self.limit.is_some()||self.noise.is_some()||self.orbital.is_some()||self.speed_modifier.is_some()||self.force.is_some(){let i=self.particles.len()-1;let trajectory=dynamics::trajectory(self,&self.particles[i]);self.particles[i].trajectory=Some(trajectory);}
    }
    pub fn advance(&mut self,dt:f64){if !self.active{return;}self.playback_elapsed+=dt.clamp(0.0,0.25);self.remaining+=(dt.clamp(0.0,0.25)*self.speed).min(0.5);let step=1.0/60.0;for _ in 0..30{if self.remaining+1e-9<step{break;}self.remaining-=step;let previous=self.time;self.time+=step;if self.trail.as_ref().is_some_and(|t|!t.die){for p in self.particles.iter().filter(|p|self.time-p.birth>=p.life){if self.dead_trails.len()<MAX_PARTICLES{self.dead_trails.push(p.clone());}}}self.dead_trails.retain(|p|self.trail.as_ref().is_some_and(|t|self.time-p.birth<p.life+(t.lifetime.at(0.,p.random)*p.life*if t.size_lifetime{p.size[0]}else{1.}).clamp(0.,120.)));self.particles.retain(|p|self.time-p.birth<p.life);let mut events=Vec::new();let first=((previous-self.delay).max(0.0)/self.duration).floor() as usize;let last=((self.time-self.delay).max(0.0)/self.duration).floor() as usize;for cycle in first..=last{if cycle>0&&!self.looping{continue;}let base=self.delay+cycle as f64*self.duration;let active_start=previous.max(base);let active_end=self.time.min(base+self.duration);if active_end>active_start{let rate=self.rate.at(((active_start+active_end)*0.5-base)/self.duration,0.5).clamp(0.0,10000.0);self.emission_fraction+=rate*(active_end-active_start);let count=(self.emission_fraction+1e-9).floor().min(MAX_PARTICLES as f64) as usize;self.emission_fraction=(self.emission_fraction-count as f64).max(0.0);for _ in 0..count{events.push((active_end,1,1.0,None));}}
            for (burst_index,burst) in self.bursts.iter().enumerate(){for repeat in 0..burst.cycles{let birth=base+burst.time+repeat as f64*burst.interval;if birth>=base+self.duration{break;}if birth<=self.time && (birth>previous || (!self.started&&birth==0.0)){events.push((birth,0,burst.probability,Some((burst_index,(birth-base)/self.duration))));}}}}
            self.started=true;for (birth,count,probability,burst) in events{let chance=self.random();if probability>0.0 && chance<probability{let random=self.random();let count=burst.map_or(count,|(index,time)|self.bursts[index].count.at(time,random).clamp(0.0,MAX_PARTICLES as f64).round() as usize);for _ in 0..count{self.spawn(birth);}}}
        }}
    pub(crate) fn update_transform(&mut self, source: &Self) {
        let changed=self.matrix.0!=source.matrix.0||self.local_scale!=source.local_scale;
        self.matrix = source.matrix;
        self.local_scale=source.local_scale;
        if changed{self.rebuild_trajectories();}
    }
    fn rebuild_trajectories(&mut self){
        if self.limit.is_none()&&self.noise.is_none()&&self.orbital.is_none()&&self.speed_modifier.is_none()&&self.force.is_none(){return;}
        for dead in [false,true]{
            let count=if dead{self.dead_trails.len()}else{self.particles.len()};
            for i in 0..count{
                let p=if dead{&self.dead_trails[i]}else{&self.particles[i]};
                let trajectory=dynamics::trajectory(self,p);
                if dead{self.dead_trails[i].trajectory=Some(trajectory)}else{self.particles[i].trajectory=Some(trajectory)}
            }
        }
        // A transform edit also invalidates the prewarmed restart snapshot.
        if let Some(mut warm)=self.warm.take(){
            for p in warm.particles.iter_mut().chain(warm.dead_trails.iter_mut()){p.trajectory=Some(dynamics::trajectory(self,p));}
            self.warm=Some(warm);
        }
    }

    pub fn draw(&self,template:&Draw)->Draw{
        self.draw_billboard(template, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]])
    }

    pub(crate) fn draw_billboard(&self, template: &Draw, axes: [[f32; 3]; 2]) -> Draw {
        if self.mesh_mode{return self.draw_mesh(template);}
        let camera_axes=axes;
        let axes=if self.vertical_billboard{vertical_billboard_axes(axes)}else{match if self.stretch.is_some(){0}else{self.billboard_alignment} {
            1=>[[1.,0.,0.],[0.,1.,0.]],
            2=>std::array::from_fn(|a|{let length=(0..3).map(|i|self.matrix.0[i][a].powi(2)).sum::<f64>().sqrt().max(1e-12);std::array::from_fn(|i|(self.matrix.0[i][a]/length) as f32)}),
            _=>axes,
        }};
        let normal=cross(axes[1].map(f64::from),axes[0].map(f64::from)).map(|v|v as f32);
        let mut vertices=Vec::with_capacity(self.particles.len()*4);let mut indices=Vec::with_capacity(self.particles.len()*6);
        for p in &self.particles{let age=(self.time-p.birth).max(0.0);let t=(age/p.life).clamp(0.0,1.0);let (offset,velocity)=self.motion(p,age);let center: [f64;3]=std::array::from_fn(|i|offset[i]+self.matrix.0[i][3]);let mut size=self.particle_size(p,t);let color_life=self.color_life_at(p,t);let color=std::array::from_fn::<_,4,_>(|i|(p.color[i]*color_life[i]).clamp(0.0,1.0) as f32);
            let rotation=p.rotation+self.noise_appearance(p,age).0+self.rotation_life.as_ref().map_or(0.0,|c|{let step=t/16.0;(0..16).map(|i|c.at((i as f64+0.5)*step,p.random)*step*p.life).sum::<f64>()});let full_scale=self.draw_scale();let scale=[full_scale[0],full_scale[1]];
            let pivot_size=size;
            let (axes,rotation)=if let Some([length_scale,velocity_scale])=self.stretch {
                let speed=velocity.iter().map(|v|v*v).sum::<f64>().sqrt();
                let up=if speed>1e-9{velocity.map(|v|v/speed)}else{camera_axes[1].map(f64::from)};
                let forward=cross(camera_axes[0].map(f64::from),camera_axes[1].map(f64::from));
                let right=cross(up,forward);let norm=right.iter().map(|v|v*v).sum::<f64>().sqrt();
                let right=if norm>1e-9{right.map(|v|v/norm)}else{camera_axes[0].map(f64::from)};
                size[1]=if scale[1]>1e-12{(size[1]*scale[1]*length_scale+speed*velocity_scale)/scale[1]}else{0.};
                ([right.map(|v|v as f32),up.map(|v|v as f32)],0.)
            }else{(axes,rotation)};
            let normal=if self.stretch.is_some(){cross(axes[1].map(f64::from),axes[0].map(f64::from)).map(|v|v as f32)}else{normal};
            let xy=self.rotation_life_xy_at(p,age);
            let tilt=|v:[f64;3]|rotate(v,[-xy[0],-xy[1],0.]);
            let basis=[axes[0].map(f64::from),axes[1].map(f64::from),cross(axes[0].map(f64::from),axes[1].map(f64::from))];
            let project=|v:[f64;3]|std::array::from_fn::<_,3,_>(|i|(0..3).map(|j|basis[j][i]*v[j]).sum::<f64>());
            let normal=if self.rotation_life_xy.is_some(){let local=tilt([0.,0.,-1.]);let n=project(std::array::from_fn(|i|local[i]/full_scale[i].abs().max(1e-12)));let len=n.iter().map(|v|v*v).sum::<f64>().sqrt().max(1e-12);n.map(|v|(v/len) as f32)}else{normal};
            let tangent=if self.rotation_life_xy.is_some(){{let local=tilt([rotation.cos(),-rotation.sin(),0.]);let v=project(std::array::from_fn(|i|local[i]*full_scale[i]));let len=v.iter().map(|v|v*v).sum::<f64>().sqrt().max(1e-12);v.map(|v|(v/len) as f32)}}else{axes[0]};
            let (sin,cos)=(-rotation).sin_cos();let start=vertices.len() as u32;for (corner,uv) in [[-0.5,-0.5],[0.5,-0.5],[0.5,0.5],[-0.5,0.5]].into_iter().zip([[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]]){let uv=self.sheet.as_ref().map_or(uv,|sheet|sheet.uv_at(t,age,p.random,uv));let x=(corner[0]+self.pivot[0])*size[0];let y=if self.stretch.is_some(){corner[1]*size[1]+self.pivot[1]*pivot_size[1]}else{(corner[1]+self.pivot[1])*size[1]};vertices.push(Vertex{uv2:[0.0;2],position:if self.rotation_life_xy.is_some(){let v=tilt([x*cos-y*sin,x*sin+y*cos,0.]);let offset=project(std::array::from_fn(|i|v[i]*full_scale[i]));std::array::from_fn(|i|(center[i]+offset[i]) as f32)}else{std::array::from_fn(|a|center[a] as f32 + axes[0][a]*((x*cos-y*sin)*scale[0]) as f32 + axes[1][a]*((x*sin+y*cos)*scale[1]) as f32)},uv,color,normal,tangent:[tangent[0],tangent[1],tangent[2],1.0]});}indices.extend([start,start+1,start+2,start,start+2,start+3]);}
        Draw{strict_shader:template.strict_shader,component:template.component.clone(),vertices:Arc::from(vertices),indices:Arc::from(indices),object_to_world:[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]],material:template.material.clone(),main_texture:template.main_texture.clone()}
    }
}
fn cone_direction(azimuth:f64,angle:f64,radial:f64)->[f64;3]{
    // Directions diverge from the cone apex. Interpolate the radial component,
    // not the angle: a 90-degree cone must be a flat disc at every radius.
    let (sin,cos)=angle.sin_cos();let v=[azimuth.cos()*radial*sin,azimuth.sin()*radial*sin,cos];
    let length=v.iter().map(|v|v*v).sum::<f64>().sqrt();
    if length>1e-12{v.map(|v|v/length)}else{[azimuth.cos(),azimuth.sin(),0.]}
}
fn vertical_billboard_axes(camera:[[f32;3];2])->[[f32;3];2]{
    // Keep world Y upright while facing the camera in yaw. Camera pitch and
    // roll must not tilt a vertical billboard, even with Local alignment set.
    let forward=cross(camera[0].map(f64::from),camera[1].map(f64::from));
    let mut right=[forward[2],0.,-forward[0]];
    let mut length=(right[0]*right[0]+right[2]*right[2]).sqrt();
    if length<1e-9{right=[camera[0][0] as f64,0.,camera[0][2] as f64];length=(right[0]*right[0]+right[2]*right[2]).sqrt();}
    if length<1e-9{right=[1.,0.,0.];length=1.;}
    [right.map(|v|(v/length) as f32),[0.,1.,0.]]
}
fn cross(a:[f64;3],b:[f64;3])->[f64;3]{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn rotate(mut p:[f64;3],r:[f64;3])->[f64;3]{for axis in [2,0,1]{let (a,b)=match axis{0=>(1,2),1=>(2,0),_=>(0,1)};let (s,c)=r[axis].sin_cos();let x=p[a]*c-p[b]*s;p[b]=p[a]*s+p[b]*c;p[a]=x;}p}

#[cfg(test)]
mod tests {
    #[test]
    fn partial_zero_arc_axis_sizes_and_local_scaling(){
        let system=format!("{SYSTEM}  ShapeModule:\n    enabled: 1\n    type: 4\n    radius: 2\n    radiusThickness: 0\n    arc:\n      value: 0\n      mode: 0\n  SizeModule:\n    enabled: 1\n    separateAxes: 1\n    curve:\n      scalar: 2\n    y:\n      scalar: 3\n    z:\n      scalar: 4\n");
        let mut e=Emitter::parse("r".into(),&system.replace("randomSeed: 42","randomSeed: 42\n  scalingMode: 1"),"",Matrix([[10.,0.,0.,0.],[0.,20.,0.,0.],[0.,0.,30.,0.],[0.,0.,0.,1.]])).unwrap();
        e.set_local_scale([2.,3.,4.]);e.advance(1./60.);
        assert_eq!(e.draw_scale(),[2.,3.,4.]);
        assert_eq!(e.transform_offset([1.,1.,1.]),[2.,3.,4.]);
        assert!(e.particles.iter().all(|p|p.position[0]==2.&&p.position[1]==0.));
        assert_eq!(e.particle_size(&e.particles[0],0.5),[4.,6.,8.]);
        let mut partial=Emitter::parse("r".into(),&system.replace("value: 0","value: 60"),"",Matrix::identity()).unwrap();
        partial.advance(1./60.);
        for p in &partial.particles{let angle=p.position[1].atan2(p.position[0]);assert!((0.0..=std::f64::consts::PI/3.).contains(&angle));}
    }
    #[test]
    #[ignore="Requires local g003 water and trail Prefabs"]
    fn real_water_emitters_parse_without_arc_size_scaling_or_mesh_rejection(){
        for name in ["landmap_middehungle_effect_01","chessactor_boat_01_water_effect","board_item_create_effect","board_item_newitem_trail02_effect"]{
            let text=std::fs::read_to_string(format!("C:/Git/g003_client/Assets/Res/Prefabs/Effect/{name}.prefab")).unwrap();let docs=crate::parse_unity_yaml(&text);
            for system in docs.iter().filter(|d|d.type_name=="ParticleSystem"){
                let renderer=docs.iter().find(|r|r.type_name=="ParticleSystemRenderer"&&r.game_object==system.game_object).unwrap();
                let emitter=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap_or_else(|error|panic!("{name} {}: {error}",system.file_id));
                println!("{name} {} count={} warnings={:?}",system.file_id,emitter.particle_count(),emitter.warnings);
            }
        }
    }
    #[test]
    fn sheet_grid_crops_top_left_and_advances_rows(){
        let sheet=Sheet::parse("tilesX: 4\ntilesY: 4\nframeOverTime:\n  scalar: 0.3125\n").unwrap();
        assert_eq!(sheet.uv(0.,0.5,[0.,0.]),[0.25,0.5]);
        assert_eq!(sheet.uv(0.,0.5,[1.,1.]),[0.5,0.75]);
        let single=Sheet::parse("tilesX: 4\ntilesY: 4\nanimationType: 1\nrowIndex: 2\nframeOverTime:\n  scalar: 0.5\n").unwrap();
        assert_eq!(single.uv(0.,0.5,[0.,0.]),[0.5,0.25]);
        assert!(Sheet::parse("tilesX: 0").is_err());assert!(Sheet::parse("mode: 1").is_err());
    }
    #[test]
    fn billboard_and_mesh_nonuniform_scale_follow_particle_rotation(){
        let mut emitter=Emitter::parse("r".into(),SYSTEM,"",Matrix::identity()).unwrap();
        emitter.advance(1./60.);
        emitter.particles.truncate(1);
        let p=&mut emitter.particles[0];p.position=[0.;3];p.velocity=[0.;3];p.size=[2.;3];p.rotation=std::f64::consts::FRAC_PI_4;
        emitter.local_scale=Some([1.,0.5,1.]);emitter.scale_size=true;
        use crate::render_system::scene::{Material,Program,RenderState,BlendFactor,UnityPipeline,Texture};
        let program=Arc::new(Program{pipeline:UnityPipeline::BuiltIn,vertex:Arc::from(""),fragment:Arc::from(""),revision:1});
        let material=Arc::new(Material{program,state:RenderState{source:BlendFactor::One,destination:BlendFactor::OneMinusSourceAlpha,color_mask:[true;4],depth_write:false,cull_back:false},uniforms:Default::default(),textures:Default::default()});
        let texture=Arc::new(Texture{size:[1,1],rgba:Arc::from([255;4]),repeat:[false;2],revision:1});
        let template=Draw{strict_shader:false,component:Arc::from("renderer"),vertices:Arc::from([]),indices:Arc::from([]),object_to_world:[[0.0;4];4],material,main_texture:texture};
        let draw=emitter.draw(&template);
        assert!((draw.vertices[0].position[0]+2f32.sqrt()).abs()<1e-6);
        assert!(draw.vertices[0].position[1].abs()<1e-6);
        assert!(draw.vertices[1].position[0].abs()<1e-6);
        assert!((draw.vertices[1].position[1]+0.5*2f32.sqrt()).abs()<1e-6);
        // A random quarter turn must not turn a horizontally flattened ring upright.
        let geometry=crate::render_system::mesh::quad();
        let template=Draw{vertices:geometry.vertices.into(),indices:geometry.submeshes[0].clone().into(),..template};
        emitter.mesh_mode=true;emitter.mesh_local=true;
        for rotation in [0.,std::f64::consts::FRAC_PI_2]{
            emitter.particles[0].rotation=rotation;
            let draw=emitter.draw(&template);
            let span=|axis:usize|draw.vertices.iter().map(|v|v.position[axis]).fold(f32::NEG_INFINITY,f32::max)-draw.vertices.iter().map(|v|v.position[axis]).fold(f32::INFINITY,f32::min);
            assert!((span(0)-2.).abs()<1e-6);
            assert!((span(1)-1.).abs()<1e-6);
        }
        // Mesh rotation follows the object's positive Z convention, whereas
        // the screen-facing billboard angle is clockwise.
        let mesh=emitter.draw(&template);
        let edge=std::array::from_fn::<_,3,_>(|i|mesh.vertices[1].position[i]-mesh.vertices[0].position[i]);
        assert!(edge[0].abs()<1e-6&&edge[1]>0.9);
        emitter.mesh_mode=false;emitter.billboard_alignment=2;emitter.local_scale=None;
        emitter.matrix=Matrix([[1.,0.,0.,0.],[0.,0.,-1.,0.],[0.,1.,0.,0.],[0.,0.,0.,1.]]);
        let camera_axes=[[0.,0.,1.],[0.,1.,0.]];
        let local=emitter.draw_billboard(&template,camera_axes);
        assert_eq!(local.vertices.as_ref(),emitter.draw(&template).vertices.as_ref());
        assert!(local.vertices.iter().all(|v|v.position[1].abs()<1e-6));
        assert!(local.vertices.iter().any(|v|v.position[2].abs()>0.9));
        emitter.billboard_alignment=1;
        let world=emitter.draw_billboard(&template,camera_axes);
        assert!(world.vertices.iter().all(|v|v.position[2].abs()<1e-6));
        assert!(world.vertices.iter().any(|v|v.position[1].abs()>0.9));
        emitter.billboard_alignment=0;
        let view=emitter.draw_billboard(&template,camera_axes);
        assert!(view.vertices.iter().all(|v|v.position[0].abs()<1e-6));
        emitter.matrix=Matrix::identity();emitter.stretch=Some([2.,0.5]);
        emitter.particles[0].velocity=[0.,-4.,0.];
        emitter.velocity_life=Some(([Scalar::parse(Some("scalar: 3"),0.).unwrap(),Scalar::parse(None,0.).unwrap(),Scalar::parse(None,0.).unwrap()],false));
        let (position,velocity)=emitter.motion(&emitter.particles[0],1.);
        assert_eq!(position,[3.,-4.,0.]);assert_eq!(velocity,[3.,-4.,0.]);
        let stretched=emitter.draw(&template);
        let edge=|a:usize,b:usize|std::array::from_fn::<_,3,_>(|i|stretched.vertices[b].position[i]-stretched.vertices[a].position[i]);
        let long=edge(1,2);let short=edge(0,1);
        assert!((long.iter().map(|v|v*v).sum::<f32>().sqrt()-6.5).abs()<1e-5);
        assert!((short.iter().map(|v|v*v).sum::<f32>().sqrt()-2.).abs()<1e-5);
        assert!((long[0]/6.5-0.6).abs()<1e-5);assert!((long[1]/6.5+0.8).abs()<1e-5);
    }
    #[test]
    fn real_waterfall_third_ring_accepts_local_billboard(){
        let path="C:/Git/g003_client/Assets/Res/Prefabs/Effect/landmap_middehungle_effect_03.prefab";
        let Ok(text)=std::fs::read_to_string(path) else{return};
        let docs=crate::parse_unity_yaml(&text);let mut checked=0;
        for renderer in docs.iter().filter(|d|d.type_name=="ParticleSystemRenderer"&&value(&d.text,"m_RenderAlignment")==Some("2")){
            let system=docs.iter().find(|d|d.type_name=="ParticleSystem"&&d.game_object==renderer.game_object).unwrap();
            let emitter=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap();
            assert!(!emitter.mesh_mode);assert_eq!(emitter.billboard_alignment,2);checked+=1;
        }
        assert_eq!(checked,1);
    }
    #[test]
    fn real_rain_accepts_local_and_stretched_billboards_with_linear_velocity(){
        let path="C:/Git/g003_client/Assets/Res/Prefabs/Effect/ui_aura_rain001_effect.prefab";
        let Ok(text)=std::fs::read_to_string(path) else{return};
        let docs=crate::parse_unity_yaml(&text);let mut stretched=0;let mut local=0;
        for renderer in docs.iter().filter(|d|d.type_name=="ParticleSystemRenderer"&&value(&d.text,"m_Enabled")==Some("1")){
            let system=docs.iter().find(|d|d.type_name=="ParticleSystem"&&d.game_object==renderer.game_object).unwrap();
            let emitter=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap();
            assert!(emitter.velocity_life.is_some());
            assert!(!emitter.warnings.iter().any(|v|v.contains("VelocityModule")));
            if emitter.stretch.is_some(){stretched+=1}else{assert_eq!(emitter.billboard_alignment,2);local+=1;}
        }
        assert_eq!((stretched,local),(4,2));
    }
    #[test]
    fn fps_sheet_uses_seconds_and_wraps_twelve_frames(){
        let sheet=Sheet::parse("tilesX: 6\ntilesY: 2\ntimeMode: 2\nfps: 8\ncycles: 30").unwrap();
        assert_eq!(sheet.uv_at(0.1,0.,0.,[0.,0.]),[0.,0.5]);
        assert_eq!(sheet.uv_at(0.1,0.75,0.,[0.,0.]),[0.,0.]);
        assert_eq!(sheet.uv_at(0.1,1.5,0.,[1.,1.]),[1./6.,1.]);
    }
    #[test]
    fn distributed_particle_trails_are_supported_but_ribbons_and_tiles_are_not(){
        assert!(Trail::parse("mode: 0\ntextureMode: 2").is_ok());
        assert!(Trail::parse("mode: 1\ntextureMode: 2").is_err());
        assert!(Trail::parse("mode: 0\ntextureMode: 1").is_err());
        assert!(Trail::parse("mode: 0\ntextureMode: 3").is_err());
    }
    fn dynamics_emitter(modules:&str)->Emitter{
        let system=format!("{}\n{modules}",SYSTEM.replace("scalar: 0.2","scalar: 2").replace("startSpeed:\n      scalar: 0","startSpeed:\n      scalar: 100"));
        let mut emitter=Emitter::parse("dynamics".into(),&system,"",Matrix::identity()).unwrap();
        emitter.advance(1./60.);emitter
    }
    #[test]
    fn damping_reference_step_matches_one_native_update_and_subdivision(){
        let e=dynamics_emitter("  ClampVelocityModule:\n    enabled: 1\n    dampen: 0.14\n    magnitude:\n      scalar: 1");
        let p=&e.particles[0];let limit=e.limit.as_ref().unwrap();
        let one=limit.apply(&e,p,0.,0.03,[100.,0.,0.]);
        assert!((one[0]-86.14).abs()<1e-10);
        let half=limit.apply(&e,p,0.,0.015,[100.,0.,0.]);let two=limit.apply(&e,p,0.,0.015,half);
        assert!((one[0]-two[0]).abs()<1e-10);
    }
    #[test]
    fn billboard_property_randomness_is_independent_and_replayable(){
        let e=dynamics_emitter("");let values=(0..256).map(|i|{
            let r=(i as f64+0.5)/256.;[e.random_value(r,1),e.random_value(r,2),e.random_value(r,3),e.random_value(r,9)]
        }).collect::<Vec<_>>();
        for v in &values{assert!(v.iter().all(|x|(0. ..1.).contains(x)));assert_ne!(v[0],v[1]);}
        let mean=|axis:usize|values.iter().map(|v|v[axis]).sum::<f64>()/values.len() as f64;
        for a in 0..4{for b in a+1..4{let (ma,mb)=(mean(a),mean(b));let cov=values.iter().map(|v|(v[a]-ma)*(v[b]-mb)).sum::<f64>();let va=values.iter().map(|v|(v[a]-ma).powi(2)).sum::<f64>();let vb=values.iter().map(|v|(v[b]-mb).powi(2)).sum::<f64>();assert!((cov/(va*vb).sqrt()).abs()<0.25);}}
        assert_eq!(e.random_value(0.123,9),e.clone().random_value(0.123,9));
        let mut mesh=e.clone();mesh.mesh_mode=true;assert_eq!(mesh.random_value(0.123,9),0.123);
    }
    #[test]
    fn real_fireworks_and_lucky_reward_spread_with_project_timestep_reference(){
        for name in ["ui_fireworks002_effect","ui_fireworks003_effect","ui_fireworks004_effect","ui_lucky_drifting_reward_fireworks_effect","ui_reward_fireworks_effect"]{
            let path=format!("C:/Git/g003_client/Assets/Res/Prefabs/Effect/{name}.prefab");let Ok(text)=std::fs::read_to_string(path) else{continue};let docs=crate::parse_unity_yaml(&text);let mut count=0;
            for system in docs.iter().filter(|d|d.type_name=="ParticleSystem"&&section(&d.text,"ClampVelocityModule").is_some_and(enabled)){
                let renderer=docs.iter().find(|d|d.type_name=="ParticleSystemRenderer"&&d.game_object==system.game_object).unwrap();
                let mut e=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap();
                e.advance(0.25);e.advance(if name.ends_with("004_effect")||name=="ui_reward_fireworks_effect"{0.15}else{0.18});assert!(!e.particles.is_empty());
                let mut old=e.clone();old.set_damping_reference_step(1./60.);
                let distance=|emitter:&Emitter|emitter.particles.iter().map(|p|{let x=emitter.motion(p,emitter.time-p.birth).0;((x[0]-p.position[0]).powi(2)+(x[1]-p.position[1]).powi(2)).sqrt()}).sum::<f64>()/emitter.particles.len() as f64;
                let current=distance(&e);let prior=distance(&old);let dampen=num(section(&system.text,"ClampVelocityModule").unwrap(),"dampen",0.).unwrap();let minimum_gain=if dampen>=0.05{1.25}else{1.};assert!(current>prior*minimum_gain,"{name}: {current} <= {prior}");
                eprintln!("{name} {}: mean XY travel {current:.2}, former 60-Hz reference {prior:.2}",system.file_id);count+=1;
            }assert!(count>=2);
        }
    }
    #[test]
    fn real_continuity_lines_keep_upward_velocity_and_delayed_right_launch(){
        let path="C:/Git/g003_client/Assets/Res/Prefabs/Effect/ui_main_board_lucky_fireworks_continuity_effect.prefab";
        let Ok(text)=std::fs::read_to_string(path) else{return};let docs=crate::parse_unity_yaml(&text);let mut count=0;
        for object in docs.iter().filter(|d|d.type_name=="GameObject"&&matches!(value(&d.text,"m_Name"),Some("L_line"|"R_line"))){
            let system=docs.iter().find(|d|d.type_name=="ParticleSystem"&&d.game_object.as_ref()==Some(&object.file_id)).unwrap();
            let renderer=docs.iter().find(|d|d.type_name=="ParticleSystemRenderer"&&d.game_object==system.game_object).unwrap();
            let mut e=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap();
            assert_eq!(e.stretch,Some([10.,0.]));assert_eq!(e.pivot,[0.,3.,0.]);e.advance(0.2);
            if value(&object.text,"m_Name")==Some("L_line"){
                assert!(!e.particles.is_empty());
                for p in &e.particles{let (a,_)=e.motion(p,0.);let (b,v)=e.motion(p,0.05);assert!(b[1]>a[1]&&v[1]>0.);}
            }else{assert!(e.particles.is_empty());}
            count+=1;
        }assert_eq!(count,2);
    }
    #[test]
    fn cone_disc_directions_are_planar_at_all_birth_radii(){
        for radial in [0.,0.1,0.5,1.]{
            let d=cone_direction(0.7,std::f64::consts::FRAC_PI_2,radial);
            assert!(d[2].abs()<1e-10,"{radial}: {d:?}");
            assert!((d[0].hypot(d[1])-1.).abs()<1e-10);
            assert_eq!(cone_direction(0.7,0.,radial),[0.,0.,1.]);
        }
        let d=cone_direction(0.,std::f64::consts::FRAC_PI_4,0.5);
        assert!((d[0]/d[2]-0.5).abs()<1e-10);
    }
    #[test]
    fn real_lucky_reward_emits_planar_stars_then_gravity_turns_them_down(){
        let path="C:/Git/g003_client/Assets/Res/Prefabs/Effect/ui_lucky_drifting_reward_fireworks_effect.prefab";
        let Ok(text)=std::fs::read_to_string(path) else{return};let docs=crate::parse_unity_yaml(&text);let mut count=0;
        for object in docs.iter().filter(|d|d.type_name=="GameObject"&&matches!(value(&d.text,"m_Name"),Some("caidai"|"star"))){
            let system=docs.iter().find(|d|d.type_name=="ParticleSystem"&&d.game_object.as_ref()==Some(&object.file_id)).unwrap();
            let renderer=docs.iter().find(|d|d.type_name=="ParticleSystemRenderer"&&d.game_object==system.game_object).unwrap();
            let mut e=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap();
            for _ in 0..18{e.advance(1./60.);}assert!(!e.particles.is_empty());assert!(e.limit.is_some());
            let mut free=e.clone();free.gravity=Scalar::parse(None,0.).unwrap();free.rebuild_trajectories();let mut falling=false;
            for (p,q) in e.particles.iter().zip(&free.particles){
                assert!(p.velocity[2].abs()<1e-6);
                assert!(p.velocity[0].hypot(p.velocity[1])>199.);
                let end=e.motion(p,p.life*0.95);let no_gravity=free.motion(q,q.life*0.95);assert!(end.0[1]<no_gravity.0[1]);falling|=end.1[1]<0.;
            }assert!(falling);count+=1;
        }assert_eq!(count,2);
    }
    #[test]
    fn vertical_billboards_remain_upright_when_camera_pitches_or_rolls(){
        for camera in [[[1.,0.,0.],[0.,1.,0.]],[[0.,0.,-1.],[0.,0.8,0.6]],[[0.,1.,0.],[-1.,0.,0.]],[[1.,0.,0.],[0.,0.,1.]]]{
            let axes=vertical_billboard_axes(camera);assert_eq!(axes[1],[0.,1.,0.]);assert_eq!(axes[0][1],0.);
            assert!((axes[0].iter().map(|v|v*v).sum::<f32>()-1.).abs()<1e-6);
        }
        let axes=vertical_billboard_axes([[0.,0.,-1.],[0.,0.8,0.6]]);assert_eq!(axes[0],[0.,0.,-1.]);
    }
    #[test]
    fn real_choose_fire_accepts_vertical_renderers_and_frame_animation(){
        let path="C:/Git/g003_client/Assets/Res/Prefabs/Effect/ui_scenario_talk_choose_fire_effect.prefab";
        let Ok(text)=std::fs::read_to_string(path) else{return};let docs=crate::parse_unity_yaml(&text);let mut count=0;
        for renderer in docs.iter().filter(|d|d.type_name=="ParticleSystemRenderer"&&value(&d.text,"m_RenderMode")==Some("3")){
            let system=docs.iter().find(|d|d.type_name=="ParticleSystem"&&d.game_object==renderer.game_object).unwrap();
            let mut e=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap();assert!(e.vertical_billboard);assert_eq!(e.pivot,[0.,0.4,0.]);
            for _ in 0..60{e.advance(1./60.);}assert!(!e.particles.is_empty());assert_eq!(e.sheet.is_some(),section(&system.text,"UVModule").is_some_and(enabled));count+=1;
        }assert_eq!(count,4);
    }
    #[test]
    fn force_accelerates_in_world_or_local_space_and_replays(){
        let mut e=dynamics_emitter("  ForceModule:\n    enabled: 1\n    inWorldSpace: 1\n    y:\n      scalar: -10");
        let p=&e.particles[0];let (pos,vel)=e.motion(p,1.);
        assert!((pos[1]+5.).abs()<1e-4&& (vel[1]+10.).abs()<1e-4,"{pos:?} {vel:?}");
        let force=section("ForceModule:\n  x:\n    scalar: 10","ForceModule").unwrap();
        e.force=Some(dynamics::Force::parse(force).unwrap());
        e.matrix=Matrix([[0.,-3.,0.,0.],[2.,0.,0.,0.],[0.,0.,4.,0.],[0.,0.,0.,1.]]);
        e.rebuild_trajectories();let p=&e.particles[0];let (pos,vel)=e.motion(p,1.);
        assert!((pos[1]-5.).abs()<1e-4&&(vel[1]-10.).abs()<1e-4);
        e.force=Some(dynamics::Force::parse("randomizePerFrame: 1\ny:\n  minMaxState: 3\n  scalar: 0\n  minScalar: -20").unwrap());e.rebuild_trajectories();
        let a=e.motion(&e.particles[0],1.);e.rebuild_trajectories();let b=e.motion(&e.particles[0],1.);assert_eq!(a,b);
    }
    #[test]
    fn real_fireworks002_confetti_and_forces_are_supported(){
        let path="C:/Git/g003_client/Assets/Res/Prefabs/Effect/ui_fireworks002_effect.prefab";
        let Ok(text)=std::fs::read_to_string(path) else{return};let docs=crate::parse_unity_yaml(&text);let mut count=0;let mut confetti=false;let mut force=false;
        for system in docs.iter().filter(|d|d.type_name=="ParticleSystem"){
            let renderer=docs.iter().find(|d|d.type_name=="ParticleSystemRenderer"&&d.game_object==system.game_object).unwrap();
            let object=docs.iter().find(|d|d.type_name=="GameObject"&&Some(&d.file_id)==system.game_object.as_ref()).unwrap();
            let mut e=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap();
            assert!(!e.warnings.iter().any(|v|v.contains("ForceModule")||v.contains("Separate-axis")));
            for _ in 0..30{e.advance(1./60.);}
            if value(&object.text,"m_Name")==Some("caidai"){
                assert!(!e.particles.is_empty());assert!(e.rotation_life_xy.is_some());
                let sheet=e.sheet.as_ref().unwrap();assert_eq!((sheet.x,sheet.y),(4,4));
                assert!(e.particles.iter().any(|p|e.rotation_life_xy_at(p,0.5)[1].abs()>0.01));confetti=true;
            }
            if e.force.is_some(){assert!(!e.particles.is_empty());let p=&e.particles[0];let a=e.motion(p,p.life*0.5);let mut free=e.clone();free.force=None;free.rebuild_trajectories();let b=free.motion(&free.particles[0],p.life*0.5);assert!(a.0[1]<b.0[1]);force=true;}
            count+=1;
        }assert_eq!(count,8);assert!(confetti&&force);
    }
    #[test]
    fn random_delay_and_orbital_velocity_replay_consistently(){
        let source=SYSTEM.replace("  randomSeed: 42","  randomSeed: 42\n  startDelay:\n    minMaxState: 3\n    scalar: 0.3\n    minScalar: 0.2");
        let mut delayed=Emitter::parse("delayed".into(),&source,"",Matrix::identity()).unwrap();
        let delay=delayed.delay;assert!((0.2..=0.3).contains(&delay));
        for _ in 0..6{delayed.advance(1./60.);}assert!(delayed.particles.is_empty());
        for _ in 0..14{delayed.advance(1./60.);}assert!(!delayed.particles.is_empty());
        delayed.restart();assert_eq!(delayed.delay,delay);
        let mut orbit=dynamics_emitter("  VelocityModule:\n    enabled: 1\n    orbitalZ:\n      scalar: 1");
        orbit.particles[0].position=[1.,0.,0.];orbit.particles[0].velocity=[0.;3];orbit.rebuild_trajectories();
        let p=orbit.motion(&orbit.particles[0],std::f64::consts::FRAC_PI_2).0;
        assert!(p[0].abs()<0.05&&(p[1]-1.).abs()<0.05,"{p:?}");
        let zero=Scalar::parse(Some("minMaxState: 3\nscalar: 0\nminScalar: 0"),1.).unwrap();assert!(zero.is_constant(0.));
    }
    #[test]
    fn native_start_delay_seed_5878_is_independent_of_file_id(){
        // Unity 2022.3: first birth = 0.13 - 0.1209043264389 seconds.
        assert!((start_delay_random(5878)*0.2-0.00909564603515).abs()<1e-12);
        let source=SYSTEM.replace("  randomSeed: 42","  randomSeed: 5878\n  startDelay:\n    minMaxState: 3\n    scalar: 0.2\n    minScalar: 0");
        let a=Emitter::parse("first".into(),&source,"",Matrix::identity()).unwrap();
        let b=Emitter::parse("other-file-id".into(),&source,"",Matrix::identity()).unwrap();
        assert_eq!(a.delay,b.delay);
        assert!((a.delay-0.00909564603515).abs()<1e-12);
    }
    #[test]
    fn native_006_lifetime_size_curve_matches_dense_full_replay(){
        let reference:serde_json::Value=serde_json::from_str(include_str!("../tools/unity/fixtures/fireworks006-dense-size-curve.json")).unwrap();
        let curve=Scalar::parse(reference["curve"].as_str(),1.).unwrap();
        let rows=reference["samples"].as_array().unwrap();assert!(rows.len()>2000);
        for row in rows{
            let seed=row[0].as_u64().unwrap() as u32;let age=row[1].as_f64().unwrap();
            let start=row[2].as_f64().unwrap();let expected=row[3].as_f64().unwrap();
            let actual=start*curve.at(age,native_size_random(seed)).max(0.);
            assert!((actual-expected).abs()<0.0001,"seed {seed}, age {age}: {actual} != {expected}");
        }
    }
    #[test]
    fn native_noise_size_amount_uses_its_independent_random_stream(){
        let reference:serde_json::Value=serde_json::from_str(include_str!("../tools/unity/fixtures/noise-size-amount-random.json")).unwrap();
        let samples=reference["samples"].as_array().unwrap();assert!(samples.len()>350);
        for row in samples{
            let seed=row[0].as_u64().unwrap() as u32;
            let constant=row[1].as_f64().unwrap();let random=row[2].as_f64().unwrap();
            // Paired baked quads isolate amount randomness without assuming
            // that the approximate preview Curl field matches Unity's field.
            let actual=1.+(constant-1.)*native_noise_size_random(seed);
            assert!((actual-random).abs()<5e-6,"seed {seed}: {actual} != {random}");
        }
        assert_ne!(native_noise_size_random(1),native_size_random(1));
    }
    #[test]
    fn native_axis_start_sizes_keep_initial_stream_and_gravity_direction(){
        let reference:serde_json::Value=serde_json::from_str(include_str!("../tools/unity/fixtures/fireworks004-axis-size-reference.json")).unwrap();
        let mut e=Emitter::parse("axis-size".into(),reference["system"].as_str().unwrap(),"",Matrix::identity()).unwrap();
        assert!(e.native_initial.is_some());e.advance(0.1);
        let initial=reference["frames"][0]["particles"].as_array().unwrap();assert_eq!(e.particles.len(),initial.len());
        for (p,row) in e.particles.iter().zip(initial){
            assert_eq!(p.native_seed,Some(row["seed"].as_u64().unwrap() as u32));
            assert!((p.life-row["lifetime"].as_f64().unwrap()).abs()<2e-7);
            let x=row["startSize"].as_f64().unwrap();let current=&row["currentSize3D"];
            for (axis,key) in ["x","y","z"].into_iter().enumerate(){
                let expected=x*current[key].as_f64().unwrap()/current["x"].as_f64().unwrap();
                assert!((p.size[axis]-expected).abs()<0.0001,"axis {axis}: {} != {expected}",p.size[axis]);
            }
            assert!((p.rotation.to_degrees()-row["rotation3D"]["z"].as_f64().unwrap()).abs()<0.00005);
            let age=0.6-p.birth;
            if age<p.life {assert!(e.motion(p,age).1[1]<0.,"seed {:?} still rising at 0.6s",p.native_seed);}
        }
        for frame in reference["frames"].as_array().unwrap().iter().filter(|f|f["time"].as_f64().unwrap()>=0.5){
            assert!(frame["particles"].as_array().unwrap().iter().all(|p|p["velocity"]["y"].as_f64().unwrap()<0.));
        }
        let before=e.particles.iter().map(|p|(p.native_seed,p.life,p.size)).collect::<Vec<_>>();
        e.restart();e.advance(0.1);assert_eq!(before,e.particles.iter().map(|p|(p.native_seed,p.life,p.size)).collect::<Vec<_>>());
    }
    #[test]
    fn native_006_seeded_initial_sizes_and_lifetime_sizes_match_unity(){
        let reference:serde_json::Value=serde_json::from_str(include_str!("../tools/unity/fixtures/fireworks006-size-reference.json")).unwrap();
        for sample in reference["weights"].as_array().unwrap(){
            let seed=sample["seed"].as_u64().unwrap() as u32;
            let lower=sample["lower"].as_f64().unwrap();let upper=sample["upper"].as_f64().unwrap();
            let expected=sample["currentSize"].as_f64().unwrap();
            let actual=lower+(upper-lower)*native_size_random(seed);
            assert!((actual-expected).abs()<3e-7,"size weight seed {seed}: {actual} != {expected}");
        }
        let mut emitter=Emitter::parse("native006".into(),reference["system"].as_str().unwrap(),"",Matrix::identity()).unwrap();
        assert!(emitter.native_initial.is_some());emitter.advance(0.25);
        assert_eq!(emitter.particles.len(),40);
        for (p,sample) in emitter.particles.iter().zip(reference["frames"][0]["particles"].as_array().unwrap()){
            assert_eq!(p.native_seed,Some(sample["seed"].as_u64().unwrap() as u32));
            assert!((p.life-sample["life"].as_f64().unwrap()).abs()<2e-7);
            assert!((p.size[0]-sample["startSize"].as_f64().unwrap()).abs()<4e-6);
            for (i,key) in ["r","g","b","a"].into_iter().enumerate(){
                let expected=sample["startColor"][key].as_u64().unwrap() as f64;
                assert!((p.color[i]*255.-expected).abs()<=1.,"initial color {key}");
            }
        }
        for frame in reference["frames"].as_array().unwrap(){for sample in frame["particles"].as_array().unwrap(){
            let seed=sample["seed"].as_u64().unwrap() as u32;
            let p=emitter.particles.iter().find(|p|p.native_seed==Some(seed)).unwrap();
            let actual=emitter.particle_size_without_noise(p,sample["normalizedAge"].as_f64().unwrap())[0];
            let expected=sample["currentSize"].as_f64().unwrap();
            assert!((actual-expected).abs()<0.001,"seed {seed}: {actual} != {expected}");
        }}
        let before=emitter.particles.iter().map(|p|(p.native_seed,p.life,p.size)).collect::<Vec<_>>();
        emitter.restart();emitter.advance(0.25);
        assert_eq!(before,emitter.particles.iter().map(|p|(p.native_seed,p.life,p.size)).collect::<Vec<_>>());
        let mut mesh=emitter.clone();mesh.mesh_mode=true;mesh.native_initial=None;
        assert_eq!(mesh.random_value(0.123,11),0.123);
    }
    #[test]
    fn real_bubbles_03_and_04_rise_with_velocity_modules(){
        for name in ["ui_bubble03_effect","ui_bubble04_move_effect"]{
            let path=format!("C:/Git/g003_client/Assets/Res/Prefabs/Effect/{name}.prefab");
            let Ok(text)=std::fs::read_to_string(path) else{continue};let docs=crate::parse_unity_yaml(&text);let mut moving=0;
            for system in docs.iter().filter(|d|d.type_name=="ParticleSystem"&&section(&d.text,"VelocityModule").is_some_and(enabled)){
                let renderer=docs.iter().find(|d|d.type_name=="ParticleSystemRenderer"&&d.game_object==system.game_object).unwrap();
                let mut emitter=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap();
                assert!(emitter.velocity_life.is_some());
                for _ in 0..120{emitter.advance(1./60.);}
                assert!(!emitter.particles.is_empty(),"{name}");
                let p=&emitter.particles[0];let a=emitter.motion(p,p.life*0.2).0;let b=emitter.motion(p,p.life*0.6).0;
                assert!(b[1]>a[1]+0.1,"{name}: {a:?} -> {b:?}");moving+=1;
            }assert!(moving>0,"{name}");
        }
    }
    #[test]
    fn real_climb_water_accepts_three_axis_mesh_start_rotation(){
        let path="C:/Git/g003_client/Assets/Res/Prefabs/Effect/ui_climb_water_effect.prefab";
        let Ok(text)=std::fs::read_to_string(path) else{return};let docs=crate::parse_unity_yaml(&text);let mut count=0;
        for system in docs.iter().filter(|d|d.type_name=="ParticleSystem"&&section(&d.text,"InitialModule").is_some_and(|v|value(v,"rotation3D")==Some("1"))){
            let renderer=docs.iter().find(|d|d.type_name=="ParticleSystemRenderer"&&d.game_object==system.game_object).unwrap();
            let mut emitter=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap();
            assert!(emitter.rotation_x.is_some()&&emitter.rotation_y.is_some()&&emitter.mesh_mode);
            for _ in 0..120{emitter.advance(1./60.);}
            assert!(emitter.particles.iter().any(|p|p.rotation_xy[0].abs()>1.));
            if emitter.size_life_z.is_some(){
                let mesh=crate::render_system::mesh::fbx(std::path::Path::new("C:/Git/g003_client/Assets/Res/Mesh/Effect/water004.FBX")).unwrap();
                let min=mesh.vertices.iter().map(|v|v.position[2] as f64).fold(f64::INFINITY,f64::min);
                let max=mesh.vertices.iter().map(|v|v.position[2] as f64).fold(f64::NEG_INFINITY,f64::max);
                assert!((emitter.pivot[2]-0.8).abs()<1e-6);
                assert!(max-emitter.pivot[2]*(max-min)<0.,"The animated cap must extend on the negative side of its depth pivot");
            }
            for p in &emitter.particles{
                let euler=emitter.mesh_euler(p,p.rotation);
                assert_eq!(euler,[p.rotation_xy[0],p.rotation_xy[1],p.rotation]);
                // These caps have a 260–280 degree X tilt. Preserve their
                // convex orientation, including the fixed-size mesh_02 layer.
                let direction=rotate([0.,0.,1.],euler);
                assert!(direction[1] > 0.9,"{}: {direction:?}",system.file_id);
            }
            count+=1;
        }assert_eq!(count,3);
    }
    #[test]
    fn velocity_limit_damping_drag_and_local_axes(){
        let unlimited=dynamics_emitter("  ClampVelocityModule:\n    enabled: 1\n    dampen: 0");
        assert!((unlimited.motion(&unlimited.particles[0],1.).0[2]-100.).abs()<1e-5);
        let mut limited=dynamics_emitter("  ClampVelocityModule:\n    enabled: 1\n    dampen: 1\n    magnitude:\n      scalar: 2");
        let (pos,vel)=limited.motion(&limited.particles[0],1.);
        assert!(pos[2]>0.&&pos[2]<5.);assert!((vel[2]-2.).abs()<1e-5);
        limited.limit=Some(dynamics::Limit::parse("separateAxis: 1\ndampen: 1\nx:\n  scalar: 1\nz:\n  scalar: 3").unwrap());
        limited.matrix=Matrix([[0.,0.,1.,0.],[0.,1.,0.,0.],[-1.,0.,0.,0.],[0.,0.,0.,1.]]);limited.rebuild_trajectories();
        assert!((limited.motion(&limited.particles[0],1.).1[0]-3.).abs()<1e-5);
        let drag=dynamics::Limit::parse("dampen: 0\ndrag:\n  scalar: 10\nmultiplyDragByParticleVelocity: 1\nmultiplyDragByParticleSize: 1").unwrap();
        let v=drag.apply(&limited,&limited.particles[0],0.5,1.,[100.,0.,0.]);assert!(v[0]>0.&&v[0]<1.);
    }
    #[test]
    fn curl_noise_is_repeatable_bounded_and_zero_strength_is_neutral(){
        let source="  NoiseModule:\n    enabled: 1\n    frequency: 0.1\n    damping: 1\n    octaves: 2\n    strength:\n      scalar: 5\n    scrollSpeed:\n      scalar: 0.5";
        let emitter=dynamics_emitter(source);let particle=&emitter.particles[0];
        let a=emitter.motion(particle,0.75);let b=emitter.motion(particle,0.75);assert_eq!(a,b);
        assert!(a.0.iter().chain(a.1.iter()).all(|v|v.is_finite()));
        assert!((a.0[0].abs()+a.0[1].abs())>1e-4);
        assert!(particle.trajectory.as_ref().unwrap().len()<=513);
        let zero=dynamics_emitter(&source.replace("scalar: 5","scalar: 0"));
        let neutral=zero.motion(&zero.particles[0],1.);assert!((neutral.0[2]-100.).abs()<1e-4);assert!(neutral.0[0].abs()<1e-6&&neutral.0[1].abs()<1e-6);
        let replay=seek_for_test(emitter.clone(),0.75);let earlier=seek_for_test(emitter,0.25);let again=seek_for_test(earlier,0.75);
        assert_eq!(replay.motion(&replay.particles[0],0.75),again.motion(&again.particles[0],0.75));
    }
    #[test]
    fn noise_size_and_rotation_follow_motion_with_zero_scroll(){
        let source="  NoiseModule:\n    enabled: 1\n    frequency: 0.5\n    damping: 1\n    strength:\n      scalar: 0.05\n    positionAmount:\n      scalar: 0\n    rotationAmount:\n      scalar: 10\n    sizeAmount:\n      scalar: 1\n    scrollSpeed:\n      scalar: 0";
        let moving=dynamics_emitter(source);let p=&moving.particles[0];
        let samples=(1..=8).map(|i|moving.noise_appearance(p,i as f64*0.05)).collect::<Vec<_>>();
        assert!(samples.iter().any(|s|(s.1[0]-samples[0].1[0]).abs()>1e-5),"moving sizes must not retain birth-position noise");
        assert!(samples.iter().any(|s|(s.0-samples[0].0).abs()>1e-5),"moving rotations must not retain birth-position noise");
        for (i,sample) in samples.iter().enumerate(){
            let age=(i+1) as f64*0.05;
            let size=moving.particle_size(p,age/p.life);
            let base=moving.particle_size_without_noise(p,age/p.life);
            assert!((size[0]-base[0]*sample.1[0]).abs()<1e-10);
        }
        let mut stationary=moving.clone();for p in &mut stationary.particles{p.velocity=[0.;3];}stationary.rebuild_trajectories();
        let p=&stationary.particles[0];assert_eq!(stationary.noise_appearance(p,0.05),stationary.noise_appearance(p,0.4));
        let replay=seek_for_test(moving.clone(),0.3);let again=seek_for_test(seek_for_test(moving,0.1),0.3);
        assert_eq!(replay.noise_appearance(&replay.particles[0],0.3),again.noise_appearance(&again.particles[0],0.3));
    }
    #[test]
    fn native_noise_damping_scales_appearance_by_inverse_frequency(){
        let rows:serde_json::Value=serde_json::from_str(include_str!("../tools/unity/fixtures/fireworks006-noise-damping.json")).unwrap();
        for pair in rows.as_array().unwrap().chunks_exact(2){
            let frequency=pair[0]["frequency"].as_f64().unwrap();
            let plain=pair[0]["bakedSize"].as_f64().unwrap();let damped=pair[1]["bakedSize"].as_f64().unwrap();
            assert!(!pair[0]["damping"].as_bool().unwrap()&&pair[1]["damping"].as_bool().unwrap());
            assert!((damped-(1.+(plain-1.)/frequency)).abs()<1e-6);
        }
        let emitter=dynamics_emitter("");let p=&emitter.particles[0];
        for frequency in [0.25,0.5,1.,2.]{
            let source=format!("frequency: {frequency}\nstrength:\n  scalar: 0.01\nsizeAmount:\n  scalar: 1\nrotationAmount:\n  scalar: 1\n");
            let plain=dynamics::Noise::parse(&format!("{source}damping: 0")).unwrap().appearance(p,0.1,[1.,2.,3.],false);
            let damped=dynamics::Noise::parse(&format!("{source}damping: 1")).unwrap().appearance(p,0.1,[1.,2.,3.],false);
            assert!((damped.1[0]-(1.+(plain.1[0]-1.)/frequency)).abs()<1e-12);
            assert!((damped.0-plain.0/frequency).abs()<1e-12);
        }
    }
    #[test]
    fn native_006_lifetime_color_and_alpha_use_independent_seed_stream(){
        let reference:serde_json::Value=serde_json::from_str(include_str!("../tools/unity/fixtures/fireworks006-transition-reference.json")).unwrap();
        for row in reference["colorRandom"].as_array().unwrap(){
            let seed=row[0].as_u64().unwrap() as u32;let expected=row[1].as_f64().unwrap();
            assert!((native_color_random(seed)*255.-expected).abs()<=2.,"controlled seed {seed}");
        }
        let mut emitter=dynamics_emitter("");
        emitter.color_life=Some(Color::parse(section(reference["colorModule"].as_str().unwrap(),"gradient")).unwrap());
        let mut p=emitter.particles[0].clone();
        for row in reference["samples"].as_array().unwrap(){
            let seed=row[0].as_u64().unwrap() as u32;p.native_seed=Some(seed);
            let actual=emitter.color_life_at(&p,row[1].as_f64().unwrap());
            for i in 0..4{
                let start=row[2][i].as_f64().unwrap();let expected=row[3][i].as_f64().unwrap();
                assert!((start*actual[i]-expected).abs()<=2.,"seed {seed} channel {i}");
            }
        }
        p.native_seed=None;let t=0.4;
        assert_eq!(emitter.color_life_at(&p,t),emitter.color_life.as_ref().unwrap().at(t,emitter.random_value(p.random,10)));
    }
    #[test]
    fn native_mesh_and_billboard_rotations_match_baked_vertices(){
        use crate::render_system::scene::{Material,Program,RenderState,BlendFactor,UnityPipeline,Texture};
        let reference:serde_json::Value=serde_json::from_str(include_str!("../tools/unity/fixtures/native-mesh-and-billboard-rotation.json")).unwrap();
        let vector=|v:&serde_json::Value|["x","y","z"].map(|key|v[key].as_f64().unwrap());
        let program=Arc::new(Program{pipeline:UnityPipeline::BuiltIn,vertex:Arc::from(""),fragment:Arc::from(""),revision:1});
        let material=Arc::new(Material{program,state:RenderState{source:BlendFactor::One,destination:BlendFactor::OneMinusSourceAlpha,color_mask:[true;4],depth_write:false,cull_back:false},uniforms:Default::default(),textures:Default::default()});
        let texture=Arc::new(Texture{size:[1,1],rgba:Arc::from([255;4]),repeat:[false;2],revision:1});
        let template=Draw{strict_shader:false,component:Arc::from("native-rotation"),vertices:Arc::from([]),indices:Arc::from([0,1,2]),object_to_world:Matrix::identity().0.map(|row|row.map(|v|v as f32)),material,main_texture:texture};
        for row in reference["meshes"].as_array().unwrap(){
            let source=row["source"].as_array().unwrap();let p=&row["particle"];
            let mut emitter=Emitter::parse("mesh".into(),SYSTEM,"m_RenderMode: 4\nm_RenderAlignment: 2",Matrix::identity()).unwrap();
            emitter.advance(1./60.);emitter.particles.truncate(1);emitter.rotation_x=Some(Scalar::parse(None,0.).unwrap());
            let particle=&mut emitter.particles[0];let rotation=vector(&p["rotation3D"]).map(f64::to_radians);
            particle.rotation_xy=[rotation[0],rotation[1]];particle.rotation=rotation[2];particle.position=vector(&p["position"]);particle.velocity=[0.;3];particle.size=vector(&p["currentSize3D"]);
            let vertices=source.iter().map(|v|crate::render_system::scene::Vertex{position:vector(v).map(|v|v as f32),uv:[0.;2],uv2:[0.;2],normal:[0.,0.,-1.],tangent:[1.,0.,0.,1.],color:[1.;4]}).collect::<Vec<_>>();
            let draw=emitter.draw(&Draw{vertices:vertices.into(),..template.clone()});
            for (actual,expected) in draw.vertices.iter().zip(row["baked"].as_array().unwrap()){
                let expected=vector(expected);let distance=(0..3).map(|i|(actual.position[i] as f64-expected[i]).powi(2)).sum::<f64>().sqrt();
                assert!(distance<0.005,"{}: {distance}",row["path"]);
            }
            // Check the importer independently when the original FBX is available.
            let path=std::path::Path::new("C:/Git/g003_client").join(row["asset"].as_str().unwrap());
            if path.exists(){let imported=crate::render_system::mesh::fbx(&path).unwrap();for vertex in imported.vertices{
                assert!(source.iter().any(|point|{let point=vector(point);(0..3).map(|i|(vertex.position[i] as f64-point[i]).powi(2)).sum::<f64>()<1e-8}),"imported source vertices: {}",path.display());
            }}
        }
        for row in reference["billboards"].as_array().unwrap(){
            let mut emitter=Emitter::parse("billboard".into(),row["system"].as_str().unwrap(),"",Matrix::identity()).unwrap();
            assert!(emitter.native_initial.is_some());emitter.advance(1./60.);
            let particle=&mut emitter.particles[0];let native=&row["particle"];
            assert_eq!(particle.native_seed,Some(native["seed"].as_u64().unwrap() as u32));
            assert!((particle.rotation.to_degrees()-native["rotation3D"]["z"].as_f64().unwrap()).abs()<0.0001);
            assert!((particle.life-native["lifetime"].as_f64().unwrap()).abs()<1e-6);
            assert!((particle.size[0]-native["startSize"].as_f64().unwrap()).abs()<1e-4);
            particle.size=vector(&native["currentSize3D"]);particle.position=vector(&native["position"]);particle.velocity=[0.;3];
            let draw=emitter.draw(&template);
            for vertex in draw.vertices.iter(){assert!(row["baked"].as_array().unwrap().iter().any(|point|{let point=vector(point);(0..3).map(|i|(vertex.position[i] as f64-point[i]).powi(2)).sum::<f64>()<1e-6}));}
        }
    }
    #[test]
    fn size_noise_distribution_does_not_inherit_curl_velocity_spikes(){
        let reference:serde_json::Value=serde_json::from_str(include_str!("../tools/unity/fixtures/noise-size-field-reference.json")).unwrap();
        let mut emitter=dynamics_emitter("  NoiseModule:\n    enabled: 1\n    frequency: 0.5\n    damping: 1\n    strength:\n      scalar: 1\n    positionAmount:\n      scalar: 0\n    sizeAmount:\n      scalar: 1");
        let noise=emitter.noise.clone().unwrap();let mut p=emitter.particles[0].clone();
        let mut expected=Vec::new();let mut actual=Vec::new();
        for row in reference["samples"].as_array().unwrap(){
            emitter.seed=row[0].as_u64().unwrap();
            emitter.random();emitter.random();p.random=emitter.random();
            p.native_seed=Some(row[1].as_u64().unwrap() as u32);
            expected.push(row[2].as_f64().unwrap());
            actual.push(noise.appearance(&p,0.02,[0.;3],false).1[0]);
        }
        assert_eq!(expected.len(),256);
        let stats=|values:&[f64]|{let mean=values.iter().sum::<f64>()/values.len() as f64;
            let deviation=(values.iter().map(|v|(v-mean).powi(2)).sum::<f64>()/values.len() as f64).sqrt();
            let zero=values.iter().filter(|v|**v==0.).count() as f64/values.len() as f64;(mean,deviation,zero)};
        let native=stats(&expected);let preview=stats(&actual);
        // Native and preview permutations differ: compare controlled field
        // statistics, not falsely claiming point-for-point phase agreement.
        // Reusing the Curl component yields 81/256 zeros versus native 5/256.
        assert!((preview.0-native.0).abs()<0.15,"mean {preview:?} vs {native:?}");
        assert!((preview.1-native.1).abs()<0.2,"spread {preview:?} vs {native:?}");
        assert!(preview.2<native.2+0.05,"zero-size rate {preview:?} vs {native:?}");
    }
    #[test]
    fn three_axis_noise_changes_aspect_without_collapsing_all_axes_together(){
        let reference:serde_json::Value=serde_json::from_str(include_str!("../tools/unity/fixtures/fireworks004-axis-size-reference.json")).unwrap();
        let frames=reference["frames"].as_array().unwrap();
        let seed=frames[0]["particles"][0]["seed"].as_u64().unwrap();
        let aspects=frames.iter().filter_map(|f|f["particles"].as_array().unwrap().iter().find(|p|p["seed"].as_u64()==Some(seed))).filter_map(|p|{
            let x=p["bakedSize"]["x"].as_f64().unwrap();let y=p["bakedSize"]["y"].as_f64().unwrap();(x>0.01).then_some(y/x)
        }).collect::<Vec<_>>();
        assert!(aspects.iter().any(|v|(v-aspects[0]).abs()>0.1),"native reference must change aspect, not only uniform size");
        let e=dynamics_emitter("  NoiseModule:\n    enabled: 1\n    frequency: 0.5\n    strength:\n      scalar: 1\n    positionAmount:\n      scalar: 0\n    sizeAmount:\n      scalar: 2");
        let p=&e.particles[0];let noise=e.noise.as_ref().unwrap();
        let mut different=false;let mut partial_collapse=false;
        for i in 0..256{
            let point=[i as f64*0.37,0.23,0.71];
            let uniform=noise.appearance(p,0.1,point,false).1;
            assert_eq!(uniform,[uniform[0];3]);
            let axes=noise.appearance(p,0.1,point,true).1;
            different|=(axes[0]-axes[1]).abs()>0.1;
            partial_collapse|=(axes[0]==0.&&axes[1]>0.1)||(axes[1]==0.&&axes[0]>0.1);
        }
        assert!(different&&partial_collapse);
    }
    #[test]
    fn noise_appearance_uses_simulation_snapshots_and_continuous_interpolation(){
        let reference:serde_json::Value=serde_json::from_str(include_str!("../tools/unity/fixtures/fireworks006-transition-reference.json")).unwrap();
        let rows=reference["noiseMotion"].as_array().unwrap();
        let initial=rows[0]["bakedSize"].as_f64().unwrap();
        for row in rows{
            let time=row["time"].as_f64().unwrap();let speed=row["speed"].as_f64().unwrap();
            if speed==0.||time<0.031{assert!((row["bakedSize"].as_f64().unwrap()-initial).abs()<5e-7);}
        }
        assert!(rows.iter().any(|row|row["speed"].as_f64().unwrap()>0.&&row["time"].as_f64().unwrap()>0.03&&(row["bakedSize"].as_f64().unwrap()-initial).abs()>0.01));
        let source="  NoiseModule:\n    enabled: 1\n    frequency: 0.5\n    strength:\n      scalar: 0.05\n    positionAmount:\n      scalar: 0\n    sizeAmount:\n      scalar: 1\n    rotationAmount:\n      scalar: 10\n    scrollSpeed:\n      scalar: 0";
        let emitter=dynamics_emitter(source);let p=&emitter.particles[0];
        let samples=p.trajectory.as_ref().unwrap();let dt=p.life/(samples.len()-1) as f64;
        assert_eq!(emitter.noise_appearance(p,0.),emitter.noise_appearance(p,dt*0.5));
        for i in 1..samples.len()-1{
            let a=emitter.noise_appearance(p,i as f64*dt);let b=emitter.noise_appearance(p,(i+1) as f64*dt);
            let mid=emitter.noise_appearance(p,(i as f64+0.5)*dt);
            assert!((mid.0-(a.0+b.0)*0.5).abs()<1e-8);
            for axis in 0..3{assert!((mid.1[axis]-(a.1[axis]+b.1[axis])*0.5).abs()<1e-8);}
            let boundary=(i+1) as f64*dt;let before=emitter.noise_appearance(p,boundary-1e-9);let after=emitter.noise_appearance(p,boundary+1e-9);
            for axis in 0..3{assert!((after.1[axis]-before.1[axis]).abs()<1e-6);}
        }
    }
    #[test]
    fn real_fireworks_accepts_limits_noise_and_distributed_trails(){
        let path="C:/Git/g003_client/Assets/Res/Prefabs/Effect/ui_common_fireworks_1.prefab";
        let Ok(text)=std::fs::read_to_string(path) else{return};let docs=crate::parse_unity_yaml(&text);let mut counts=[0;3];
        for system in docs.iter().filter(|d|d.type_name=="ParticleSystem"){
            let renderer=docs.iter().find(|d|d.type_name=="ParticleSystemRenderer"&&d.game_object==system.game_object).unwrap();
            let emitter=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap();
            for (module,parsed) in [("ClampVelocityModule",emitter.limit.is_some()),("NoiseModule",emitter.noise.is_some()),("TrailModule",emitter.trail.is_some())]{
                assert_eq!(parsed,section(&system.text,module).is_some_and(enabled),"{}: {module}",system.file_id);
            }
            counts[0]+=usize::from(emitter.limit.is_some());counts[1]+=usize::from(emitter.noise.is_some());counts[2]+=usize::from(emitter.trail.is_some());
            assert!(!emitter.warnings.iter().any(|v|v.contains("ClampVelocityModule is not reproduced")||v.contains("NoiseModule is not reproduced")));
        }assert!(counts.iter().all(|count|*count>0),"fixture must exercise all three modules: {counts:?}");
    }
    #[test]
    fn real_flame_sheet_uv_replays_deterministically(){
        let path="C:/Git/g001_client_new/Assets/Res/Prefabs/Effect/alazing_flames.prefab";
        let Ok(text)=std::fs::read_to_string(path) else{return};let docs=crate::parse_unity_yaml(&text);let mut checked=0;
        for system in docs.iter().filter(|d|d.type_name=="ParticleSystem"){
            if !section(&system.text,"UVModule").is_some_and(enabled){continue;}
            let renderer=docs.iter().find(|d|d.type_name=="ParticleSystemRenderer"&&d.game_object==system.game_object).unwrap();
            let emitter=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap();let sheet=emitter.sheet.as_ref().unwrap();assert_eq!((sheet.x,sheet.y),(4,4));
            let a=seek_for_test(emitter.clone(),0.1);let _later=seek_for_test(emitter.clone(),0.5);let b=seek_for_test(emitter,0.1);
            let uvs=|e:&Emitter|e.particles.iter().map(|p|e.sheet.as_ref().unwrap().uv(((e.time-p.birth)/p.life).clamp(0.,1.),p.random,[0.,0.])).collect::<Vec<_>>();
            assert!(!a.particles.is_empty());assert_eq!(uvs(&a),uvs(&b));checked+=1;
        }assert!(checked>0);
    }

    fn seek_for_test(emitter:Emitter,time:f32)->Emitter{
        let job=SeekJob::start(vec![emitter],time,eframe::egui::Context::default());
        job.receiver.recv_timeout(std::time::Duration::from_secs(5)).unwrap().1.remove(0)
    }
    fn state_for_test(e:&Emitter)->(u64,Vec<(f64,f64,[f64;3],[f64;3],[f64;4],f64)>){
        (e.seed,e.particles.iter().map(|p|(p.birth,p.life,p.position,p.size,p.color,p.random)).collect())
    }
    #[test]
    fn seek_replays_forward_and_backward_with_original_random_seed(){
        let system=SYSTEM.replace("scalar: 0.2","scalar: 2").replace("  looping: 0","  looping: 1");
        let mut expected=Emitter::parse("renderer".into(),&system,"",Matrix::identity()).unwrap();
        for _ in 0..6{expected.advance(1./60.);}
        let mut later=expected.clone();for _ in 0..20{later.advance(1./60.);}
        let rewound=seek_for_test(later,0.1);
        assert_eq!(state_for_test(&rewound),state_for_test(&expected));
        assert!((rewound.playback_elapsed()-0.1).abs()<1e-5);
        let forward=seek_for_test(rewound,0.3);
        for _ in 0..12{expected.advance(1./60.);}
        assert_eq!(state_for_test(&forward),state_for_test(&expected));
        let repeated=seek_for_test(forward,0.1);
        let fresh=seek_for_test(expected,0.1);assert_eq!(state_for_test(&repeated),state_for_test(&fresh));
    }
    #[test]
    fn seek_keeps_prewarm_and_simulation_speed_while_using_playback_seconds(){
        let system=SYSTEM.replace("  looping: 0","  looping: 1\n  prewarm: 1\n  simulationSpeed: 2").replace("scalar: 0.2","scalar: 2");
        let mut expected=Emitter::parse("renderer".into(),&system,"",Matrix::identity()).unwrap();
        assert_eq!(expected.playback_elapsed(),0.);let start=expected.time;
        for _ in 0..6{expected.advance(1./60.);}
        let actual=seek_for_test(expected.clone(),0.1);
        assert_eq!(state_for_test(&actual),state_for_test(&expected));assert!((actual.time-start-0.2).abs()<0.02);
        assert!((actual.playback_elapsed()-0.1).abs()<1e-5);
    }
    #[test]
    fn stop_clears_particles_and_playback_time_and_restart_emits_again(){
        let mut e=Emitter::parse("renderer".into(),SYSTEM,"",Matrix::identity()).unwrap();e.advance(1./60.);
        assert!(!e.particles.is_empty());e.advance(0.25);assert!(e.particles.is_empty());e.stop();e.advance(0.1);
        assert_eq!(e.playback_elapsed(),0.);assert!(e.particles.is_empty());assert!(!e.is_playing());
        e.restart();e.advance(1./60.);assert_eq!(e.particles.len(),2);
    }

    #[test]
    fn prewarm_cache_replays_without_repeating_simulation_work(){
        let system=SYSTEM.replace("  looping: 0","  looping: 1\n  prewarm: 1").replace("scalar: 0.2","scalar: 2");
        let mut emitter=Emitter::parse("renderer".into(),&system,"",Matrix::identity()).unwrap();
        assert!(emitter.time>=0.99 && !emitter.particles.is_empty());
        let seed=emitter.seed;let count=emitter.particles.len();let random=emitter.particles[0].random;
        emitter.advance(0.25);emitter.restart();assert_eq!(emitter.seed,seed);assert_eq!(emitter.particles.len(),count);assert_eq!(emitter.particles[0].random,random);
    }
    #[test]
    #[ignore="Requires the user's g003 project"]
    fn real_lighthouse_prewarmed_systems_parse_and_emit(){
        let text=std::fs::read_to_string("C:/Git/g003_client/Assets/Res/Prefabs/Effect/building_night_lighthouse_01_effect.prefab").unwrap();let docs=crate::parse_unity_yaml(&text);let mut emitted=0;
        for system in docs.iter().filter(|d|d.type_name=="ParticleSystem") {
            let renderer=docs.iter().find(|d|d.type_name=="ParticleSystemRenderer" && d.game_object==system.game_object).unwrap();
            let mut emitter=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap_or_else(|e|panic!("{}: {e}",system.file_id));
            assert!(emitter.warm.is_some());emitter.advance(0.25);println!("{} time={} alive={} rate={} bursts={} max={} active={}",system.file_id,emitter.time,emitter.particles.len(),emitter.rate.at(0.5,0.5),emitter.bursts.len(),emitter.max,emitter.active);if !emitter.particles.is_empty(){emitted+=1;}
        }assert!(emitted>=4);
    }
    use super::*;
    const SYSTEM:&str="ParticleSystem:\n  lengthInSec: 1\n  looping: 0\n  randomSeed: 42\n  InitialModule:\n    enabled: 1\n    maxNumParticles: 10\n    startLifetime:\n      scalar: 0.2\n    startSpeed:\n      scalar: 0\n    startSize:\n      scalar: 2\n  EmissionModule:\n    enabled: 1\n    rateOverTime:\n      scalar: 0\n    m_Bursts:\n    - serializedVersion: 2\n      time: 0\n      countCurve:\n        minMaxState: 0\n        scalar: 2\n        maxCurve:\n          m_Curve:\n          - serializedVersion: 3\n            time: 0\n            value: 1\n          - serializedVersion: 3\n            time: 1\n            value: 1\n      cycleCount: 1\n      repeatInterval: 0.01\n      probability: 1\n";
    #[test]
    fn nested_curve_keys_do_not_become_bursts_and_replay_is_deterministic(){
        let mut emitter=Emitter::parse("renderer".into(),SYSTEM,"",Matrix::identity()).unwrap();
        assert_eq!(emitter.bursts.len(),1);
        emitter.advance(1.0/60.0);assert_eq!(emitter.particles.len(),2);
        let first=emitter.particles[0].random;
        emitter.advance(0.25);assert!(emitter.particles.is_empty());
        emitter.restart();emitter.advance(1.0/60.0);assert_eq!(emitter.particles.len(),2);assert_eq!(emitter.particles[0].random,first);
    }
    #[test]
    fn thumbnail_particle_cap_survives_restart_without_affecting_full_preview(){
        let mut full=Emitter::parse("renderer".into(),SYSTEM,"",Matrix::identity()).unwrap();
        let mut thumbnail=full.clone();thumbnail.limit_thumbnail_particles(1);
        for _ in 0..2 {
            thumbnail.advance(1./60.);assert_eq!(thumbnail.particle_count(),1);
            thumbnail.restart();
        }
        full.advance(1./60.);assert_eq!(full.particle_count(),2);
    }
    #[test]
    fn emission_rate_duration_and_disabled_modules_are_respected(){
        let system=SYSTEM.replace("scalar: 0\n    m_Bursts:","scalar: 60\n    m_Bursts:").replace("scalar: 0.2","scalar: 2").replace("maxNumParticles: 10","maxNumParticles: 100");
        let mut emitter=Emitter::parse("renderer".into(),&system,"",Matrix::identity()).unwrap();
        emitter.advance(0.25);assert_eq!(emitter.particles.len(),17);
        for _ in 0..4{emitter.advance(0.25);}let count=emitter.particles.len();assert!(count>=60 && count<=63);
        emitter.advance(0.25);assert_eq!(emitter.particles.len(),count);
        assert!(Emitter::parse("renderer".into(),SYSTEM,"  m_RenderMode: 4",Matrix::identity()).is_err());
        let mut disabled=Emitter::parse("renderer".into(),&SYSTEM.replace("  randomSeed: 42","  randomSeed: 42\n  playOnAwake: 0"),"",Matrix::identity()).unwrap();disabled.advance(0.1);assert!(disabled.particles.is_empty());disabled.restart();disabled.advance(1.0/60.0);assert_eq!(disabled.particles.len(),2);
    }
    #[test]
    fn particle_draw_preserves_straight_vertex_color_for_original_shader(){
        use crate::render_system::scene::{Material,Program,RenderState,BlendFactor,UnityPipeline,Texture};
        let program=Arc::new(Program{pipeline:UnityPipeline::BuiltIn,vertex:Arc::from(""),fragment:Arc::from(""),revision:1});
        let material=Arc::new(Material{program,state:RenderState{source:BlendFactor::One,destination:BlendFactor::OneMinusSourceAlpha,color_mask:[true;4],depth_write:false,cull_back:false},uniforms:Default::default(),textures:Default::default()});
        let texture=Arc::new(Texture{size:[1,1],rgba:Arc::from([255;4]),repeat:[false;2],revision:1});
        let template=Draw{strict_shader:false,component:Arc::from("renderer"),vertices:Arc::from([]),indices:Arc::from([]),object_to_world:[[0.0;4];4],material,main_texture:texture};
        let mut emitter=Emitter::parse("renderer".into(),SYSTEM,"",Matrix::identity()).unwrap();emitter.advance(1.0/60.0);
        emitter.particles[0].color=[1.0,0.5,0.25,0.5];let draw=emitter.draw(&template);
        assert_eq!(draw.vertices.len(),8);assert_eq!(draw.indices.len(),12);
        assert_eq!(draw.vertices[0].color,[1.0,0.5,0.25,0.5]);assert_eq!(draw.vertices[0].uv,[0.0,0.0]);
        assert_eq!(draw.vertices[0].position,[-1.0,-1.0,0.0]);
        // A paper billboard rotating around Y becomes edge-on, with depth and
        // normals following the same tilt instead of dropping the whole layer.
        let mut paper=emitter.clone();paper.particles.truncate(1);paper.particles[0].life=2.;
        paper.time=paper.particles[0].birth+1.;
        paper.rotation_life_xy=Some([Scalar::parse(None,0.).unwrap(),Scalar::parse(None,std::f64::consts::FRAC_PI_2).unwrap()]);
        let tilted=paper.draw(&template);
        assert_eq!(tilted.vertices.len(),4);
        assert!(tilted.vertices.iter().all(|v|v.position[0].abs()<1e-5));
        assert!((tilted.vertices[0].position[2].abs()-1.).abs()<1e-5);
        assert!(tilted.vertices.iter().all(|v|v.normal[0]>0.99));
        // A stretched sprite keeps its renderer pivot in the original particle
        // size units. Length/velocity stretching must not multiply the offset.
        let mut streak=emitter.clone();streak.particles.truncate(1);streak.particles[0].velocity=[0.,100.,0.];
        for velocity_scale in [0.,2.]{
            streak.stretch=Some([10.,velocity_scale]);streak.pivot=[0.;3];let centered=streak.draw(&template);
            streak.pivot=[0.,3.,0.];let shifted=streak.draw(&template);
            for (a,b) in centered.vertices.iter().zip(shifted.vertices.iter()){
                assert!((b.position[1]-a.position[1]-6.).abs()<1e-5);
            }
            let height=shifted.vertices.iter().map(|v|v.position[1]).fold(f32::NEG_INFINITY,f32::max)-shifted.vertices.iter().map(|v|v.position[1]).fold(f32::INFINITY,f32::min);
            assert!((height-(20.+100.*velocity_scale) as f32).abs()<1e-4);
        }
        // Renderer pivot is a signed geometry offset, not a UI anchor.
        // The lighthouse uses a negative Y pivot to extend below its origin.
        emitter.particles.truncate(1);
        emitter.pivot=[-0.05,-0.51,0.0];
        let draw=emitter.draw(&template);
        assert!((draw.vertices[0].position[0]+1.1).abs()<1e-6);
        assert!((draw.vertices[0].position[1]+2.02).abs()<1e-6);
        assert!((draw.vertices[2].position[1]+0.02).abs()<1e-6);
        emitter.particles[0].rotation=std::f64::consts::PI;
        let draw=emitter.draw(&template);
        assert!((draw.vertices[0].position[0]-1.1).abs()<1e-6);
        assert!((draw.vertices[0].position[1]-2.02).abs()<1e-6);
        emitter.time=1.;emitter.particles[0].life=2.;emitter.particles[0].birth=0.;
        emitter.pivot=[0.;3];emitter.particles[0].rotation=0.;
        emitter.gravity=Scalar::parse(Some("minMaxState: 3\nscalar: 0.1\nminScalar: 0.05\n"),0.).unwrap();
        for random in [0.,1.]{
            let expected_y=-4.905*(0.05+0.05*emitter.random_value(random,15));
            emitter.particles[0].random=random;
            let draw=emitter.draw(&template);
            let center_y=draw.vertices.iter().map(|v|v.position[1]).sum::<f32>()/4.;
            assert!((center_y as f64-expected_y).abs()<1e-6);
        }
        // Mesh particles keep actual geometry, UV and per-vertex tint.
        emitter.mesh_mode=true;emitter.mesh_local=true;emitter.gravity=Scalar::parse(None,0.).unwrap();
        let geometry=crate::render_system::mesh::quad();
        let mesh_template=Draw{vertices:geometry.vertices.into(),indices:geometry.submeshes.into_iter().next().unwrap().into(),..template.clone()};
        let mesh=emitter.draw(&mesh_template);assert_eq!(mesh.vertices.len(),4);assert_eq!(mesh.indices.len(),6);
        assert_eq!(mesh.vertices[0].uv,[0.,0.]);assert_eq!(mesh.vertices[0].color,[1.,0.5,0.25,0.5]);
        // A non-unit source mesh must use its physical dimensions for pivot.
        let mut wide=crate::render_system::mesh::quad();
        for v in &mut wide.vertices{v.position[0]*=4.;v.position[1]*=2.;}
        let wide_template=Draw{vertices:wide.vertices.into(),..mesh_template.clone()};
        let base=emitter.draw(&wide_template);
        emitter.pivot=[0.25,0.5,0.];let shifted=emitter.draw(&wide_template);
        for (a,b) in base.vertices.iter().zip(shifted.vertices.iter()){
            assert!((b.position[0]-a.position[0]-2.).abs()<1e-6);
            assert!((b.position[1]-a.position[1]-2.).abs()<1e-6);
        }
        emitter.particles[0].rotation=std::f64::consts::FRAC_PI_2;
        emitter.pivot=[0.;3];let base=emitter.draw(&wide_template);
        emitter.pivot=[0.25,0.5,0.];let shifted=emitter.draw(&wide_template);
        for (a,b) in base.vertices.iter().zip(shifted.vertices.iter()){
            assert!((b.position[0]-a.position[0]+2.).abs()<1e-6);
            assert!((b.position[1]-a.position[1]-2.).abs()<1e-6);
        }
        emitter.pivot=[0.;3];emitter.particles[0].rotation=0.;
        // Changing size must move a cap down without turning its convex face
        // inside out. Positive renderer depth pivot offsets toward -mesh Z.
        let mut cap=emitter.clone();cap.particles.truncate(1);cap.rotation_x=Some(Scalar::parse(None,0.).unwrap());
        cap.particles[0].rotation_xy=[3.*std::f64::consts::FRAC_PI_2,0.];
        cap.particles[0].size=[2.;3];cap.time=cap.particles[0].birth;cap.pivot=[0.,0.,0.8];
        let mut geometry=crate::render_system::mesh::quad();
        for v in &mut geometry.vertices{v.position[2]=v.position[0]+0.189;}
        let cap_template=Draw{vertices:geometry.vertices.into(),..mesh_template.clone()};
        let small=Scalar::parse(None,0.2).unwrap();cap.size_life_z=Some(small);
        let early=cap.draw(&cap_template);cap.size_life_z=Some(Scalar::parse(None,1.).unwrap());let late=cap.draw(&cap_template);
        for (a,b) in early.vertices.iter().zip(late.vertices.iter()){
            assert!(b.position[1]<a.position[1]);
            assert_eq!(a.uv,b.uv);assert_eq!(a.normal,b.normal);
        }
        // A depth-pivot translation must not mirror vertex-to-vertex vectors.
        cap.pivot=[0.;3];let unshifted=cap.draw(&cap_template);
        for i in 1..late.vertices.len(){for axis in 0..3{
            let a=late.vertices[i].position[axis]-late.vertices[0].position[axis];
            let b=unshifted.vertices[i].position[axis]-unshifted.vertices[0].position[axis];
            assert!((a-b).abs()<1e-5);
        }}
        // A real moving particle produces a strip; a stationary one does not.
        emitter.trail=Some(Trail::parse("enabled: 1\nmode: 0\ntextureMode: 0\nratio: 1\ninheritParticleColor: 0\nsizeAffectsWidth: 0\n").unwrap());
        emitter.particles[0].velocity=[1.,0.,0.];emitter.particles[0].random=0.5;
        let trail=emitter.draw_trails(&template,[[1.,0.,0.],[0.,1.,0.]]);assert!(!trail.indices.is_empty());
        assert!(trail.vertices.iter().all(|v|v.position.iter().all(|v|v.is_finite())));
        emitter.particles[0].velocity=[0.;3];assert!(emitter.draw_trails(&template,[[1.,0.,0.],[0.,1.,0.]]).vertices.is_empty());
        emitter.stop();assert!(emitter.particles.is_empty()&&emitter.dead_trails.is_empty());
    }
    #[test]
    #[ignore="Requires the user's g003 project"]
    fn real_newitem_prefab_initial_burst_and_lifetime(){
        let text=std::fs::read_to_string("C:/Git/g003_client/Assets/Res/Prefabs/Effect/board_item_newitem_effect.prefab").unwrap();let docs=crate::parse_unity_yaml(&text);
        let system=docs.iter().find(|d|d.type_name=="ParticleSystem").unwrap();let renderer=docs.iter().find(|d|d.type_name=="ParticleSystemRenderer" && d.game_object==system.game_object).unwrap();
        let mut emitter=Emitter::parse(renderer.file_id.clone(),&system.text,&renderer.text,Matrix::identity()).unwrap();assert_eq!(emitter.bursts.len(),1);emitter.advance(1.0/60.0);assert_eq!(emitter.particles.len(),1);
        assert!(emitter.particles[0].life>0.59 && emitter.particles[0].life<0.61);for _ in 0..4{emitter.advance(0.25);}assert!(emitter.particles.is_empty());
    }
}

/// Replay copies off the UI thread. Replacing/dropping a seek cancels obsolete work.
pub(crate) struct SeekJob {
    cancel:Arc<std::sync::atomic::AtomicBool>,
    receiver:std::sync::mpsc::Receiver<(f32,Vec<Emitter>)>,
}
impl Drop for SeekJob {fn drop(&mut self){self.cancel.store(true,std::sync::atomic::Ordering::Relaxed);}}
impl SeekJob {
    pub(crate) fn start(mut emitters:Vec<Emitter>,target:f32,ctx:eframe::egui::Context)->Self{
        let cancel=Arc::new(std::sync::atomic::AtomicBool::new(false));let worker=cancel.clone();
        let (send,receiver)=std::sync::mpsc::channel();
        std::thread::spawn(move||{
            let target=target.max(0.) as f64;
            for emitter in &mut emitters{
                emitter.restart();
                while emitter.playback_elapsed+1e-8<target{
                    if worker.load(std::sync::atomic::Ordering::Relaxed){return;}
                    emitter.advance((target-emitter.playback_elapsed).min(1./60.));
                }
            }
            if !worker.load(std::sync::atomic::Ordering::Relaxed){let _=send.send((target as f32,emitters));ctx.request_repaint();}
        });
        Self{cancel,receiver}
    }
    pub(crate) fn poll(&self,ctx:&eframe::egui::Context)->Option<(f32,Vec<Emitter>)>{
        let result=self.receiver.try_recv().ok();if result.is_none(){ctx.request_repaint_after(std::time::Duration::from_millis(16));}result
    }
}
