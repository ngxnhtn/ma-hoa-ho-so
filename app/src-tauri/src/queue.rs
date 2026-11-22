//! Hàng đợi OCR: các Tài liệu mở cùng lúc được OCR lần lượt theo thứ tự mở
//! (OCR một Tài liệu đã dùng hết các nhân CPU, chạy song song không nhanh hơn).

use std::collections::VecDeque;

use serde::Serialize;

/// Trạng thái hàng đợi để báo giao diện.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct QueueView<Id> {
    /// Tài liệu đang OCR.
    pub running: Option<Id>,
    /// Tài liệu đang chờ, theo thứ tự sẽ chạy.
    pub waiting: Vec<Id>,
}

#[derive(Debug)]
pub struct OcrQueue<Id> {
    running: Option<Id>,
    waiting: VecDeque<Id>,
}

impl<Id> Default for OcrQueue<Id> {
    fn default() -> Self {
        Self { running: None, waiting: VecDeque::new() }
    }
}

impl<Id: Copy + PartialEq> OcrQueue<Id> {
    /// Thêm vào cuối hàng. Trả về Tài liệu cần bắt đầu OCR ngay (khi hàng đang rảnh).
    pub fn push(&mut self, id: Id) -> Option<Id> {
        self.waiting.push_back(id);
        self.start_next()
    }

    /// Tài liệu đang OCR đã xong (thành công hay lỗi). Trả về Tài liệu tiếp
    /// theo cần bắt đầu.
    pub fn finish(&mut self, id: Id) -> Option<Id> {
        if self.running == Some(id) {
            self.running = None;
        }
        self.start_next()
    }

    /// Bỏ Tài liệu khỏi hàng (đóng tab); người gọi tự huỷ lượt OCR đang chạy
    /// của nó. Trả về Tài liệu tiếp theo cần bắt đầu, nếu Tài liệu bị bỏ đang chạy.
    pub fn remove(&mut self, id: Id) -> Option<Id> {
        self.waiting.retain(|w| *w != id);
        self.finish(id)
    }

    pub fn view(&self) -> QueueView<Id> {
        QueueView { running: self.running, waiting: self.waiting.iter().copied().collect() }
    }

    fn start_next(&mut self) -> Option<Id> {
        if self.running.is_some() {
            return None;
        }
        self.running = self.waiting.pop_front();
        self.running
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(q: &OcrQueue<u32>) -> (Option<u32>, Vec<u32>) {
        let v = q.view();
        (v.running, v.waiting)
    }

    #[test]
    fn the_first_document_starts_at_once_and_the_others_wait_in_order() {
        let mut q = OcrQueue::default();

        assert_eq!(q.push(1), Some(1));
        assert_eq!(q.push(2), None);
        assert_eq!(q.push(3), None);

        assert_eq!(view(&q), (Some(1), vec![2, 3]));
    }

    #[test]
    fn when_a_document_finishes_or_fails_the_next_one_starts() {
        let mut q = OcrQueue::default();
        q.push(1);
        q.push(2);

        assert_eq!(q.finish(1), Some(2));
        assert_eq!(view(&q), (Some(2), vec![]));
        assert_eq!(q.finish(2), None);
        assert_eq!(view(&q), (None, vec![]));
        assert_eq!(q.push(3), Some(3), "hàng rảnh thì Tài liệu mới chạy ngay");
    }

    #[test]
    fn closing_a_waiting_document_drops_it_and_closing_the_running_one_starts_the_next() {
        let mut q = OcrQueue::default();
        for id in [1, 2, 3, 4] {
            q.push(id);
        }

        assert_eq!(q.remove(3), None);
        assert_eq!(view(&q), (Some(1), vec![2, 4]));
        assert_eq!(q.remove(1), Some(2));
        assert_eq!(view(&q), (Some(2), vec![4]));
    }

    #[test]
    fn a_cancelled_document_finishing_late_changes_nothing() {
        let mut q = OcrQueue::default();
        q.push(1);
        q.push(2);
        q.push(3);
        q.remove(1);

        // Luồng OCR của Tài liệu 1 dừng sau khi Tài liệu 2 đã chạy.
        assert_eq!(q.finish(1), None);
        assert_eq!(view(&q), (Some(2), vec![3]));
    }
}
