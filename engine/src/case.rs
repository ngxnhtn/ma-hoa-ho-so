//! Hồ sơ: văn bản OCR của các Tài liệu cùng các Thực thể, Lần nhắc và Tên nhãn
//! dùng chung (xem `documents` về trang của Hồ sơ).

use std::collections::BTreeSet;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

mod documents;
pub(crate) mod given_name;
mod propagate;
mod review;

pub use documents::{CaseDocument, DocumentId};
pub(crate) use documents::page_after_removal;
pub use given_name::PersonRedaction;

use documents::DocumentEntry;

use crate::plan::{LabeledRegion, RedactionPlan, text_layer};
use crate::reference_table::{ReferenceRow, ReferenceTable};
use crate::search::{mention_from_spans, search_parts, similarity_rank};
use crate::{jurisdiction, organization};
use crate::{
    DocumentText, Error, GroundTruth, Mention, QueryKind, RedactionColor, RedactionRegion, Result, SearchOptions,
    Suggestion, TruthEntity, fold, label,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntityId(pub u64);

/// Nhãn che của Thực thể; quyết định phần chữ của Tên nhãn. Thứ tự khai báo là
/// thứ tự Nhãn che ở mọi danh sách.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EntityType {
    Person,
    Address,
    /// Số bản án, thụ lý, quyết định, cáo trạng, biên bản…: đủ để tra ra vụ án.
    DocumentNumber,
    /// Giấy tờ: mọi số, mã định danh (CCCD, hộ chiếu, số giam, tài khoản, biển
    /// số, điện thoại, email, số khung, số máy, IMEI).
    IdNumber,
    /// Khu vực: phần địa danh sau tên một cơ quan nhà nước ("Tòa án nhân dân",
    /// "Công an", "Ủy ban nhân dân"…): Tên nhãn chữ cái theo cấp ("khu vực A",
    /// "huyện A"); cùng một nơi là một Thực thể. Dữ liệu chuẩn cũ ghi
    /// "Court"/"Procuracy" vẫn đọc được.
    #[serde(alias = "Court", alias = "Procuracy")]
    Jurisdiction,
    /// Tổ chức ngoài nhà nước: Tên nhãn giữ loại hình, thay tên riêng bằng chữ
    /// cái đầu ("Công ty TNHH B").
    Organization,
    /// Nhãn che tự đặt (xem `LabeledEntity::category`).
    Other,
}

impl EntityType {
    pub const ALL: [EntityType; 7] = [
        Self::Person,
        Self::Address,
        Self::DocumentNumber,
        Self::IdNumber,
        Self::Jurisdiction,
        Self::Organization,
        Self::Other,
    ];

    /// Tên Nhãn che hiện trong các danh sách. Khác phần chữ của Tên nhãn ở
    /// Tên người (`Người #1`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Person => "Tên người",
            _ => self.label_prefix(),
        }
    }

    /// Phần chữ của Tên nhãn tự động.
    pub fn label_prefix(self) -> &'static str {
        match self {
            Self::Person => "Người",
            Self::Address => "Địa chỉ",
            Self::DocumentNumber => "Số văn bản",
            Self::IdNumber => "Giấy tờ",
            Self::Jurisdiction => "Khu vực",
            Self::Organization => "Tổ chức",
            Self::Other => "Khác",
        }
    }
}

/// Thực thể nhận các Lần nhắc mới.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Target {
    Existing(EntityId),
    /// Thực thể mới. Riêng Khu vực ở cùng nơi với một Khu vực đã có thì gắn vào
    /// Khu vực đó (cùng một nơi là một Thực thể).
    New { entity_type: EntityType, value: String },
}

/// Một kết quả tìm kiếm trong Hồ sơ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchResult {
    pub mention: Mention,
    /// Thực thể đã sở hữu (một phần) Lần nhắc này, nếu có.
    pub taken_by: Option<EntityId>,
}

/// Một Thực thể khớp chữ tìm ([`Case::find_entities`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct EntityMatch {
    pub id: EntityId,
    /// 0 là giống nhất; bằng nhau là giống ngang nhau (giao diện xếp tiếp theo
    /// Thực thể vừa dùng).
    pub rank: u8,
}

/// Thực thể kèm Tên nhãn hiện tại.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LabeledEntity {
    pub id: EntityId,
    pub entity_type: EntityType,
    /// Giữ lại: không che, không chiếm số Tên nhãn.
    pub kept: bool,
    /// Sinh ra từ Đề xuất của nhận diện tự động (người dùng nên soát lại).
    pub suggested: bool,
    /// Nhãn che tự đặt của Thực thể Nhãn che Khác ("Trường học").
    pub category: Option<String>,
    /// Vai trò tố tụng của Người (xem `Entity::role`); Thực thể khác luôn `None`.
    pub role: Option<String>,
    /// Màu che đã áp dụng (đã tính mặc định theo Nhãn che nếu chưa chọn riêng).
    pub color: RedactionColor,
    /// Tên nhãn tuỳ chỉnh người dùng đặt (khi có, `label` chính là nó).
    pub custom_label: Option<String>,
    /// `None` khi Giữ lại: Thực thể không bị che thì không có Tên nhãn.
    pub label: Option<String>,
    /// Giá trị gốc.
    pub value: String,
    /// Thứ tự xuất hiện đầu tiên trong Tài liệu, tính trên mọi Thực thể (0 là
    /// xuất hiện sớm nhất), để xếp danh sách không theo Nhãn che.
    pub appearance: usize,
    /// Theo thứ tự đọc.
    pub mentions: Vec<Mention>,
    /// Cùng thứ tự với `mentions`: Lần nhắc Chưa chắc (Che đồng loạt không chắc
    /// chắn Lần nhắc thuộc Thực thể này).
    pub needs_review: Vec<bool>,
}

/// Người chờ Tài liệu nhắc tới: tên + vai trò do người dùng ghi trước, thêm
/// Tài liệu (hay OCR xong) nhắc tới thì tự nở thành Thực thể mang vai trò đó.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WantedPerson {
    pub name: String,
    pub role: Option<String>,
}

/// Chỉ tới một Lần nhắc: Thực thể và vị trí trong danh sách Lần nhắc (theo thứ tự đọc).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MentionRef {
    pub entity: EntityId,
    pub index: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Entity {
    id: EntityId,
    entity_type: EntityType,
    value: String,
    kept: bool,
    origin: Origin,
    category: Option<String>,
    custom_label: Option<String>,
    /// Vai trò tố tụng của Người (bị can, nhân chứng…), do người dùng gán; một
    /// Người một vai cho cả Hồ sơ. Chỉ để tổ chức và tìm, không đổi cách che.
    /// Kho lưu từ trước khi có trường này mở lên vẫn được (`default`).
    #[serde(default)]
    role: Option<String>,
    /// Màu che người dùng chọn; `None`: mặc định theo Nhãn che (Người vàng, còn
    /// lại đen). Kho cũ không có trường này mở lên là `None`.
    #[serde(default)]
    color: Option<RedactionColor>,
    /// Luôn theo thứ tự đọc.
    mentions: Vec<Mention>,
}

/// Khoá so giá trị khi gộp Đề xuất: chữ thường, khoảng trắng gọn. Khu vực: so
/// địa danh đã chuẩn hoá (cùng một khu vực viết nhiều kiểu).
fn value_key(entity_type: EntityType, value: &str) -> String {
    if entity_type == EntityType::Jurisdiction {
        jurisdiction::key(value)
    } else {
        value.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
    }
}

/// Tên nhãn tự động thứ `n` (từ 1) của Thực thể: "Người #n", "<Nhãn che tự đặt> #n",
/// hoặc chữ cái cho Khu vực ("khu vực A").
fn automatic_label(e: &Entity, n: usize) -> String {
    if e.entity_type == EntityType::Jurisdiction {
        jurisdiction::label(&e.value, n)
    } else {
        format!("{} #{n}", e.category.as_deref().unwrap_or(e.entity_type.label_prefix()))
    }
}

/// Thực thể do người dùng tạo hay sinh ra từ Đề xuất.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Origin {
    User,
    Suggestion,
}

/// Vị trí trong thứ tự đọc của Hồ sơ: (trang của Hồ sơ, chỉ số từ, ký tự).
pub(crate) type Position = (usize, usize, usize);

/// Lần nhắc không xác định được vị trí: xếp cuối.
const UNPLACED: Position = (usize::MAX, usize::MAX, 0);

/// Lề quanh khung OCR của Lần nhắc: che thừa một chút để không lộ mép chữ, dấu.
pub(crate) const MENTION_PADDING_PT: f32 = 1.0;

/// Sao chép rẻ (văn bản OCR dùng chung giữa các bản sao), để lưu từng bước
/// Hoàn tác. Ghi ra JSON được, để lưu Hồ sơ trong kho của app (ticket 31).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Case {
    /// Trang của mọi Tài liệu, nối theo thứ tự `documents`.
    #[serde(with = "crate::case::documents::arc_text")]
    text: Arc<DocumentText>,
    documents: Vec<DocumentEntry>,
    next_document: u64,
    entities: Vec<Entity>,
    next_id: u64,
    /// Vị trí các Lần nhắc Chưa chắc.
    needs_review: BTreeSet<Position>,
    /// Vị trí các Lần nhắc người dùng đã quyết định thuộc Thực thể nào (xác nhận,
    /// tách): Che đồng loạt không gắn lại cờ Chưa chắc cho chúng.
    confirmed: BTreeSet<Position>,
    /// Lần nhắc người dùng đã bỏ: Che đồng loạt không gắn lại vào chỗ đó.
    rejected: Vec<Mention>,
    /// Đang đánh dấu Dữ liệu chuẩn: Thực thể mới không được Che đồng loạt, để
    /// mọi Lần nhắc đều do người đánh dấu chọn.
    marking_ground_truth: bool,
    /// Che cả họ tên hay Che Tên gọi cho mọi Người của Hồ sơ.
    person_redaction: PersonRedaction,
    /// Người chờ: tên + vai trò do người dùng ghi trước; thêm Tài liệu (hay OCR
    /// xong) nhắc tới thì tự nở thành Thực thể. Kho cũ không có trường này.
    #[serde(default)]
    wanted: Vec<WantedPerson>,
}

impl Case {
    /// Hồ sơ có đúng một Tài liệu (không tên), đã OCR xong.
    pub fn new(text: DocumentText) -> Self {
        let text = text.normalized();
        let pages = text.pages.len();
        let document = DocumentEntry { id: DocumentId(1), name: String::new(), pages, has_text: true };
        Self::with_text(text, vec![document])
    }

    fn with_text(text: DocumentText, documents: Vec<DocumentEntry>) -> Self {
        Self {
            next_document: documents.iter().map(|d| d.id.0).max().unwrap_or(0) + 1,
            text: Arc::new(text),
            documents,
            entities: Vec::new(),
            next_id: 1,
            needs_review: BTreeSet::new(),
            confirmed: BTreeSet::new(),
            rejected: Vec::new(),
            marking_ground_truth: false,
            person_redaction: PersonRedaction::default(),
            wanted: Vec::new(),
        }
    }

    /// Văn bản OCR của mọi Tài liệu nối lại, theo trang của Hồ sơ (dạng NFC).
    pub fn text(&self) -> &DocumentText {
        &self.text
    }

    /// Đang đánh dấu Dữ liệu chuẩn: không Đề xuất, không Che đồng loạt.
    pub fn marking_ground_truth(&self) -> bool {
        self.marking_ground_truth
    }

    pub(crate) fn has_entities(&self) -> bool {
        !self.entities.is_empty()
    }

    /// Xoá hết chỗ che: bỏ mọi Thực thể (kể cả Giữ lại) và quên các Lần nhắc
    /// người dùng đã bỏ, đã xác nhận, Chưa chắc, nên Đề xuất và Che đồng loạt lại
    /// che được ở đó. Giữ Cách che Người, chế độ đánh dấu Dữ liệu chuẩn; mã
    /// Thực thể không đánh lại (giao diện có thể còn giữ mã cũ).
    pub fn clear(&mut self) {
        self.entities.clear();
        self.needs_review.clear();
        self.confirmed.clear();
        self.rejected.clear();
        self.wanted.clear();
    }


    pub(crate) fn set_marking_ground_truth(&mut self, on: bool) {
        self.marking_ground_truth = on;
    }

    /// Mở lại Hồ sơ một Tài liệu từ Dữ liệu chuẩn để sửa tiếp (xem
    /// [`Case::load_ground_truth`]).
    pub fn from_ground_truth(text: DocumentText, truth: &GroundTruth) -> Self {
        let mut case = Self::new(text);
        case.load_ground_truth(truth).expect("Hồ sơ mới có đúng một Tài liệu");
        case
    }

    /// Thay mọi Thực thể của Hồ sơ bằng Dữ liệu chuẩn để sửa tiếp, ở chế độ đánh
    /// dấu Dữ liệu chuẩn (giữ Tài liệu, Cách che Người). Lần nhắc giữ nguyên Vùng
    /// che đã lưu; các đoạn ký tự OCR chỉ được giữ khi vẫn khớp với văn bản OCR
    /// hiện tại. Lần nhắc có Vùng che nằm ngoài Tài liệu bị bỏ; Thực thể không còn
    /// Lần nhắc nào cũng bị bỏ. Chỉ dùng được với Hồ sơ có đúng một Tài liệu.
    pub fn load_ground_truth(&mut self, truth: &GroundTruth) -> Result<()> {
        self.check_one_document()?;
        self.clear();
        self.marking_ground_truth = true;
        let pages = self.text.pages.len();
        for e in &truth.entities {
            let mentions: Vec<Mention> = e
                .mentions
                .iter()
                .filter(|m| !m.regions.is_empty() && m.regions.iter().all(|r| r.page < pages))
                .map(|m| {
                    let still_valid = self.validate(m).is_ok()
                        && mention_from_spans(&self.text, m.spans.clone()).regions == m.regions;
                    if still_valid { m.clone() } else { Mention { spans: Vec::new(), ..m.clone() } }
                })
                .collect();
            if !mentions.is_empty() {
                let entity = self.insert(e.entity_type, e.value.clone(), mentions, Origin::User);
                entity.category = e.category.clone();
                entity.custom_label = e.custom_label.clone();
            }
        }
        Ok(())
    }

    /// Dữ liệu chuẩn chỉ dùng được trong Hồ sơ có đúng một Tài liệu.
    pub(crate) fn check_one_document(&self) -> Result<()> {
        if self.documents.len() == 1 { Ok(()) } else { Err(Error::GroundTruthNeedsOneDocument) }
    }

    /// Bảng đối chiếu của Hồ sơ tên `case_name`: mọi Thực thể, theo thứ tự danh
    /// sách Thực thể, kèm các Tài liệu nhắc tới nó.
    pub fn reference_table(&self, case_name: &str) -> ReferenceTable {
        let documents = self.documents();
        let rows = self
            .entities()
            .into_iter()
            .map(|e| {
                let mentioned = |d: &&CaseDocument| e.mentions.iter().any(|m| d.pages.contains(&self.position(m).0));
                let names = documents.iter().filter(mentioned).map(|d| d.name.clone()).collect();
                ReferenceRow::new(e, names)
            })
            .collect();
        let documents = documents.into_iter().map(|d| d.name).collect();
        ReferenceTable { case_name: case_name.to_string(), documents, rows }
    }

    /// Dữ liệu chuẩn của Hồ sơ một Tài liệu, tên `document`: các Thực thể cần che
    /// (trừ Giữ lại) theo thứ tự Tên nhãn.
    pub fn ground_truth(&self, document: &str) -> Result<GroundTruth> {
        self.check_one_document()?;
        Ok(GroundTruth {
            document: document.to_string(),
            entities: self
                .entities()
                .into_iter()
                .filter(|e| !e.kept)
                .map(|e| TruthEntity {
                    entity_type: e.entity_type,
                    value: e.value,
                    category: e.category,
                    custom_label: e.custom_label,
                    mentions: e.mentions,
                })
                .collect(),
        })
    }

    /// Biến Đề xuất thành Thực thể (bị che theo mặc định). Đề xuất cùng Nhãn che
    /// và cùng chữ (không phân biệt hoa/thường) gộp thành một Thực thể; Khu vực ở
    /// cùng nơi với một Khu vực đã có thì gắn vào Khu vực đó. Đề xuất trùng chỗ
    /// với Lần nhắc đã có, hoặc với chỗ người dùng đã bỏ, thì bỏ.
    pub fn apply_suggestions(&mut self, suggestions: Vec<Suggestion>) {
        struct Group {
            entity_type: EntityType,
            value: String,
            mentions: Vec<Mention>,
        }
        let mut groups: Vec<Group> = Vec::new();
        for s in suggestions {
            let owned = self.entities.iter().flat_map(|e| &e.mentions);
            if owned.chain(&self.rejected).any(|m| self.same_place(m, &s.mention)) {
                continue;
            }
            let key = value_key(s.entity_type, &s.mention.text);
            let same = |g: &&mut Group| g.entity_type == s.entity_type && value_key(g.entity_type, &g.value) == key;
            match groups.iter_mut().find(same) {
                Some(g) => g.mentions.push(s.mention),
                None => groups.push(Group {
                    entity_type: s.entity_type,
                    value: s.mention.text.clone(),
                    mentions: vec![s.mention],
                }),
            }
        }
        for g in groups {
            let (index, _) = self.entity_for_new(g.entity_type, g.value, Origin::Suggestion);
            self.add_in_order(index, g.mentions);
        }
    }

    /// Đề xuất của nhận diện bằng luật trên Tài liệu `doc`, thuộc các Nhãn che
    /// `types`, thành Thực thể, rồi Che đồng loạt trên cả Hồ sơ: khi bấm Đề xuất
    /// che (Thực thể đã có giữ nguyên). Lọc sau khi luật đã chọn Nhãn che cho
    /// từng chỗ, nên bỏ một Nhãn che không làm chỗ đó thành Nhãn che khác (như
    /// "xã X" trong một Địa chỉ thành Khu vực). Đang đánh dấu Dữ liệu chuẩn, hay
    /// Tài liệu chưa có văn bản OCR, thì báo lỗi, không đổi gì.
    pub fn suggest_and_propagate(&mut self, doc: DocumentId, types: &[EntityType]) -> Result<()> {
        if self.marking_ground_truth {
            return Err(Error::MarkingGroundTruth);
        }
        let first_page = self.document_pages(doc)?.start;
        let mut suggestions = crate::suggest(&self.document_text(doc)?);
        suggestions.retain(|s| types.contains(&s.entity_type));
        for s in &mut suggestions {
            s.mention.map_pages(|p| p + first_page);
        }
        self.apply_suggestions(suggestions);
        self.propagate();
        Ok(())
    }

    /// Vùng che của các Lần nhắc thuộc Thực thể Giữ lại (để đánh dấu khi Duyệt,
    /// không che), kèm Lần nhắc sở hữu, không có Tên nhãn.
    pub fn kept_regions(&self) -> Vec<LabeledRegion> {
        self.entities
            .iter()
            .filter(|e| e.kept)
            .flat_map(|e| {
                e.mentions.iter().enumerate().flat_map(move |(index, m)| {
                    let mention = Some(MentionRef { entity: e.id, index });
                    m.regions.iter().map(move |r| LabeledRegion::new(*r, None, mention))
                })
            })
            .collect()
    }

    /// Đặt Tên nhãn tuỳ chỉnh (chữ hiện nguyên văn trên Bản đã che, không đánh
    /// số); `None` hoặc chữ rỗng thì quay về Tên nhãn tự động. Không được trùng
    /// Tên nhãn hiện tại của Thực thể khác (tự động hay tuỳ chỉnh); Thực thể Giữ
    /// lại không có Tên nhãn nên không chặn.
    pub fn set_custom_label(&mut self, id: EntityId, label: Option<&str>) -> Result<()> {
        let label = label.map(str::trim).filter(|l| !l.is_empty()).map(String::from);
        if let Some(l) = &label {
            self.check_label_free(Some(id), l)?;
        }
        self.entity_mut(id)?.custom_label = label;
        Ok(())
    }

    /// Tên nhãn `label` chưa được Thực thể nào (ngoài `except`) dùng.
    pub fn check_label_free(&self, except: Option<EntityId>, label: &str) -> Result<()> {
        let clash = self.entities().iter().any(|e| Some(e.id) != except && e.label.as_deref() == Some(label));
        if clash { Err(Error::DuplicateLabel(label.to_string())) } else { Ok(()) }
    }

    /// Đặt Nhãn che tự đặt cho Thực thể Nhãn che Khác ("Trường học" → Tên nhãn "Trường học #1").
    pub fn set_category(&mut self, id: EntityId, category: &str) -> Result<()> {
        let category = category.trim();
        self.entity_mut(id)?.category = (!category.is_empty()).then(|| category.to_string());
        Ok(())
    }

    /// Gán vai trò tố tụng cho Người; chuỗi rỗng hoặc khoảng trắng thì xoá.
    /// Thực thể khác không có vai trò.
    pub fn set_role(&mut self, id: EntityId, role: Option<&str>) -> Result<()> {
        let i = self.index_of(id)?;
        if self.entities[i].entity_type != EntityType::Person {
            return Err(Error::NotPerson);
        }
        let role = role.map(str::trim).filter(|r| !r.is_empty());
        self.entity_mut(id)?.role = role.map(str::to_string);
        Ok(())
    }

    /// Đặt màu che cho Thực thể (5 preset). Một lần đổi là một bước Hoàn tác.
    pub fn set_color(&mut self, id: EntityId, color: RedactionColor) -> Result<()> {
        self.entity_mut(id)?.color = Some(color);
        Ok(())
    }

    /// Mọi chỗ khớp `query` trong các Tài liệu, không vắt qua hai Tài liệu.
    fn find_text(&self, query: &str, opts: SearchOptions) -> Vec<Mention> {
        search_parts(&self.text, query, opts, &self.document_starts())
    }

    fn index_of(&self, id: EntityId) -> Result<usize> {
        self.entities.iter().position(|e| e.id == id).ok_or(Error::UnknownEntity(id))
    }

    /// Các id hợp lệ, bỏ trùng, giữ thứ tự; có id lạ thì lỗi (để kiểm trước khi đổi gì).
    fn unique_valid_ids(&self, ids: &[EntityId]) -> Result<Vec<EntityId>> {
        let mut unique: Vec<EntityId> = Vec::new();
        for id in ids {
            self.index_of(*id)?;
            if !unique.contains(id) {
                unique.push(*id);
            }
        }
        Ok(unique)
    }

    fn entity_mut(&mut self, id: EntityId) -> Result<&mut Entity> {
        self.entities.iter_mut().find(|e| e.id == id).ok_or(Error::UnknownEntity(id))
    }

    /// Bật/tắt Giữ lại cho một Thực thể.
    pub fn set_kept(&mut self, id: EntityId, kept: bool) -> Result<()> {
        self.entity_mut(id)?.kept = kept;
        Ok(())
    }

    /// Giữ lại hay Che lại nhiều Thực thể cùng lúc. Id lạ thì không đổi gì.
    pub fn set_kept_many(&mut self, ids: &[EntityId], kept: bool) -> Result<()> {
        for id in self.unique_valid_ids(ids)? {
            self.set_kept(id, kept)?;
        }
        Ok(())
    }

    /// Các Thực thể khớp gần đúng `query`, giống nhất trước. Chữ gõ để lọc thì
    /// so với Tên nhãn và Giá trị gốc; chữ vừa bôi đen thì chỉ so với Giá trị gốc
    /// (Tên nhãn không có trên trang).
    pub fn find_entities(&self, query: &str, kind: QueryKind) -> Vec<EntityMatch> {
        let mut found: Vec<EntityMatch> = self
            .entities()
            .into_iter()
            .filter_map(|e| {
                let label = e.label.as_deref().filter(|_| kind == QueryKind::Typed);
                let texts = [label, Some(e.value.as_str())];
                let rank = texts.into_iter().flatten().filter_map(|t| similarity_rank(query, t, kind)).min()?;
                Some(EntityMatch { id: e.id, rank })
            })
            .collect();
        found.sort_by_key(|m| m.rank);
        found
    }

    /// Tìm trên mọi Tài liệu của Hồ sơ; một kết quả không vắt qua hai Tài liệu.
    pub fn search(&self, query: &str, opts: SearchOptions) -> Vec<SearchResult> {
        self.find_text(query, opts)
            .into_iter()
            .map(|mention| {
                let taken_by = self
                    .entities
                    .iter()
                    .find(|e| e.mentions.iter().any(|m| self.same_place(m, &mention)))
                    .map(|e| e.id);
                SearchResult { mention, taken_by }
            })
            .collect()
    }

    /// Gắn các Lần nhắc vào Thực thể. Chỉ các đoạn ký tự (`spans`) của Lần nhắc
    /// được dùng; chữ và Vùng che được dựng lại từ văn bản OCR. Lần nhắc trùng
    /// với Lần nhắc đã có của bất kỳ Thực thể nào thì bỏ qua; nếu không còn Lần
    /// nhắc nào để gắn thì báo [`Error::NothingToAdd`].
    pub fn add_mentions(&mut self, target: Target, mentions: Vec<Mention>) -> Result<EntityId> {
        for m in &mentions {
            self.validate(m)?;
        }
        let fresh: Vec<Mention> = mentions
            .into_iter()
            .map(|m| mention_from_spans(&self.text, m.spans))
            .filter(|m| !self.entities.iter().any(|e| e.mentions.iter().any(|o| self.same_place(o, m))))
            .collect();
        if fresh.is_empty() {
            return Err(Error::NothingToAdd);
        }
        // Người dùng tự gắn lại chỗ đã bỏ: Che đồng loạt lại được phép gắn ở đó.
        let rejected = std::mem::take(&mut self.rejected);
        self.rejected = rejected.into_iter().filter(|r| !fresh.iter().any(|m| self.same_place(r, m))).collect();
        self.attach(target, fresh)
    }

    /// Gắn một Vùng che vẽ tay vào Thực thể, thành một Lần nhắc không có đoạn
    /// ký tự OCR (dùng khi OCR đọc sai quá xa để tìm được).
    pub fn add_region(&mut self, target: Target, region: RedactionRegion) -> Result<EntityId> {
        let page = self
            .text
            .pages
            .get(region.page)
            .ok_or(Error::PageOutOfRange { page: region.page, pages: self.text.pages.len() })?;
        let under: Vec<&str> = page
            .words
            .iter()
            .filter(|w| w.is_under(&region.rect))
            .map(|w| w.text.as_str())
            .collect();
        let mention = Mention { text: under.join(" "), spans: Vec::new(), regions: vec![region] };
        self.attach(target, vec![mention])
    }

    /// Bỏ một Lần nhắc; Thực thể không còn Lần nhắc nào thì bị bỏ theo.
    pub fn remove_mention(&mut self, at: MentionRef) -> Result<()> {
        let i = self.index_of(at.entity)?;
        let e = &mut self.entities[i];
        if at.index >= e.mentions.len() {
            return Err(Error::InvalidMention);
        }
        let removed = e.mentions.remove(at.index);
        if e.mentions.is_empty() {
            self.entities.remove(i);
        }
        self.reject(vec![removed]);
        Ok(())
    }

    pub fn remove_entity(&mut self, id: EntityId) {
        let removed: Vec<Mention> =
            self.entities.iter().filter(|e| e.id == id).flat_map(|e| e.mentions.iter().cloned()).collect();
        self.entities.retain(|e| e.id != id);
        self.reject(removed);
    }

    /// Xoá nhiều Thực thể cùng lúc (mọi Lần nhắc của chúng bị bỏ, không Che
    /// đồng loạt lại). Id lạ thì không đổi gì.
    pub fn remove_entities(&mut self, ids: &[EntityId]) -> Result<()> {
        for id in self.unique_valid_ids(ids)? {
            self.remove_entity(id);
        }
        Ok(())
    }

    /// Các chỗ người dùng không muốn gắn (kết quả tìm kiếm đã bỏ chọn): Lan
    /// truyền không gắn vào đó.
    pub fn decline(&mut self, mentions: Vec<Mention>) {
        self.rejected.extend(mentions);
    }

    /// Ghi nhớ các Lần nhắc người dùng đã bỏ, và bỏ cờ Chưa chắc của chúng.
    fn reject(&mut self, mentions: Vec<Mention>) {
        self.forget_review(&mentions);
        self.rejected.extend(mentions);
    }

    /// Bỏ cờ Chưa chắc và dấu đã xác nhận của các Lần nhắc.
    fn forget_review(&mut self, mentions: &[Mention]) {
        for m in mentions {
            let at = self.position(m);
            self.needs_review.remove(&at);
            self.confirmed.remove(&at);
        }
    }

    /// Số chỗ Chưa chắc còn lại trên mọi Tài liệu của Hồ sơ.
    pub fn uncertain_count(&self) -> usize {
        self.needs_review.len()
    }

    /// Cách che Người của Hồ sơ.
    pub fn person_redaction(&self) -> PersonRedaction {
        self.person_redaction
    }

    /// Che cả họ tên hay Che Tên gọi cho mọi Người của Hồ sơ.
    pub fn set_person_redaction(&mut self, style: PersonRedaction) {
        self.person_redaction = style;
    }

    /// Thực thể bị Che Tên gọi: Người trong Hồ sơ Che Tên gọi, không có Tên nhãn
    /// tuỳ chỉnh (Tên nhãn tuỳ chỉnh luôn che cả họ tên). Dùng chung cho Tên nhãn và
    /// Vùng che để hai bên không lệch nhau.
    fn covers_given_name(&self, entity_type: EntityType, custom_label: Option<&str>) -> bool {
        self.person_redaction == PersonRedaction::GivenName
            && entity_type == EntityType::Person
            && custom_label.is_none()
    }

    /// Tên nhãn chữ cái, chưa đánh số: chữ cái đầu Tên gọi của Người bị Che Tên
    /// gọi ("B"), loại hình và chữ cái của Tổ chức ("Công ty TNHH B"). `None` với
    /// Thực thể khác, Thực thể Giữ lại hay có Tên nhãn tuỳ chỉnh, và Tổ chức không
    /// nhận ra loại hình (dùng "Tổ chức #n").
    fn letter_label(&self, e: &Entity) -> Option<String> {
        if e.kept {
            return None;
        }
        match e.entity_type {
            EntityType::Person if self.covers_given_name(e.entity_type, e.custom_label.as_deref()) => {
                given_name::initial(&e.value)
            }
            EntityType::Organization if e.custom_label.is_none() => organization::letter_label(&e.value),
            _ => None,
        }
    }

    /// Các Thực thể theo Nhãn che, rồi theo số Tên nhãn. Tên nhãn đánh số theo thứ tự xuất
    /// hiện đầu tiên trong từng Nhãn che.
    pub fn entities(&self) -> Vec<LabeledEntity> {
        let mut ordered: Vec<&Entity> = self.entities.iter().collect();
        ordered.sort_by_key(|e| (e.entity_type, self.first_appearance(e)));
        let mut firsts: Vec<Position> = self.entities.iter().map(|e| self.first_appearance(e)).collect();
        firsts.sort_unstable();
        // Tên nhãn tuỳ chỉnh đã chiếm chỗ: Tên nhãn tự động bỏ qua chúng.
        let taken: Vec<&str> =
            self.entities.iter().filter(|e| !e.kept).filter_map(|e| e.custom_label.as_deref()).collect();
        // Tên nhãn chữ cái nhiều Thực thể cùng mang thì đánh số (B1, B2;
        // Công ty TNHH B1, Công ty TNHH B2). So không phân biệt hoa/thường, dấu:
        // "Công ty TNHH B" và "CÔNG TY TNHH B" đọc lên là một.
        let letters: Vec<String> = self.entities.iter().filter_map(|e| self.letter_label(e)).map(|l| fold(&l)).collect();
        // Tên nhãn tự động đã cấp (dạng `fold`).
        let mut used: Vec<String> = Vec::new();
        let mut out: Vec<LabeledEntity> = Vec::with_capacity(ordered.len());
        for e in ordered {
            let label = if e.kept {
                None
            } else if let Some(custom) = &e.custom_label {
                Some(custom.clone())
            } else {
                let candidates: Box<dyn Iterator<Item = String>> = match self.letter_label(e) {
                    Some(letter) => {
                        let alone = letters.iter().filter(|l| **l == fold(&letter)).count() == 1;
                        let plain = alone.then(|| letter.clone());
                        Box::new(plain.into_iter().chain((1..).map(move |n| format!("{letter}{n}"))))
                    }
                    None => Box::new((1..).map(|n| automatic_label(e, n))),
                };
                let label = candidates
                    .into_iter()
                    .find(|l| !taken.contains(&l.as_str()) && !used.contains(&fold(l)))
                    .expect("luôn có số chưa dùng");
                used.push(fold(&label));
                Some(label)
            };
            out.push(LabeledEntity {
                id: e.id,
                entity_type: e.entity_type,
                kept: e.kept,
                suggested: e.origin == Origin::Suggestion,
                category: e.category.clone(),
                role: e.role.clone(),
                color: e.color.unwrap_or_else(|| RedactionColor::default_for(e.entity_type)),
                custom_label: e.custom_label.clone(),
                label,
                value: e.value.clone(),
                appearance: firsts.partition_point(|p| *p < self.first_appearance(e)),
                mentions: e.mentions.clone(),
                needs_review: e.mentions.iter().map(|m| self.needs_review.contains(&self.position(m))).collect(),
            });
        }
        out
    }

    /// Kế hoạch xuất: mỗi Vùng che của mỗi Lần nhắc kèm Tên nhãn (nới cho vừa
    /// Tên nhãn), cộng các Vùng che vẽ tay không Tên nhãn, cùng lớp chữ đã làm sạch.
    pub fn redaction_plan(&self, manual: &[RedactionRegion]) -> RedactionPlan {
        self.redaction_plan_with(manual.iter().map(|r| LabeledRegion::new(*r, None, None)).collect())
    }

    /// Kế hoạch xuất Bản đã che của riêng Tài liệu `doc`, với Tên nhãn của cả Hồ
    /// sơ: chỉ các Vùng che trên trang của nó, trang đánh số từ 0 như trong file
    /// của nó. `manual`: Vùng che vẽ tay, theo trang của Hồ sơ. Tài liệu chưa có
    /// văn bản OCR thì không có lớp chữ.
    pub fn redaction_plan_for(&self, doc: DocumentId, manual: &[RedactionRegion]) -> Result<RedactionPlan> {
        let manual = manual.iter().map(|r| LabeledRegion::new(*r, None, None)).collect();
        self.document_plan(doc, manual)
    }

    /// Như [`Case::redaction_plan_for`], với Vùng che vẽ tay có thể mang Tên nhãn.
    pub(crate) fn document_plan(&self, doc: DocumentId, manual: Vec<LabeledRegion>) -> Result<RedactionPlan> {
        self.document_plan_with(doc, manual, false)
    }

    /// Kế hoạch xuất theo cách tính cũ cho Vùng che Con dấu, chữ ký (tô đặc,
    /// nới vùng cho vừa chữ, lớp chữ thay bằng Tên nhãn): chỉ để nhận ra vân
    /// tay lần xuất cũ của hồ sơ đã xuất trước bản tẩy mực đỏ.
    pub(crate) fn legacy_seal_document_plan(&self, doc: DocumentId, manual: Vec<LabeledRegion>) -> Result<RedactionPlan> {
        self.document_plan_with(doc, manual, true)
    }

    fn document_plan_with(&self, doc: DocumentId, manual: Vec<LabeledRegion>, legacy_seals: bool) -> Result<RedactionPlan> {
        let pages = self.document_pages(doc)?;
        let whole = self.redaction_plan_with_style(manual, legacy_seals);
        let regions = whole
            .regions
            .into_iter()
            .filter(|r| pages.contains(&r.region.page))
            .map(|mut r| {
                r.region.page -= pages.start;
                r
            })
            .collect();
        let text = whole.text.filter(|_| self.has_text(doc)).map(|t| DocumentText { pages: t.pages[pages].to_vec() });
        Ok(RedactionPlan { regions, text })
    }

    /// Như [`Case::redaction_plan`], nhưng Vùng che vẽ tay có thể mang Nhãn che
    /// Con dấu, chữ ký: Vùng này không nới cho vừa chữ, không in Tên nhãn, và
    /// lớp chữ giữ các từ OCR bên dưới.
    pub(crate) fn redaction_plan_with(&self, manual: Vec<LabeledRegion>) -> RedactionPlan {
        self.redaction_plan_with_style(manual, false)
    }

    fn redaction_plan_with_style(&self, manual: Vec<LabeledRegion>, legacy_seals: bool) -> RedactionPlan {
        // Thực thể Giữ lại: không che, chữ vẫn ở lớp chữ.
        let mut entities: Vec<LabeledEntity> = self.entities().into_iter().filter(|e| !e.kept).collect();
        // Che Tên gọi: Lần nhắc của Người chỉ còn phần bị che, họ và tên đệm ở lại
        // trên ảnh và lớp chữ.
        for e in entities.iter_mut().filter(|e| self.covers_given_name(e.entity_type, e.custom_label.as_deref())) {
            e.mentions = e.mentions.iter().map(|m| given_name::covered_part(&self.text, &e.value, m)).collect();
        }
        let mut regions = Vec::new();
        for e in &entities {
            let Some(text) = &e.label else { continue };
            for (index, m) in e.mentions.iter().enumerate() {
                for r in &m.regions {
                    let Some(page) = self.text.pages.get(r.page) else { continue };
                    let padded = r.rect.inflated(MENTION_PADDING_PT, page.width_pt, page.height_pt);
                    let rect = label::fit(&padded, text, page.width_pt);
                    regions.push(
                        LabeledRegion::new(
                            RedactionRegion { page: r.page, rect },
                            Some(text.clone()),
                            Some(MentionRef { entity: e.id, index }),
                        )
                        .with_color(e.color),
                    );
                }
            }
        }
        regions.extend(manual.into_iter().map(|mut r| {
            if (legacy_seals || !r.is_seal())
                && let (Some(text), Some(page)) = (&r.label, self.text.pages.get(r.region.page))
            {
                r.region.rect = label::fit(&r.region.rect, text, page.width_pt);
            }
            r
        }));
        let text = text_layer(&self.text, &entities, &regions, legacy_seals);
        RedactionPlan { regions, text: Some(text) }
    }

    fn attach(&mut self, target: Target, mentions: Vec<Mention>) -> Result<EntityId> {
        let index = match target {
            Target::Existing(id) => self.index_of(id)?,
            Target::New { entity_type, value } => {
                let (index, existing) = self.entity_for_new(entity_type, value, Origin::User);
                // Người dùng vừa chọn che nơi này: Khu vực đang Giữ lại được che lại.
                if existing {
                    self.entities[index].kept = false;
                }
                index
            }
        };
        self.add_in_order(index, mentions);
        let id = self.entities[index].id;
        self.entities.retain(|e| !e.mentions.is_empty());
        Ok(id)
    }

    /// Thêm các Lần nhắc vào Thực thể thứ `index`, giữ thứ tự đọc.
    fn add_in_order(&mut self, index: usize, mentions: Vec<Mention>) {
        let mut all = std::mem::take(&mut self.entities[index].mentions);
        all.extend(mentions);
        all.sort_by_key(|m| self.position(m));
        self.entities[index].mentions = all;
    }

    /// Thêm Thực thể mới (chưa Giữ lại, chưa có Nhãn che tự đặt hay Tên nhãn tuỳ chỉnh) và
    /// trả về nó để người gọi đặt nốt các trường đó.
    fn insert(&mut self, entity_type: EntityType, value: String, mut mentions: Vec<Mention>, origin: Origin) -> &mut Entity {
        let id = EntityId(self.next_id);
        self.next_id += 1;
        mentions.sort_by_key(|m| self.position(m));
        self.entities.push(Entity {
            id,
            entity_type,
            value,
            kept: false,
            origin,
            category: None,
            custom_label: None,
            role: None,
            color: None,
            mentions,
        });
        self.entities.last_mut().expect("vừa thêm")
    }

    /// Chỗ của Thực thể nhận các Lần nhắc của một Thực thể mới: Khu vực đã có ở
    /// cùng nơi (cùng một nơi là một Thực thể, dù đứng sau cơ quan nào và dù Đề
    /// xuất hay người dùng đánh dấu), không thì một Thực thể mới chưa có Lần nhắc.
    /// `true` khi là Thực thể đã có.
    fn entity_for_new(&mut self, entity_type: EntityType, value: String, origin: Origin) -> (usize, bool) {
        if entity_type == EntityType::Jurisdiction {
            let key = value_key(entity_type, &value);
            let same = |e: &Entity| e.entity_type == entity_type && value_key(entity_type, &e.value) == key;
            if let Some(index) = self.entities.iter().position(same) {
                return (index, true);
            }
        }
        self.insert(entity_type, value, Vec::new(), origin);
        (self.entities.len() - 1, false)
    }

    /// Vị trí các Lần nhắc Chưa chắc trên các trang `pages` của Hồ sơ.
    pub fn uncertain_places(&self, pages: &std::ops::Range<usize>) -> Vec<Position> {
        self.needs_review.iter().filter(|p| pages.contains(&p.0)).copied().collect()
    }

    fn first_appearance(&self, e: &Entity) -> Position {
        e.mentions.iter().map(|m| self.position(m)).min().unwrap_or(UNPLACED)
    }

    /// Vị trí của Lần nhắc trong thứ tự đọc. Lần nhắc vẽ tay (không có đoạn ký
    /// tự) đứng ở chỗ từ OCR đầu tiên nằm dưới hoặc sau Vùng che của nó.
    fn position(&self, m: &Mention) -> Position {
        if let Some(s) = m.spans.first() {
            return (s.page, s.word, s.chars.start);
        }
        let Some(r) = m.regions.first() else { return UNPLACED };
        let words = self.text.pages.get(r.page).map_or(&[][..], |p| &p.words[..]);
        (r.page, crate::text::reading_index(words, &r.rect), 0)
    }

    /// Hai Lần nhắc che cùng một chỗ: chung ký tự OCR; hoặc (khi một bên vẽ
    /// tay) có từ OCR của bên kia nằm dưới Vùng che của nó; hoặc (cả hai vẽ
    /// tay) Vùng che giao nhau.
    fn same_place(&self, a: &Mention, b: &Mention) -> bool {
        match (a.spans.is_empty(), b.spans.is_empty()) {
            (false, false) => a.overlaps(b),
            (true, true) => {
                a.regions.iter().any(|x| b.regions.iter().any(|y| x.page == y.page && x.rect.intersects(&y.rect)))
            }
            (true, false) => self.words_under(a, b),
            (false, true) => self.words_under(b, a),
        }
    }

    /// Có từ OCR nào của `spanned` nằm dưới Vùng che của `drawn`.
    fn words_under(&self, drawn: &Mention, spanned: &Mention) -> bool {
        spanned.spans.iter().any(|s| {
            self.text.word(s.page, s.word).is_some_and(|w| {
                drawn.regions.iter().any(|r| r.page == s.page && w.is_under(&r.rect))
            })
        })
    }

    fn validate(&self, m: &Mention) -> Result<()> {
        let ok = !m.spans.is_empty()
            && m.spans.iter().all(|s| {
                self.text
                    .word(s.page, s.word)
                    .is_some_and(|w| s.chars.start < s.chars.end && s.chars.end <= w.text.chars().count())
            });
        if ok { Ok(()) } else { Err(Error::InvalidMention) }
    }
}
