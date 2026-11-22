//! Duyệt một Tài liệu: Hồ sơ, các Vùng che vẽ tay chưa gắn Thực thể, và lịch
//! sử để Hoàn tác (Undo), Làm lại (Redo) từng thao tác.

use serde::{Deserialize, Serialize};

use crate::{Case, Error, RedactionPlan, RedactionRegion, Result};

/// Vùng che người dùng vẽ tay, chưa gắn vào Thực thể nào. `id` do giao diện đặt.
/// JSON phẳng: `{id, page, x, y, width, height}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualRegion {
    pub id: String,
    #[serde(flatten)]
    pub region: RedactionRegion,
}

/// Những gì một thao tác Duyệt đổi được.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ReviewState {
    /// `None` khi OCR chưa xong hoặc thất bại: vẫn vẽ Vùng che tay được.
    case: Option<Case>,
    manual_regions: Vec<ManualRegion>,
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

    /// Những gì Bản đã che tô đặc: Vùng che vẽ tay cộng các Thực thể. OCR chưa
    /// xong hay thất bại thì chỉ có Vùng che vẽ tay, không có lớp chữ.
    pub fn redaction_plan(&self) -> RedactionPlan {
        let manual: Vec<RedactionRegion> = self.manual_regions.iter().map(|r| r.region).collect();
        match &self.case {
            Some(case) => case.redaction_plan(&manual),
            None => RedactionPlan::from_regions(&manual),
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

    /// OCR xong: Hồ sơ đầu tiên của Tài liệu (đã có Đề xuất nếu mở với "Tự đề
    /// xuất khi mở"). Không phải một bước Hoàn tác.
    pub fn start_case(&mut self, case: Case) {
        self.state.case = Some(case);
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
