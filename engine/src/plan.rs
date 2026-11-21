//! Kế hoạch xuất Bản đã che: các ô tô đặc (có hoặc không có Nhãn) và lớp chữ
//! ẩn đã làm sạch.

use std::collections::HashMap;
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::{DocumentText, LabeledEntity, Rect, RedactionRegion, Word};

/// Một ô tô đặc trong Bản đã che.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RedactionBox {
    pub region: RedactionRegion,
    /// `None` với Vùng che vẽ tay.
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RedactionPlan {
    pub boxes: Vec<RedactionBox>,
    /// Lớp chữ ẩn (tìm kiếm, copy được). Đã thay giá trị bị che bằng Nhãn và bỏ
    /// mọi từ nằm dưới ô. `None`: Bản đã che không có lớp chữ.
    pub text: Option<DocumentText>,
}

impl RedactionPlan {
    /// Chỉ gồm Vùng che vẽ tay, không có lớp chữ.
    pub fn from_regions(regions: &[RedactionRegion]) -> Self {
        Self { boxes: regions.iter().map(|r| RedactionBox { region: *r, label: None }).collect(), text: None }
    }
}

/// Khoảng ký tự của một từ thuộc Lần nhắc, kèm Nhãn nếu đây là đoạn đầu của Lần nhắc.
type CoveredChars<'a> = (Range<usize>, Option<&'a str>);

/// Lớp chữ của Bản đã che. Từ thuộc Lần nhắc: thay phần khớp bằng Nhãn (một
/// lần cho mỗi Lần nhắc), giữ phần dính kèm như dấu câu. Từ khác nằm dưới bất
/// kỳ ô nào: bỏ, vì phần chữ đó đã bị che trên ảnh.
pub(crate) fn text_layer(text: &DocumentText, entities: &[LabeledEntity], boxes: &[RedactionBox]) -> DocumentText {
    let mut covered: HashMap<(usize, usize), Vec<CoveredChars>> = HashMap::new();
    for e in entities {
        for m in &e.mentions {
            for (i, s) in m.spans.iter().enumerate() {
                let label = (i == 0).then_some(e.label.as_str());
                covered.entry((s.page, s.word)).or_default().push((s.chars.clone(), label));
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
                .filter_map(|(i, w)| match covered.get(&(p, i)) {
                    Some(spans) => {
                        let t = replace(&w.text, spans);
                        (!t.trim().is_empty()).then(|| Word { text: t, ..w.clone() })
                    }
                    None => {
                        let hidden = boxes.iter().any(|b| b.region.page == p && core(&w.bbox).intersects(&b.region.rect));
                        (!hidden).then(|| w.clone())
                    }
                })
                .collect();
            crate::PageText { words, ..page.clone() }
        })
        .collect();
    DocumentText { pages }
}

/// Phần lõi theo chiều dọc của khung từ, để ô của dòng kề không "chạm" nhầm.
fn core(r: &Rect) -> Rect {
    Rect { y: r.y + r.height * 0.15, height: r.height * 0.7, ..*r }
}

fn replace(text: &str, spans: &[CoveredChars]) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut spans = spans.to_vec();
    spans.sort_by_key(|(r, _)| r.start);
    let mut out = String::new();
    let mut pos = 0;
    for (range, label) in spans {
        if range.start > pos {
            out.extend(&chars[pos..range.start.min(chars.len())]);
        }
        if let Some(l) = label {
            out.push_str(l);
        }
        pos = pos.max(range.end);
    }
    if pos < chars.len() {
        out.extend(&chars[pos..]);
    }
    out
}
