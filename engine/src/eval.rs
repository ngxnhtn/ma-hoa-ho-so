//! Chấm điểm đề xuất tự động so với dữ liệu chuẩn.
//!
//! - Lần nhắc chuẩn "đã che" khi các Vùng che đề xuất (bất kể Loại, kèm lề
//!   như khi xuất) phủ ít nhất 90% diện tích của **từng** dòng của nó; "đúng
//!   Loại" khi chỉ tính đề xuất cùng Loại.
//! - Lần nhắc đề xuất "đúng" khi ít nhất 50% diện tích nằm trong Vùng che chuẩn
//!   (bất kể Loại).

use std::collections::BTreeMap;

use crate::case::MENTION_PADDING_PT;
use crate::{EntityType, GroundTruth, Mention, Rect, RedactionRegion, Suggestion};

const COVERED: f32 = 0.9;
const CORRECT: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TypeScore {
    /// Số Lần nhắc chuẩn.
    pub truth_mentions: usize,
    /// Số Lần nhắc chuẩn đã được che.
    pub covered: usize,
    /// Số Lần nhắc chuẩn đã được che bởi đề xuất cùng Loại.
    pub covered_same_type: usize,
    /// Số Lần nhắc đề xuất.
    pub suggested: usize,
    /// Số Lần nhắc đề xuất đúng chỗ.
    pub correct: usize,
}

impl TypeScore {
    /// Độ phủ; `None` khi không có Lần nhắc chuẩn nào.
    pub fn recall(&self) -> Option<f32> {
        ratio(self.covered, self.truth_mentions)
    }

    /// Độ chính xác; `None` khi không có đề xuất nào.
    pub fn precision(&self) -> Option<f32> {
        ratio(self.correct, self.suggested)
    }

    fn add(&mut self, o: &TypeScore) {
        self.truth_mentions += o.truth_mentions;
        self.covered += o.covered;
        self.covered_same_type += o.covered_same_type;
        self.suggested += o.suggested;
        self.correct += o.correct;
    }
}

fn ratio(a: usize, b: usize) -> Option<f32> {
    (b > 0).then(|| a as f32 / b as f32)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scorecard {
    rows: BTreeMap<EntityType, TypeScore>,
}

impl Scorecard {
    pub fn row(&self, t: EntityType) -> TypeScore {
        self.rows.get(&t).copied().unwrap_or_default()
    }

    /// Các Loại có số liệu, theo thứ tự Loại.
    pub fn rows(&self) -> impl Iterator<Item = (EntityType, TypeScore)> + '_ {
        self.rows.iter().map(|(t, s)| (*t, *s))
    }

    pub fn total(&self) -> TypeScore {
        let mut t = TypeScore::default();
        for s in self.rows.values() {
            t.add(s);
        }
        t
    }

    /// Cộng dồn số liệu của Tài liệu khác.
    pub fn merge(&mut self, other: &Scorecard) {
        for (t, s) in &other.rows {
            self.rows.entry(*t).or_default().add(s);
        }
    }
}

pub fn score(truth: &GroundTruth, suggestions: &[Suggestion]) -> Scorecard {
    let mut rows: BTreeMap<EntityType, TypeScore> = BTreeMap::new();
    let padded = padded(suggestions);
    let all: Vec<&RedactionRegion> = padded.iter().map(|(_, r)| r).collect();
    let truth_regions = truth_regions(truth);

    for e in &truth.entities {
        let same: Vec<&RedactionRegion> =
            padded.iter().filter(|(t, _)| *t == e.entity_type).map(|(_, r)| r).collect();
        let row = rows.entry(e.entity_type).or_default();
        for m in &e.mentions {
            row.truth_mentions += 1;
            if every_line_covered(&m.regions, &all) {
                row.covered += 1;
            }
            if every_line_covered(&m.regions, &same) {
                row.covered_same_type += 1;
            }
        }
    }
    for s in suggestions {
        let row = rows.entry(s.entity_type).or_default();
        row.suggested += 1;
        if coverage(&s.mention.regions, &truth_regions) >= CORRECT {
            row.correct += 1;
        }
    }
    Scorecard { rows }
}

/// Chỗ nhận diện tự động làm chưa đúng, để tìm nguyên nhân.
pub struct Misses<'a> {
    /// Lần nhắc chuẩn chưa được che (bất kể Loại), theo thứ tự trong dữ liệu chuẩn.
    pub missed: Vec<Missed<'a>>,
    /// Đề xuất không "đúng" (xem đầu module).
    pub wrong: Vec<&'a Suggestion>,
}

pub struct Missed<'a> {
    pub entity_type: EntityType,
    pub mention: &'a Mention,
    /// Thực thể có Lần nhắc khác đã được che: tìm theo Thực thể đã biết thì
    /// có thể ra Lần nhắc này.
    pub entity_found: bool,
}

pub fn misses<'a>(truth: &'a GroundTruth, suggestions: &'a [Suggestion]) -> Misses<'a> {
    let padded = padded(suggestions);
    let all: Vec<&RedactionRegion> = padded.iter().map(|(_, r)| r).collect();
    let mut missed = Vec::new();
    for e in &truth.entities {
        let covered: Vec<bool> = e.mentions.iter().map(|m| every_line_covered(&m.regions, &all)).collect();
        let entity_found = covered.contains(&true);
        for (m, _) in e.mentions.iter().zip(&covered).filter(|(_, c)| !**c) {
            missed.push(Missed { entity_type: e.entity_type, mention: m, entity_found });
        }
    }
    let truth_regions = truth_regions(truth);
    let wrong = suggestions.iter().filter(|s| coverage(&s.mention.regions, &truth_regions) < CORRECT).collect();
    Misses { missed, wrong }
}

/// Vùng che của các đề xuất như khi xuất: có lề quanh khung từ OCR.
fn padded(suggestions: &[Suggestion]) -> Vec<(EntityType, RedactionRegion)> {
    suggestions
        .iter()
        .flat_map(|s| {
            s.mention.regions.iter().map(|r| {
                let rect = Rect {
                    x: r.rect.x - MENTION_PADDING_PT,
                    y: r.rect.y - MENTION_PADDING_PT,
                    width: r.rect.width + 2.0 * MENTION_PADDING_PT,
                    height: r.rect.height + 2.0 * MENTION_PADDING_PT,
                };
                (s.entity_type, RedactionRegion { page: r.page, rect })
            })
        })
        .collect()
}

fn truth_regions(truth: &GroundTruth) -> Vec<&RedactionRegion> {
    truth.entities.iter().flat_map(|e| e.mentions.iter().flat_map(|m| &m.regions)).collect()
}

fn every_line_covered(target: &[RedactionRegion], cover: &[&RedactionRegion]) -> bool {
    !target.is_empty() && target.iter().all(|t| coverage(std::slice::from_ref(t), cover) >= COVERED)
}

/// Tỉ lệ diện tích của `target` nằm trong hợp các `cover` (cùng trang), ước
/// lượng bằng lưới điểm cách nhau khoảng 1pt.
fn coverage(target: &[RedactionRegion], cover: &[&RedactionRegion]) -> f32 {
    let (mut inside, mut total) = (0usize, 0usize);
    for t in target {
        let on_page: Vec<&Rect> = cover.iter().filter(|c| c.page == t.page).map(|c| &c.rect).collect();
        for (x, y) in grid(&t.rect) {
            total += 1;
            if on_page.iter().any(|r| r.contains(x, y)) {
                inside += 1;
            }
        }
    }
    if total == 0 { 0.0 } else { inside as f32 / total as f32 }
}

fn grid(r: &Rect) -> impl Iterator<Item = (f32, f32)> + '_ {
    let nx = (r.width.ceil() as usize).max(4);
    let ny = (r.height.ceil() as usize).max(4);
    (0..ny).flat_map(move |j| {
        (0..nx).map(move |i| {
            (r.x + r.width * (i as f32 + 0.5) / nx as f32, r.y + r.height * (j as f32 + 0.5) / ny as f32)
        })
    })
}
