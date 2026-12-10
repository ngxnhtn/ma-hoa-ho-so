//! Con dấu đỏ trên ảnh trang, để đặt Vùng che Con dấu, chữ ký: vệt đỏ có hình
//! con dấu (tròn hay bầu dục, kể cả dấu nhỏ ở góc trang và dấu treo; dấu chữ
//! nhật có khung như dấu "Đến"; chữ nhật cỡ dấu tên, dấu chức danh; các mẩu dấu
//! giáp lai dọc lề trái, phải). Chữ đỏ khác (tiêu đề, gạch chân, chữ viết tay)
//! bỏ qua. Chỉ dùng được trên bản scan màu.

use image::RgbImage;

use crate::Rect;

/// Cỡ con dấu tròn, bầu dục (cm, theo mỗi chiều): từ dấu nhỏ ở góc trang (khoảng
/// 1,5–2 cm) tới con dấu cơ quan (3,5–4,5 cm).
const ROUND_CM: (f32, f32) = (1.3, 5.2);
/// Bầu dục dẹt nhất còn là con dấu (chiều dài / chiều ngắn).
const MAX_OVAL: f32 = 1.45;
/// Tỉ lệ các hướng quanh tâm có nét đỏ ở vành (con dấu có vòng chạy quanh;
/// chữ ký đè lên làm đứt một phần vòng, đo được tới khoảng một nửa).
const MIN_RING: f32 = 0.4;
/// Dấu chữ nhật có khung ("Đến", "Sao y"): cỡ (cm) và tỉ lệ khung có nét đỏ.
const FRAMED_WIDTH_CM: (f32, f32) = (3.0, 8.0);
const FRAMED_HEIGHT_CM: (f32, f32) = (1.5, 4.0);
const MIN_FRAME: f32 = 0.6;
/// Dấu tên, dấu chức danh: chữ nhật nằm ngang (cm).
const STAMP_WIDTH_CM: (f32, f32) = (3.0, 7.0);
const STAMP_HEIGHT_CM: (f32, f32) = (0.5, 1.5);
const STAMP_MIN_ASPECT: f32 = 2.5;
/// Nửa con dấu chạm mép trái hay phải của ảnh (dấu giáp lai): cỡ dấu (chiều cao)
/// và phần còn thấy theo chiều ngang (cm, và tối đa bao nhiêu phần chiều cao).
const SIDE_SEAL_CM: (f32, f32) = (2.8, 5.2);
const SIDE_MIN_CM: f32 = 0.5;
const SIDE_MAX_SHARE: f32 = 0.7;
/// Dấu giáp lai còn từng mẩu hẹp: mọi vệt đỏ nằm trọn trong dải sát mép trái hay
/// phải rộng `STRIP_CM`, cách nhau theo chiều dọc dưới `STRIP_GAP_CM`, gom thành
/// một Vùng che cao tối đa `STRIP_MAX_CM` (cỡ một con dấu). Nhóm nhỏ hơn
/// `STRIP_MIN_CM` (mọi chiều) là vết bẩn.
const STRIP_CM: f32 = 2.0;
const STRIP_GAP_CM: f32 = 3.0;
const STRIP_MAX_CM: f32 = 5.5;
const STRIP_MIN_CM: f32 = 0.5;
/// Khoảng hở giữa các nét được gom vào một vệt (cm): chữ trong dấu, vòng trong, vòng ngoài.
const GAP_CM: f32 = 0.15;
/// Phần nới thêm quanh vệt đỏ, theo cỡ vệt, để che cả mép dấu và phần chữ ký sát bên.
const PADDING: f32 = 0.1;

/// Các Vùng che (điểm, theo trang) đặt lên con dấu đỏ trên ảnh trang `img`
/// dựng ở `dpi`, theo thứ tự trên xuống; mỗi dấu một Vùng che.
pub fn find_seals(img: &RgbImage, dpi: f32) -> Vec<Rect> {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let red: Vec<bool> = img.pixels().map(|p| is_red(p.0)).collect();
    let px_per_cm = dpi / 2.54;
    let gap = ((GAP_CM * px_per_cm).round() as usize).max(1);
    let blobs = blobs(&red, &grow(&red, w, h, gap), w, h);
    let cm = |b: &Blob| (b.width() as f32 / px_per_cm, b.height() as f32 / px_per_cm);
    let within = |v: f32, (lo, hi): (f32, f32)| (lo..=hi).contains(&v);

    let mut found: Vec<Blob> = Vec::new();
    for b in &blobs {
        let (bw, bh) = cm(b);
        let round = within(bw, ROUND_CM)
            && within(bh, ROUND_CM)
            && bw.max(bh) / bw.min(bh) <= MAX_OVAL
            && ring_share(&red, w, h, b) >= MIN_RING;
        let framed = within(bw, FRAMED_WIDTH_CM)
            && within(bh, FRAMED_HEIGHT_CM)
            && frame_share(&red, w, h, b) >= MIN_FRAME;
        let stamp = within(bw, STAMP_WIDTH_CM) && within(bh, STAMP_HEIGHT_CM) && bw / bh >= STAMP_MIN_ASPECT;
        let side = b.touches_side(w)
            && within(bh, SIDE_SEAL_CM)
            && bw >= SIDE_MIN_CM
            && bw <= SIDE_MAX_SHARE * bh;
        if round || framed || stamp || side {
            found.push(b.clone());
        }
    }
    found.extend(strip_groups(&blobs, w, px_per_cm));

    let mut regions: Vec<Rect> = found
        .iter()
        .map(|b| {
            let (dx, dy) = (b.width() as f32 * PADDING, b.height() as f32 * PADDING);
            let x0 = (b.x0 as f32 - dx).max(0.0);
            let y0 = (b.y0 as f32 - dy).max(0.0);
            let x1 = (b.x1 as f32 + 1.0 + dx).min(w as f32);
            let y1 = (b.y1 as f32 + 1.0 + dy).min(h as f32);
            Rect { x: x0, y: y0, width: x1 - x0, height: y1 - y0 }.scaled(72.0 / dpi)
        })
        .collect();
    drop_contained(&mut regions);
    regions.sort_by(|a, b| (a.y, a.x).partial_cmp(&(b.y, b.x)).expect("toạ độ là số"));
    regions
}

/// Bỏ Vùng che nằm phần lớn trong một Vùng che lớn hơn (cùng một dấu được nhận
/// hai lần: một mẩu giáp lai và cả nhóm mẩu). Hai dấu sát nhau (con dấu và dấu
/// tên) chỉ chạm lề thì vẫn là hai Vùng che.
fn drop_contained(regions: &mut Vec<Rect>) {
    let area = |r: &Rect| r.width * r.height;
    let mut i = 0;
    while i < regions.len() {
        let inside = (0..regions.len())
            .any(|j| j != i && area(&regions[j]) >= area(&regions[i]) && regions[i].share_covered_by(&regions[j]) >= 0.5);
        if inside { regions.remove(i); } else { i += 1 }
    }
}

/// Các mẩu đỏ nằm trọn trong dải sát mép trái hay phải (dấu giáp lai), gom theo
/// chiều dọc: mỗi nhóm là một vệt bao các mẩu của nó, cao tối đa cỡ một con dấu.
fn strip_groups(blobs: &[Blob], w: usize, px_per_cm: f32) -> Vec<Blob> {
    let px = |cm: f32| (cm * px_per_cm) as usize;
    let (strip, max_gap, max_height, min) = (px(STRIP_CM), px(STRIP_GAP_CM), px(STRIP_MAX_CM), px(STRIP_MIN_CM));
    let mut out = Vec::new();
    for left in [true, false] {
        let mut pieces: Vec<&Blob> = blobs.iter().filter(|b| if left { b.x1 < strip } else { b.x0 + strip >= w }).collect();
        pieces.sort_by_key(|b| b.y0);
        let mut group: Option<Blob> = None;
        for b in pieces {
            group = match group {
                Some(g) if b.y0 <= g.y1 + max_gap && b.y1 <= g.y0 + max_height => Some(g.union(b)),
                Some(g) => {
                    out.push(g);
                    Some(b.clone())
                }
                None => Some(b.clone()),
            };
        }
        out.extend(group);
    }
    out.retain(|g| g.width().max(g.height()) >= min);
    out
}

/// Điểm ảnh đỏ: kênh đỏ trội và đủ sáng, đủ đậm màu, sắc gần đỏ (lệch tới 35°,
/// nhận cả đỏ hồng của dấu phai). Mực đen, xanh, xám và nền giấy thì không.
fn is_red([r, g, b]: [u8; 3]) -> bool {
    let (r, g, b) = (i32::from(r), i32::from(g), i32::from(b));
    let delta = r - g.min(b);
    r >= g && r >= b && r >= 90 && delta * 100 >= 35 * r && (g - b).abs() * 60 <= 35 * delta
}

/// Mặt nạ `mask` nới thêm `by` điểm ảnh mỗi phía (lấy max theo hàng rồi theo cột).
fn grow(mask: &[bool], w: usize, h: usize, by: usize) -> Vec<bool> {
    let along = |get: &dyn Fn(usize) -> bool, len: usize| -> Vec<bool> {
        // Số điểm đỏ trong cửa sổ trượt rộng 2·by + 1.
        let mut out = vec![false; len];
        let mut count = 0usize;
        for i in 0..len + by {
            if i < len && get(i) {
                count += 1;
            }
            if i >= 2 * by + 1 && get(i - 2 * by - 1) {
                count -= 1;
            }
            if i >= by && i - by < len {
                out[i - by] = count > 0;
            }
        }
        out
    };
    let mut rows = vec![false; w * h];
    for y in 0..h {
        let row = along(&|x| mask[y * w + x], w);
        rows[y * w..(y + 1) * w].copy_from_slice(&row);
    }
    let mut out = vec![false; w * h];
    for x in 0..w {
        let col = along(&|y| rows[y * w + x], h);
        for (y, v) in col.into_iter().enumerate() {
            out[y * w + x] = v;
        }
    }
    out
}

/// Một vệt đỏ: khung bao các điểm đỏ thật (chưa nới) của một vùng liền trên mặt
/// nạ đã nới; toạ độ điểm ảnh, gồm cả hai đầu.
#[derive(Clone)]
struct Blob {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

impl Blob {
    fn width(&self) -> usize {
        self.x1 - self.x0 + 1
    }

    fn height(&self) -> usize {
        self.y1 - self.y0 + 1
    }

    /// Chạm mép trái hay phải của ảnh rộng `w`.
    fn touches_side(&self, w: usize) -> bool {
        const NEAR: usize = 2;
        self.x0 <= NEAR || self.x1 + NEAR >= w - 1
    }

    fn union(&self, other: &Blob) -> Blob {
        Blob { x0: self.x0.min(other.x0), y0: self.y0.min(other.y0), x1: self.x1.max(other.x1), y1: self.y1.max(other.y1) }
    }
}

/// Các vùng liền (8 hướng) của `grown`, mỗi vùng một khung bao các điểm `red` bên trong.
fn blobs(red: &[bool], grown: &[bool], w: usize, h: usize) -> Vec<Blob> {
    let mut seen = vec![false; w * h];
    let mut out = Vec::new();
    let mut stack = Vec::new();
    for start in 0..w * h {
        if !grown[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let mut b: Option<Blob> = None;
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            if red[i] {
                let b = b.get_or_insert(Blob { x0: x, y0: y, x1: x, y1: y });
                (b.x0, b.y0, b.x1, b.y1) = (b.x0.min(x), b.y0.min(y), b.x1.max(x), b.y1.max(y));
            }
            for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                let (nx, ny) = (x as isize + dx, y as isize + dy);
                if nx < 0 || ny < 0 || nx as usize >= w || ny as usize >= h {
                    continue;
                }
                let n = ny as usize * w + nx as usize;
                if grown[n] && !seen[n] {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
        out.extend(b);
    }
    out
}

/// Tỉ lệ các hướng quanh tâm khung của `b` mà vành ngoài (85–100% bán kính
/// khung) có điểm đỏ: gần 1 với con dấu, thấp với chữ, nét nguệch ngoạc.
fn ring_share(red: &[bool], w: usize, h: usize, b: &Blob) -> f32 {
    const DIRECTIONS: usize = 48;
    let (cx, cy) = ((b.x0 + b.x1) as f32 / 2.0, (b.y0 + b.y1) as f32 / 2.0);
    let (rx, ry) = (b.width() as f32 / 2.0, b.height() as f32 / 2.0);
    let red_at = |x: f32, y: f32| {
        let (x, y) = (x.round(), y.round());
        x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h && red[y as usize * w + x as usize]
    };
    let hits = (0..DIRECTIONS)
        .filter(|&k| {
            let a = k as f32 / DIRECTIONS as f32 * std::f32::consts::TAU;
            (85..=100).step_by(3).any(|pct| {
                let f = pct as f32 / 100.0;
                let (x, y) = (cx + rx * f * a.cos(), cy + ry * f * a.sin());
                [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().any(|(dx, dy)| red_at(x + dx, y + dy))
            })
        })
        .count();
    hits as f32 / DIRECTIONS as f32
}

/// Tỉ lệ các điểm dọc khung bao của `b` có nét đỏ sát mép (trong 12% bề ngắn,
/// tính vào trong): gần 1 với dấu có khung chữ nhật.
fn frame_share(red: &[bool], w: usize, h: usize, b: &Blob) -> f32 {
    const SAMPLES: usize = 64;
    let depth = ((b.width().min(b.height()) as f32 * 0.12) as usize).max(2);
    let red_at = |x: usize, y: usize| x < w && y < h && red[y * w + x];
    let (bw, bh) = (b.width(), b.height());
    let perimeter = 2 * (bw + bh);
    let hits = (0..SAMPLES)
        .filter(|&k| {
            let mut t = k * perimeter / SAMPLES;
            // Điểm trên khung và hướng vào trong.
            let (x, y, dx, dy): (usize, usize, isize, isize) = if t < bw {
                (b.x0 + t, b.y0, 0, 1)
            } else if { t -= bw; t < bh } {
                (b.x1, b.y0 + t, -1, 0)
            } else if { t -= bh; t < bw } {
                (b.x1 - t, b.y1, 0, -1)
            } else {
                (b.x0, b.y1 - (t - bw).min(bh - 1), 1, 0)
            };
            (0..depth).any(|d| {
                let (px, py) = (x as isize + dx * d as isize, y as isize + dy * d as isize);
                px >= 0 && py >= 0 && red_at(px as usize, py as usize)
            })
        })
        .count();
    hits as f32 / SAMPLES as f32
}
