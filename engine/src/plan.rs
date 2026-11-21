//! Kế hoạch xuất Bản đã che: các Vùng che (có hoặc không có Nhãn) và lớp chữ
//! ẩn đã làm sạch.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::text::word_core;
use crate::{DocumentText, LabeledEntity, MentionRef, RedactionRegion, Word};

/// Một Vùng che trong Bản đã che, kèm Nhãn nếu nó thuộc một Thực thể.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LabeledRegion {
    pub region: RedactionRegion,
    /// `None` với Vùng che vẽ tay chưa gắn Thực thể.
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
pub(crate) fn text_layer(text: &DocumentText, entities: &[LabeledEntity], regions: &[LabeledRegion]) -> DocumentText {
    // Từ thuộc Lần nhắc → các Nhãn bắt đầu ở từ đó. Lần nhắc vẽ tay đặt Nhãn
    // ở từ OCR đầu tiên nằm dưới Vùng che của nó.
    let mut labels: HashMap<(usize, usize), Vec<&str>> = HashMap::new();
    for e in entities {
        for m in &e.mentions {
            for (i, s) in m.spans.iter().enumerate() {
                let at = labels.entry((s.page, s.word)).or_default();
                if i == 0 {
                    at.push(e.label.as_str());
                }
            }
            if m.spans.is_empty()
                && let Some(r) = m.regions.first()
                && let Some(anchor) = text.pages.get(r.page).and_then(|p| {
                    p.words.iter().position(|w| word_core(&w.bbox).intersects(&r.rect))
                })
            {
                labels.entry((r.page, anchor)).or_default().push(e.label.as_str());
            }
        }
    }

    let pages = text
        .pages
        .iter()
        .enumerate()
        .map(|(p, page)| {
            let words = page
                .words
                .iter()
                .enumerate()
                .filter_map(|(i, w)| match labels.get(&(p, i)) {
                    Some(here) => (!here.is_empty()).then(|| Word { text: here.join(" "), ..w.clone() }),
                    None => {
                        let hidden = regions
                            .iter()
                            .any(|r| r.region.page == p && word_core(&w.bbox).intersects(&r.region.rect));
                        (!hidden).then(|| w.clone())
                    }
                })
                .collect();
            crate::PageText { words, ..page.clone() }
        })
        .collect();
    DocumentText { pages }
}
