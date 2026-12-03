use super::*;
use crate::asset_viewer::sequence_tpsheet;

#[test]
#[ignore = "Set UYAV_ATLAS2_PROJECT to the ten-sprite atlas2.uyatlas fixture"]
fn sloped_sprite_corners_in_saved_atlas() {
    let project = PathBuf::from(std::env::var_os("UYAV_ATLAS2_PROJECT").unwrap());
    let doc: serde_json::Value = serde_json::from_slice(&std::fs::read(&project).unwrap()).unwrap();
    let paths: Vec<_> = doc["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|source| {
            project
                .parent()
                .unwrap()
                .join(source["path"].as_str().unwrap())
        })
        .collect();
    let mut options: Options = serde_json::from_value(doc["packing"].clone()).unwrap();
    options.max_height = 512;
    options.max_vertices = 12;
    options.allow_concave = true;
    let (sheet, sprites) = render(&paths, options, &BTreeMap::new()).unwrap();
    let metadata = sequence_tpsheet::encode(
        Path::new("atlas_test2.png"),
        sheet.dimensions(),
        &paths,
        &sprites,
        options.alpha_handling(),
    )
    .unwrap();
    println!("{metadata}");
    for (path, sprite) in paths.iter().zip(&sprites) {
        let name = path.file_stem().unwrap().to_str().unwrap();
        let image = decode(path).unwrap();
        let [ox, oy, ..] = sprite.rect;
        for (x, y, pixel) in image.enumerate_pixels() {
            let inside = polygon::contains(&sprite.vertices, [x as f32 + 0.5, y as f32 + 0.5]);
            let alpha = if inside {
                sheet[(ox + x, oy + y)][3]
            } else {
                0
            };
            assert_eq!(alpha, pixel[3], "{name} ({x}, {y})");
        }
        let corners: &[[u32; 4]] = match name {
            "t3" => &[[2, 15, 5, 21], [83, 203, 87, 208]],
            "t5" => &[[0, 413, 2, 427], [57, 420, 60, 425]],
            "t6" => &[[157, 0, 160, 4]],
            "t9" => &[[106, 0, 112, 2]],
            _ => continue,
        };
        for (x, y, _) in image.enumerate_pixels().filter(|(_, _, p)| p[3] != 0) {
            for [dx, dy] in [[0, 0], [1, 0], [0, 1], [1, 1]] {
                assert!(
                    polygon::contains(&sprite.vertices, [(x + dx) as f32, (y + dy) as f32]),
                    "{name}"
                );
            }
        }
        for &[left, top, right, bottom] in corners {
            let count = sprite
                .vertices
                .iter()
                .filter(|&&[x, y]| (left..=right).contains(&x) && (top..=bottom).contains(&y))
                .count();
            assert_eq!(count, 1, "{name}: {:?}", sprite.vertices);
        }
        assert!(sprite.vertices.len() <= 8, "{name}: {:?}", sprite.vertices);
    }

    let t10 = project.parent().unwrap().join("t10.png");
    let index = paths.iter().position(|p| p == &t10).unwrap();
    for (global, local) in [(8, None), (8, Some(12)), (16, None)] {
        options.max_vertices = global;
        let limits = local.into_iter().map(|n| (t10.clone(), n)).collect();
        let (page, meshes) = render(&paths, options, &limits).unwrap();
        assert!(page.width() <= 1024 && page.height() <= 512);
        assert!(
            paths
                .iter()
                .zip(&meshes)
                .all(|(p, mesh)| mesh.vertices.len() <= *limits.get(p).unwrap_or(&global))
        );
        let outline = &meshes[index].vertices;
        assert!(!polygon::contains(outline, [200., 400.]));
        if local.is_some() || global >= 12 {
            assert!(!polygon::contains(outline, [181., 25.]));
        }
    }
}

#[test]
fn native_slopes_keep_both_notches_with_sixteen_vertices() {
    let source = [
        [7, 14],
        [40, 6],
        [71, 31],
        [109, 9],
        [142, 3],
        [150, 116],
        [116, 116],
        [98, 86],
        [59, 86],
        [25, 119],
        [2, 119],
    ];
    let img = RgbaImage::from_fn(152, 121, |x, y| {
        image::Rgba([
            100,
            150,
            200,
            u8::from(polygon::contains(&source, [x as f32 + 0.5, y as f32 + 0.5])),
        ])
    });
    let crop = Rect {
        x: 0,
        y: 0,
        w: img.width(),
        h: img.height(),
    };
    let convex = polygon::outline(&img, crop, 16, false);
    let fitted = polygon::outline(&img, crop, 16, true);
    assert!(fitted.len() <= 16);
    for point in [[71.0, 22.0], [78.0, 99.0]] {
        assert!(polygon::contains(&convex, point));
        assert!(!polygon::contains(&fitted, point));
    }
    let mut rim = vec![false; (crop.w * crop.h) as usize];
    for (x, y, _) in img.enumerate_pixels().filter(|(_, _, p)| p[3] != 0) {
        // Include the bilinear filter footprint around every nonzero source texel.
        for px in [x as f32 - 0.5, x as f32 + 1.5] {
            for py in [y as f32 - 0.5, y as f32 + 1.5] {
                assert!(polygon::contains(&fitted, [px, py]));
            }
        }
        for row in y.saturating_sub(1)..=(y + 1).min(crop.h - 1) {
            for col in x.saturating_sub(1)..=(x + 1).min(crop.w - 1) {
                rim[(row * crop.w + col) as usize] = true;
            }
        }
    }
    let padded_area = rim.into_iter().filter(|&p| p).count() as u64;
    assert!(polygon::Profile::from_outline(&fitted, crop.w).area() * 100 < padded_area * 108);
    assert_eq!(
        polygon::triangulate(&fitted).unwrap().len(),
        fitted.len() - 2
    );
}

#[test]
fn crowded_page_uses_the_l_corner_and_fits_every_sprite() {
    // Taking the highest slot at every step fragments this page in both size orders.
    let sizes = [(12, 12), (7, 9), (8, 2), (2, 6), (7, 8), (8, 5)];
    let rings: Vec<_> = sizes
        .iter()
        .enumerate()
        .map(|(i, &(w, h))| {
            if i == 0 {
                vec![[0, 0], [2, 0], [2, 10], [12, 10], [12, 12], [0, 12]]
            } else {
                vec![[0, 0], [w, 0], [w, h], [0, h]]
            }
        })
        .collect();
    let profiles: Vec<_> = rings
        .iter()
        .zip(sizes)
        .map(|(ring, (w, _))| polygon::Profile::from_outline(ring, w))
        .collect();
    let opts = Options {
        algorithm: Algorithm::Polygon,
        allow_concave: true,
        min_width: 24,
        max_width: 24,
        min_height: 12,
        max_height: 12,
        spacing: 0,
        edge_padding: 0,
        ..Default::default()
    };
    let (page, placements) = layout(&sizes, &profiles, opts).unwrap();
    assert_eq!(page, (24, 12));
    let mut occupied = [[false; 24]; 12];
    for ((ring, &(w, h)), (x, y)) in rings.iter().zip(&sizes).zip(placements) {
        assert!(x + w <= page.0 && y + h <= page.1);
        for dy in 0..h {
            for dx in 0..w {
                if polygon::contains(ring, [dx as f32 + 0.5, dy as f32 + 0.5]) {
                    let slot = &mut occupied[(y + dy) as usize][(x + dx) as usize];
                    assert!(!*slot);
                    *slot = true;
                }
            }
        }
    }
}

#[test]
fn concave_sprites_nest_with_clearance_and_export_only_their_own_pixels() {
    let dir = std::env::temp_dir().join(format!("uyv-concave-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files = [dir.join("frame.png"), dir.join("inset.png")];
    let opts = Options {
        algorithm: Algorithm::Polygon,
        allow_concave: true,
        max_width: 34,
        max_height: 34,
        edge_padding: 1,
        spacing: 2,
        multiple_of_four: false,
        ..Default::default()
    };
    for door in [false, true] {
        let side = if door { 14 } else { 20 };
        let inset = RgbaImage::from_pixel(side, side, image::Rgba([10, 240, 80, 255]));
        inset.save(&files[1]).unwrap();
        let mut frame = RgbaImage::from_fn(32, 32, |x, y| {
            let visible = x < 5 || y < 5 || (door && x >= 27);
            let alpha = if !visible {
                0
            } else if y == 0 {
                1
            } else {
                255
            };
            image::Rgba([255, 10, 20, alpha])
        });
        for _ in 0..4 {
            frame.save(&files[0]).unwrap();
            let budget = if door { 8 } else { 6 };
            let limits = BTreeMap::from([(files[0].clone(), budget)]);
            let (sheet, sprites) = render(&files, opts, &limits).unwrap();
            assert_eq!(sheet.dimensions(), (34, 34));
            assert_eq!(sprites[0].vertices.len(), budget);
            let [fx, fy, ..] = sprites[0].rect;
            let [sx, sy, ..] = sprites[1].rect;
            let (ix, iy) = (sx - fx, sy - fy);
            assert!(ix + side <= 32 && iy + side <= 32);
            let gap = opts.spacing + 2 * opts.edge_padding;
            for (x, y, _) in frame.enumerate_pixels().filter(|(_, _, p)| p[3] > 0) {
                assert!(
                    x + gap < ix || ix + side + gap <= x || y + gap < iy || iy + side + gap <= y
                );
            }
            let data = sequence_tpsheet::encode(
                Path::new("atlas.png"),
                sheet.dimensions(),
                &files,
                &sprites,
                AlphaHandling::Keep,
            )
            .unwrap();
            let line = data
                .lines()
                .find(|line| line.starts_with("frame;"))
                .unwrap();
            let fields: Vec<u32> = line
                .split(';')
                .skip(11)
                .map(|v| v.parse().unwrap())
                .collect();
            let n = fields[0] as usize;
            let points: Vec<_> = fields[1..1 + 2 * n]
                .chunks_exact(2)
                .map(|v| [v[0], 32 - v[1]])
                .collect();
            let triangles = &fields[2 + 2 * n..];
            assert_eq!(fields[1 + 2 * n] as usize, n - 2);
            assert_eq!(triangles.len(), (n - 2) * 3);
            for (x, y, pixel) in frame.enumerate_pixels() {
                let point = [x as f32 + 0.5, y as f32 + 0.5];
                let rendered = triangles.chunks_exact(3).any(|ids| {
                    let triangle = [
                        points[ids[0] as usize],
                        points[ids[1] as usize],
                        points[ids[2] as usize],
                    ];
                    polygon::contains(&triangle, point)
                });
                assert_eq!(rendered, pixel[3] != 0);
                assert_eq!(polygon::contains(&sprites[0].vertices, point), rendered);
                if rendered {
                    assert_eq!(sheet[(fx + x, fy + y)], *pixel);
                }
            }
            for (x, y, pixel) in inset.enumerate_pixels() {
                assert_eq!(sheet[(sx + x, sy + y)], *pixel);
            }
            if door {
                assert!(render(&files, Options { spacing: 3, ..opts }, &limits).is_err());
            }
            frame = image::imageops::rotate90(&frame);
        }
    }
    for file in files {
        std::fs::remove_file(file).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
}
