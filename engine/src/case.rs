//! Hồ sơ: văn bản OCR của Tài liệu cùng các Thực thể, Lần nhắc và Nhãn.
//!
//! Ticket 02: một Hồ sơ có đúng một Tài liệu (mặc định của spec).

use serde::{Deserialize, Serialize};

use crate::plan::{RedactionBox, RedactionPlan, text_layer};
use crate::{DocumentText, Error, Mention, Rect, RedactionRegion, Result, SearchOptions, label, search};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntityId(pub u64);

/// Loại thực thể; quyết định phần chữ của Nhãn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EntityType {
    Person,
    Address,
    IdDocument,
    BirthDate,
    Contact,
    LicensePlate,
    BankAccount,
    Organization,
}

impl EntityType {
    pub const ALL: [EntityType; 8] = [
        Self::Person,
        Self::Address,
        Self::IdDocument,
        Self::BirthDate,
        Self::Contact,
        Self::LicensePlate,
        Self::BankAccount,
        Self::Organization,
    ];

    pub fn label_prefix(self) -> &'static str {
        match self {
            Self::Person => "Người",
            Self::Address => "Địa chỉ",
            Self::IdDocument => "Giấy tờ",
            Self::BirthDate => "Ngày sinh",
            Self::Contact => "Liên lạc",
            Self::LicensePlate => "Biển số",
            Self::BankAccount => "Tài khoản",
            Self::Organization => "Tổ chức",
        }
    }
}

/// Thực thể nhận các Lần nhắc mới.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Target {
    Existing(EntityId),
    New { entity_type: EntityType, value: String },
}

/// Một kết quả tìm kiếm trong Hồ sơ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchResult {
    pub mention: Mention,
    /// Thực thể đã sở hữu (một phần) Lần nhắc này, nếu có.
    pub taken_by: Option<EntityId>,
}

/// Thực thể kèm Nhãn hiện tại.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LabeledEntity {
    pub id: EntityId,
    pub entity_type: EntityType,
    pub label: String,
    /// Giá trị gốc (cho Bảng đối chiếu).
    pub value: String,
    /// Theo thứ tự đọc.
    pub mentions: Vec<Mention>,
}

#[derive(Debug, Clone)]
struct Entity {
    id: EntityId,
    entity_type: EntityType,
    value: String,
    mentions: Vec<Mention>,
}

impl Entity {
    fn first_appearance(&self) -> (usize, usize, usize) {
        self.mentions.iter().map(Mention::reading_position).min().unwrap_or((usize::MAX, usize::MAX, 0))
    }
}

/// Lề quanh khung OCR của Lần nhắc: che thừa một chút để không lộ mép chữ, dấu.
const MENTION_PADDING_PT: f32 = 1.0;

fn pad(r: &Rect, by: f32, page_width: f32, page_height: f32) -> Rect {
    let (x, y) = ((r.x - by).max(0.0), (r.y - by).max(0.0));
    Rect { x, y, width: (r.right() + by).min(page_width) - x, height: (r.bottom() + by).min(page_height) - y }
}

#[derive(Debug, Clone)]
pub struct Case {
    text: DocumentText,
    entities: Vec<Entity>,
    next_id: u64,
}

impl Case {
    pub fn new(text: DocumentText) -> Self {
        Self { text, entities: Vec::new(), next_id: 1 }
    }

    pub fn text(&self) -> &DocumentText {
        &self.text
    }

    pub fn search(&self, query: &str, opts: SearchOptions) -> Vec<SearchResult> {
        search(&self.text, query, opts)
            .into_iter()
            .map(|mention| {
                let taken_by =
                    self.entities.iter().find(|e| e.mentions.iter().any(|m| m.overlaps(&mention))).map(|e| e.id);
                SearchResult { mention, taken_by }
            })
            .collect()
    }

    /// Gắn các Lần nhắc vào Thực thể. Lần nhắc trùng với Lần nhắc đã có của
    /// bất kỳ Thực thể nào thì bỏ qua. Thực thể mới không còn Lần nhắc nào thì
    /// không được tạo.
    pub fn add_mentions(&mut self, target: Target, mentions: Vec<Mention>) -> Result<EntityId> {
        for m in &mentions {
            self.validate(m)?;
        }
        let fresh: Vec<Mention> = mentions
            .into_iter()
            .filter(|m| !self.entities.iter().any(|e| e.mentions.iter().any(|o| o.overlaps(m))))
            .collect();

        let index = match target {
            Target::Existing(id) => {
                self.entities.iter().position(|e| e.id == id).ok_or(Error::UnknownEntity(id))?
            }
            Target::New { entity_type, value } => {
                let id = EntityId(self.next_id);
                self.next_id += 1;
                self.entities.push(Entity { id, entity_type, value, mentions: Vec::new() });
                self.entities.len() - 1
            }
        };
        let entity = &mut self.entities[index];
        entity.mentions.extend(fresh);
        entity.mentions.sort_by_key(Mention::reading_position);
        let id = entity.id;
        self.entities.retain(|e| !e.mentions.is_empty());
        Ok(id)
    }

    pub fn remove_entity(&mut self, id: EntityId) {
        self.entities.retain(|e| e.id != id);
    }

    /// Các Thực thể theo Loại, rồi theo số Nhãn. Nhãn đánh số theo thứ tự xuất
    /// hiện đầu tiên trong từng Loại.
    pub fn entities(&self) -> Vec<LabeledEntity> {
        let mut ordered: Vec<&Entity> = self.entities.iter().collect();
        ordered.sort_by_key(|e| (e.entity_type, e.first_appearance()));
        let mut out: Vec<LabeledEntity> = Vec::with_capacity(ordered.len());
        for e in ordered {
            let n = out.iter().filter(|o| o.entity_type == e.entity_type).count() + 1;
            out.push(LabeledEntity {
                id: e.id,
                entity_type: e.entity_type,
                label: format!("{} #{n}", e.entity_type.label_prefix()),
                value: e.value.clone(),
                mentions: e.mentions.clone(),
            });
        }
        out
    }

    /// Kế hoạch xuất: mỗi Vùng che của mỗi Lần nhắc thành một ô có Nhãn (nới
    /// cho vừa Nhãn), cộng các Vùng che vẽ tay không Nhãn, cùng lớp chữ đã làm sạch.
    pub fn redaction_plan(&self, manual: &[RedactionRegion]) -> RedactionPlan {
        let entities = self.entities();
        let mut boxes = Vec::new();
        for e in &entities {
            for m in &e.mentions {
                for r in &m.regions {
                    let page = &self.text.pages[r.page];
                    let padded = pad(&r.rect, MENTION_PADDING_PT, page.width_pt, page.height_pt);
                    let rect = label::fit(&padded, &e.label, page.width_pt);
                    boxes.push(RedactionBox {
                        region: RedactionRegion { page: r.page, rect },
                        label: Some(e.label.clone()),
                    });
                }
            }
        }
        boxes.extend(manual.iter().map(|r| RedactionBox { region: *r, label: None }));
        let text = text_layer(&self.text, &entities, &boxes);
        RedactionPlan { boxes, text: Some(text) }
    }

    fn validate(&self, m: &Mention) -> Result<()> {
        let ok = !m.spans.is_empty()
            && m.spans.iter().all(|s| {
                self.text
                    .pages
                    .get(s.page)
                    .and_then(|p| p.words.get(s.word))
                    .is_some_and(|w| s.chars.start < s.chars.end && s.chars.end <= w.text.chars().count())
            });
        if ok { Ok(()) } else { Err(Error::InvalidMention) }
    }
}
