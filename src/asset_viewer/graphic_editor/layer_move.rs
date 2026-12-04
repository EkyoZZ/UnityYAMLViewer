//! Move layer pixels in the Tile lattice; navigation remains a separate gesture.
use super::*;
use std::sync::Arc;
type MoveStamp=(Arc<RgbaImage>,[i32;2]);
enum CacheKey {
    Text(text_layer::Text,[u32;2],Arc<text_layer::font_samples::Catalog>),
    Vector(super::vector::Vector),
}
impl CacheKey {
    fn matches(&self,other:&Self)->bool {match (self,other){
        (Self::Text(a,sa,fa),Self::Text(b,sb,fb))=>a==b&&sa==sb&&Arc::ptr_eq(fa,fb),
        (Self::Vector(a),Self::Vector(b))=>a==b,
        _=>false,
    }}
}
pub(super) struct CachedRaster {key:CacheKey,image:Arc<RgbaImage>,start:[i32;2]}
pub(super) struct Drag {
    start: Pos2,
    before: Snapshot,
    members: Vec<usize>,
    mask_only: bool,
    last_delta: Option<(i32, i32)>,
    alignment: Option<Alignment>,
    move_stamps:std::collections::HashMap<usize,MoveStamp>,
}

fn translated_text_stamp(stamp:&RgbaImage,start:[i32;2],delta:Vec2,w:u32,h:u32)->RgbaImage{
    let mut image=RgbaImage::new(w,h);
    let x=start[0]+delta.x.round() as i32;let y=start[1]+delta.y.round() as i32;
    let sx=(-x).max(0).min(stamp.width() as i32) as u32;
    let sy=(-y).max(0).min(stamp.height() as i32) as u32;
    let width=(w as i64-i64::from(x.max(0))).max(0).min(i64::from(stamp.width()-sx)) as usize;
    let height=(h as i64-i64::from(y.max(0))).max(0).min(i64::from(stamp.height()-sy)) as usize;
    if width==0||height==0{return image;}
    for row in 0..height {
        let source=((sy as usize+row)*stamp.width() as usize+sx as usize)*4;
        let target=((y.max(0) as usize+row)*w as usize+x.max(0) as usize)*4;
        image.as_mut()[target..target+width*4].copy_from_slice(&stamp.as_raw()[source..source+width*4]);
    }
    image
}

struct Alignment {
    moving: Rect,
    targets: Vec<Rect>,
    lines: [Option<f32>; 2],
}

impl Alignment {
    fn snap(&mut self, delta: Vec2, scale: f32) -> Vec2 {
        let mut result = delta;
        self.lines = [None; 2];
        for axis in 0..2 {
            let edges = |rect: Rect| [rect.min[axis], rect.center()[axis], rect.max[axis]];
            let mut closest = 6. / scale;
            for target in &self.targets {
                for at in edges(*target) {
                    for source in edges(self.moving) {
                        let correction = at - source - delta[axis];
                        if correction.abs() < closest && correction.fract() == 0. {
                            closest = correction.abs();
                            result[axis] = delta[axis] + correction;
                            self.lines[axis] = Some(at);
                        }
                    }
                }
            }
        }
        result
    }
}
impl Editor {
    fn cached_move_raster(&mut self,index:usize,key:CacheKey,render:impl FnOnce()->Option<RgbaImage>)->Option<Arc<RgbaImage>>{
        if let Some(cached)=self.geometry_move_cache.get(&index).filter(|cached|cached.key.matches(&key)){return Some(cached.image.clone());}
        let image=Arc::new(render()?);
        let bytes=image.as_raw().len();
        if self.geometry_move_cache.values().map(|cached|cached.image.as_raw().len()).sum::<usize>()+bytes>32*1024*1024{self.geometry_move_cache.clear();}
        self.geometry_move_cache.insert(index,CachedRaster{key,image:image.clone(),start:[0,0]});
        Some(image)
    }
    pub(super) fn nudge_layers(&mut self, ctx: &egui::Context) {
        let mut moves = Vec::new();
        ctx.input_mut(|input| {
            input.events.retain(|event| {
                let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
                else {
                    return true;
                };
                let Some((_, direction)) = [
                    (Shortcut::Left, -Vec2::X), (Shortcut::Right, Vec2::X),
                    (Shortcut::Up, -Vec2::Y), (Shortcut::Down, Vec2::Y),
                    (Shortcut::LeftFast, -10. * Vec2::X), (Shortcut::RightFast, 10. * Vec2::X),
                    (Shortcut::UpFast, -10. * Vec2::Y), (Shortcut::DownFast, 10. * Vec2::Y),
                ].into_iter().find(|(shortcut, _)| shortcut.matches_event(*key, *modifiers)) else { return true; };
                moves.push(direction);
                false
            })
        });
        if moves.is_empty() {
            return;
        }
        let members = self.move_members(self.active_layer, false);
        if members.is_empty() || members.iter().any(|&index| !self.position_editable(index)) {
            self.message = tr("图层已锁定移动或不可编辑。").into();
            return;
        }
        self.finish_stroke();
        self.sync_layer();
        let layout = self.whole_unit() || self.infinite_view;
        for delta in moves {
            let before = self.snapshot();
            self.apply_layer_translation_target(
                &before,
                &members,
                delta,
                layout,
                self.infinite_view,
                false,
            );
            self.before = Some(before);
            self.finish_stroke();
        }
    }

    pub(super) fn guide_layer_bounds(&self, layout: bool) -> Option<Rect> {
        let members = self.move_members(self.active_layer, false);
        self.move_alignment(&members, layout, false)
            .map(|alignment| alignment.moving)
    }

    fn move_alignment(
        &self,
        members: &[usize],
        layout: bool,
        include_targets: bool,
    ) -> Option<Alignment> {
        let (w, h) = self.pixels.dimensions();
        let half = egui::vec2(w as f32, h as f32) * 0.5;
        let mut cells = Vec::new();
        if layout {
            for row in 0..self.rows {
                for col in 0..self.columns {
                    cells.push((
                        self.tile_at(col as i32, row as i32),
                        self.mapped_center(col as i32, row as i32, w, h) - half,
                    ));
                }
            }
        } else {
            cells.push((self.selected, self.mapped_center(0, 0, w, h) - half));
        }
        let mut canvas = Rect::NOTHING;
        for &(_, offset) in &cells {
            canvas = canvas.union(Rect::from_min_size(offset.to_pos2(), half * 2.));
        }
        let mut moving = Rect::NOTHING;
        let mut targets = vec![canvas];
        for (index, layer) in self.layers.iter().enumerate() {
            let selected = members.contains(&index);
            if layer.settings.group_id != 0
                || layer.settings.adjustment.is_some()
                || (!selected
                    && (!include_targets || !layer.visible || !self.ancestors_visible(index)))
            {
                continue;
            }
            let mut bounds = Rect::NOTHING;
            let mut local = std::collections::HashMap::new();
            for &(tile, offset) in &cells {
                let rect = local.entry(tile).or_insert_with(|| {
                    let mut rect = Rect::NOTHING;
                    for (x, y, pixel) in layer.tiles[tile].enumerate_pixels() {
                        if pixel[3] != 0 {
                            let p = egui::pos2(x as f32, y as f32);
                            rect.extend_with(p);
                            rect.extend_with(p + Vec2::splat(1.));
                        }
                    }
                    rect
                });
                if rect.is_positive() {
                    bounds = bounds.union(rect.translate(offset));
                }
            }
            if bounds.is_positive() {
                if selected {
                    moving = moving.union(bounds);
                } else {
                    targets.push(bounds);
                }
            }
        }
        moving.is_positive().then_some(Alignment {
            moving,
            targets,
            lines: [None; 2],
        })
    }

    pub(super) fn paint_move_alignment(&self, painter: &egui::Painter, origin: Pos2, scale: f32) {
        let Some(alignment) = self
            .layer_drag
            .as_ref()
            .and_then(|drag| drag.alignment.as_ref())
        else {
            return;
        };
        let clip = painter.clip_rect();
        let stroke = egui::Stroke::new(1_f32, Color32::from_rgb(199, 116, 255));
        for (axis, at) in alignment.lines.into_iter().enumerate() {
            if let Some(at) = at {
                let mut start = clip.min;
                let mut end = clip.max;
                start[axis] = origin[axis] + at * scale;
                end[axis] = start[axis];
                painter.line_segment([start, end], stroke);
            }
        }
    }
    #[cfg(test)]
    fn apply_layer_translation(
        &mut self,
        before: &Snapshot,
        members: &[usize],
        delta: Vec2,
        layout: bool,
        infinite: bool,
    ) {
        self.apply_layer_translation_target(before, members, delta, layout, infinite, false);
    }
    fn apply_layer_translation_target(
        &mut self,
        before: &Snapshot,
        members: &[usize],
        delta: Vec2,
        layout: bool,
        infinite: bool,
        mask_only: bool,
    ) {
        self.apply_layer_translation_cached(before,members,delta,layout,infinite,mask_only,&mut Default::default());
    }
    fn apply_layer_translation_cached(&mut self,before:&Snapshot,members:&[usize],delta:Vec2,layout:bool,infinite:bool,mask_only:bool,move_stamps:&mut std::collections::HashMap<usize,MoveStamp>) {
        let (w, h) = self.pixels.dimensions();
        let (cols, rows) = if layout && self.multiple {
            (self.columns, self.rows)
        } else {
            (1, 1)
        };
        for &index in members {
            let source = &before.layers[index];
            if !mask_only&&source.settings.mask.is_none()
                && let Some(vector)=source.settings.vector.as_ref().filter(|vector|vector.fill.is_some()&&!vector.inverted&&!matches!(&vector.geometry,super::vector::Geometry::Compound(_))) {
                let moved=vector.transformed(|point|point+delta.round(),Vec2::splat(1.0),0.0);
                if !moved.valid(){
                    self.layers[index].tiles=source.tiles.clone();
                    self.layers[index].settings.vector=source.settings.vector.clone();
                    continue;
                }
                if !move_stamps.contains_key(&index)&&let Some(bounds)=vector.bounds(){
                    let start=bounds.min.floor()-Vec2::splat(1.0);
                    let size=bounds.max.ceil()+Vec2::splat(1.0)-start;
                    if size.x*size.y<=4.0*1024.0*1024.0 {
                        let local=vector.transformed(|point|point-start.to_vec2(),Vec2::splat(1.0),0.0);
                        if let Some(image)=self.cached_move_raster(index,CacheKey::Vector(local.clone()),||local.raster(size.x.max(1.0) as u32,size.y.max(1.0) as u32)){move_stamps.insert(index,(image,[start.x as i32,start.y as i32]));}
                    }
                }
                if let Some((stamp,start))=move_stamps.get(&index){
                    let origin=self.vector_origin(source.settings.vector_origin);
                    let tiles=if let Some(origin)=origin {
                        let mut tiles=vec![RgbaImage::new(w,h);self.tiles.len()];
                        for (sx,sy,pixel) in stamp.enumerate_pixels(){
                            if pixel[3]==0{continue;}
                            if let Some((tile,px,py))=self.geometry_hit(origin[0]+start[0]+sx as i32+delta.x.round() as i32,origin[1]+start[1]+sy as i32+delta.y.round() as i32,self.multiple,self.wrap){
                                let target=tiles[tile].get_pixel_mut(px,py);
                                if pixel[3]>target[3]{*target=*pixel;}
                            }
                        }
                        tiles
                    } else {vec![translated_text_stamp(stamp,*start,delta,w,h);self.tiles.len()]};
                    self.layers[index].tiles=tiles;
                    self.layers[index].settings.vector=Some(moved);
                    self.layers[index].settings.vector_origin=origin;
                    continue;
                }
            }
            if !mask_only&&source.settings.mask.is_none()
                && let Some(text)=source.settings.text.as_ref()
                && let Some(fonts)=self.font_samples.catalog.clone() {
                if !move_stamps.contains_key(&index) {
                    let mut normalized=text.clone();normalized.offset=[0,0];normalized.tile_origin=None;
                    let key=CacheKey::Text(normalized.clone(),[w,h],fonts.clone());
                    // The position is separate from cached text content. Cache the
                    // tight bitmap plus its local origin, even beyond the canvas.
                    if let Some(cached)=self.geometry_move_cache.get(&index).filter(|cached|cached.key.matches(&key)) {
                        let start=[cached.start[0]+text.offset[0],cached.start[1]+text.offset[1]];
                        move_stamps.insert(index,(cached.image.clone(),start));
                    } else if let Ok((image,start))=normalized.move_stamp(w,h,&fonts) {
                        let image=self.cached_move_raster(index,key,||Some(image)).unwrap();
                        self.geometry_move_cache.get_mut(&index).unwrap().start=start;
                        move_stamps.insert(index,(image,[start[0]+text.offset[0],start[1]+text.offset[1]]));
                    }
                }
                if let Some((stamp,start))=move_stamps.get(&index) {
                    let mut next=text.clone();
                    if text.repeat&&!self.plain_image&&(text.tile_origin.is_some()||self.multiple||self.diamond||self.hex!=0) {
                        let origin=self.vector_cell(Pos2::ZERO,1.0,layout).min;
                        let [x,y]=text.tile_origin.unwrap_or([origin.x.round() as i32,origin.y.round() as i32]);
                        next.tile_origin=Some([(x+delta.x.round() as i32).clamp(-32768,32768),(y+delta.y.round() as i32).clamp(-32768,32768)]);
                        let base=next.tile_origin.unwrap();
                        let mut tiles=vec![RgbaImage::new(w,h);self.tiles.len()];
                        for (sx,sy,pixel) in stamp.enumerate_pixels(){
                            if pixel[3]==0{continue;}
                            if let Some((tile,px,py))=self.geometry_hit(base[0]+start[0]+sx as i32,base[1]+start[1]+sy as i32,self.multiple,self.wrap){
                                image::Pixel::blend(tiles[tile].get_pixel_mut(px,py),pixel);
                            }
                        }
                        self.layers[index].tiles=tiles;
                        self.layers[index].settings.text=Some(next);
                        continue;
                    }
                    if text.repeat {
                        let mut image=RgbaImage::new(w,h);
                        for (sx,sy,pixel) in stamp.enumerate_pixels(){
                            if pixel[3]!=0 {
                                let px=(start[0]+sx as i32+delta.x.round() as i32).rem_euclid(w as i32) as u32;
                                let py=(start[1]+sy as i32+delta.y.round() as i32).rem_euclid(h as i32) as u32;
                                image::Pixel::blend(image.get_pixel_mut(px,py),pixel);
                            }
                        }
                        next.offset=[(text.offset[0]+delta.x.round() as i32+w as i32/2).rem_euclid(w as i32)-w as i32/2,(text.offset[1]+delta.y.round() as i32+h as i32/2).rem_euclid(h as i32)-h as i32/2];
                        self.layers[index].tiles=vec![image;self.tiles.len()];
                        self.layers[index].settings.text=Some(next);
                        continue;
                    }
                    next.offset=[(text.offset[0]+delta.x.round() as i32).clamp(-8192,8192),(text.offset[1]+delta.y.round() as i32).clamp(-8192,8192)];
                    let actual=egui::vec2((next.offset[0]-text.offset[0]) as f32,(next.offset[1]-text.offset[1]) as f32);
                    self.layers[index].tiles=vec![translated_text_stamp(stamp,*start,actual,w,h)];
                    self.layers[index].settings.text=Some(next);
                    continue;
                }
            }
            if let Some(smart) = &source.settings.smart {
                if !mask_only && smart.movable() {
                    let [x, y] = source.settings.smart_offset;
                    let offset = [x.saturating_add(delta.x.round() as i32), y.saturating_add(delta.y.round() as i32)];
                    let layer = &mut self.layers[index];
                    layer.settings.smart_offset = offset;
                    layer.tiles[0] = smart.render(offset);
                    layer.settings.mask = smart.mask_at(offset, source.settings.mask_linked);
                }
                continue;
            }
            let mut rendered_text = None;
            if let Some(text) = source
                .settings
                .text
                .as_ref()
                .filter(|t| !mask_only && !t.repeat)
            {
                let mut next = text.clone();
                next.offset = [
                    (text.offset[0] + delta.x.round() as i32).clamp(-8192, 8192),
                    (text.offset[1] + delta.y.round() as i32).clamp(-8192, 8192),
                ];
                self.layers[index].settings.text = Some(next);
            }
            if let Some(text) = source
                .settings
                .text
                .as_ref()
                .filter(|t| !mask_only && t.repeat)
            {
                if !self.plain_image
                    && (text.tile_origin.is_some()
                        || self.multiple
                        || self.diamond
                        || self.hex != 0)
                {
                    let origin = self.vector_cell(Pos2::ZERO, 1., layout).min;
                    let mut next = text.clone();
                    let [x, y] = next
                        .tile_origin
                        .unwrap_or([origin.x.round() as i32, origin.y.round() as i32]);
                    next.tile_origin = Some([
                        x.saturating_add(delta.x.round() as i32)
                            .clamp(-32768, 32768),
                        y.saturating_add(delta.y.round() as i32)
                            .clamp(-32768, 32768),
                    ]);
                    if let Some(fonts) = &self.font_samples.catalog
                        && let Ok(tiles) = self.render_text_tiles(&next, fonts)
                    {
                        rendered_text = Some(tiles);
                        self.layers[index].settings.text = Some(next);
                    } else {
                        continue;
                    }
                } else {
                    let dx = (delta.x.round() as i32).rem_euclid(w as i32);
                    let dy = (delta.y.round() as i32).rem_euclid(h as i32);
                    let layer = &mut self.layers[index];
                    let previous = |x: u32, y: u32| {
                        (
                            ((x as i32 - dx).rem_euclid(w as i32)) as u32,
                            ((y as i32 - dy).rem_euclid(h as i32)) as u32,
                        )
                    };
                    layer.tiles = source
                        .tiles
                        .iter()
                        .map(|im| {
                            RgbaImage::from_fn(w, h, |x, y| {
                                let (px, py) = previous(x, y);
                                *im.get_pixel(px, py)
                            })
                        })
                        .collect();
                    if source.settings.mask_linked {
                        layer.settings.mask = source.settings.mask.as_ref().map(|masks| {
                            masks
                                .iter()
                                .map(|m| {
                                    (0..w * h)
                                        .map(|i| {
                                            let (px, py) = previous(i % w, i / w);
                                            m[(py * w + px) as usize]
                                        })
                                        .collect()
                                })
                                .collect()
                        });
                    }
                    let shifted = |coord: i32, d: i32, side: u32| {
                        if d == 0 {
                            coord
                        } else {
                            let s = side as i32;
                            (coord + d + s / 2).rem_euclid(s) - s / 2
                        }
                    };
                    layer.settings.text.as_mut().unwrap().offset = [
                        shifted(text.offset[0], dx, w),
                        shifted(text.offset[1], dy, h),
                    ];
                    continue;
                }
            }
            let move_content = rendered_text.is_none()
                && !mask_only
                && source.settings.group_id == 0
                && source.settings.adjustment.is_none();
            let move_mask = mask_only || source.settings.mask_linked;
            let geometry_text = rendered_text.is_some();
            let mut tiles = rendered_text.unwrap_or_else(|| source.tiles.clone());
            let mut mask = source.settings.mask.clone();
            if geometry_text && mask.as_ref().filter(|_| move_mask).is_none() {
                self.layers[index].tiles = tiles;
                continue;
            }
            for row in 0..rows {
                for col in 0..cols {
                    let tile = if layout {
                        self.tile_at(col as i32, row as i32)
                    } else {
                        self.selected
                    };
                    for y in 0..h {
                        for x in 0..w {
                            if self.inside_tile(x as i32, y as i32, w, h) {
                                if move_content {
                                    tiles[tile].put_pixel(x, y, Rgba([0; 4]));
                                }
                                if let Some(m) = mask.as_mut().filter(|_| move_mask) {
                                    m[tile][(y * w + x) as usize] = 255;
                                }
                            }
                        }
                    }
                }
            }
            for row in 0..rows {
                for col in 0..cols {
                    let tile = if layout {
                        self.tile_at(col as i32, row as i32)
                    } else {
                        self.selected
                    };
                    let center = self.mapped_center(col as i32, row as i32, w, h);
                    for y in 0..h {
                        for x in 0..w {
                            if !self.inside_tile(x as i32, y as i32, w, h) {
                                continue;
                            }
                            let world = center
                                + egui::vec2(x as f32 - w as f32 / 2., y as f32 - h as f32 / 2.)
                                + if geometry_text { delta.round() } else { delta };
                            let hit = if geometry_text {
                                self.geometry_hit(
                                    world.x.round() as i32,
                                    world.y.round() as i32,
                                    layout,
                                    self.wrap,
                                )
                            } else if self.wrap || infinite {
                                self.plane_hit(world.x as i32, world.y as i32, layout)
                            } else {
                                self.finite_plane_hit(world.x as i32, world.y as i32, layout)
                            };
                            if let Some((to, px, py)) = hit {
                                if move_content {
                                    tiles[to].put_pixel(
                                        px,
                                        py,
                                        *source.tiles[tile].get_pixel(x, y),
                                    );
                                }
                                if let (Some(dst), Some(src)) = (
                                    mask.as_mut().filter(|_| move_mask),
                                    source.settings.mask.as_ref(),
                                ) {
                                    dst[to][(py * w + px) as usize] =
                                        src[tile][(y * w + x) as usize];
                                }
                            }
                        }
                    }
                }
            }
            if !mask_only
                && let Some(text) = self.layers[index]
                    .settings
                    .text
                    .as_ref()
                    .filter(|t| !t.repeat)
                && let Some(fonts) = &self.font_samples.catalog
                && let Ok(im) = text.raster(w, h, fonts)
            {
                tiles = vec![im];
            }
            if !mask_only && let Some(vector) = &source.settings.vector {
                let moved = vector.transformed(|point| point + delta.round(), Vec2::splat(1.), 0.);
                let origin = self.vector_origin(source.settings.vector_origin);
                if moved.valid()
                    && let Some(images) = self.render_vector_tiles(&moved, origin)
                {
                    if moved.fill.is_some() {
                        tiles = images;
                    } else {
                        mask = Some(
                            images
                                .iter()
                                .map(|image| image.pixels().map(|pixel| pixel[3]).collect())
                                .collect(),
                        );
                    }
                    self.layers[index].settings.vector = Some(moved);
                    self.layers[index].settings.vector_origin = origin;
                } else {
                    tiles.clone_from(&source.tiles);
                    mask.clone_from(&source.settings.mask);
                    self.layers[index]
                        .settings
                        .vector
                        .clone_from(&source.settings.vector);
                }
            }
            self.layers[index].tiles = tiles;
            self.layers[index].settings.mask = mask;
        }
        self.tiles = self.layers[self.active_layer].tiles.clone();
        self.pixels = self.tiles[self.selected].clone();
        self.invalidate_textures();
        self.revision = self.revision.wrapping_add(1);
    }
    pub(super) fn layer_move_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        origin: Pos2,
        scale: f32,
        layout: bool,
        infinite: bool,
    ) {
        if let Some((deadline,_))=&self.pending_geometry_move {
            if std::time::Instant::now()>=*deadline {self.finish_stroke();}
            else {ui.ctx().request_repaint_after(deadline.saturating_duration_since(std::time::Instant::now()));}
        }
        if self.tool != Tool::Move {
            return;
        }
        if response.hovered() {
            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::None);
            if let Some(pointer) = response.hover_pos() {
                let cursor_painter = ui.ctx().layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    ui.id().with("tile_move_cursor"),
                ));
                cursor_painter.add(egui::Shape::convex_polygon(
                    vec![
                        pointer,
                        pointer + egui::vec2(1., 16.),
                        pointer + egui::vec2(12., 10.),
                    ],
                    Color32::BLACK,
                    egui::Stroke::new(1_f32, Color32::WHITE),
                ));
            }
        }
        let Some(pointer) = response.interact_pointer_pos() else {
            return;
        };
        let local = (pointer - origin) / scale;
        let point = Pos2::new(local.x.floor(), local.y.floor());
        if self.move_auto_select && response.clicked_by(egui::PointerButton::Primary) {
            if let Some(index) = self.move_hit_target(point, layout, infinite) {
                self.select_layer_click(index, ui.input(|i| i.modifiers));
            }
        }
        if response.drag_started_by(egui::PointerButton::Primary) {
            if self.move_auto_select {
                let pressed = ui.input(|i| i.pointer.press_origin()).unwrap_or(pointer);
                let local = (pressed - origin) / scale;
                let Some(index) =
                    self.move_hit_target(Pos2::new(local.x, local.y), layout, infinite)
                else {
                    return;
                };
                if self.mask_editing {
                    self.mask_editing = false;
                }
                if !self.selected_layers.contains(&index) {
                    self.select_layer_click(index, ui.input(|i| i.modifiers));
                }
            }
            let mask_only = self.mask_editing
                && self.layers[self.active_layer].settings.mask.is_some()
                && !self.layers[self.active_layer].settings.mask_linked;
            let members = if mask_only {
                vec![self.active_layer]
            } else {
                self.move_members(self.active_layer, false)
            };
            if members.iter().any(|i| {
                if mask_only {
                    self.layers[*i].locked
                        || self.ancestor_locked(*i)
                        || self.layers[*i].settings.lock_position
                        || self.ancestor_move_locked(*i)
                } else {
                    !self.position_editable(*i)
                }
            }) {
                self.message = tr("图层已锁定移动或不可编辑。").into();
                return;
            }
            self.finish_stroke();
            let before = self.snapshot();
            self.before = Some(before.clone());
            let start = ui
                .input(|i| i.pointer.press_origin())
                .map(|p| {
                    let p = (p - origin) / scale;
                    Pos2::new(p.x.floor(), p.y.floor())
                })
                .unwrap_or(point);
            let alignment = (!mask_only && !infinite)
                .then(|| self.move_alignment(&members, layout, true))
                .flatten();
            self.layer_drag = Some(Drag {
                start,
                before,
                members,
                mask_only,
                last_delta: None,
                alignment,
                move_stamps:Default::default(),
            });
        }
        if let Some(mut drag) = self.layer_drag.take() {
            let mut delta = point - drag.start;
            if let Some(alignment) = &mut drag.alignment {
                delta = alignment.snap(delta, scale);
            }
            let key = (delta.x as i32, delta.y as i32);
            if drag.last_delta == Some(key) {
                if response.drag_stopped_by(egui::PointerButton::Primary) {
                    self.finish_geometry_move(ui,&drag.members,drag.mask_only);
                } else {
                    self.layer_drag = Some(drag);
                }
                return;
            }
            drag.last_delta = Some(key);
            self.apply_layer_translation_cached(
                &drag.before,
                &drag.members,
                delta,
                layout,
                infinite,
                drag.mask_only,
                &mut drag.move_stamps,
            );
            if response.drag_stopped_by(egui::PointerButton::Primary) {
                self.finish_geometry_move(ui,&drag.members,drag.mask_only);
            } else {
                self.layer_drag = Some(drag);
            }
        }
    }
    fn finish_geometry_move(&mut self,ui:&egui::Ui,members:&[usize],mask_only:bool) {
        let geometry_members:Vec<_>=members.iter().copied().filter(|&index|(self.layers[index].settings.text.is_some()||self.layers[index].settings.vector.is_some())&&self.layers[index].settings.mask.is_none()).collect();
        if !self.plain_image&&!mask_only&&!geometry_members.is_empty() {
            self.pending_geometry_move=Some((std::time::Instant::now()+std::time::Duration::from_millis(100),geometry_members));
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        } else {self.finish_stroke();}
    }
    pub(super) fn settle_pending_geometry_move(&mut self){
        let Some((_,members))=self.pending_geometry_move.take() else{return;};
        for index in members {
            if let Some(text)=self.layers.get(index).and_then(|layer|layer.settings.text.clone()) {
                if let Some(fonts)=&self.font_samples.catalog&&let Ok(tiles)=self.render_text_tiles(&text,fonts){self.layers[index].tiles=tiles;}
            } else if let Some(vector)=self.layers.get(index).and_then(|layer|layer.settings.vector.clone()) {
                if let Some(tiles)=self.render_vector_tiles(&vector,self.layers[index].settings.vector_origin){self.layers[index].tiles=tiles;}
            }
        }
        self.tiles=self.layers[self.active_layer].tiles.clone();self.pixels=self.tiles[self.selected].clone();
        self.invalidate_textures();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::vector::{Vector,Geometry};
    fn same_visible_pixels(actual:&[RgbaImage],expected:&[RgbaImage]){
        assert_eq!(actual.len(),expected.len());
        for (actual,expected) in actual.iter().zip(expected) {
            assert_eq!(actual.dimensions(),expected.dimensions());
            for (a,b) in actual.pixels().zip(expected.pixels()) {
                assert_eq!(a[3],b[3]);
                if a[3]!=0{assert_eq!(a,b);}
            }
        }
    }
    #[test]
    fn cached_shape_moves_match_image_rectangular_and_diamond_tile_rendering(){
        for (plain,diamond) in [(true,false),(false,false),(false,true)] {
            let mut editor=Editor::default();editor.reset_document(RgbaImage::new(32,32));
            editor.plain_image=plain;editor.diamond=diamond;editor.wrap=true;
            if !plain{editor.multiple=true;editor.columns=2;editor.rows=2;editor.independent_slots().unwrap();}
            let index=editor.active_layer;
            let shape=Vector{geometry:Geometry::Rectangle{min:[4.,5.],max:[20.,19.],radii:[2.;4],angle:0.},fill:Some([20,180,70]),inverted:false};
            let origin=editor.vector_origin(None);
            editor.layers[index].settings.vector_origin=origin;
            editor.update_vector(index,shape,false);
            let before=editor.snapshot();let mut cache=std::collections::HashMap::new();
            let mut pointer=None;
            for delta in [egui::vec2(3.,2.),egui::vec2(-20.,-18.),egui::vec2(48.,32.),Vec2::ZERO] {
                editor.apply_layer_translation_cached(&before,&[index],delta,!plain,false,false,&mut cache);
                let current=cache[&index].0.as_raw().as_ptr();
                if let Some(pointer)=pointer{assert_eq!(current,pointer);}else{pointer=Some(current);}
                let moved=editor.layers[index].settings.vector.as_ref().unwrap();
                let expected=editor.render_vector_tiles(moved,origin).unwrap();
                same_visible_pixels(&editor.layers[index].tiles,&expected);
            }
        }
    }
    #[test]
    fn cached_text_move_matches_fresh_raster_and_restores_off_canvas_content(){
        let mut editor=Editor::default();editor.plain_image=true;editor.diamond=false;
        editor.reset_document(RgbaImage::new(128,64));
        let index=editor.active_layer;
        let fonts=std::sync::Arc::new(text_layer::font_samples::Catalog::read());
        let mut text=text_layer::Text::new(64,[20,200,80,255]);text.content="Move".into();text.repeat=false;
        editor.font_samples.catalog=Some(fonts.clone());
        editor.layers[index].settings.text=Some(text.clone());
        editor.layers[index].tiles=vec![text.raster(128,64,&fonts).unwrap()];
        editor.tiles=editor.layers[index].tiles.clone();editor.pixels=editor.tiles[0].clone();
        let before=editor.snapshot();let mut cache=std::collections::HashMap::new();
        editor.apply_layer_translation_cached(&before,&[index],egui::vec2(200.,0.),false,false,false,&mut cache);
        assert!(editor.pixels.pixels().all(|pixel|pixel[3]==0));
        let pointer=cache[&index].0.as_raw().as_ptr();
        for delta in [egui::vec2(3.,5.),egui::vec2(-4.,2.),egui::Vec2::ZERO]{
            editor.apply_layer_translation_cached(&before,&[index],delta,false,false,false,&mut cache);
            assert_eq!(cache.len(),1);assert_eq!(cache[&index].0.as_raw().as_ptr(),pointer,"Dragging reuses the same glyph bitmap");
            same_visible_pixels(&[editor.pixels.clone()],&[editor.layers[index].settings.text.as_ref().unwrap().raster(128,64,&fonts).unwrap()]);
        }
        let cached=cache[&index].0.clone();
        let next_before=editor.snapshot();let mut next_cache=std::collections::HashMap::new();
        editor.apply_layer_translation_cached(&next_before,&[index],egui::vec2(2.,1.),false,false,false,&mut next_cache);
        assert!(Arc::ptr_eq(&cached,&next_cache[&index].0),"A second drag reuses unchanged content");
        editor.layers[index].settings.text.as_mut().unwrap().content.push('!');
        let changed=editor.snapshot();let mut changed_cache=std::collections::HashMap::new();
        editor.apply_layer_translation_cached(&changed,&[index],Vec2::ZERO,false,false,false,&mut changed_cache);
        assert!(!Arc::ptr_eq(&cached,&changed_cache[&index].0),"Changed text rebuilds its content cache");
        editor.pending_geometry_move=Some((std::time::Instant::now()+std::time::Duration::from_millis(100),vec![index]));
        editor.before=Some(before);editor.finish_stroke();
        assert!(editor.pending_geometry_move.is_none(),"Explicit operations flush pending text before committing history");
    }
    #[test]
    fn unlinked_mask_and_content_move_independently() {
        let mut e = Editor::default();
        e.diamond = false;
        e.reset_document(RgbaImage::new(8, 4));
        let i = e.active_layer;
        e.write_pixel(0, 1, 1, Rgba([200, 100, 50, 255]));
        e.sync_layer();
        let mut mask = vec![255; 32];
        mask[9] = 0;
        e.layers[i].settings.mask = Some(vec![mask]);
        e.layers[i].settings.mask_linked = false;
        let before = e.snapshot();
        e.apply_layer_translation_target(&before, &[i], egui::vec2(2., 0.), false, true, true);
        assert_eq!(e.layers[i].tiles[0], before.layers[i].tiles[0]);
        assert_eq!(e.layers[i].settings.mask.as_ref().unwrap()[0][11], 0);
        assert_eq!(e.layers[i].settings.mask.as_ref().unwrap()[0][9], 255);
        e.apply_layer_translation_target(&before, &[i], egui::vec2(2., 0.), false, true, false);
        assert_eq!(e.layers[i].settings.mask, before.layers[i].settings.mask);
        assert_eq!(e.layers[i].tiles[0].get_pixel(3, 1)[3], 255);
        assert_eq!(e.layers[i].tiles[0].get_pixel(1, 1)[3], 0);
    }
    #[test]
    fn layer_move_wraps_across_cells_and_moves_linked_mask() {
        let mut e = Editor::default();
        e.diamond = false;
        e.reset_document(RgbaImage::new(8, 4));
        e.multiple = true;
        e.columns = 2;
        e.rows = 2;
        e.independent_slots().unwrap();
        let index = e.active_layer;
        e.write_pixel(0, 7, 2, Rgba([200, 100, 50, 255]));
        let mut masks = vec![vec![255; 32]; 4];
        masks[0][23] = 0;
        e.layers[index].settings.mask = Some(masks);
        let before = e.snapshot();
        e.apply_layer_translation(&before, &[index], egui::vec2(2., 0.), true, true);
        let to = e.tile_at(1, 0);
        assert_eq!(e.tiles[to].get_pixel(1, 2).0, [200, 100, 50, 255]);
        assert_eq!(e.tiles[0].get_pixel(7, 2)[3], 0);
        assert_eq!(e.layers[index].settings.mask.as_ref().unwrap()[to][17], 0);
        assert!(
            e.layers[0]
                .tiles
                .iter()
                .all(|t| t.pixels().all(|p| p[3] == 0))
        );
    }

    #[test]
    fn diamond_tile_2x2_linked_text_mask_follows_the_text() {
        let mut editor = Editor::default();
        editor.set_single_tile(RgbaImage::new(32, 16));
        editor.multiple = true;
        editor.columns = 2;
        editor.rows = 2;
        editor.wrap = true;
        editor.independent_slots().unwrap();
        let index = editor.active_layer;
        let first = editor.tile_at(0, 0);
        let next = editor.tile_at(1, 0);
        let mut text = text_layer::Text::new(16, [255; 4]);
        text.content = "A".into();
        text.tile_origin = Some([-16, -8]);
        editor.font_samples.catalog = Some(std::sync::Arc::new(
            text_layer::font_samples::Catalog::read(),
        ));
        editor.layers[index].settings.text = Some(text);
        let mut masks = vec![vec![255; 512]; editor.tiles.len()];
        masks[first][8 * 32 + 16] = 0;
        editor.layers[index].settings.mask = Some(masks.clone());
        let before = editor.snapshot();
        let delta = egui::vec2(-16., -8.);
        editor.apply_layer_translation(&before, &[index], delta, true, false);
        let moved = editor.layers[index].settings.mask.as_ref().unwrap();
        assert_eq!(moved[next][8 * 32 + 16], 0);
        assert_eq!(moved[first][8 * 32 + 16], 255);
        assert_eq!(
            editor.layers[index]
                .settings
                .text
                .as_ref()
                .unwrap()
                .tile_origin,
            Some([-32, -16])
        );
        editor.layers[index].settings.mask_linked = false;
        editor.layers[index].settings.mask = Some(masks.clone());
        let before = editor.snapshot();
        editor.apply_layer_translation(&before, &[index], -delta, true, false);
        assert_eq!(editor.layers[index].settings.mask, Some(masks));
    }
}
