use super::*;

#[derive(Default, PartialEq)]
pub(super) struct Placement {
    pub(super) present: bool,
    pub(super) record: Vec<u8>,
    pub(super) lock: Option<usize>,
    pub(super) fill: Option<usize>,
    coordinates: Vec<usize>,
    fixed: bool,
    source_id: Option<Vec<u8>>,
}

impl Placement {
    pub(super) fn read(&mut self, key: &[u8], bytes: &[u8], base: usize) -> Result<()> {
        self.present = true;
        let offsets = if matches!(key, b"PlLd" | b"plLd") {
            if !bytes.starts_with(b"plcL\0\0\0\x03") {
                return Err("Invalid PSD Placed Layer".into());
            }
            let first = 9 + usize::from(*bytes.get(8).ok_or("Missing placed-layer ID")?) + 16;
            bytes
                .get(first..first + 64)
                .ok_or("Missing placed-layer quad")?;
            self.source_id = Some(bytes[9..9 + usize::from(bytes[8])].to_vec());
            Some((0..8).map(|i| first + i * 8).collect::<Vec<_>>())
        } else {
            if bytes.len() < 12
                || &bytes[..4] != b"soLD"
                || !matches!(&bytes[4..8], b"\0\0\0\x04" | b"\0\0\0\x05")
                || &bytes[8..12] != b"\0\0\0\x10"
            {
                return Err("Invalid PSD Smart Object descriptor".into());
            }
            if let Some(id) =
                super::super::super::layer_properties::effects::placed_source_id(&bytes[12..])
            {
                if self.source_id.as_ref().is_some_and(|legacy| legacy != &id) {
                    return Err("Conflicting smart object identifiers".into());
                }
                self.source_id = Some(id);
            }
            super::super::super::layer_properties::effects::placement_coordinates(&bytes[12..])
                .map(|offsets| offsets.into_iter().map(|i| 12 + i).collect())
        };
        if let Some(offsets) = offsets {
            for i in offsets {
                if !f64::from_be_bytes(bytes[i..i + 8].try_into().unwrap()).is_finite() {
                    return Err("Invalid smart object placement".into());
                }
                self.coordinates.push(base + i);
            }
        } else {
            self.fixed = true;
        }
        Ok(())
    }
}

#[derive(PartialEq)]
pub(in crate::asset_viewer::graphic_editor) struct SmartObject {
    placement: Placement,
    pub(super) channels: Vec<u8>,
    pixels: RgbaImage,
    rect: [i32; 4],
    mask: Option<(image::GrayImage, ([i32; 4], u8))>,
    canvas: [u32; 2],
    properties: Properties,
    name: String,
}

impl SmartObject {
    pub(super) fn new(
        placement: Placement,
        channels: Vec<u8>,
        pixels: RgbaImage,
        rect: [i32; 4],
        mask: Option<(image::GrayImage, ([i32; 4], u8))>,
        canvas: [u32; 2],
        original: &Properties,
        name: &str,
    ) -> Self {
        let mut properties = original.clone();
        properties.mask = None;
        Self {
            placement,
            channels,
            pixels,
            rect,
            mask,
            canvas,
            properties,
            name: name.into(),
        }
    }

    pub(in crate::asset_viewer::graphic_editor) fn movable(&self) -> bool {
        !self.placement.fixed
    }
    pub(in crate::asset_viewer::graphic_editor) fn source_id(&self) -> Option<&[u8]> {
        self.placement.source_id.as_deref()
    }

    pub(in crate::asset_viewer::graphic_editor) fn render(&self, [dx, dy]: [i32; 2]) -> RgbaImage {
        let mut pixels = RgbaImage::new(self.canvas[0], self.canvas[1]);
        image::imageops::replace(
            &mut pixels,
            &self.pixels,
            i64::from(self.rect[1]) + i64::from(dx),
            i64::from(self.rect[0]) + i64::from(dy),
        );
        pixels
    }

    pub(in crate::asset_viewer::graphic_editor) fn mask_at(
        &self,
        [dx, dy]: [i32; 2],
        linked: bool,
    ) -> Option<Vec<Vec<u8>>> {
        let (source, (rect, default)) = self.mask.as_ref()?;
        let mut mask =
            image::GrayImage::from_pixel(self.canvas[0], self.canvas[1], image::Luma([*default]));
        image::imageops::replace(
            &mut mask,
            source,
            i64::from(rect[1]) + if linked { i64::from(dx) } else { 0 },
            i64::from(rect[0]) + if linked { i64::from(dy) } else { 0 },
        );
        Some(vec![mask.into_raw()])
    }

    pub(super) fn encode_record(&self, layer: &Layer, canvas: [u32; 2]) -> Result<Vec<u8>> {
        let p = &layer.settings;
        let offset = p.smart_offset;
        let error = || tr("无法完整保留智能对象，已停止写入 PSD。").to_owned();
        if canvas != self.canvas
            || (!self.movable() && offset != [0, 0])
            || p.effects != self.properties.effects
            || p.vector.is_some()
            || p.text.is_some()
            || p.adjustment.is_some()
            || p.group_id != 0
            || p.mask != self.mask_at(offset, p.mask_linked)
            || layer.tiles.first() != Some(&self.render(offset))
        {
            return Err(error());
        }
        let mut record = self.placement.record.clone();
        let count = usize::from(u16::from_be_bytes(record[16..18].try_into().unwrap()));
        let header = 18 + 6 * count;
        let extra = header + 16;
        if p.blend != self.properties.blend {
            record[header + 4..header + 8].copy_from_slice(blend_key(p.blend)?);
        }
        let pct = |v| ((u16::from(v) * 255 + 50) / 100) as u8;
        if p.opacity != self.properties.opacity {
            record[header + 8] = pct(p.opacity);
        }
        if p.clipped != self.properties.clipped {
            record[header + 9] = u8::from(p.clipped);
        }
        if p.lock_alpha != self.properties.lock_alpha {
            record[header + 10] = (record[header + 10] & !1) | u8::from(p.lock_alpha);
        }
        record[header + 10] = (record[header + 10] & !2) | (u8::from(!layer.visible) << 1);
        let locks = (u32::from(layer.locked) << 31)
            | u32::from(p.lock_alpha)
            | (u32::from(p.lock_pixels) << 1)
            | (u32::from(p.lock_position) << 2);
        if let Some(i) = self.placement.lock {
            record[i..i + 4].copy_from_slice(&locks.to_be_bytes());
        } else if locks & !1 != 0 {
            tag(&mut record, b"lspf", &locks.to_be_bytes());
        }
        if p.fill != self.properties.fill {
            if let Some(i) = self.placement.fill {
                record[i] = pct(p.fill);
            } else {
                tag(&mut record, b"iOpa", &[pct(p.fill), 0, 0, 0]);
            }
        }
        let shift_rect = |record: &mut [u8], start, rect: [i32; 4]| -> Result<()> {
            for (axis, v) in rect.into_iter().enumerate() {
                let i = start + axis * 4;
                let shifted = v.checked_add(offset[1 - axis % 2]).ok_or_else(error)?;
                record[i..i + 4].copy_from_slice(&shifted.to_be_bytes());
            }
            Ok(())
        };
        if let Some((_, (rect, _))) = &self.mask {
            record[extra + 21] = (record[extra + 21] & !3)
                | u8::from(!p.mask_linked)
                | (u8::from(!p.mask_enabled) << 1);
            if p.mask_linked {
                shift_rect(&mut record, extra + 4, *rect)?;
            }
        }
        if offset != [0, 0] {
            shift_rect(&mut record, 0, self.rect)?;
            for (axis, &i) in self.placement.coordinates.iter().enumerate() {
                let value = f64::from_be_bytes(record[i..i + 8].try_into().unwrap())
                    + f64::from(offset[axis % 2]);
                record[i..i + 8].copy_from_slice(&value.to_be_bytes());
            }
        }
        if layer.name != self.name {
            let mut extra_data = Bytes(&record[extra..]);
            extra_data.section()?;
            extra_data.section()?;
            let start = record.len() - extra_data.0.len();
            let size = (usize::from(extra_data.byte()?) + 1).next_multiple_of(4);
            let mut name = Vec::new();
            let short: Vec<u8> = layer
                .name
                .chars()
                .take(255)
                .map(|c| if c.is_ascii() { c as u8 } else { b'?' })
                .collect();
            name.push(short.len() as u8);
            name.extend(short);
            name.resize(name.len().next_multiple_of(4), 0);
            let mut blocks = Bytes(&record[start + size..]);
            let mut has_name = false;
            let mut unicode = (layer.name.encode_utf16().count() as u32)
                .to_be_bytes()
                .to_vec();
            unicode.extend(layer.name.encode_utf16().flat_map(u16::to_be_bytes));
            while blocks.0.len() >= 12 {
                let before = blocks.0;
                blocks.take(4)?;
                let key = blocks.take(4)?;
                let len = blocks.section()?.0.len();
                if len % 2 != 0 && blocks.0.first() == Some(&0) {
                    blocks.take(1)?;
                }
                if key == b"luni" {
                    tag(&mut name, b"luni", &unicode);
                    has_name = true;
                } else {
                    name.extend(&before[..before.len() - blocks.0.len()]);
                }
            }
            if !has_name {
                tag(&mut name, b"luni", &unicode);
            }
            name.extend(blocks.0);
            record.truncate(start);
            record.extend(name);
        }
        let len = u32::try_from(record.len() - extra).map_err(|_| error())?;
        record[extra - 4..extra].copy_from_slice(&len.to_be_bytes());
        Ok(record)
    }
}

// Several placed layers can share one source. Only retire a resource when
// its last instance is gone; remaining entries retain their exact bytes.
pub(super) struct RetiredSources<'a> {
    all: bool,
    ids: std::collections::HashSet<&'a [u8]>,
}

impl<'a> RetiredSources<'a> {
    pub(super) fn from_editor(e: &'a Editor) -> Result<Self> {
        let live: Vec<_> = e
            .layers
            .iter()
            .filter_map(|l| l.settings.smart.as_ref())
            .map(|s| s.source_id())
            .collect();
        let all = live.is_empty() && !e.psd_smart_sources.is_empty();
        let ids: std::collections::HashSet<_> = e
            .psd_smart_sources
            .iter()
            .filter_map(|id| id.as_deref())
            .filter(|id| !live.contains(&Some(*id)))
            .collect();
        if !all
            && e.psd_smart_sources.len() > live.len()
            && (e.psd_smart_sources.iter().any(Option::is_none) || live.contains(&None))
        {
            return Err(tr("无法完整保留智能对象，已停止写入 PSD。").into());
        }
        Ok(Self { all, ids })
    }

    pub(super) fn rewrite(&self, key: &[u8], payload: &[u8], out: &mut Vec<u8>) -> Result<bool> {
        if !self.all && self.ids.is_empty() {
            return Ok(false);
        }
        if matches!(key, b"FXid" | b"FEid") {
            if self.all || payload.is_empty() {
                return Ok(true);
            }
            return Err(tr("无法完整保留智能对象，已停止写入 PSD。").into());
        }
        if !matches!(key, b"lnkD" | b"lnk2" | b"lnk3" | b"lnkE") {
            return Ok(false);
        }
        if self.all {
            return Ok(true);
        }
        let mut remaining = Bytes(payload);
        let mut kept = Vec::new();
        while !remaining.0.is_empty() {
            let start = remaining.0;
            let size = usize::try_from(u64::from_be_bytes(remaining.take(8)?.try_into().unwrap()))
                .map_err(|_| "PSD resource too large")?;
            let mut entry = Bytes(remaining.take(size)?);
            if !matches!(entry.take(4)?, b"liFD" | b"liFE" | b"liFA") {
                return Err("Unknown linked PSD resource".into());
            }
            entry.long()?;
            let n = usize::from(entry.byte()?);
            let id = entry.take(n)?;
            remaining.take((4 - size % 4) % 4)?;
            if !self.ids.contains(id) {
                kept.extend_from_slice(&start[..start.len() - remaining.0.len()]);
            }
        }
        if kept.len() == payload.len() {
            return Ok(false);
        }
        out.extend(b"8BIM");
        out.extend(key);
        out.extend((kept.len() as u32).to_be_bytes());
        out.extend(kept);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_editor(bytes: &[u8], size: (u32, u32)) -> Editor {
        let (layers, resources, globals, protected) = decode(bytes, size).unwrap();
        assert!(!protected);
        let mut e = Editor::default();
        e.init_image(&layers[0].tiles[0]);
        e.layers = layers;
        e.psd_smart_sources = e
            .layers
            .iter()
            .filter_map(|l| l.settings.smart.as_ref())
            .map(|s| s.source_id().map(<[u8]>::to_vec))
            .collect();
        e.psd_resources = resources;
        e.psd_patterns = globals;
        e
    }

    fn save(e: &Editor) -> Vec<u8> {
        let mut bytes = vec![];
        write(&mut bytes, e, &e.composite(0)).unwrap();
        bytes
    }

    fn smart_fixture() -> Vec<u8> {
        let mut e = Editor::default();
        e.init_image(&RgbaImage::new(4, 3));
        e.insert_empty_layer(false);
        let layer = e.layers.last_mut().unwrap();
        layer.tiles[0].put_pixel(1, 1, Rgba([1, 2, 3, 255]));
        let mut placed = b"plcL\0\0\0\x03\x01a".to_vec();
        placed.extend([0u8; 16]);
        placed.extend(
            [0., 0., 4., 0., 4., 3., 0., 3.]
                .into_iter()
                .flat_map(f64::to_be_bytes),
        );
        tag(&mut layer.settings.psd_metadata, b"PlLd", &placed);
        tag(&mut e.psd_patterns, b"lnk2", b"opaque embedded resource");
        save(&e)
    }

    #[test]
    fn off_canvas_smart_pixels_survive_save_reopen_and_move_back() {
        let fixture = smart_fixture();
        let mut e = open_editor(&fixture, (4, 3));
        let original = e.layers[1].tiles[0].clone();
        let move_layer = |e: &mut Editor, offset| {
            let layer = &mut e.layers[1];
            layer.settings.smart_offset = offset;
            layer.tiles[0] = layer.settings.smart.as_ref().unwrap().render(offset);
        };
        move_layer(&mut e, [-3, 0]);
        assert!(e.layers[1].tiles[0].pixels().all(|p| p[3] == 0));
        let mut reopened = open_editor(&save(&e), (4, 3));
        move_layer(&mut reopened, [3, 0]);
        assert_eq!(reopened.layers[1].tiles[0], original);
        assert_eq!(open_editor(&save(&reopened), (4, 3)).layers[1].tiles[0], original);
    }

    #[test]
    fn smart_object_roundtrip_preserves_original_record_resources_and_channels() {
        let bytes = smart_fixture();
        let mut e = open_editor(&bytes, (4, 3));
        let original = e.layers[1].settings.smart.clone().unwrap();
        e.select_layer(1);
        e.fill_selection_with_color([240; 4]);
        assert!(!e.changed && !e.layer_editable());
        e.select_layer(0);
        e.fill_selection_with_color([50, 60, 70, 255]);
        e.sync_layer();
        let again = open_editor(&save(&e), (4, 3));
        assert!(again.layers[1].settings.smart.as_ref() == Some(&original));
        assert_eq!(again.psd_patterns, e.psd_patterns);
        assert_eq!(
            again.layers[0].tiles[0].get_pixel(0, 0).0,
            [50, 60, 70, 255]
        );
        e.select_layer(1);
        e.rasterize_smart(1);
        assert!(
            e.layer_editable()
                && open_editor(&save(&e), (4, 3)).layers[1]
                    .settings
                    .smart
                    .is_none()
        );
        e.history(false);
        assert!(e.layers[1].settings.smart.as_ref() == Some(&original));
        e.smart_composite_only = true;
        let mut dest = vec![];
        assert!(write(&mut dest, &e, &e.composite(0)).is_err() && dest.is_empty());
    }

    #[test]
    #[ignore = "requires a two-layer Photoshop fixture and an output directory"]
    fn photoshop_smart_object_interop() {
        let path = std::env::var_os("UYV_SMART_FIXTURE").expect("fixture path");
        let dir = std::path::PathBuf::from(
            std::env::var_os("UYV_SMART_OUTPUT").expect("output directory"),
        );
        let bytes = std::fs::read(path).unwrap();
        let size = (
            u32::from_be_bytes(bytes[18..22].try_into().unwrap()),
            u32::from_be_bytes(bytes[14..18].try_into().unwrap()),
        );
        let mut e = open_editor(&bytes, size);
        assert_eq!(e.layers.len(), 2);
        let original = e.layers[1].settings.smart.clone().unwrap();
        assert!(original.movable());
        let dest = dir.join("preserved.psd");
        std::fs::write(&dest, &bytes).unwrap();
        e.image_target = Some(dest.clone());
        e.image_version = Some(FileVersion::from_bytes(&bytes));
        e.fill_selection_with_color([40, 80, 120, 255]);
        e.save_image(&dest, false);
        assert_eq!(e.image_saved.as_deref(), Some(dest.as_path()), "{}", e.message);
        let saved = std::fs::read(&dest).unwrap();
        let again = open_editor(&saved, size);
        assert!(again.layers[1].settings.smart.as_ref() == Some(&original));
        assert_eq!(e.psd_patterns, again.psd_patterns);
        e.select_layer(1);
        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::ArrowRight,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let _ = egui::Context::default().run_pass(input, |ctx| e.nudge_layers(ctx));
        assert_eq!(e.layers[1].settings.smart_offset, [1, 0]);
        e.layers[1].settings.blend = Blend::Multiply;
        e.layers[1].visible = false;
        e.layers[1].locked = true;
        let saved = save(&e);
        let moved = open_editor(&saved, size);
        assert!(
            moved.layers[1].locked
                && !moved.layers[1].visible
                && moved.layers[1].settings.blend == Blend::Multiply
        );
        assert_eq!(e.psd_patterns, moved.psd_patterns);
        assert_eq!(moved.layers[1].tiles, e.layers[1].tiles);
        std::fs::write(dir.join("moved.psd"), saved).unwrap();
        e.layers[1].locked = false;
        e.layers[1].visible = true;
        e.rasterize_smart(1);
        assert!(e.layer_editable());
        std::fs::write(dir.join("rasterized.psd"), save(&e)).unwrap();
    }

    #[test]
    #[ignore = "requires a Photoshop fixture with two embedded instances and a linked layer"]
    fn photoshop_shared_smart_source_interop() {
        let bytes = std::fs::read(std::env::var_os("UYV_SMART_FIXTURE").unwrap()).unwrap();
        let dir = std::path::PathBuf::from(std::env::var_os("UYV_SMART_OUTPUT").unwrap());
        let mut e = open_editor(&bytes, (12, 10));
        assert_eq!(e.layers.len(), 4);
        assert_eq!(e.psd_smart_sources[0], e.psd_smart_sources[1]);
        assert_ne!(e.psd_smart_sources[1], e.psd_smart_sources[2]);
        let linked = e.layers[3].settings.smart.clone();
        e.rasterize_smart(1);
        let bytes = save(&e);
        let first = open_editor(&bytes, (12, 10));
        assert_eq!(first.psd_patterns, e.psd_patterns);
        assert!(
            first.layers[1].settings.smart.is_none() && first.layers[2].settings.smart.is_some()
        );
        std::fs::write(dir.join("one-instance.psd"), &bytes).unwrap();
        e.rasterize_smart(2);
        let bytes = save(&e);
        let last = open_editor(&bytes, (12, 10));
        assert!(last.layers[3].settings.smart == linked);
        assert!(last.psd_patterns.len() < first.psd_patterns.len());
        std::fs::write(dir.join("linked-only.psd"), bytes).unwrap();
    }
}

pub(in crate::asset_viewer::graphic_editor::bitmap_workspace) fn may_contain_smart_objects(
    bytes: &[u8],
) -> bool {
    let section = || -> Result<&[u8]> {
        let mut data = Bytes(bytes.get(26..).ok_or("PSD header")?);
        data.section()?;
        data.section()?;
        Ok(data.section()?.0)
    };
    section().map_or(true, |data| {
        data.windows(12).any(|tag| {
            matches!(&tag[..4], b"8BIM" | b"8B64")
                && (matches!(&tag[4..8], b"PlLd" | b"plLd" | b"SoLd" | b"SoLE")
                    || (matches!(&tag[4..8], b"lnkD" | b"lnk2" | b"lnk3" | b"lnkE")
                        && tag[8..12] != [0; 4]))
        })
    })
}
