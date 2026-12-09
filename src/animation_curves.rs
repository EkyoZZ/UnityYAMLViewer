//! Unity animation key blocks and curve evaluation. Preserve unrelated YAML verbatim.
use std::collections::BTreeSet;
use eframe::egui::{self, Color32, Stroke};
use crate::{AnimationBinding, SelectedKeyframe, editing, localization::tr};
#[derive(Clone)]
struct Block { start: usize, end: usize, time_line: usize, parent: usize, time: f64, fields: Vec<(String,String)> }
pub(crate) struct ScalarSampler(Vec<Block>);
impl ScalarSampler {
    pub(crate) fn parse(text:&str)->Option<Self>{let mut keys=blocks(text);keys.sort_by(|a,b|a.time.total_cmp(&b.time));(!keys.is_empty()).then_some(Self(keys))}
    pub(crate) fn at(&self,time:f64)->f64{let first=&self.0[0];let last=self.0.last().unwrap();if time<=first.time{return number(first,"value",None).unwrap_or(0.0);}if time>=last.time{return number(last,"value",None).unwrap_or(0.0);}let a=self.0.iter().rev().find(|k|k.time<=time).unwrap();let b=self.0.iter().find(|k|k.time>=time).unwrap();evaluate(a,b,time,None).map_or(0.0,|v|v.0)}
}
fn blocks(text: &str) -> Vec<Block> {
    let lines: Vec<_> = text.split_inclusive('\n').collect();
    let mut result = Vec::new(); let mut parent = 0;
    for (i,line) in lines.iter().enumerate() {
        if line.trim() == "m_Curve:" { parent = i; }
        if !line.trim().starts_with("time:") || i == 0 || !lines[i-1].trim().starts_with("- serializedVersion:") { continue; }
        let indent = lines[i-1].len()-lines[i-1].trim_start().len();
        let end = (i+1..lines.len()).find(|j| !lines[*j].trim().is_empty() && lines[*j].len()-lines[*j].trim_start().len() <= indent).unwrap_or(lines.len());
        let fields = lines[i..end].iter().filter_map(|line| line.trim().split_once(':').map(|(k,v)| (k.to_string(),v.trim().to_string()))).collect();
        if let Some(time) = line.trim().strip_prefix("time:").and_then(|s| s.trim().parse::<f64>().ok()).filter(|t| t.is_finite()) {
            result.push(Block {start:i-1,end,time_line:i,parent,time,fields});
        }
    } result
}
fn field<'a>(block: &'a Block, name: &str) -> &'a str { block.fields.iter().find(|(k,_)| k == name).map_or("",|(_,v)| v) }
// Unity stores several curve channels in one YAML field. Slopes may be
// infinite when a channel holds its value until the next keyframe.
fn curve_component<'a>(raw: &'a str, axis: &str) -> Option<&'a str> {
    let body = raw.trim().strip_prefix('{')?.strip_suffix('}')?;
    let mut found = None;
    for entry in body.split(',') {
        let (name, value) = entry.split_once(':')?;
        if name.trim() == axis {
            if found.is_some() { return None; }
            found = Some(value.trim());
        }
    }
    found
}

fn number(block: &Block, name: &str, component: Option<&str>) -> Option<f64> {
    let raw = field(block, name);
    match component {
        Some(axis) => {
            let value: f64 = curve_component(raw, axis)?.parse().ok()?;
            (value.is_finite() || (value.is_infinite() && matches!(name, "inSlope" | "outSlope"))).then_some(value)
        }
        None => raw.parse().ok(),
    }
}

fn tangent_field(raw: &str, component: Option<&str>, replacement: String) -> Option<String> {
    let Some(axis) = component else { return Some(replacement); };
    curve_component(raw, axis)?;
    let mut fields = Vec::new();
    for entry in raw.trim().strip_prefix('{')?.strip_suffix('}')?.split(',') {
        let (name, _) = entry.split_once(':')?;
        if name.trim() == axis {
            fields.push(format!("{axis}: {replacement}"));
        } else {
            fields.push(entry.trim().to_owned());
        }
    }
    Some(format!("{{{}}}", fields.join(", ")))
}
fn components(raw: &str) -> Vec<&str> { if raw.starts_with('{') { raw.trim_matches(['{','}']).split(',').filter_map(|s| s.trim().split_once(':').map(|(k,_)|k)).collect() } else { Vec::new() } }
fn evaluate(a: &Block,b: &Block,time: f64,c: Option<&str>) -> Option<(f64,f64)> {
    let v0=number(a,"value",c)?; let v1=number(b,"value",c)?;
    let dt=b.time-a.time;
    if dt <= 0.0 {return Some((v0,0.0))}
    let m0=number(a,"outSlope",c).unwrap_or((v1-v0)/dt);
    let m1=number(b,"inSlope",c).unwrap_or((v1-v0)/dt);
    if !m0.is_finite() || !m1.is_finite() { return Some((if time < b.time {v0} else {v1},f64::INFINITY)); }
    let mode0=field(a,"weightedMode").parse::<u32>().unwrap_or(0);
    let mode1=field(b,"weightedMode").parse::<u32>().unwrap_or(0);
    let w0=if mode0 & 2 != 0 {number(a,"outWeight",c).unwrap_or(1.0/3.0).clamp(0.0,1.0)} else {1.0/3.0};
    let w1=if mode1 & 1 != 0 {number(b,"inWeight",c).unwrap_or(1.0/3.0).clamp(0.0,1.0)} else {1.0/3.0};
    let target=((time-a.time)/dt).clamp(0.0,1.0);
    let bezier=|u:f64,p:f64,q:f64,r:f64,s:f64| {let t=1.0-u;t*t*t*p+3.0*t*t*u*q+3.0*t*u*u*r+u*u*u*s};
    let derivative=|u:f64,p:f64,q:f64,r:f64,s:f64| 3.0*((1.0-u).powi(2)*(q-p)+2.0*(1.0-u)*u*(r-q)+u*u*(s-r));
    let u = if w0 == 1.0 / 3.0 && w1 == 1.0 / 3.0 {
        target
    } else {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..48 {
            let mid = (lo + hi) * 0.5;
            if bezier(mid, 0.0, w0, 1.0-w1, 1.0) < target { lo = mid; } else { hi = mid; }
        }
        (lo + hi) * 0.5
    }; let p1=v0+m0*dt*w0;let p2=v1-m1*dt*w1;
    let dx=derivative(u,0.0,w0,1.0-w1,1.0)*dt;
    Some((bezier(u,v0,p1,p2,v1), if dx.abs()>1e-12 {derivative(u,v0,p1,p2,v1)/dx} else {0.0}))
}
fn sample(keys: &[&Block],time:f64,c:Option<&str>) -> Option<(f64,f64)> {
    let first=*keys.first()?;let last=*keys.last()?;
    if time<=first.time {return Some((number(first,"value",c)?,0.0))}
    if time>=last.time {return Some((number(last,"value",c)?,0.0))}
    let right = keys.partition_point(|key| key.time < time);
    let b = *keys.get(right)?;
    let a = if b.time == time { b } else { *keys.get(right.checked_sub(1)?)? };
    evaluate(a,b,time,c)
}
fn replace_fields(lines:&[&str],block:&Block,changes:&[(String,String)]) -> String {
    lines[block.start..block.end].iter().map(|line| {
        if let Some((key,_))=line.trim().split_once(':') && let Some((_,value))=changes.iter().find(|(k,_)|k==key) {
            let colon=line.find(':').unwrap();let newline=if line.ends_with("\r\n"){"\r\n"}else if line.ends_with('\n'){"\n"}else{""};
            format!("{}: {}{}",&line[..colon],value,newline)
        } else {line.to_string()}
    }).collect()
}
fn apply(text:&str,mut changes:Vec<(usize,usize,String)>) -> String {
    let lines:Vec<_>=text.split_inclusive('\n').collect();let mut offsets=vec![0];for line in &lines {offsets.push(offsets.last().unwrap()+line.len())}
    changes.sort_by_key(|c|(c.0,c.1));let mut result=text.to_owned();for (start,end,value) in changes.into_iter().rev(){result.replace_range(offsets[start]..offsets[end],&value)}result
}
/// Reduce scalar curves whose interpolation is linear in this preview.
pub(crate) fn keyframe_count(text: &str) -> usize { blocks(text).len() }

pub(crate) fn optimize_linear_clip(text: &str, tolerance: f64) -> (String, usize, usize, f64) {
    let parsed = blocks(text);
    let lines: Vec<_> = text.split_inclusive('\n').collect();
    let mut changes = Vec::new();
    let mut worst = 0.0_f64;
    for track in parsed.chunk_by(|a, b| a.parent == b.parent) {
        if track.len() < 3 || track[0].parent == 0 { continue; }
        let attribute = lines[track.last().unwrap().end..].iter().find_map(|line| {
            if line.starts_with("    attribute:") { Some(line.trim().trim_start_matches("attribute:").trim()) }
            else if line.starts_with("  -") || line.starts_with("  m_") { Some("") }
            else { None }
        });
        if !attribute.is_some_and(|attribute| attribute.starts_with("m_LocalPosition.")
            || attribute.starts_with("m_AnchoredPosition.") || attribute.starts_with("m_LocalScale.")) { continue; }
        let values: Option<Vec<_>> = track.iter().map(|key| {
            number(key, "value", None).filter(|value| value.is_finite())
        }).collect();
        let Some(values) = values else { continue; };
        let implicit_linear = track.iter().all(|key| field(key, "inSlope").is_empty()
            && field(key, "outSlope").is_empty() && field(key, "weightedMode").is_empty());
        let exact_constant = values.iter().all(|value| *value == values[0])
            && track.iter().all(|key| ["inSlope", "outSlope"].iter().all(|name| {
                let value = field(key, name);
                value.is_empty() || value.parse::<f64>().ok() == Some(0.0)
            }));
        if !implicit_linear && !exact_constant { continue; }
        if track.windows(2).any(|keys| keys[0].time >= keys[1].time) { continue; }
        let mut keep = vec![false; track.len()];
        keep[0] = true;
        keep[track.len() - 1] = true;
        let mut pending = vec![(0, track.len() - 1)];
        while let Some((first, last)) = pending.pop() {
            if last <= first + 1 { continue; }
            let duration = track[last].time - track[first].time;
            let error = |i: usize| {
                let t = (track[i].time - track[first].time) / duration;
                (values[first] + t * (values[last] - values[first]) - values[i]).abs()
            };
            let (index, max) = (first + 1..last).map(|i| (i, error(i)))
                .max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
            if max > tolerance {
                keep[index] = true;
                pending.extend([(first, index), (index, last)]);
            } else {
                worst = worst.max(max);
            }
        }
        changes.extend(track.iter().zip(keep).filter(|(_, keep)| !keep).map(|(key, _)| {
            // Only replace the key block itself. Preserve sibling YAML and import metadata.
            (key.start, key.end.min(lines.len()), String::new())
        }));
    }
    let before = parsed.len();
    let after = before - changes.len();
    (apply(text, changes), before, after, worst)
}

pub fn value_at(text:&str,binding:&AnimationBinding,time:f32)->Option<String> {
    let all=blocks(text);let keys:Vec<_>=binding.keyframes.iter().filter_map(|k|all.iter().find(|b|b.time_line==k.yaml_line)).collect();
    sample(&keys,time as f64,None).filter(|(v,_)|v.is_finite()).map(|(v,_)|(v as f32).to_string())
}
pub(crate) fn is_boolean_track(binding: &AnimationBinding) -> bool {
    (binding.class_name == "GameObject" && binding.attribute == "m_IsActive")
        || (binding.attribute == "m_Enabled" && matches!(binding.class_name.as_str(),
            "MonoBehaviour" | "Animator" | "Animation" | "Camera" | "MeshRenderer" | "SkinnedMeshRenderer" | "SpriteRenderer"))
}

type PlotPoints = std::sync::Arc<[(f64, f64)]>;

struct PlotSeries {
    duration: f32,
    tracks: std::collections::HashMap<usize, (PlotPoints, f64, f64)>,
}

pub(crate) struct CurveData {
    blocks: Vec<Block>,
    by_line: std::collections::HashMap<usize, usize>,
    plot: std::sync::Mutex<Option<PlotSeries>>,
}
impl CurveData {
    pub(crate) fn parse(text: &str) -> Self {
        let blocks = blocks(text);
        let by_line = blocks.iter().enumerate().map(|(index, block)| (block.time_line, index)).collect();
        Self { blocks, by_line, plot: Default::default() }
    }

    fn plot_series(&self, bindings: &[&AnimationBinding], duration: f32) -> (Vec<PlotPoints>, f64, f64) {
        let mut plot = self.plot.lock().unwrap();
        if plot.as_ref().is_none_or(|plot| plot.duration != duration) {
            *plot = Some(PlotSeries { duration, tracks: Default::default() });
        }
        let plot = plot.as_mut().unwrap();
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        let series = bindings.iter().map(|binding| {
            let Some(first) = binding.keyframes.first() else { return std::sync::Arc::from([]); };
            let (points, min, max) = plot.tracks.entry(first.yaml_line).or_insert_with(|| {
                let keys: Vec<_> = binding.keyframes.iter().filter_map(|key| self.by_line.get(&key.yaml_line)
                    .map(|&index| &self.blocks[index])).collect();
                let mut points: Vec<(f64, f64)> = Vec::new();
                let mut min = f64::INFINITY;
                let mut max = f64::NEG_INFINITY;
                for i in 0..=400 {
                    let t = i as f64 / 400.0 * duration as f64;
                    let Some((v, _)) = sample(&keys, t, None).filter(|(v, _)| v.is_finite()) else { continue; };
                    min = min.min(v);
                    max = max.max(v);
                    if let [.., (t0, v0), (t1, v1)] = points.as_slice()
                        && (v0 + (v - v0) * ((t1 - t0) / (t - t0)) - v1).abs() <= 1e-10 * (1.0 + v.abs()) {
                        points.pop();
                    }
                    points.push((t, v));
                }
                (points.into(), min, max)
            });
            low = low.min(*min);
            high = high.max(*max);
            points.clone()
        }).collect();
        (series, low, high)
    }

    pub(crate) fn track_value(&self, binding: &AnimationBinding, time: f32) -> Option<String> {
        let holding = || binding.keyframes.iter().rev().find(|key| key.time <= time)
            .or_else(|| binding.keyframes.first()).map(|key| key.value.clone());
        if is_boolean_track(binding) { return holding(); }
        let keys: Vec<_> = binding.keyframes.iter().filter_map(|key| self.by_line.get(&key.yaml_line)
            .map(|&index| &self.blocks[index])).collect();
        sample(&keys, f64::from(time), None).filter(|(value, _)| value.is_finite())
            .map(|(value, _)| {
                let value = format!("{value:.5}");
                let rounded = value.trim_end_matches('0').trim_end_matches('.');
                if rounded == "-0" { "0".to_owned() } else { rounded.to_owned() }
            }).or_else(holding)
    }
}

pub(crate) fn transform_values_at(text: &str, bindings: &[&AnimationBinding], time: f32) -> Vec<(String, String, String)> {
    transform_values_from(&CurveData::parse(text), text, bindings, time)
}

pub(crate) fn transform_values_from(curves: &CurveData, text: &str, bindings: &[&AnimationBinding], time: f32) -> Vec<(String, String, String)> {
    let mut result = Vec::new();
    let all = &curves.blocks;
    let mut section = "";
    let mut start = None;
    for (line_number, line) in text.lines().enumerate() {
        if line.starts_with("  m_") && let Some((key, _)) = line.trim().split_once(':') {
            section = key;
            start = None;
        }
        let (field_name, axes) = match section {
            "m_PositionCurves" => ("m_LocalPosition", &["x", "y", "z"][..]),
            "m_ScaleCurves" => ("m_LocalScale", &["x", "y", "z"][..]),
            "m_RotationCurves" => ("m_LocalRotation", &["x", "y", "z", "w"][..]),
            _ => continue,
        };
        if line.trim() == "- curve:" { start = Some(line_number); }
        if let Some(path) = line.trim().strip_prefix("path:") && let Some(start) = start.take() {
            let keys: Vec<_> = all.iter().filter(|key| (start..line_number).contains(&key.time_line)).collect();
            let values: Option<Vec<_>> = axes.iter().map(|axis| {
                let (value, _) = sample(&keys, time as f64, Some(axis))?;
                value.is_finite().then(|| format!("{axis}: {value}"))
            }).collect();
            if let Some(values) = values {
                result.push((path.trim().to_owned(), field_name.to_owned(), format!("{{{}}}", values.join(", "))));
            }
        }
    }
    for binding in bindings {
        if binding.class_name == "GameObject" && binding.attribute == "m_IsActive" {
            if let Some(key) = binding.keyframes.iter().rev().find(|key| key.time <= time)
                .or_else(|| binding.keyframes.first())
                && let Ok(value) = key.value.parse::<f32>()
                && value.is_finite()
            {
                result.push((binding.path.clone(), binding.attribute.clone(), if value >= 0.5 { "1" } else { "0" }.into()));
            }
            continue;
        }
        let supported = match binding.class_name.as_str() {
            "Transform" | "RectTransform" => matches!(binding.attribute.split('.').next(),
                Some("m_LocalPosition" | "m_LocalScale" | "m_LocalRotation" | "m_AnchoredPosition" | "m_SizeDelta")),
            "MonoBehaviour" => matches!(binding.attribute.as_str(),
                "m_Color.r" | "m_Color.g" | "m_Color.b" | "m_Color.a"
                | "m_fontColor.r" | "m_fontColor.g" | "m_fontColor.b" | "m_fontColor.a"),
            _ => false,
        };
        if !supported { continue; }
        let keys: Vec<_> = binding.keyframes.iter().filter_map(|key| curves.by_line.get(&key.yaml_line).map(|&index| &all[index])).collect();
        if let Some((value, _)) = sample(&keys, time as f64, None).filter(|(v, _)| v.is_finite()) {
            result.push((binding.path.clone(), binding.attribute.clone(), value.to_string()));
        }
    }
    result
}

fn deletion_lines(bindings:&[&AnimationBinding],selected:&BTreeSet<usize>)->BTreeSet<usize> {
    let aliases:BTreeSet<_>=bindings.iter().flat_map(|b|b.keyframes.iter()).filter(|k|selected.contains(&k.yaml_line)).flat_map(|k|k.time_lines.iter().copied()).collect();
    bindings.iter().flat_map(|b|b.keyframes.iter()).filter(|k|k.time_lines.iter().any(|line|aliases.contains(line))).flat_map(|k|k.time_lines.iter().copied()).collect()
}
pub fn delete(ui:&egui::Ui,lines:&BTreeSet<usize>) -> bool {
    editing::change_animation_document(ui,|text|{
        let all=blocks(text);let chosen:Vec<_>=all.iter().filter(|b|lines.contains(&b.time_line)).collect();
        if chosen.is_empty(){return None}
        let mut changes=Vec::new();
        for parent in chosen.iter().map(|b|b.parent).collect::<BTreeSet<_>>() {
            let keys:Vec<_>=all.iter().filter(|b|b.parent==parent).collect();
            if keys.iter().all(|b|lines.contains(&b.time_line)) {
                let raw:Vec<_>=text.split_inclusive('\n').collect();let newline=if text.contains("\r\n"){"\r\n"}else{"\n"};
                changes.push((parent,keys.last()?.end,format!("{} []{}",raw[parent].trim_end(),newline)));
            } else {for b in keys.iter().filter(|b|lines.contains(&b.time_line)){changes.push((b.start,b.end,String::new()))}}
        }Some(apply(text,changes))
    })
}
fn split_weights(a:&Block,b:&Block,time:f64,c:Option<&str>) -> Option<[f64;4]> {
    let dt=b.time-a.time;let target=(time-a.time)/dt;
    if target<=0.0 || target>=1.0 {return None}
    let w0=if field(a,"weightedMode").parse::<u32>().unwrap_or(0)&2!=0{number(a,"outWeight",c).unwrap_or(1.0/3.0).clamp(0.0,1.0)}else{1.0/3.0};
    let w1=if field(b,"weightedMode").parse::<u32>().unwrap_or(0)&1!=0{number(b,"inWeight",c).unwrap_or(1.0/3.0).clamp(0.0,1.0)}else{1.0/3.0};
    let (mut lo,mut hi)=(0.0_f64,1.0_f64);
    for _ in 0..48 {let u=(lo+hi)*0.5;let x=3.0*(1.0-u).powi(2)*u*w0+3.0*(1.0-u)*u*u*(1.0-w1)+u*u*u;if x<target{lo=u}else{hi=u}}
    let u=(lo+hi)*0.5;let q0=u*w0;let q1=w0+(1.0-w1-w0)*u;let q2=1.0-w1+w1*u;let r0=q0+(q1-q0)*u;let r1=q1+(q2-q1)*u;
    Some([q0/target,(target-r0)/target,(r1-target)/(1.0-target),(1.0-q2)/(1.0-target)])
}
fn extend_stop_time(text:&str,time:f64)->String {
    let mut offset=0;
    for line in text.split_inclusive('\n') {
        if let Some(value)=line.trim().strip_prefix("m_StopTime:") && value.trim().parse::<f64>().is_ok_and(|stop|time>stop) {
            let colon=line.find(':').unwrap()+1;
            let start=offset+colon+line[colon..].len()-line[colon..].trim_start().len();
            let mut result=text.to_owned();result.replace_range(start..start+value.trim().len(),&(time as f32).to_string());return result;
        }
        offset+=line.len();
    }
    text.to_owned()
}
pub fn insert(ui:&egui::Ui,bindings:&[&AnimationBinding],time:f64) -> bool {
    let aliases:BTreeSet<_>=bindings.iter().flat_map(|b|b.keyframes.iter().flat_map(|k|k.time_lines.iter().copied())).collect();
    editing::change_animation_document(ui,|text|{
        let all=blocks(text);let raw:Vec<_>=text.split_inclusive('\n').collect();let mut changes=Vec::new();
        for parent in all.iter().filter(|b|aliases.contains(&b.time_line)).map(|b|b.parent).collect::<BTreeSet<_>>() {
            let keys:Vec<_>=all.iter().filter(|b|b.parent==parent).collect();
            if keys.iter().any(|b|(b.time-time).abs()<1e-6){continue}
            let template=*keys.iter().rev().find(|b|b.time<time).unwrap_or(&keys[0]);
            let cs=components(field(template,"value"));
            let format_sample=|slope:bool| -> Option<String> {
                let format=|v:f64|if v.is_infinite(){"Infinity".to_owned()}else{(v as f32).to_string()};
                if cs.is_empty(){let (v,m)=sample(&keys,time,None)?;Some(format(if slope{m}else{v}))}
                else {let mut values=Vec::new();for c in &cs {let(v,m)=sample(&keys,time,Some(c))?;values.push(format!("{c}: {}",format(if slope{m}else{v})))}Some(format!("{{{}}}",values.join(", ")))}
            };
            let value=format_sample(false)?;let slope=format_sample(true)?;
            let mut replacement=replace_fields(&raw,template,&[("time".into(),(time as f32).to_string()),("value".into(),value),("inSlope".into(),slope.clone()),("outSlope".into(),slope),("tangentMode".into(),"1".into()),("weightedMode".into(),"0".into())]);
            if let (Some(a),Some(b))=(keys.iter().rev().find(|b|b.time<time),keys.iter().find(|b|b.time>time)) {
                // Split the Bezier segment so insertion preserves weighted curve shape.
                let weight_value=|index:usize| -> Option<String> {
                    if cs.is_empty(){Some((split_weights(a,b,time,None)?[index] as f32).to_string())}
                    else {let mut values=Vec::new();for c in &cs {values.push(format!("{c}: {}",split_weights(a,b,time,Some(c))?[index] as f32))}Some(format!("{{{}}}",values.join(", ")))}
                };
                let new_lines:Vec<_>=replacement.split_inclusive('\n').collect();let new_blocks=blocks(&replacement);let new_block=new_blocks.first()?;
                replacement=replace_fields(&new_lines,new_block,&[("inWeight".into(),weight_value(1)?),("outWeight".into(),weight_value(2)?),("weightedMode".into(),"3".into())]);
                for (old,name,index,bit) in [(*a,"outWeight",0,2),(*b,"inWeight",3,1)] {
                    let mode=field(old,"weightedMode").parse::<u32>().unwrap_or(0)|bit;
                    let mut fields=vec![(name.into(),weight_value(index)?),("weightedMode".into(),mode.to_string())];
                    if cs.is_empty(){let shift=if name=="outWeight"{5}else{1};let flags=field(old,"tangentMode").parse::<u32>().unwrap_or(0);fields.push(("tangentMode".into(),((flags & !(15<<shift))|1).to_string()));}
                    changes.push((old.start,old.end,replace_fields(&raw,old,&fields)));
                }
            }
            let at=keys.iter().find(|b|b.time>time).map_or(keys.last()?.end,|b|b.start);
            changes.push((at,at,replacement));
        }
        for (index,line) in raw.iter().enumerate().filter(|(_,line)|line.trim()=="m_Curve: []") {
            let indent=line.len()-line.trim_start().len();
            let end=(index+1..raw.len()).find(|j|raw[*j].trim()=="- curve:" || raw[*j].starts_with("  m_")).unwrap_or(raw.len());
            let metadata=&raw[index+1..end];
            let get=|name:&str|metadata.iter().find_map(|line|line.trim().strip_prefix(&format!("{name}:")).map(str::trim));
            let section=raw[..index].iter().rev().find(|line|line.starts_with("  m_")).and_then(|line|line.trim().split_once(':').map(|(k,_)|k)).unwrap_or("");
            let runtime_root=match section {"m_PositionCurves"=>Some("m_LocalPosition"),"m_ScaleCurves"=>Some("m_LocalScale"),"m_RotationCurves"=>Some("m_LocalRotation"),"m_EulerCurves"=>Some("localEulerAnglesRaw"),_=>None};
            let matches=bindings.iter().any(|b|get("path").unwrap_or("")==b.path && if let Some(root)=runtime_root{crate::is_group_component(&b.attribute,root)}else{get("attribute")==Some(b.attribute.as_str()) && get("classID").is_some_and(|id|crate::animation_class_name(id)==b.class_name)});
            if !matches{continue}
            let newline=if text.contains("\r\n"){"\r\n"}else{"\n"};let space=" ".repeat(indent);let field_space=" ".repeat(indent+2);
            let cs=if runtime_root.is_some(){if section=="m_RotationCurves"{vec!["x","y","z","w"]}else{vec!["x","y","z"]}}else{vec![]};
            let vector=|value:bool|if cs.is_empty(){"0".into()}else{format!("{{{}}}",cs.iter().map(|c|format!("{c}: {}",if value && (section=="m_ScaleCurves" || section=="m_RotationCurves" && *c=="w"){1}else{0})).collect::<Vec<_>>().join(", "))};
            let mut block=format!("{space}m_Curve:{newline}{space}- serializedVersion: 3{newline}");
            for (key,value) in [("time",(time as f32).to_string()),("value",vector(true)),("inSlope",vector(false)),("outSlope",vector(false)),("tangentMode","1".into()),("weightedMode","0".into()),("inWeight",if cs.is_empty(){"0.33333334".into()}else{format!("{{{}}}",cs.iter().map(|c|format!("{c}: 0.33333334")).collect::<Vec<_>>().join(", "))}),("outWeight",if cs.is_empty(){"0.33333334".into()}else{format!("{{{}}}",cs.iter().map(|c|format!("{c}: 0.33333334")).collect::<Vec<_>>().join(", "))})] {block.push_str(&format!("{field_space}{key}: {value}{newline}"));}
            changes.push((index,index+1,block));
        }
        if changes.is_empty(){None}else{Some(extend_stop_time(&apply(text,changes),time))}
    })
}
/// Apply tangent operations to editor and runtime copies together.
fn tangent(ui:&egui::Ui,bindings:&[&AnimationBinding],selected:&BTreeSet<usize>,side:usize,mode:&str,manual:Option<f64>) -> bool {
    editing::change_animation_document(ui,|text|{
        let all=blocks(text);let raw:Vec<_>=text.split_inclusive('\n').collect();
        let mut updates=std::collections::BTreeMap::<usize,Vec<(String,String)>>::new();
        for binding in bindings { for key in binding.keyframes.iter().filter(|k|selected.contains(&k.yaml_line)) {
            for line in &key.time_lines {
                let block=all.iter().find(|b|b.time_line==*line)?;
                let component=if field(block,"value").starts_with('{'){binding.attribute.rsplit('.').next()}else{None};
                let keys:Vec<_>=all.iter().filter(|b|b.parent==block.parent).collect();let index=keys.iter().position(|b|b.time_line==*line)?;
                let value=number(block,"value",component)?;
                let prev=index.checked_sub(1).map(|i|keys[i]);let next=keys.get(index+1).copied();
                let left=prev.and_then(|b|number(b,"value",component).map(|v|(value-v)/(block.time-b.time))).unwrap_or(0.0);
                let right=next.and_then(|b|number(b,"value",component).map(|v|(v-value)/(b.time-block.time))).unwrap_or(0.0);
                let auto=match(prev,next){(Some(a),Some(b))=>(number(b,"value",component)?-number(a,"value",component)?)/(b.time-a.time),_=>if prev.is_some(){left}else{right}};
                let slope=match mode {"Free Smooth"=>(number(block,"inSlope",component).unwrap_or(0.0)+number(block,"outSlope",component).unwrap_or(0.0))*0.5,"Flat"=>0.0,"Constant"=>f64::INFINITY,"Auto"=>auto,"Clamped Auto"=>if left*right<=0.0{0.0}else{auto.signum()*auto.abs().min(3.0*left.abs().min(right.abs()))},_=>manual.unwrap_or(auto)};
                let changes=updates.entry(block.start).or_default();
                let current=|name:&str,changes:&Vec<(String,String)>| changes.iter().find(|(k,_)|k==name).map_or_else(||field(block,name).to_owned(),|(_,v)|v.clone());
                for which in 0..2 { if side!=2 && side!=which {continue}
                    let name=if which==0{"inSlope"}else{"outSlope"};
                    let m=if mode=="Linear" {if which==0{left}else{right}}else{slope};
                    if mode!="Broken" && mode!="Weighted" && mode!="Weight" && (mode!="Free" || manual.is_some()) {
                        let replacement = if m.is_infinite() { "Infinity".into() } else { (m as f32).to_string() };
                        let value = tangent_field(&current(name, changes), component, replacement)?;
                        if let Some(item)=changes.iter_mut().find(|(k,_)|k==name){item.1=value}else{changes.push((name.into(),value))}
                    }
                    if component.is_none() && mode!="Weight" && mode!="Weighted" {
                        let mut bits=current("tangentMode",changes).parse::<u32>().unwrap_or(0);let shift=if which==0{1}else{5};
                        if mode=="Broken" {bits|=1}else{let kind=match mode{"Auto"=>1,"Linear"=>2,"Constant"=>3,"Clamped Auto"=>4,_=>0};bits=(bits & !(15<<shift))|(kind<<shift);if side!=2{bits|=1}else{bits&=!1}}
                        let value=bits.to_string();if let Some(item)=changes.iter_mut().find(|(k,_)|k=="tangentMode"){item.1=value}else{changes.push(("tangentMode".into(),value))}
                    }
                    if mode=="Weighted" || mode=="Weight" {
                        if mode=="Weight" {
                            let name=if which==0{"inWeight"}else{"outWeight"};let old=current(name,changes);let weight=manual?.clamp(0.0,1.0);
                            let value = tangent_field(&old, component, (weight as f32).to_string())?;
                            if let Some(item)=changes.iter_mut().find(|(k,_)|k==name){item.1=value}else{changes.push((name.into(),value))}
                        }
                        let mut bits=current("weightedMode",changes).parse::<u32>().unwrap_or(0);bits|=1<<which;
                        let value=bits.to_string();if let Some(item)=changes.iter_mut().find(|(k,_)|k=="weightedMode"){item.1=value}else{changes.push(("weightedMode".into(),value))}
                    }
                }
            }
        }}
        let changes=updates.into_iter().map(|(start,updates)|{let block=all.iter().find(|b|b.start==start).unwrap();(start,block.end,replace_fields(&raw,block,&updates))}).collect();Some(apply(text,changes))
    })
}
fn menu_label(mode:&str)->&str {tr(match mode {"Clamped Auto"=>"自动钳制","Auto"=>"自动","Free Smooth"=>"自由平滑","Flat"=>"平坦","Broken"=>"断开切线","Left Tangent"=>"左切线","Right Tangent"=>"右切线","Both Tangents"=>"双侧切线","Free"=>"自由","Linear"=>"线性","Constant"=>"常量","Weighted"=>"加权",_=>mode})}
pub fn color(attribute:&str) -> Color32 {
    match attribute.rsplit('.').next().unwrap_or("") {"x"|"r"=>Color32::from_rgb(235,85,85),"y"|"g"=>Color32::from_rgb(90,190,105),"z"|"b"=>Color32::from_rgb(85,145,245),"w"|"a"=>Color32::from_rgb(210,160,65),_=>Color32::from_rgb(180,120,220)}
}
#[derive(Clone, Copy)]
pub(crate) struct CurveViewport {
    pub zoom: f32,
    pub vertical: f32,
    pub height: f32,
    pub scroll_id: egui::Id,
    pub vertical_scroll_id: egui::Id,
    pub playhead: f32,
}

pub fn show(ui:&mut egui::Ui,text:&str,bindings:&[&AnimationBinding],duration:f32,primary:&mut Option<SelectedKeyframe>, viewport: Option<CurveViewport>) {
    show_parsed(ui, text, &CurveData::parse(text), bindings, duration, primary, viewport);
}

pub(crate) fn show_parsed(ui: &mut egui::Ui, text: &str, data: &CurveData, bindings: &[&AnimationBinding],
    duration: f32, primary: &mut Option<SelectedKeyframe>, viewport: Option<CurveViewport>) {
    let all = &data.blocks;
    let mut selected=crate::timeline_edit::selected_lines(ui);
    if let Some(key)=primary.as_ref(){selected.insert(key.yaml_line);}
    let embedded = viewport.is_some();
    let (zoom, vertical, height, scroll_id) = if let Some(viewport) = viewport {
        (viewport.zoom, viewport.vertical, viewport.height, viewport.scroll_id)
    } else {
        ui.horizontal(|ui|{for binding in bindings{ui.colored_label(color(&binding.attribute),&binding.attribute);}});
        let zoom=ui.ctx().data_mut(|d|d.get_temp::<f32>(ui.id().with("timeline_zoom"))).unwrap_or(1.0);
        let vertical_id=ui.id().with("curve_vertical_zoom");
        let mut vertical=ui.ctx().data_mut(|d|d.get_temp::<f32>(vertical_id)).unwrap_or(1.0);
        ui.horizontal(|ui|{ui.label(tr("纵向缩放"));crate::theme::zoom_slider(ui, &mut vertical, 10.0);});
        ui.ctx().data_mut(|d|d.insert_temp(vertical_id,vertical));
        (zoom, vertical, 260.0, ui.id().with("timeline_scroll_x"))
    };
    let width=ui.available_width();let mut changed=false;
    let scroll_x=ui.ctx().data_mut(|d|d.get_temp::<f32>(scroll_id)).unwrap_or(0.0);
    let range_id=ui.id().with("curve_drag_range");
    let mut area = egui::ScrollArea::new([!embedded, true]).id_salt("animation_curve_view")
        .horizontal_scroll_offset(if embedded { 0.0 } else { scroll_x })
        .max_width(width).max_height(height).auto_shrink([!embedded; 2]);
    if let Some(viewport) = viewport {
        let scroll = ui.ctx().data(|data| data.get_temp::<f32>(viewport.vertical_scroll_id)).unwrap_or(0.0);
        area = area.vertical_scroll_offset(scroll).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
    }
    let output = area.show(ui, |ui| {
        let plot_height = (if embedded { height } else { 220.0 }) * vertical;
        let mut shifted;
        let ui = if embedded {
            let (visible, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), plot_height), egui::Sense::hover());
            let full = egui::Rect::from_min_size(visible.min - egui::vec2(scroll_x, 0.0), egui::vec2(width * zoom, plot_height));
            shifted = ui.new_child(egui::UiBuilder::new().id_salt("curve_horizontal_view").max_rect(full)
                .layout(egui::Layout::top_down(egui::Align::Min)));
            shifted.set_clip_rect(visible.intersect(ui.clip_rect()));
            &mut shifted
        } else { ui };
        let (rect, response) = ui.allocate_exact_size(egui::vec2(width * zoom, plot_height), egui::Sense::click_and_drag());
        let (series, mut low, mut high) = data.plot_series(bindings, duration);
        if !low.is_finite(){low=0.0;high=1.0}let pad=((high-low)*0.12).max(0.1);low-=pad;high+=pad;
        if ui.input(|i|i.pointer.primary_down()) {
            if let Some((saved_low,saved_high))=ui.ctx().data_mut(|d|d.get_temp::<(f64,f64)>(range_id)){low=saved_low;high=saved_high}else{ui.ctx().data_mut(|d|d.insert_temp(range_id,(low,high)));}
        }else{ui.ctx().data_mut(|d|d.remove::<(f64,f64)>(range_id));}
        let plot=rect.shrink2(egui::vec2(0.0,16.0));
        let point=|t:f64,v:f64|egui::pos2(crate::animation_time_x(plot,t,duration as f64),egui::lerp(plot.bottom()..=plot.top(),((v-low)/(high-low)) as f32));
        ui.painter().rect_filled(rect,2.0,ui.visuals().extreme_bg_color);
        if let Some(viewport) = viewport {
            let x = crate::animation_time_x(plot, viewport.playhead as f64, duration as f64);
            ui.painter().vline(x, rect.y_range(), Stroke::new(1.0_f32, ui.visuals().selection.stroke.color));
        }
        for i in 0..=4 {let v=low+(high-low)*i as f64/4.0;let y=point(0.0,v).y;ui.painter().line_segment([egui::pos2(plot.left(),y),egui::pos2(plot.right(),y)],Stroke::new(0.5_f32,ui.visuals().widgets.noninteractive.bg_stroke.color));ui.painter().text(egui::pos2(plot.left()+3.0,y),egui::Align2::LEFT_BOTTOM,format!("{v:.2}"),egui::FontId::proportional(10.0),ui.visuals().weak_text_color());}
        for (binding,values) in bindings.iter().zip(series){
            let clip = ui.clip_rect();
            let first = values.partition_point(|(t, _)| point(*t, low).x < clip.left()).saturating_sub(1);
            let end = (values.partition_point(|(t, _)| point(*t, low).x <= clip.right()) + 1).min(values.len());
            if end.saturating_sub(first) >= 2 {
                ui.painter().add(egui::Shape::line(values[first..end].iter().map(|(t,v)|point(*t,*v)).collect(),
                    Stroke::new(1.5_f32,color(&binding.attribute))));
            }
            for key in &binding.keyframes {if let Ok(value)=key.value.parse::<f64>() {
                let p=point(key.time as f64,value);let hit=egui::Rect::from_center_size(p,egui::vec2(14.0,14.0));
                if !ui.is_rect_visible(hit) { continue; }
                ui.painter().circle_filled(p,if selected.contains(&key.yaml_line){4.5}else{3.0},if selected.contains(&key.yaml_line){Color32::YELLOW}else{color(&binding.attribute)});
                if (response.clicked()||response.secondary_clicked()) && response.interact_pointer_pos().is_some_and(|pos|hit.contains(pos)) {
                    if !ui.input(|i|i.modifiers.ctrl||i.modifiers.shift){selected.clear()}selected.insert(key.yaml_line);
                    crate::timeline_edit::set_selection(ui,&selected,key.yaml_line);
                    *primary=Some(SelectedKeyframe{track_name:format!("{} · {}",binding.path,binding.attribute),time:key.time,value:key.value.clone(),yaml_line:key.yaml_line});
                }
            }}
        }
        if let Some(key)=primary.as_ref() && let Some(block)=all.iter().find(|b|b.time_line==key.yaml_line) && let Some(value)=number(block,"value",None) {
            let origin=point(key.time as f64,value);
            for (name,side,direction) in [("inSlope",0,-1.0),("outSlope",1,1.0)] {
                let slope=number(block,name,None).unwrap_or(0.0);
                if !slope.is_finite(){continue}
                let dt=(duration as f64*0.06/zoom as f64).max(1e-6)*direction;
                let handle=point(key.time as f64+dt,value+slope*dt);
                ui.painter().line_segment([origin,handle],Stroke::new(1.0_f32,Color32::YELLOW));
                ui.painter().circle_filled(handle,3.5,Color32::YELLOW);
                let response=ui.interact(egui::Rect::from_center_size(handle,egui::vec2(12.0,12.0)),ui.id().with(("curve_handle",key.yaml_line,side)),egui::Sense::drag());
                if response.dragged() && editing::active(ui) && let Some(position)=response.interact_pointer_pos() {
                    let v=low+(plot.bottom()-position.y) as f64/plot.height() as f64*(high-low);
                    let slope=(v-value)/dt;
                    if slope.is_finite(){changed=tangent(ui,bindings,&selected,side,"Free",Some(slope));}
                }
            }
        }
        response.context_menu(|ui|{
            crate::theme::menu_no_wrap(ui);
            ui.add_enabled_ui(editing::active(ui)&&!selected.is_empty(),|ui|{
                for mode in ["Clamped Auto","Auto","Free Smooth","Flat","Broken"]{if ui.button(menu_label(mode)).clicked(){changed=tangent(ui,bindings,&selected,2,mode,None);ui.close();}}
                ui.separator();
                for (label,side) in [("Left Tangent",0),("Right Tangent",1),("Both Tangents",2)]{ui.menu_button(menu_label(label),|ui|{crate::theme::menu_no_wrap(ui);for mode in ["Free","Linear","Constant","Weighted"]{if ui.button(menu_label(mode)).clicked(){changed=tangent(ui,bindings,&selected,side,mode,None);ui.close();}}});}
                ui.separator();if ui.button(tr("删除选中关键帧")).clicked(){let lines=deletion_lines(bindings,&selected);changed=delete(ui,&lines);ui.close();}
            });
        });
    });
    if let Some(viewport) = viewport {
        ui.ctx().data_mut(|data| data.insert_temp(viewport.vertical_scroll_id, output.state.clamped_offset().y));
    } else {
        ui.ctx().data_mut(|data| data.insert_temp(scroll_id, output.state.clamped_offset().x));
    }
    if changed {return}
    if let Some(key)=primary.as_ref() && let Some(block)=all.iter().find(|b|b.time_line==key.yaml_line) {
        ui.horizontal(|ui|{for (label,name,side) in [("Left Tangent","inSlope",0),("Right Tangent","outSlope",1)] {
            ui.label(menu_label(label));let mut value=number(block,name,None).unwrap_or(0.0);
            let response=ui.add_enabled(editing::active(ui),egui::DragValue::new(&mut value).speed(0.05));
            if response.changed(){changed=tangent(ui,bindings,&selected,side,"Free",Some(value));}
        }});
        ui.horizontal(|ui|{for (label,name,side) in [("左权重","inWeight",0),("右权重","outWeight",1)] {
            ui.label(menu_label(label));let mut weight=number(block,name,None).unwrap_or(1.0/3.0);
            if ui.add_enabled(editing::active(ui),egui::DragValue::new(&mut weight).range(0.0..=1.0).speed(0.01)).changed(){
                changed=tangent(ui,bindings,&selected,side,"Weight",Some(weight));
            }
        }});
    }
    if changed {ui.ctx().request_repaint();}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vector_keyframes_sample_and_edit_tangents_per_axis() {
        let clip = "m_Curve:\n- serializedVersion: 3\n  time: 0\n  value: {y: 4, x: 0}\n  outSlope: {y: Infinity, x: 8}\n- serializedVersion: 3\n  time: 1\n  value: {x: 8, y: 12}\n  inSlope: {x: 8, y: Infinity}\n";
        let keys = blocks(clip);
        let track: Vec<_> = keys.iter().collect();
        assert_eq!(sample(&track, 0.5, Some("x")).unwrap().0, 4.);
        assert_eq!(sample(&track, 0.5, Some("y")).unwrap().0, 4.);
        assert_eq!(sample(&track, 1., Some("y")).unwrap().0, 12.);
        assert!(sample(&track, 0.5, Some("z")).is_none());
        assert_eq!(tangent_field(field(&keys[0], "outSlope"), Some("x"), "0".into()).as_deref(),
            Some("{y: Infinity, x: 0}"));
        assert!(tangent_field("{x: 0, x: 3}", Some("x"), "1".into()).is_none());
    }
    #[test] fn hermite_and_step_sampling(){
        let text="    m_Curve:\n    - serializedVersion: 3\n      time: 0\n      value: 0\n      inSlope: 0\n      outSlope: 0\n    - serializedVersion: 3\n      time: 1\n      value: 1\n      inSlope: 0\n      outSlope: 0\n    m_PreInfinity: 2\n";
        let mut keys=blocks(text);assert_eq!(keys.len(),2);assert!((evaluate(&keys[0],&keys[1],0.25,None).unwrap().0-0.15625).abs()<1e-8);
        keys[0].fields.iter_mut().find(|(k,_)|k=="outSlope").unwrap().1="Infinity".into();assert_eq!(evaluate(&keys[0],&keys[1],0.5,None).unwrap().0,0.0);
    }
    #[test]
    fn weighted_split_preserves_original_segment() {
        let text="    m_Curve:\n    - serializedVersion: 3\n      time: 0\n      value: 0\n      inSlope: 0\n      outSlope: 3\n      weightedMode: 2\n      outWeight: 0.15\n    - serializedVersion: 3\n      time: 1\n      value: 1\n      inSlope: -2\n      outSlope: 0\n      weightedMode: 1\n      inWeight: 0.6\n    m_PreInfinity: 2\n";
        let keys=blocks(text);let (a,b)=(&keys[0],&keys[1]);let time=0.4;
        let (value,slope)=evaluate(a,b,time,None).unwrap();let weights=split_weights(a,b,time,None).unwrap();
        let mut left=a.clone();let mut right=b.clone();let mut middle=a.clone();middle.time=time;
        let set=|key:&mut Block,name:&str,value:f64|{if let Some((_,v))=key.fields.iter_mut().find(|(k,_)|k==name){*v=value.to_string()}else{key.fields.push((name.into(),value.to_string()))}};
        set(&mut left,"outWeight",weights[0]);set(&mut left,"weightedMode",2.0);
        set(&mut middle,"value",value);set(&mut middle,"inSlope",slope);set(&mut middle,"outSlope",slope);set(&mut middle,"inWeight",weights[1]);set(&mut middle,"outWeight",weights[2]);set(&mut middle,"weightedMode",3.0);
        set(&mut right,"inWeight",weights[3]);set(&mut right,"weightedMode",1.0);
        for i in 1..100 {let t=i as f64/100.0;let expected=evaluate(a,b,t,None).unwrap().0;let actual=if t<time{evaluate(&left,&middle,t,None)}else{evaluate(&middle,&right,t,None)}.unwrap().0;assert!((expected-actual).abs()<1e-8);}
    }
    #[test]
    fn insertion_deletion_and_undo_sync_curve_copies() {
        use std::sync::{Arc,Mutex};
        let curve="  - curve:\n      serializedVersion: 2\n      m_Curve:\n      - serializedVersion: 3\n        time: 0\n        value: 0\n        inSlope: 0\n        outSlope: 0\n        tangentMode: 1\n        weightedMode: 0\n        inWeight: 0.33333334\n        outWeight: 0.33333334\n      - serializedVersion: 3\n        time: 1\n        value: 1\n        inSlope: 0\n        outSlope: 0\n        tangentMode: 1\n        weightedMode: 0\n        inWeight: 0.33333334\n        outWeight: 0.33333334\n      m_PreInfinity: 2\n      m_PostInfinity: 2\n    attribute: m_Alpha\n    path: Child\n    classID: 225\n    script: {fileID: 0}\n";
        let original=format!("--- !u!74 &7400000\nAnimationClip:\n  m_FloatCurves:\n{curve}  m_EditorCurves:\n{curve}  m_StopTime: 1\n").replace("\n","\r\n");
        let session=Arc::new(Mutex::new(editing::Session::new("test.anim".into(),original.clone(),original.as_bytes().to_vec())));
        let ctx=egui::Context::default();
        let _=crate::egui_compat::run_headless(&ctx, Default::default(),|ctx|{crate::egui_compat::CentralPanel::default().show(ctx,|ui|{
            editing::publish(ctx,Some(session.clone()),0..original.len());
            let tree=crate::animation_path_tree(&original);let mut bindings=Vec::new();crate::collect_animation_bindings(&tree,&mut bindings);
            assert!(insert(ui,&bindings,0.25));
        });});
        let inserted=session.lock().unwrap().rendered();let keys=blocks(&inserted);assert_eq!(keys.len(),6);
        let added:Vec<_>=keys.iter().filter(|k|(k.time-0.25).abs()<1e-6).collect();assert_eq!(added.len(),2);assert!(added.iter().all(|k|(number(k,"value",None).unwrap()-0.15625).abs()<1e-6));
        let _=crate::egui_compat::run_headless(&ctx, Default::default(),|ctx|{crate::egui_compat::CentralPanel::default().show(ctx,|ui|{
            editing::publish(ctx,Some(session.clone()),0..inserted.len());
            assert!(delete(ui,&added.iter().map(|k|k.time_line).collect()));
        });});
        assert_eq!(blocks(&session.lock().unwrap().rendered()).len(),4);
        session.lock().unwrap().undo();assert_eq!(session.lock().unwrap().rendered(),inserted);
        session.lock().unwrap().undo();assert_eq!(session.lock().unwrap().rendered(),original);
    }

}


#[cfg(test)]
mod optimization_tests {
    #[test]
    fn linear_reduction_preserves_endpoints_and_unrelated_tracks() {
        let source = "AnimationClip:\n  m_FloatCurves:\n  - curve:\n      m_Curve:\n      - serializedVersion: 3\n        time: 0\n        value: 1\n      - serializedVersion: 3\n        time: 1\n        value: 2.0001\n      - serializedVersion: 3\n        time: 2\n        value: 3\n    attribute: m_LocalPosition.x\n    path: bone\n    classID: 4\n  m_StopTime: 2\n";
        let (draft, before, after, error) = super::optimize_linear_clip(source, 0.001);
        assert_eq!((before, after), (3, 2));
        assert!(error > 0.0 && error <= 0.001);
        assert!(draft.contains("time: 0\n") && draft.contains("time: 2\n"));
        assert!(draft.contains("m_StopTime: 2"));
        let rotation = source.replace("m_LocalPosition.x", "m_LocalRotation.x");
        assert_eq!(super::optimize_linear_clip(&rotation, 1.0).0, rotation);
    }
}
