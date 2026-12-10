//! Deterministic, bounded preview approximations of Unity's native dynamics.
//! Unity's native noise permutation and damping solver are not public APIs.
use super::*;

#[derive(Clone)]
pub(super) struct Force {axes:[Scalar;3],world:bool,randomized:bool}
impl Force {
    pub(super) fn travel_bound(&self,life:f64)->f64{
        0.5*life*life*self.axes.iter().map(|s|(0..=8).flat_map(|i|[s.at(i as f64/8.,0.).abs(),s.at(i as f64/8.,1.).abs()]).fold(0.,f64::max)).sum::<f64>()
    }
    pub(super) fn parse(text:&str)->Result<Self,String>{
        Ok(Self{axes:[Scalar::parse(section(text,"x"),0.)?,Scalar::parse(section(text,"y"),0.)?,Scalar::parse(section(text,"z"),0.)?],world:num(text,"inWorldSpace",0.)?!=0.,randomized:num(text,"randomizePerFrame",0.)?!=0.})
    }
    fn acceleration(&self,e:&Emitter,p:&Particle,t:f64,step:usize)->[f64;3]{
        let a=std::array::from_fn(|i|{
            let r=if self.randomized{(hash(step as i64,i as i64,0,p.random.to_bits())>>11) as f64/(1u64<<53) as f64}else{p.random};
            self.axes[i].at(t,r)
        });
        if self.world{a}else{e.rotate_offset(a)}
    }
}

#[derive(Clone)]
pub(super) struct Orbit {axes:[Scalar;3],offset:[Scalar;3],radial:Scalar,world:bool}
impl Orbit {
    pub(super) fn parse(text:&str)->Result<Option<Self>,String>{
        let axes=[Scalar::parse(section(text,"orbitalX"),0.)?,Scalar::parse(section(text,"orbitalY"),0.)?,Scalar::parse(section(text,"orbitalZ"),0.)?];
        let radial=Scalar::parse(section(text,"radial"),0.)?;
        if axes.iter().chain(std::iter::once(&radial)).all(|v|v.is_constant(0.)){return Ok(None);}
        Ok(Some(Self{axes,offset:[Scalar::parse(section(text,"orbitalOffsetX"),0.)?,Scalar::parse(section(text,"orbitalOffsetY"),0.)?,Scalar::parse(section(text,"orbitalOffsetZ"),0.)?],radial,world:num(text,"inWorldSpace",0.)?!=0.}))
    }
    fn velocity(&self,e:&Emitter,p:&Particle,t:f64,position:[f64;3])->[f64;3]{
        let omega=std::array::from_fn(|i|self.axes[i].at(t,p.random));
        let center=std::array::from_fn(|i|self.offset[i].at(t,p.random));
        let (omega,center)=if self.world{(omega,center)}else{(e.rotate_offset(omega),e.transform_offset(center))};
        let r=std::array::from_fn(|i|position[i]-center[i]);let tangent=cross(omega,r);let radius=length(r);let radial=self.radial.at(t,p.random);
        std::array::from_fn(|i|tangent[i]+if radius>1e-12{r[i]/radius*radial}else{0.})
    }
}

#[derive(Clone)]
pub(super) struct Limit {
    axes:[Scalar;3], magnitude:Scalar, drag:Scalar, separate:bool, world:bool,
    dampen:f64, size_drag:bool, velocity_drag:bool,pub(super) reference_step:f64,
}
impl Limit {
    pub(super) fn parse(text:&str)->Result<Self,String>{
        Ok(Self{axes:[Scalar::parse(section(text,"x"),1.)?,Scalar::parse(section(text,"y"),1.)?,Scalar::parse(section(text,"z"),1.)?],magnitude:Scalar::parse(section(text,"magnitude"),1.)?,drag:Scalar::parse(section(text,"drag"),0.)?,separate:num(text,"separateAxis",0.)?!=0.,world:num(text,"inWorldSpace",0.)?!=0.,dampen:num(text,"dampen",0.)?.clamp(0.,1.),size_drag:num(text,"multiplyDragByParticleSize",0.)?!=0.,velocity_drag:num(text,"multiplyDragByParticleVelocity",0.)?!=0.,reference_step:0.03})
    }
    pub(super) fn apply(&self,e:&Emitter,p:&Particle,t:f64,dt:f64,mut v:[f64;3])->[f64;3]{
        // Native Dampen is per update, not per second. Use the project's particle
        // timestep as a deterministic resimulation reference, not render FPS.
        let factor=1.-(1.-self.dampen).powf(dt/self.reference_step);
        if self.separate {
            let mut aligned=if self.world{v}else{e.unrotate(v)};
            for i in 0..3 {let limit=self.axes[i].at(t,p.random).max(0.);let excess=(aligned[i].abs()-limit).max(0.);aligned[i]-=aligned[i].signum()*excess*factor;}
            v=if self.world{aligned}else{e.rotate_offset(aligned)};
        }else{
            let speed=length(v);let limit=self.magnitude.at(t,p.random).max(0.);
            if speed>limit&&speed>1e-12{let ratio=(speed-(speed-limit)*factor)/speed;v=v.map(|x|x*ratio);}
        }
        let speed=length(v);let size=if self.size_drag{e.particle_size_without_noise(p,t).into_iter().fold(0.,f64::max)*e.draw_scale().into_iter().fold(0.,f64::max)}else{1.};
        let drag=self.drag.at(t,p.random).max(0.)*size;
        // Quadratic drag has an analytic, non-reversing decay over each step.
        let ratio=if self.velocity_drag{1./(1.+drag*speed*dt)}else{(-drag*dt).exp()};
        v.map(|x|x*ratio)
    }
}

#[derive(Clone)]
pub(super) struct Noise {
    strength:[Scalar;3],scroll:Scalar,remap:Option<[Scalar;3]>,
    position:Scalar,rotation:Scalar,size:Scalar,frequency:f64,damping:bool,
    octaves:usize,multiplier:f64,scale:f64,quality:u8,
}
impl Noise {
    pub(super) fn travel_bound(&self,life:f64)->f64{
        let maximum=|s:&Scalar|(0..=8).flat_map(|i|[s.at(i as f64/8.,0.).abs(),s.at(i as f64/8.,1.).abs()]).fold(0.,f64::max);
        self.strength.iter().map(maximum).fold(0.,f64::max)*maximum(&self.position)*if self.damping{1./self.frequency.max(0.01)}else{1.}*life
    }
    pub(super) fn parse(text:&str)->Result<Self,String>{
        let separate=num(text,"separateAxes",0.)?!=0.;
        let main=Scalar::parse(section(text,"strength"),1.)?;
        let remap=Scalar::parse(section(text,"remap"),1.)?;
        let octaves=num(text,"octaves",1.)?;let quality=num(text,"quality",2.)?;
        if octaves.fract()!=0.||!(1. ..=4.).contains(&octaves)||![0.,1.,2.].contains(&quality){return Err("Invalid particle noise octave count or quality".into());}
        Ok(Self{strength:[main.clone(),if separate{Scalar::parse(section(text,"strengthY"),1.)?}else{main.clone()},if separate{Scalar::parse(section(text,"strengthZ"),1.)?}else{main}],scroll:Scalar::parse(section(text,"scrollSpeed"),0.)?,remap:if num(text,"remapEnabled",0.)?!=0.{Some([remap.clone(),if separate{Scalar::parse(section(text,"remapY"),1.)?}else{remap.clone()},if separate{Scalar::parse(section(text,"remapZ"),1.)?}else{remap}])}else{None},position:Scalar::parse(section(text,"positionAmount"),1.)?,rotation:Scalar::parse(section(text,"rotationAmount"),0.)?,size:Scalar::parse(section(text,"sizeAmount"),0.)?,frequency:num(text,"frequency",0.5)?.max(0.),damping:num(text,"damping",1.)?!=0.,octaves:octaves as usize,multiplier:num(text,"octaveMultiplier",0.5)?.clamp(0.,1.),scale:num(text,"octaveScale",2.)?.clamp(0.,16.),quality:quality as u8})
    }
    fn field(&self,point:[f64;3],seed:u64,scalar:bool)->[f64;3]{
        let mut result=[0.;3];let mut amplitude=1.;let mut frequency=1.;let mut weight=0.;
        for octave in 0..self.octaves {
            let mut q=point.map(|v|v*frequency);let seed=seed.wrapping_add(octave as u64*31);
            let field=if scalar{
                if self.quality==0{q[1]=0.;q[2]=0.;}else if self.quality==1{q[2]=0.;}
                std::array::from_fn(|i|perlin(q,seed.wrapping_add(i as u64*0x10001)))
            }else{curl(q,seed,self.quality)};
            for i in 0..3{result[i]+=field[i]*amplitude;}weight+=amplitude;
            amplitude*=self.multiplier;frequency*=self.scale;
        }
        result.map(|v|(v/weight.max(1e-12)).clamp(-1.,1.))
    }
    pub(super) fn sample(&self,p:&Particle,age:f64,point:[f64;3])->[f64;3]{
        self.sample_field(p,age,point,false)
    }
    fn sample_field(&self,p:&Particle,age:f64,point:[f64;3],scalar:bool)->[f64;3]{
        let t=(age/p.life).clamp(0.,1.);let scroll=self.scroll.at(t,p.random)*(p.birth+age);
        let seed=(p.random.to_bits()).wrapping_mul(0x9e3779b97f4a7c15);
        let q=std::array::from_fn(|i|point[i]*self.frequency+scroll+[13.7,47.1,91.3][i]);
        let noise=self.field(q,seed,scalar);
        let damping=if self.damping{1./self.frequency.max(0.01)}else{1.};
        std::array::from_fn(|i|{
            let n=self.remap.as_ref().map_or(noise[i],|map|map[i].at((noise[i]+1.)*0.5,p.random));
            n*self.strength[i].at(t,p.random)*damping
        })
    }
    pub(super) fn velocity(&self,p:&Particle,age:f64,point:[f64;3])->[f64;3]{self.sample(p,age,point).map(|v|v*self.position.at((age/p.life).clamp(0.,1.),p.random))}
    fn size_amount(&self,p:&Particle,t:f64)->f64{
        self.size.at(t,p.native_seed.map_or(p.random,native_noise_size_random))
    }
    pub(super) fn appearance(&self,p:&Particle,age:f64,point:[f64;3],size3d:bool)->(f64,[f64;3]){
        let t=(age/p.life).clamp(0.,1.);
        let size_amount=self.size_amount(p,t);
        if self.rotation.at(t,p.random)==0.&&size_amount==0.{return (0.,[1.;3]);}
        // Size is an appearance multiplier, not a velocity component. Reusing
        // a differentiated Curl component greatly over-amplifies size and
        // clips entire intervals to zero. Use the continuous scalar potential
        // for appearance; native permutation/phase are still approximate.
        let size_noise=self.sample_field(p,age,point,true);
        let rotation_amount=self.rotation.at(t,p.random);
        let rotation=if rotation_amount==0.{0.}else{(self.sample(p,age,point)[0]*rotation_amount).to_radians()};
        (rotation,std::array::from_fn(|i|(1.+size_noise[if size3d{i}else{0}]*size_amount).max(0.)))
    }

}
fn length(v:[f64;3])->f64{v.iter().map(|x|x*x).sum::<f64>().sqrt()}
fn hash(x:i64,y:i64,z:i64,seed:u64)->u64{
    let mut h=seed^(x as u64).wrapping_mul(0x9e3779b185ebca87)^(y as u64).wrapping_mul(0xc2b2ae3d27d4eb4f)^(z as u64).wrapping_mul(0x165667b19e3779f9);
    h^=h>>30;h=h.wrapping_mul(0xbf58476d1ce4e5b9);h^=h>>27;h=h.wrapping_mul(0x94d049bb133111eb);h^(h>>31)
}
fn perlin(q:[f64;3],seed:u64)->f64{
    let q=q.map(|v|v.clamp(-1e9,1e9));let cell=q.map(|v|v.floor() as i64);let f=std::array::from_fn::<_,3,_>(|i|q[i]-cell[i] as f64);
    let fade=f.map(|x|x*x*x*(x*(x*6.-15.)+10.));let mut value=0.;
    for x in 0..2{for y in 0..2{for z in 0..2{
        let h=hash(cell[0]+x,cell[1]+y,cell[2]+z,seed);let d=[f[0]-x as f64,f[1]-y as f64,f[2]-z as f64];
        let a=(h%3) as usize;let b=(a+1) %3;let gradient=if h&4==0{d[a]}else{-d[a]}+if h&8==0{d[b]}else{-d[b]};
        let weight=[x,y,z].iter().enumerate().map(|(i,v)|if *v==0{1.-fade[i]}else{fade[i]}).product::<f64>();value+=gradient*weight;
    }}}value
}
fn curl(q:[f64;3],seed:u64,quality:u8)->[f64;3]{
    let potential=|mut p:[f64;3],channel:usize|{if quality==0{p[1]=0.;p[2]=0.;}else if quality==1{p[2]=0.;}perlin(p,seed.wrapping_add(channel as u64*0x10001))};
    let derivative=|channel,axis|{let mut a=q;let mut b=q;a[axis]+=0.01;b[axis]-=0.01;(potential(a,channel)-potential(b,channel))/0.02};
    [derivative(2,1)-derivative(1,2),derivative(0,2)-derivative(2,0),derivative(1,0)-derivative(0,1)]
}

#[derive(Clone,Copy)]
pub(super) struct Sample {pub position:[f32;3],pub velocity:[f32;3],pub appearance:[f32;4]}
pub(super) fn trajectory(e:&Emitter,p:&Particle)->Arc<Vec<Sample>>{
    // At most 513 samples (about 20 KiB per particle); common short effects use 60 Hz.
    let steps=(p.life*60.).ceil().clamp(1.,512.) as usize;let dt=p.life/steps as f64;
    let mut position=e.transform_offset(p.position);let mut velocity=e.transform_offset(p.velocity);
    let mut previous_added=[0.;3];let mut previous_modifier=1.;let mut result=Vec::with_capacity(steps+1);
    let appearance_at=|age,point|{let (rotation,size)=e.noise.as_ref().map_or((0.,[1.;3]),|n|n.appearance(p,age,point,e.size_y.is_some()));[rotation as f32,size[0] as f32,size[1] as f32,size[2] as f32]};
    result.push(Sample{position:position.map(|v|v as f32),velocity:velocity.map(|v|v as f32),appearance:appearance_at(0.,position)});
    for step in 0..steps {
        // Native BakeMesh probes retain the birth appearance throughout the
        // first simulation step: sample before advancing the position.
        let appearance=appearance_at(step as f64*dt,position);
        let age=(step as f64+0.5)*dt;let t=age/p.life;let before=velocity.map(|v|v*previous_modifier);
        let mut added=[0.;3];
        if let Some((curves,world))=&e.velocity_life{let v=std::array::from_fn(|i|curves[i].at(t,p.random));added=if *world{v}else{e.transform_offset(v)};}
        if let Some(noise)=&e.noise{let n=noise.velocity(p,age,position);for i in 0..3{added[i]+=n[i];}}
        if let Some(orbit)=&e.orbital{let v=orbit.velocity(e,p,t,position);for i in 0..3{added[i]+=v[i];}}
        for i in 0..3{velocity[i]+=added[i]-previous_added[i];}previous_added=added;
        velocity[1]-=9.81*e.gravity.at(0.,e.random_value(p.random,15))*dt;
        if let Some(force)=&e.force{let a=force.acceleration(e,p,t,step);for i in 0..3{velocity[i]+=a[i]*dt;}}
        let modifier=e.speed_modifier.as_ref().map_or(1.,|v|v.at(t,p.random).max(0.));let mut effective=velocity.map(|v|v*modifier);
        if let Some(limit)=&e.limit{effective=limit.apply(e,p,t,dt,effective);}
        for i in 0..3{position[i]+=(before[i]+effective[i])*0.5*dt;}
        if modifier>1e-12{velocity=effective.map(|v|v/modifier);}previous_modifier=modifier;
        // Prevent malformed source curves from poisoning GPU vertices.
        for value in position.iter_mut().chain(velocity.iter_mut()){*value=if value.is_finite(){value.clamp(-1e9,1e9)}else{0.};}
        result.push(Sample{position:position.map(|v|v as f32),velocity:effective.map(|v|if v.is_finite(){v.clamp(-1e9,1e9) as f32}else{0.}),appearance});
    }Arc::new(result)
}
