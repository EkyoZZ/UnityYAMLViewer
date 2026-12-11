//! Bounded, silent local-video decoding for folder cards.
use super::*;
pub(super) fn supported(path: &Path) -> bool {
    path.extension().and_then(|s|s.to_str()).is_some_and(|s|matches!(s.to_ascii_lowercase().as_str(),"mp4"|"m4v"|"mkv"|"mov"|"avi"|"webm"|"wmv"|"flv"|"mpeg"|"mpg"|"ts"|"mts"|"m2ts"))
}
fn extract(tool:&Path,path:&Path,seconds:&str,animated:bool)->Option<Vec<egui::ColorImage>> {
    use std::io::Read;
    use std::process::Stdio;
    let count=if animated {24}else{1};
    let output_limit=16*1024*1024;
    let mut child=crate::media_tools::command(tool)
        .args(["-nostdin","-v","error","-threads","1","-ss",seconds,"-i"]).arg(path)
        .args(["-map","0:V:0","-an","-sn","-dn","-vf","fps=8,scale=w='max(1,round(min(256,512*dar)))':h='max(1,round(min(512,256/dar)))',setsar=1","-frames:v",if animated {"24"}else{"1"},"-c:v","png","-threads:v","1","-pix_fmt","rgba","-f","image2pipe","pipe:1"])
        .stdin(Stdio::null()).stderr(Stdio::null()).stdout(Stdio::piped()).spawn().ok()?;
    let stdout=child.stdout.take()?;
    let reader=std::thread::spawn(move||{let mut bytes=Vec::new();stdout.take((output_limit+1) as u64).read_to_end(&mut bytes).ok()?;Some(bytes)});
    let start=Instant::now();
    let success=loop {
        match child.try_wait(){Ok(Some(status))=>break status.success(),Ok(None) if start.elapsed()<Duration::from_secs(8)=>std::thread::sleep(Duration::from_millis(20)),_=>{let _=child.kill();let _=child.wait();break false;}}
    };
    let bytes=reader.join().ok()??;
    if !success||bytes.len()>output_limit {return None;}
    decode_frames(&bytes,count)
}
fn decode_frames(bytes:&[u8],limit:usize)->Option<Vec<egui::ColorImage>> {
    let mut frames=Vec::new();
    let mut offset=0usize;
    while offset<bytes.len() {
        if frames.len()>=limit || bytes.get(offset..offset+8)?!=b"\x89PNG\r\n\x1a\n" {return None;}
        let start=offset;
        offset+=8;
        loop {
            let length=u32::from_be_bytes(bytes.get(offset..offset+4)?.try_into().ok()?) as usize;
            let end=offset.checked_add(length)?.checked_add(12)?;
            let kind=bytes.get(offset+4..offset+8)?;
            bytes.get(offset..end)?;
            offset=end;
            if kind==b"IEND" {break;}
        }
        let mut reader=image::ImageReader::with_format(std::io::Cursor::new(&bytes[start..offset]),image::ImageFormat::Png);
        let mut limits=image::Limits::default();
        limits.max_image_width=Some(256);limits.max_image_height=Some(512);limits.max_alloc=Some(4*1024*1024);
        reader.limits(limits);
        let image=reader.decode().ok()?.to_rgba8();
        frames.push(egui::ColorImage::from_rgba_unmultiplied([image.width() as usize,image.height() as usize],image.as_raw()));
    }
    (!frames.is_empty()).then_some(frames)
}
pub(super) fn decode(path:&Path,animated:bool)->Option<Decoded> {
    let tool=crate::media_tools::find_tool("ffmpeg")?;
    let frames=extract(&tool,path,"1",animated).or_else(||extract(&tool,path,"0",animated))?;
    Some(Decoded{delays:vec![Duration::from_millis(125);frames.len()],frames,limited:false,preview_only:!animated})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn png_sequence_retains_portrait_ratio_and_rejects_incomplete_or_excess_frames() {
        let image=image::DynamicImage::new_rgba8(9,16);
        let mut stream=std::io::Cursor::new(Vec::new());
        image.write_to(&mut stream,image::ImageFormat::Png).unwrap();
        let bytes=stream.into_inner();
        let joined=[bytes.as_slice(),bytes.as_slice()].concat();
        let frames=decode_frames(&joined,24).unwrap();
        assert_eq!(frames.len(),2);
        assert!(frames.iter().all(|frame|frame.size==[9,16]));
        assert!(decode_frames(&joined,1).is_none());
        assert!(decode_frames(&bytes[..bytes.len()-1],24).is_none());
    }
}
