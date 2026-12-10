//! Duyệt một Tài liệu: Hồ sơ, các Vùng che không gắn Thực thể (vẽ tay, hay đặt
//! lên con dấu khi Đề xuất), và lịch sử để Hoàn tác (Undo), Làm lại (Redo) từng
//! thao tác.

use serde::{Deserialize, Serialize};

use crate::{Case, Error, LabeledRegion, RedactionPlan, RedactionRegion, Result};

/// Vùng che không gắn Thực thể nào: người dùng vẽ tay (`id` do giao diện đặt),
/// hay Đề xuất đặt lên một con dấu (`id` dạng `dau-<số>`). Kéo, đổi cỡ, xoá như
/// nhau. JSON phẳng: `{id, page, x, y, width, height, seal}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualRegion {
    pub id: String,
    #[serde(flatten)]
    pub region: RedactionRegion,
    /// Mang Nhãn che Con dấu, chữ ký: Bản đã che in [`SEAL_LABEL`]. Không thì
    /// là ô đen không chữ.
    #[serde(default)]
    pub seal: bool,
}

/// Tên nhãn của Vùng che mang Nhãn che Con dấu, chữ ký (không đánh số).
pub const SEAL_LABEL: &str = "Con dấu, chữ ký";

impl ManualRegion {
    /// Vùng che trong Bản đã che, kèm Tên nhãn nếu có.
    fn labeled(&self) -> LabeledRegion {
        LabeledRegion { region: self.region, label: self.seal.then(|| SEAL_LABEL.to_string()), mention: None }
    }
}

/// Những gì một thao tác Duyệt đổi được.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ReviewState {
    /// `None` khi OCR chưa xong hoặc thất bại: vẫn vẽ Vùng che tay được.
    case: Option<Case>,
    manual_regions: Vec<ManualRegion>,
    /// Chỗ Đề xuất đã đặt Vùng che con dấu (chỗ ban đầu): Đề xuất lại không đặt
    /// thêm ở đó, kể cả khi người dùng đã xoá hay kéo Vùng che đó đi.
    suggested_seals: Vec<RedactionRegion>,
}

impl ReviewState {
    pub fn case(&self) -> Option<&Case> {
        self.case.as_ref()
    }

    pub fn case_mut(&mut self) -> Result<&mut Case> {
        self.case.as_mut().ok_or(Error::NoCase)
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

    /// Xoá hết chỗ che: về như lúc vừa OCR xong (xem [`Case::clear`]), bỏ mọi
    /// Vùng che vẽ tay và con dấu, quên chỗ đã Đề xuất con dấu. OCR chưa xong
    /// hay thất bại thì chỉ có Vùng che vẽ tay, con dấu.
    pub fn clear(&mut self) {
        if let Some(case) = &mut self.case {
            case.clear();
        }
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

    /// Những gì Bản đã che tô đặc: Vùng che vẽ tay cộng các Thực thể. OCR chưa
    /// xong hay thất bại thì chỉ có Vùng che vẽ tay, không có lớp chữ.
    pub fn redaction_plan(&self) -> RedactionPlan {
        let manual: Vec<LabeledRegion> = self.manual_regions.iter().map(ManualRegion::labeled).collect();
        match &self.case {
            Some(case) => case.redaction_plan_with(manual),
            None => RedactionPlan { regions: manual, text: None },
        }
    }

    /// Lấy Vùng che vẽ tay ra (để gắn vào Thực thể).
    pub fn take_manual_region(&mut self, id: &str) -> Result<RedactionRegion> {
        let i = self.manual_regions.iter().position(|r| r.id == id).ok_or_else(|| Error::UnknownRegion(id.into()))?;
        Ok(self.manual_regions.remove(i).region)
    }
}

/// Số bước Hoàn tác giữ lại cho mỗi Tài liệu; bước cũ hơn bị bỏ.
const UNDO_STEPS: usize = 200;

/// Trạng thái Duyệt hiện tại của một Tài liệu kèm lịch sử Hoàn tác. Mỗi bước
/// lưu nguyên trạng thái trước đó; bản sao Hồ sơ dùng chung văn bản OCR nên rẻ.
#[derive(Debug, Default)]
pub struct Review {
    state: ReviewState,
    undo: Vec<ReviewState>,
    redo: Vec<ReviewState>,
}

impl Review {
    pub fn state(&self) -> &ReviewState {
        &self.state
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// OCR xong: Hồ sơ đầu tiên của Tài liệu, chưa có Thực thể nào. Không phải
    /// một bước Hoàn tác.
    pub fn start_case(&mut self, case: Case) {
        self.state.case = Some(case);
    }

    /// Bật, tắt chế độ đánh dấu Dữ liệu chuẩn (cần OCR xong). Chỉ bật được khi
    /// Hồ sơ chưa có Thực thể nào, để Dữ liệu chuẩn không lẫn Lần nhắc đã tự
    /// gắn; Vùng che vẽ tay chưa gắn Thực thể không tính. Không phải một bước
    /// Hoàn tác: đặt cho các trạng thái trong lịch sử, nên Hoàn tác, Làm lại
    /// không đổi chế độ. Riêng khi bật, trạng thái có Thực thể từ trước thì giữ
    /// như cũ: Hoàn tác về đó là ra khỏi chế độ.
    pub fn set_marking_ground_truth(&mut self, on: bool) -> Result<()> {
        if on && self.state.case().ok_or(Error::NoCase)?.has_entities() {
            return Err(Error::CaseHasEntities);
        }
        for state in std::iter::once(&mut self.state).chain(&mut self.undo).chain(&mut self.redo) {
            if let Some(case) = &mut state.case
                && !(on && case.has_entities())
            {
                case.set_marking_ground_truth(on);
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

    /// Hoàn tác bước gần nhất; `false` khi không còn gì để hoàn tác.
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop() else { return false };
        let current = self.restore(previous);
        self.redo.push(current);
        true
    }

    /// Làm lại bước vừa hoàn tác; `false` khi không còn gì để làm lại.
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else { return false };
        let current = self.restore(next);
        self.push_undo(current);
        true
    }

    fn push_undo(&mut self, state: ReviewState) {
        if self.undo.len() == UNDO_STEPS {
            self.undo.remove(0);
        }
        self.undo.push(state);
    }

    /// Về trạng thái `to`, trả lại trạng thái vừa rời. Trạng thái lưu lúc OCR
    /// chưa xong không có Hồ sơ: giữ Hồ sơ hiện có, vì các bước trước khi OCR
    /// xong chỉ đổi Vùng che vẽ tay.
    fn restore(&mut self, mut to: ReviewState) -> ReviewState {
        if to.case.is_none() {
            to.case = self.state.case.clone();
        }
        std::mem::replace(&mut self.state, to)
    }
}
