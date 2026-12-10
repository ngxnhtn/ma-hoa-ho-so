//! Kế hoạch xuất Bản đã che: các Vùng che (có hoặc không có Nhãn) và lớp chữ
//! ẩn đã làm sạch.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::text::reading_index;
use crate::{DocumentText, LabeledEntity, MentionRef, RedactionRegion, Word};

/// Một Vùng che trong Bản đã che, kèm Tên nhãn nếu có: của Thực thể sở hữu nó,
/// hoặc của Nhãn che Con dấu, chữ ký trên Vùng che vẽ tay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LabeledRegion {
    pub region: RedactionRegion,
    /// `None` với Vùng che vẽ tay chưa gắn Thực thể và không mang Con dấu, chữ ký.
    pub label: Option<String>,
    /// Lần nhắc sở hữu Vùng che này.
    pub mention: Option<MentionRef>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RedactionPlan {
    pub regions: Vec<LabeledRegion>,
    /// Lớp chữ ẩn (tìm kiếm, copy được). Đã thay giá trị bị che bằng Nhãn và bỏ
    /// mọi từ nằm dưới Vùng che. `None`: Bản đã che không có lớp chữ.
    pub text: Option<DocumentText>,
}

impl RedactionPlan {
    /// Chỉ gồm Vùng che vẽ tay, không có lớp chữ.
    pub fn from_regions(regions: &[RedactionRegion]) -> Self {
        Self {
            regions: regions.iter().map(|r| LabeledRegion { region: *r, label: None, mention: None }).collect(),
            text: None,
        }
    }
}

/// Lớp chữ của Bản đã che: chỉ giữ chữ còn nhìn thấy trên ảnh.
///
/// - Từ OCR có bất kỳ phần nào thuộc Lần nhắc: cả từ bị che trên ảnh, nên lớp
///   chữ chỉ còn Nhãn (một lần cho mỗi Lần nhắc, ở từ đầu tiên của nó). Phần
///   dính kèm như "12/03/" trong "12/03/1990," cũng bị bỏ.
/// - Từ khác nằm dưới bất kỳ Vùng che nào: bỏ.
/// - Vùng che vẽ tay có Tên nhãn (Con dấu, chữ ký): Tên nhãn ở từ OCR đầu tiên
///   nằm dưới nó; OCR không đọc ra chữ nào ở đó (chữ ký là hình) thì thêm một
///   từ đúng chỗ Vùng che, theo thứ tự đọc.
pub(crate) fn text_layer(text: &DocumentText, entities: &[LabeledEntity], regions: &[LabeledRegion]) -> DocumentText {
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
    for r in regions.iter().filter(|r| r.mention.is_none()) {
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
                        let hidden = regions.iter().any(|r| r.region.page == p && w.is_under(&r.region.rect));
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
