//! Explicit external component overrides, kept outside disposable cache directories.
use std::{collections::BTreeMap,path::{Path,PathBuf}};
use eframe::egui;
use crate::localization::tr;
fn config()->Result<PathBuf,String>{
    crate::app_cache::root().and_then(|p|p.parent().map(|p|p.join("UnityYAMLViewer-components/manual_paths.json"))).ok_or_else(||tr("无法确定组件目录").to_owned())
}
fn read()->Result<BTreeMap<String,PathBuf>,String>{
    let path=config()?;
    if !path.exists(){return Ok(BTreeMap::new())}
    serde_json::from_slice(&std::fs::read(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())
}
pub(crate) fn selected(key:&str)->Option<PathBuf>{read().ok()?.remove(key)}
fn save(key:&str,path:Option<PathBuf>)->Result<(),String>{
    let mut values=read()?;
    if let Some(path)=path {values.insert(key.into(),path);}else{values.remove(key);}
    let file=config()?;std::fs::create_dir_all(file.parent().unwrap()).map_err(|e|e.to_string())?;
    let temporary=file.with_extension("json.tmp");
    std::fs::write(&temporary,serde_json::to_vec_pretty(&values).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    std::fs::rename(temporary,file).map_err(|e|e.to_string())
}
pub(crate) fn validate_tool(path:&Path,name:&str)->Result<(),String>{
    if !path.is_absolute()||!path.is_file(){return Err(tr("请选择存在的程序或 DLL 的绝对路径。").into())}
    if name=="pdfium" {return crate::third_party::validate_library(path)}
    if name=="yt-dlp" {return yt_dlp_version(path).map(|_| ());}
    let output=crate::media_tools::command(path).arg("-version").output().map_err(|e|e.to_string())?;
    if output.status.success()&&String::from_utf8_lossy(&output.stdout).trim_start().starts_with(&format!("{name} version")){Ok(())}
    else{Err(tr("指定程序与组件不匹配或无法运行。").into())}
}
pub(crate) fn yt_dlp_version_key(version: &str) -> Option<[u32; 4]> {
    let mut parts = version.split('.');
    let mut key = [0; 4];
    for (part, width) in key[..3].iter_mut().zip([4, 2, 2]) {
        let value = parts.next()?;
        if value.len() != width || !value.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
        *part = value.parse().ok()?;
    }
    if let Some(value) = parts.next() {
        if !value.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
        key[3] = value.parse().ok()?;
    }
    if parts.next().is_some() || !(1..=12).contains(&key[1]) || !(1..=31).contains(&key[2]) { return None; }
    Some(key)
}

pub(crate) fn yt_dlp_version(path: &Path) -> Result<String, String> {
    if let Some(version)=crate::media_tools::yt_cache::version(path){return Ok(version);}
    let output = crate::media_tools::command(path).args(["--ignore-config", "--no-update", "--version"])
        .output().map_err(|error| error.to_string())?;
    let version = String::from_utf8_lossy(&output.stdout);
    let version = version.trim();
    if output.status.success() && yt_dlp_version_key(version).is_some() {
        crate::media_tools::yt_cache::remember(path,version);
        return Ok(version.to_owned());
    }
    Err(tr("指定程序与组件不匹配或无法运行。").into())
}
#[derive(Default)]
pub(crate) struct Picker {value:Option<String>,error:Option<String>}

fn path_controls(ui: &mut egui::Ui, value: &mut String, labels: [&str; 3]) -> [bool; 3] {
    // Reserve the actual translated buttons and gaps. An oversized row widens
    // the parent scroll area, including all subsequent component cards.
    let mut measure = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("measure_path_actions")
            .layout(egui::Layout::left_to_right(egui::Align::Center))
            .sizing_pass()
            .invisible(),
    );
    for label in labels {
        let _ = measure.button(label);
    }
    let width = ui.available_width();
    let remaining = (width - measure.min_size().x - ui.spacing().item_spacing.x).floor();
    let input_width = if remaining >= 80.0 { remaining } else { width };
    ui.horizontal_wrapped(|ui| {
        ui.add(egui::TextEdit::singleline(value).desired_width(input_width));
        labels.map(|label| ui.button(label).clicked())
    }).inner
}

impl Picker {
    pub(crate) fn show(&mut self,ui:&mut egui::Ui,key:&str,label:&str)->bool {
        if self.value.is_none(){match read(){Ok(values)=>self.value=Some(values.get(key).map(|p|p.to_string_lossy().into_owned()).unwrap_or_default()),Err(e)=>{self.value=Some(String::new());self.error=Some(e);}}}
        let mut changed=false;let mut commit=false;let mut clear=false;
        ui.push_id(key,|ui|{
            ui.label(label);
            let [choose, save_path, reset] = path_controls(
                ui, self.value.as_mut().unwrap(), [tr("选择文件"), tr("保存"), tr("恢复自动")],
            );
            if choose {
                let extension=if key=="pdfium" {"dll"}else{"exe"};
                if let Some(path)=rfd::FileDialog::new().add_filter(label,&[extension]).pick_file(){self.value=Some(path.to_string_lossy().into_owned());commit=true;}
            }
            commit |= save_path;
            clear = reset;
        });
        if commit||clear {
            let path=if clear||self.value.as_deref()==Some(""){None}else{Some(PathBuf::from(self.value.as_deref().unwrap()))};
            let result=(||{if let Some(path)=&path {validate_tool(path,key)?;}save(key,path)})();
            match result {Ok(())=>{if clear{self.value=Some(String::new());}self.error=None;changed=true},Err(e)=>self.error=Some(e)}
        }
        if let Some(error)=&self.error{ui.colored_label(ui.visuals().error_fg_color,error);}
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::third_party::{component_card, install_progress::Shared};

    #[test]
    fn path_rows_keep_following_cards_inside_the_scroll_area() {
        let ctx = egui::Context::default();
        let progress = Shared::default();
        progress.phase(2);
        progress.bytes(1_792_645_120, 3_406_736_596);
        progress.log(format!("https://example.org/resolve/{}/windows/model.zip", "a".repeat(40)));
        for (width, labels) in [
            (524.0, ["选择文件", "保存", "恢复自动"]),
            (524.0, ["Choose file", "Save", "Use automatic detection"]),
            (260.0, ["Datei wählen", "Speichern", "Automatisch erkennen"]),
        ] {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.set_width(width);
                // Exercise wide actions even on test machines without CJK fonts.
                ui.spacing_mut().button_padding.x = 18.0;
                egui::ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
                    let available = ui.available_width();
                    let mut card_width = 0.0;
                    component_card(ui, "ffmpeg", |ui| {
                        card_width = ui.available_width();
                        for key in ["ffmpeg", "ffprobe"] {
                            ui.push_id(key, |ui| {
                                let mut path = format!("C:/{}{key}.exe", "long_path/".repeat(20));
                                path_controls(ui, &mut path, labels);
                            });
                            assert!(ui.available_width() <= card_width + 0.5);
                        }
                    });
                    component_card(ui, "subtitle-ai", |ui| {
                        let toggle = crate::theme::toggle_switch(ui, "GPU", &mut true);
                        assert!(toggle.rect.width() <= card_width + 0.5);
                    });
                    component_card(ui, "qwen3-tts", |ui| {
                        progress.show_for(ui, "Qwen3-TTS 1.7B");
                        assert!((ui.min_size().x - card_width).abs() <= 0.5);
                    });
                    assert!(ui.min_size().x <= available + 0.5);
                });
            });
            output.textures_delta.clear();
        }
    }
}
