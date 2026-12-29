//! Small persistent thumbnails, keyed by URL, with pooled HTTP connections.
use super::*;
const MAX_BYTES: u64 = 8 * 1024 * 1024;
const MAX_FILES: usize = 256;
const MAX_DISK: u64 = 64 * 1024 * 1024;
const TTL: Duration = Duration::from_secs(7 * 24 * 3600);

fn decode(data: Vec<u8>) -> Result<image::RgbaImage, String> {
    // Signed URLs may have a misleading extension. Inspect the ISO BMFF file type box.
    if data.get(4..8) == Some(b"ftyp") {
        let info = heifer::read_info(&data).map_err(|e| e.to_string())?;
        if info.width > 8192 || info.height > 8192 {
            return Err("HEIF poster exceeds dimension limits".into());
        }
        let mut options = heifer::PreviewOptions::new(280, 420);
        options.max_canvas_pixels = 8192 * 8192;
        options.decode = heifer::Options::new()
            .with_max_threads(1)
            .with_max_pixels(8192 * 8192)
            .with_max_memory_bytes(64 * 1024 * 1024);
        let preview = heifer::decode_preview_rgba8(&data, &options).map_err(|e| e.to_string())?;
        return image::RgbaImage::from_raw(preview.width, preview.height, preview.data)
            .ok_or_else(|| "Invalid HEIF poster dimensions".into());
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(data))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let decoded = reader.decode().map_err(|e| e.to_string())?;
    Ok(if decoded.width() > 280 || decoded.height() > 420 {
        decoded.thumbnail(280, 420).to_rgba8()
    } else {
        decoded.to_rgba8()
    })
}
fn cache_path(root: &Path, url: &str) -> PathBuf {
    root.join(format!("{:x}.png", Sha256::digest(url.as_bytes())))
}
fn read_cache(path: &Path) -> Option<image::RgbaImage> {
    let meta = fs::metadata(path).ok()?;
    if meta.len() > MAX_BYTES || meta.modified().ok()?.elapsed().ok()? > TTL {
        return None;
    }
    decode(fs::read(path).ok()?).ok()
}
fn store(root: &Path, path: &Path, image: &image::RgbaImage) {
    let _guard = crate::app_cache::mutation_guard();
    if fs::create_dir_all(root).is_err() {
        return;
    }
    // Atomic rename keeps another request from reading a partly written PNG.
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let temp = root.join(format!(
        "{}-{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    if image
        .save_with_format(&temp, image::ImageFormat::Png)
        .is_ok()
    {
        let _ = crate::playlist::replace(&temp, path);
    }
    let _ = fs::remove_file(&temp);
    let mut entries: Vec<_> = fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().is_none_or(|ext| ext != "png") {
                return None;
            }
            let meta = entry.metadata().ok()?;
            Some((meta.modified().ok()?, meta.len(), path))
        })
        .collect();
    entries.sort_by_key(|entry| entry.0);
    let mut bytes: u64 = entries.iter().map(|entry| entry.1).sum();
    let mut count = entries.len();
    for (modified, len, path) in entries {
        if count > MAX_FILES || bytes > MAX_DISK || modified.elapsed().is_ok_and(|age| age > TTL) {
            if fs::remove_file(path).is_ok() {
                count -= 1;
                bytes = bytes.saturating_sub(len);
            }
        }
    }
}
fn load_at(url: &str, root: &Path) -> Result<eframe::egui::ColorImage, String> {
    let parsed = reqwest::Url::parse(url).map_err(|e| e.to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Unsupported poster URL".into());
    }
    let path = cache_path(root, url);
    let decoded = if let Some(image) = read_cache(&path) {
        image
    } else {
        let data = bytes(
            http_pool::POSTERS
                .send(|client| client.get(parsed))
                .map_err(|e| e.to_string())?,
            MAX_BYTES,
        )?;
        let image = decode(data)?;
        store(root, &path, &image);
        image
    };
    Ok(eframe::egui::ColorImage::from_rgba_unmultiplied(
        [decoded.width() as usize, decoded.height() as usize],
        decoded.as_raw(),
    ))
}
pub(super) fn load(url: &str) -> Result<eframe::egui::ColorImage, String> {
    load_at(url, &crate::app_cache::network_root().join("tvbox-posters"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heic_poster_scales_to_fit_and_rejects_truncation() {
        // Single 320 x 160 red frame encoded with x265.
        let bytes = include_bytes!("poster_red.heic");
        let poster = decode(bytes.to_vec()).unwrap();
        assert_eq!(poster.dimensions(), (280, 140));
        let [r, g, b, a] = poster.get_pixel(140, 70).0;
        assert!(r > 230 && g < 25 && b < 25 && a == 255);
        assert!(decode(bytes[..24].to_vec()).is_err());
    }

    #[test]
    fn valid_thumbnail_cache_works_without_network_and_corruption_is_ignored() {
        let root = std::env::temp_dir().join(format!(
            "utv-posters-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let url = "http://127.0.0.1:1/not-contacted.png";
        let path = cache_path(&root, url);
        let image = image::RgbaImage::from_pixel(8, 12, image::Rgba([20, 40, 60, 255]));
        store(&root, &path, &image);
        let loaded = load_at(url, &root).unwrap();
        assert_eq!(loaded.size, [8, 12]);
        assert_eq!(loaded.pixels[0].to_array(), [20, 40, 60, 255]);
        fs::write(&path, b"bad image").unwrap();
        assert!(read_cache(&path).is_none());
        store(&root, &path, &image);
        assert!(read_cache(&path).is_some());
        assert_ne!(path, cache_path(&root, "http://127.0.0.1:1/other.png"));
        fs::remove_dir_all(root).unwrap();
    }
}
