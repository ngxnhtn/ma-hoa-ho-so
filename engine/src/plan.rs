//! Kế hoạch xuất Bản đã che: các Vùng che (có hoặc không có Nhãn) và lớp chữ
//! ẩn đã làm sạch.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::text::reading_index;
use crate::{DocumentText, LabeledEntity, MentionRef, RedactionColor, RedactionRegion, Word};

/// Một Vùng che trong Bản đã che, kèm Tên nhãn nếu có: của Thực thể sở hữu nó,
/// hoặc dấu hiệu Nhãn che Con dấu, chữ ký trên Vùng che vẽ tay (không in lên ảnh).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LabeledRegion {
    pub region: RedactionRegion,
    /// `None` với Vùng che vẽ tay chưa gắn Thực thể và không mang Con dấu, chữ ký.
    /// Vùng con dấu giữ `SEAL_LABEL` để [`is_seal`](Self::is_seal) nhận ra.
    pub label: Option<String>,
    /// Lần nhắc sở hữu Vùng che này.
    pub mention: Option<MentionRef>,
    /// Màu tô ô và màu chữ Tên nhãn (chữ chốt sẵn theo preset). Vùng che vẽ tay
    /// không gắn Thực thể: đen.
    #[serde(default)]
    pub color: RedactionColor,
}

impl LabeledRegion {
    /// Vùng che chưa gắn màu riêng (mặc định đen: vẽ tay, Giữ lại).
    pub fn new(region: RedactionRegion, label: Option<String>, mention: Option<MentionRef>) -> Self {
        Self { region, label, mention, color: RedactionColor::Black }
    }

    pub fn with_color(mut self, color: RedactionColor) -> Self {
        self.color = color;
        self
    }

    /// Vùng che mang Nhãn che Con dấu, chữ ký: tẩy mực đỏ trong vùng thành màu
    /// giấy thay vì tô đặc, không in Tên nhãn và không bỏ chữ OCR bên dưới. `label`
    /// vẫn là `SEAL_LABEL` để nhận ra loại Vùng che này (giữ nguyên dấu vân tay
    /// của hồ sơ đã xuất).
    pub fn is_seal(&self) -> bool {
        self.mention.is_none() && self.label.as_deref() == Some(crate::SEAL_LABEL)
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RedactionPlan {
    pub regions: Vec<LabeledRegion>,
    /// Lớp chữ ẩn (tìm kiếm, copy được). Đã thay giá trị bị che bằng Nhãn và bỏ
    /// mọi từ nằm dưới Vùng che tô đặc; Vùng che Con dấu, chữ ký giữ từ OCR bên
    /// dưới (lúc xuất lọc thêm từ trên mực đỏ của chính con dấu). `None`: Bản đã
    /// che không có lớp chữ.
    pub text: Option<DocumentText>,
}

impl RedactionPlan {
    /// Dấu vân tay của những gì Bản đã che chứa: Vùng che, Tên nhãn trên đó và lớp
    /// chữ (không tính Lần nhắc nào sở hữu Vùng che, hay thứ tự các Vùng che).
    /// Hai kế hoạch cùng dấu vân tay cho cùng Bản đã che (với cùng Mẫu xuất).
    /// Không đổi giữa các lần chạy, để lưu lúc xuất rồi so về sau ("Đã sửa sau
    /// lần xuất").
    pub fn fingerprint(&self) -> String {
        let mut regions: Vec<(&RedactionRegion, &Option<String>, RedactionColor)> =
            self.regions.iter().map(|r| (&r.region, &r.label, r.color)).collect();
        regions.sort_by(|(a, a_label, a_color), (b, b_label, b_color)| {
            let place = |r: &RedactionRegion| [r.rect.y, r.rect.x, r.rect.width, r.rect.height];
            let rects = place(a).iter().zip(place(b)).map(|(x, y)| x.total_cmp(&y)).find(|o| o.is_ne());
            a.page
                .cmp(&b.page)
                .then(rects.unwrap_or(std::cmp::Ordering::Equal))
                .then_with(|| a_label.cmp(b_label))
                .then_with(|| a_color.cmp(b_color))
        });
        fnv(&serde_json::to_vec(&(regions, &self.text)).expect("kế hoạch xuất ghi ra JSON được"))
    }

    /// Vân tay theo cách tính trước khi có Màu che (hồ sơ đã xuất từ bản cũ):
    /// chỉ để nhận ra lần xuất cũ, không dùng cho lần xuất mới.
    pub fn legacy_fingerprint(&self) -> String {
        let mut regions: Vec<(&RedactionRegion, &Option<String>)> =
            self.regions.iter().map(|r| (&r.region, &r.label)).collect();
        regions.sort_by(|(a, a_label), (b, b_label)| {
            let place = |r: &RedactionRegion| [r.rect.y, r.rect.x, r.rect.width, r.rect.height];
            let rects = place(a).iter().zip(place(b)).map(|(x, y)| x.total_cmp(&y)).find(|o| o.is_ne());
            a.page.cmp(&b.page).then(rects.unwrap_or(std::cmp::Ordering::Equal)).then_with(|| a_label.cmp(b_label))
        });
        fnv(&serde_json::to_vec(&(regions, &self.text)).expect("kế hoạch xuất ghi ra JSON được"))
    }

    /// Vân tay đã lưu lúc xuất có còn khớp kế hoạch hiện tại không (nhận cả vân
    /// tay kiểu cũ trước khi có Màu che, để hồ sơ cũ không bị báo "đã sửa" oan).
    pub fn matches_export(&self, stored: &str) -> bool {
        stored == self.fingerprint() || stored == self.legacy_fingerprint()
    }

    /// Chỉ gồm Vùng che vẽ tay, không có lớp chữ.
    pub fn from_regions(regions: &[RedactionRegion]) -> Self {
        Self {
            regions: regions.iter().map(|r| LabeledRegion::new(*r, None, None)).collect(),
            text: None,
        }
    }
}

/// Băm FNV-1a 64 bit.
fn fnv(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
    format!("{hash:016x}")
}

/// Lớp chữ của Bản đã che: chỉ giữ chữ còn nhìn thấy trên ảnh.
///
/// - Từ OCR có bất kỳ phần nào thuộc Lần nhắc: cả từ bị che trên ảnh, nên lớp
///   chữ chỉ còn Nhãn (một lần cho mỗi Lần nhắc, ở từ đầu tiên của nó). Phần
///   dính kèm như "12/03/" trong "12/03/1990," cũng bị bỏ.
/// - Từ khác nằm dưới bất kỳ Vùng che nào: bỏ. Riêng Vùng che Con dấu, chữ ký
///   không in Tên nhãn và để lại các từ OCR bên dưới; từ OCR nằm chủ yếu trên
///   mực đỏ của chính con dấu được lọc lúc xuất (xem `red_ink`).
///
/// `legacy_seals`: tính theo cách cũ cho Vùng che Con dấu, chữ ký (in Tên nhãn
/// và bỏ chữ dưới vùng) — chỉ dùng để nhận ra vân tay lần xuất cũ.
pub(crate) fn text_layer(
    text: &DocumentText,
    entities: &[LabeledEntity],
    regions: &[LabeledRegion],
    legacy_seals: bool,
) -> DocumentText {
    // Từ thuộc Lần nhắc → các Tên nhãn bắt đầu ở từ đó. Lần nhắc vẽ tay đặt
    // Tên nhãn ở từ OCR đầu tiên nằm dưới Vùng che của nó.
    let mut labels: HashMap<(usize, usize), Vec<&str>> = HashMap::new();
    for e in entities {
        for m in &e.mentions {
            let Some(label) = e.label.as_deref() else { continue };
            for (i, s) in m.spans.iter().enumerate() {
                let at = labels.entry((s.page, s.word)).or_default();
                if i == 0 {
                    at.push(label);
                }
            }
            if m.spans.is_empty()
                && let Some(r) = m.regions.first()
                && let Some(anchor) = first_word_under(text, r)
            {
                labels.entry((r.page, anchor)).or_default().push(label);
            }
        }
    }

    // Tên nhãn của Vùng che vẽ tay không có từ OCR nào bên dưới: (trang, chỉ
    // số từ đứng sau) → từ thêm vào.
    let mut added: HashMap<(usize, usize), Vec<Word>> = HashMap::new();
    for r in regions.iter().filter(|r| r.mention.is_none() && (legacy_seals || !r.is_seal())) {
        let (Some(label), Some(page)) = (&r.label, text.pages.get(r.region.page)) else { continue };
        match first_word_under(text, &r.region) {
            Some(anchor) => labels.entry((r.region.page, anchor)).or_default().push(label),
            None => {
                let at = reading_index(&page.words, &r.region.rect);
                let line = page.words.get(at).or(page.words.last()).map_or(0, |w| w.line);
                let word = Word { text: label.clone(), bbox: r.region.rect, confidence: 100.0, line };
                added.entry((r.region.page, at)).or_default().push(word);
            }
        }
    }

    let pages = text
        .pages
        .iter()
        .enumerate()
        .map(|(p, page)| {
            let mut words = Vec::with_capacity(page.words.len());
            for (i, w) in page.words.iter().enumerate() {
                words.extend(added.remove(&(p, i)).unwrap_or_default());
                match labels.get(&(p, i)) {
                    Some(here) if !here.is_empty() => words.push(Word { text: here.join(" "), ..w.clone() }),
                    Some(_) => {}
                    None => {
                        let hidden = regions.iter().any(|r| {
                            r.region.page == p
                                && (legacy_seals || !r.is_seal())
                                && w.is_under(&r.region.rect)
                        });
                        if !hidden {
                            words.push(w.clone());
                        }
                    }
                }
            }
            words.extend(added.remove(&(p, page.words.len())).unwrap_or_default());
            crate::PageText { words, ..page.clone() }
        })
        .collect();
    DocumentText { pages }
}

/// Chỉ số từ OCR đầu tiên nằm dưới Vùng che `r`.
fn first_word_under(text: &DocumentText, r: &RedactionRegion) -> Option<usize> {
    text.pages.get(r.page)?.words.iter().position(|w| w.is_under(&r.rect))
}
