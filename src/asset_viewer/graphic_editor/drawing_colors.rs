use super::*;

#[derive(Clone,Copy,Debug,PartialEq,serde::Serialize,serde::Deserialize)]
#[serde(default)]
struct Colors {foreground:[u8;4],background:[u8;4]}
impl Default for Colors {fn default()->Self{Self{foreground:[80,180,100,255],background:[0,0,0,255]}}}
impl Colors {
    fn load(path:&Path)->Self {std::fs::read(path).ok().and_then(|bytes|serde_json::from_slice(&bytes).ok()).unwrap_or_default()}
    fn save(&self,path:&Path)->Result<(),String>{
        std::fs::create_dir_all(path.parent().ok_or("Settings directory unavailable")?).map_err(|error|error.to_string())?;
        let temporary=path.with_extension(format!("{}.tmp",std::process::id()));
        let result=(||{
            std::fs::write(&temporary,serde_json::to_vec(self).map_err(|error|error.to_string())?).map_err(|error|error.to_string())?;
            crate::playlist::replace(&temporary,path)
        })();
        if result.is_err(){let _=std::fs::remove_file(temporary);}
        result
    }
}
fn preference()->&'static std::sync::Mutex<Colors>{
    static COLORS:std::sync::OnceLock<std::sync::Mutex<Colors>>=std::sync::OnceLock::new();
    COLORS.get_or_init(||std::sync::Mutex::new(if cfg!(test){Colors::default()}else{crate::last_open_dir_config_path()
        .map(|path|Colors::load(&path.with_file_name("drawing_colors.json"))).unwrap_or_default()}))
}
impl Editor {
    pub(super) fn sync_drawing_colors(&mut self){
        if cfg!(test){return;}
        let mut saved=preference().lock().unwrap_or_else(|error|error.into_inner());
        let current=(self.color,self.drawing_background);
        if self.drawing_color_stamp.is_some_and(|stamp|stamp!=current){
            let value=Colors{foreground:self.color,background:self.drawing_background};
            let result=(||->Result<(),String>{
                if cfg!(test){return Ok(());}
                let path=crate::last_open_dir_config_path().ok_or("Settings directory unavailable")?.with_file_name("drawing_colors.json");
                value.save(&path)
            })();
            if let Err(error)=result {crate::error_log::error("drawing/colors",error);}
            *saved=value;
        } else {
            self.color=saved.foreground;self.drawing_background=saved.background;
        }
        self.drawing_color_stamp=Some((self.color,self.drawing_background));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drawing_colors_roundtrip_and_replace_keep_both_alpha_channels(){
        let path=std::env::temp_dir().join(format!("uyav-drawing-colors-{}-{}.json",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        assert_eq!(Colors::load(&path),Colors::default());
        let first=Colors{foreground:[1,2,3,120],background:[4,5,6,200]};
        first.save(&path).unwrap();assert_eq!(Colors::load(&path),first);
        let next=Colors{foreground:first.background,background:first.foreground};
        next.save(&path).unwrap();assert_eq!(Colors::load(&path),next);
        std::fs::remove_file(path).unwrap();
    }
}
