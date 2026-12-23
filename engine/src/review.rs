//! Duyệt một Hồ sơ: Hồ sơ, các Vùng che không gắn Thực thể (vẽ tay, hay đặt lên
//! con dấu khi Đề xuất), và một lịch sử chung cho mọi Tài liệu để Hoàn tác (Undo),
//! Làm lại (Redo) từng thao tác.

use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::case::{Position, page_after_removal};
use crate::{Case, DocumentId, DocumentText, Error, LabeledRegion, PageInfo, PersonRedaction, RedactionPlan, RedactionRegion, Result};

/// Vùng che không gắn Thực thể nào: người dùng vẽ tay (`id` do giao diện đặt),
/// hay Đề xuất đặt lên một con dấu (`id` dạng `dau-<số>`). Kéo, đổi cỡ, xoá như
/// nhau. JSON phẳng: `{id, page, x, y, width, height, seal}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualRegion {
    pub id: String,
    #[serde(flatten)]
    pub region: RedactionRegion,
    /// Mang Nhãn che Con dấu, chữ ký: Bản đã che tẩy mực đỏ trong vùng thành màu
    /// giấy (chữ đen bên dưới vẫn đọc được), không in chữ. Không thì là ô đen
    /// không chữ.
    #[serde(default)]
    pub seal: bool,
}

/// Tên của Nhãn che Con dấu, chữ ký (không đánh số, không in lên Bản đã che).
pub const SEAL_LABEL: &str = "Con dấu, chữ ký";

impl ManualRegion {
    /// Vùng che trong Bản đã che; Vùng con dấu mang `SEAL_LABEL` để nhận ra
    /// (không in lên ảnh).
    fn labeled(&self) -> LabeledRegion {
        LabeledRegion::new(self.region, self.seal.then(|| SEAL_LABEL.to_string()), None)
    }
}

/// Những gì một thao tác Duyệt đổi được. Vùng che tính theo trang của Hồ sơ.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ReviewState {
    /// Luôn có: Tài liệu chưa OCR xong (hay OCR thất bại) vẫn giữ chỗ trong Hồ
    /// sơ, trang không có chữ, vẫn vẽ Vùng che tay được.
    case: Case,
    manual_regions: Vec<ManualRegion>,
    /// Chỗ Đề xuất đã đặt Vùng che con dấu (chỗ ban đầu): Đề xuất lại không đặt
    /// thêm ở đó, kể cả khi người dùng đã xoá hay kéo Vùng che đó đi.
    suggested_seals: Vec<RedactionRegion>,
}

impl ReviewState {
    pub fn case(&self) -> &Case {
        &self.case
    }

    pub fn case_mut(&mut self) -> &mut Case {
        &mut self.case
    }

    pub fn manual_regions(&self) -> &[ManualRegion] {
        &self.manual_regions
    }

    pub fn add_manual_region(&mut self, region: ManualRegion) {
        self.manual_regions.push(region);
    }

    /// Kéo, đổi cỡ Vùng che vẽ tay cùng `id`.
    pub fn update_manual_region(&mut self, region: ManualRegion) {
        if let Some(r) = self.manual_regions.iter_mut().find(|r| r.id == region.id) {
            *r = region;
        }
    }

    pub fn remove_manual_region(&mut self, id: &str) {
        self.manual_regions.retain(|r| r.id != id);
    }

    /// Đề xuất con dấu: đặt Vùng che Con dấu, chữ ký lên các con dấu `seals` tìm
    /// được trên ảnh trang. Bỏ con dấu mà phần lớn đã nằm dưới một Vùng che (vẽ
    /// tay hay của Lần nhắc), và chỗ đã từng Đề xuất con dấu.
    pub fn suggest_seals(&mut self, seals: Vec<RedactionRegion>) {
        let covered: Vec<RedactionRegion> = self.redaction_plan().regions.into_iter().map(|r| r.region).collect();
        for seal in seals {
            let under = |r: &RedactionRegion| r.page == seal.page && seal.rect.share_covered_by(&r.rect) >= 0.5;
            if covered.iter().chain(&self.suggested_seals).any(under) {
                continue;
            }
            let id = (1..).map(|n| format!("dau-{n}")).find(|id| self.manual_regions.iter().all(|r| &r.id != id));
            let id = id.expect("luôn có số chưa dùng");
            self.manual_regions.push(ManualRegion { id, region: seal, seal: true });
            self.suggested_seals.push(seal);
        }
    }

    /// Xoá hết chỗ che trên cả Hồ sơ: về như lúc vừa OCR xong (xem
    /// [`Case::clear`]), bỏ mọi Vùng che vẽ tay và con dấu, quên chỗ đã Đề xuất
    /// con dấu.
    pub fn clear(&mut self) {
        self.case.clear();
        self.manual_regions.clear();
        self.suggested_seals.clear();
    }

    /// Còn gì để Xoá hết chỗ che: Thực thể, Vùng che, hay chỗ người dùng đã xoá.
    /// Tính từ chính [`ReviewState::clear`], để thứ gì cần quên thêm sau này
    /// cũng được tính.
    pub fn can_clear(&self) -> bool {
        let mut cleared = self.clone();
        cleared.clear();
        cleared != *self
    }

    /// Những gì Bản đã che xử lý, trên cả Hồ sơ (trang của Hồ sơ): Vùng che vẽ
    /// tay cộng các Thực thể.
    pub fn redaction_plan(&self) -> RedactionPlan {
        self.case.redaction_plan_with(self.labeled_manual_regions())
    }

    /// Kế hoạch xuất Bản đã che của Tài liệu `doc` (xem
    /// [`Case::redaction_plan_for`]): Tài liệu chưa có văn bản OCR thì chỉ có Vùng
    /// che vẽ tay, không có lớp chữ.
    pub fn redaction_plan_for(&self, doc: DocumentId) -> Result<RedactionPlan> {
        self.case.document_plan(doc, self.labeled_manual_regions())
    }

    /// Vân tay đã lưu có khớp kế hoạch xuất hiện tại của Tài liệu `doc` không,
    /// nhận cả vân tay theo cách tính cũ cho Vùng che Con dấu, chữ ký (tô đặc,
    /// in Tên nhãn, bỏ chữ dưới vùng), để hồ sơ đã xuất trước bản tẩy mực đỏ
    /// không bị báo "đã sửa sau lần xuất" oan.
    pub fn matches_export_for(&self, doc: DocumentId, stored: &str) -> bool {
        let legacy = || {
            self.case
                .legacy_seal_document_plan(doc, self.labeled_manual_regions())
                .is_ok_and(|p| p.matches_export(stored))
        };
        self.redaction_plan_for(doc).is_ok_and(|p| p.matches_export(stored)) || legacy()
    }

    /// Vân tay đã lưu có khớp cách tính cũ cho Vùng che Con dấu, chữ ký không
    /// (chỉ xét kế hoạch cũ, bỏ qua kế hoạch hiện tại): dùng khi mở Hồ sơ để
    /// nâng vân tay cũ lên cách tính mới.
    pub fn matches_legacy_seal_export(&self, doc: DocumentId, stored: &str) -> bool {
        self.case
            .legacy_seal_document_plan(doc, self.labeled_manual_regions())
            .is_ok_and(|p| p.matches_export(stored))
    }

    fn labeled_manual_regions(&self) -> Vec<LabeledRegion> {
        self.manual_regions.iter().map(ManualRegion::labeled).collect()
    }

    /// Dấu vân tay những gì thấy được khi Duyệt Tài liệu `doc`: Bản đã che
    /// (kể cả Vùng che vẽ tay), chỗ Chưa chắc, chỗ Giữ lại và Cách che Người
    /// của Hồ sơ. Đổi Cách che Người thì mọi Tài liệu có Người đều đổi theo.
    pub(crate) fn visible_fingerprint(
        &self,
        doc: DocumentId,
    ) -> Option<(String, Vec<Position>, Vec<RedactionRegion>, PersonRedaction)> {
        let pages = self.case.document_pages(doc).ok()?;
        let output = self.redaction_plan_for(doc).ok()?.fingerprint();
        let kept: Vec<RedactionRegion> =
            self.case.kept_regions().into_iter().map(|r| r.region).filter(|r| pages.contains(&r.page)).collect();
        Some((output, self.case.uncertain_places(&pages), kept, self.case.person_redaction()))
    }

    /// Các trang `gone` vừa bị gỡ khỏi Hồ sơ: bỏ Vùng che vẽ tay và chỗ đã Đề
    /// xuất con dấu trên đó, đánh số lại trang phía sau.
    fn forget_pages(&mut self, gone: Range<usize>) {
        let renumber = |r: &mut RedactionRegion| match page_after_removal(r.page, &gone) {
            Some(page) => {
                r.page = page;
                true
            }
            None => false,
        };
        self.manual_regions.retain_mut(|r| renumber(&mut r.region));
        self.suggested_seals.retain_mut(renumber);
    }

    /// Gỡ Tài liệu `doc` khỏi trạng thái Duyệt (xem [`Case::remove_document`]),
    /// cùng Vùng che vẽ tay và chỗ đã Đề xuất con dấu trên trang của nó. Không
    /// Hoàn tác được (lịch sử nằm ở [`Review`]).
    pub fn remove_document(&mut self, doc: DocumentId) -> Result<()> {
        let gone = self.case.document_pages(doc)?;
        self.case.remove_document(doc)?;
        self.forget_pages(gone);
        Ok(())
    }

    /// Lấy Vùng che vẽ tay ra (để gắn vào Thực thể).
    pub fn take_manual_region(&mut self, id: &str) -> Result<RedactionRegion> {
        let i = self.manual_regions.iter().position(|r| r.id == id).ok_or_else(|| Error::UnknownRegion(id.into()))?;
        Ok(self.manual_regions.remove(i).region)
    }
}

/// Số bước Hoàn tác giữ lại cho mỗi Hồ sơ; bước cũ hơn bị bỏ.
const UNDO_STEPS: usize = 200;

/// Trạng thái Duyệt hiện tại của một Hồ sơ kèm lịch sử Hoàn tác chung cho mọi
/// Tài liệu. Mỗi bước lưu nguyên trạng thái trước đó; bản sao Hồ sơ dùng chung
/// văn bản OCR nên rẻ. Lịch sử Hoàn tác không ghi ra JSON: kho không lưu lịch sử
/// (ADR-0003), mở lại Hồ sơ là mở `state`.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Review {
    state: ReviewState,
    #[serde(skip)]
    undo: Vec<ReviewState>,
    #[serde(skip)]
    redo: Vec<ReviewState>,
}

impl Review {
    pub fn new(case: Case) -> Self {
        Self { state: ReviewState { case, ..ReviewState::default() }, undo: Vec::new(), redo: Vec::new() }
    }

    /// Dựng lại Duyệt từ trạng thái đã lưu trong kho (ticket 31): lịch sử Hoàn
    /// tác trống, như vừa mở app.
    pub fn from_state(state: ReviewState) -> Self {
        Self { state, undo: Vec::new(), redo: Vec::new() }
    }

    pub fn state(&self) -> &ReviewState {
        &self.state
    }

    /// Trạng thái Duyệt để sửa trực tiếp, không qua một bước Hoàn tác: chỉ
    /// dùng khi dựng lại từ kho (thêm Tài liệu còn thiếu sau khi tắt app giữa
    /// chừng), vì lịch sử Hoàn tác không lưu trong kho.
    pub fn state_mut(&mut self) -> &mut ReviewState {
        &mut self.state
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Thêm Tài liệu chưa có văn bản OCR vào cuối Hồ sơ (xem
    /// [`Case::add_document_awaiting_ocr`]). Không phải một bước Hoàn tác.
    pub fn add_document_awaiting_ocr(&mut self, name: impl Into<String>, pages: &[PageInfo]) -> Result<DocumentId> {
        self.state.case.add_document_awaiting_ocr(name, pages)
    }

    /// OCR xong Tài liệu `doc` (xem [`Case::set_document_text`]). Không phải một
    /// bước Hoàn tác: Hoàn tác về trạng thái lưu trước đó vẫn giữ văn bản OCR.
    pub fn set_document_text(&mut self, doc: DocumentId, text: DocumentText) -> Result<()> {
        self.state.case.set_document_text(doc, text)
    }

    /// Gỡ Tài liệu `doc` khỏi Hồ sơ (xem [`Case::remove_document`]), cùng Vùng
    /// che vẽ tay và chỗ đã Đề xuất con dấu trên trang của nó. Không Hoàn tác
    /// được: lịch sử Hoàn tác bị xoá, vì các trạng thái trong đó còn Tài liệu này.
    pub fn remove_document(&mut self, doc: DocumentId) -> Result<()> {
        self.state.remove_document(doc)?;
        self.undo.clear();
        self.redo.clear();
        Ok(())
    }

    /// Bật, tắt chế độ đánh dấu Dữ liệu chuẩn. Chỉ bật được trong Hồ sơ có đúng
    /// một Tài liệu, đã OCR xong, chưa có Thực thể nào, để Dữ liệu chuẩn không
    /// lẫn Lần nhắc đã tự gắn; Vùng che vẽ tay chưa gắn Thực thể không tính.
    /// Không phải một bước Hoàn tác: đặt cho các trạng thái trong lịch sử, nên
    /// Hoàn tác, Làm lại không đổi chế độ. Riêng khi bật, trạng thái có Thực thể
    /// từ trước thì giữ như cũ: Hoàn tác về đó là ra khỏi chế độ.
    pub fn set_marking_ground_truth(&mut self, on: bool) -> Result<()> {
        if on {
            let case = &self.state.case;
            case.check_one_document()?;
            if !case.documents().iter().all(|d| d.has_text) {
                return Err(Error::NoOcrText);
            }
            if case.has_entities() {
                return Err(Error::CaseHasEntities);
            }
        }
        for state in std::iter::once(&mut self.state).chain(&mut self.undo).chain(&mut self.redo) {
            if !(on && state.case.has_entities()) {
                state.case.set_marking_ground_truth(on);
            }
        }
        Ok(())
    }

    /// Một thao tác Duyệt. Có đổi gì thì thành một bước Hoàn tác và bỏ phần
    /// Làm lại; lỗi thì bỏ luôn phần đã làm trước khi lỗi, không thành bước.
    pub fn change<T>(&mut self, action: impl FnOnce(&mut ReviewState) -> Result<T>) -> Result<T> {
        let before = self.state.clone();
        match action(&mut self.state) {
            Ok(out) => {
                if self.state != before {
                    self.push_undo(before);
                    self.redo.clear();
                }
                Ok(out)
            }
            Err(e) => {
                self.state = before;
                Err(e)
            }
        }
    }

    /// Hoàn tác bước gần nhất, trả về các Tài liệu có Bản đã che đổi theo (để
    /// giao diện chuyển sang đó); `None` khi không còn gì để hoàn tác.
    pub fn undo(&mut self) -> Option<Vec<DocumentId>> {
        let previous = self.undo.pop()?;
        let current = self.restore(previous);
        let changed = self.changed_since(&current);
        self.redo.push(current);
        Some(changed)
    }

    /// Làm lại bước vừa hoàn tác, trả về các Tài liệu có Bản đã che đổi theo;
    /// `None` khi không còn gì để làm lại.
    pub fn redo(&mut self) -> Option<Vec<DocumentId>> {
        let next = self.redo.pop()?;
        let current = self.restore(next);
        let changed = self.changed_since(&current);
        self.push_undo(current);
        Some(changed)
    }

    /// Các Tài liệu mà trạng thái hiện tại khác `before` ở chỗ thấy được khi
    /// Duyệt Tài liệu đó (xem [`ReviewState::visible_fingerprint`]).
    fn changed_since(&self, before: &ReviewState) -> Vec<DocumentId> {
        let seen = |s: &ReviewState, doc| s.visible_fingerprint(doc);
        let docs = self.state.case.documents().into_iter().map(|d| d.id);
        docs.filter(|&doc| seen(&self.state, doc) != seen(before, doc)).collect()
    }

    fn push_undo(&mut self, state: ReviewState) {
        if self.undo.len() == UNDO_STEPS {
            self.undo.remove(0);
        }
        self.undo.push(state);
    }

    /// Về trạng thái `to`, trả lại trạng thái vừa rời. Thêm Tài liệu và OCR không
    /// phải bước Hoàn tác: `to` nhận các Tài liệu thêm vào, hay OCR xong, sau khi
    /// nó được lưu.
    fn restore(&mut self, mut to: ReviewState) -> ReviewState {
        to.case.catch_up_documents(&self.state.case);
        std::mem::replace(&mut self.state, to)
    }
}
