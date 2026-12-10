//! `hoso seals`: đo việc tìm con dấu trên Tài liệu thật. Chỉ in số liệu (cỡ, vị
//! trí); ảnh xem trước (mọi trang, để đếm cả con dấu bị sót) chỉ ghi khi được
//! yêu cầu, để người dùng tự mở trên máy.

use std::path::{Path, PathBuf};

use anyhow::Context;
use engine::{Engine, RedactionRegion, SEAL_DPI};
use image::{Rgb, RgbImage};

use crate::{documents, file_name, load};

pub fn run(engine: &Engine, paths: &[PathBuf], preview: Option<&Path>) -> anyhow::Result<()> {
    if let Some(dir) = preview {
        std::fs::create_dir_all(dir).with_context(|| format!("tạo thư mục {}", dir.display()))?;
    }
    for path in documents(paths)? {
        let document = load(engine, &path)?;
        let seals = engine.find_seals_in(&document)?;
        println!("{}: {} con dấu", file_name(&path), seals.len());
        for s in &seals {
            let cm = |pt: f32| pt / 72.0 * 2.54;
            let r = &s.rect;
            println!(
                "  tr {}: {:.1} × {:.1} cm tại ({:.1}, {:.1}) cm",
                s.page + 1,
                cm(r.width),
                cm(r.height),
                cm(r.x),
                cm(r.y)
            );
        }
        if let Some(dir) = preview {
            let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            for page in 0..document.pages().len() {
                let mut img = engine.render_page(&document, page, SEAL_DPI)?;
                for s in seals.iter().filter(|s| s.page == page) {
                    outline(&mut img, s);
                }
                let out = dir.join(format!("{stem}-tr{}.jpg", page + 1));
                img.save(&out).with_context(|| format!("ghi {}", out.display()))?;
            }
        }
    }
    Ok(())
}

/// Khung xanh lá dày 3 điểm ảnh quanh Vùng che `s` (ảnh dựng ở `SEAL_DPI`).
fn outline(img: &mut RgbImage, s: &RedactionRegion) {
    let r = s.rect.scaled(SEAL_DPI / 72.0);
    let (w, h) = (img.width() as i64, img.height() as i64);
    let (x0, y0, x1, y1) = (r.x as i64, r.y as i64, r.right() as i64, r.bottom() as i64);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let border = x - x0 < 3 || x1 - x < 3 || y - y0 < 3 || y1 - y < 3;
            if border && x >= 0 && y >= 0 && x < w && y < h {
                img.put_pixel(x as u32, y as u32, Rgb([0, 170, 60]));
            }
        }
    }
}
