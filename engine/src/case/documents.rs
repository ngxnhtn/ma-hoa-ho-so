//! Các Tài liệu của Hồ sơ. Hồ sơ đọc các Tài liệu nối tiếp nhau, theo thứ tự
//! thêm vào: trang của Hồ sơ là trang các Tài liệu nối lại (Tài liệu thứ hai bắt
//! đầu ngay sau trang cuối của Tài liệu thứ nhất). Mọi Lần nhắc, Vùng che và vị
//! trí trong Hồ sơ tính theo trang của Hồ sơ, nên Che đồng loạt, thứ tự xuất hiện
//! và Tên nhãn tự chạy trên cả Hồ sơ.

use std::ops::Range;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::{Case, UNPLACED};
use crate::{DocumentText, Error, Mention, PageInfo, PageText, Result};

/// `Arc<T>` ghi ra JSON như `T` (serde không derive cho Arc mặc định).
pub(crate) mod arc_text {
    use std::sync::Arc;

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::super::super::DocumentText;

    pub(crate) fn serialize<S: Serializer>(text: &Arc<DocumentText>, s: S) -> Result<S::Ok, S::Error> {
        (**text).serialize(s)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Arc<DocumentText>, D::Error> {
        Ok(Arc::new(DocumentText::deserialize(d)?))
    }
}

/// Số trang mới của trang `page` sau khi các trang `gone` bị gỡ khỏi Hồ sơ;
/// `None` khi chính nó bị gỡ.
pub(crate) fn page_after_removal(page: usize, gone: &Range<usize>) -> Option<usize> {
    match page {
        p if gone.contains(&p) => None,
        p if p >= gone.end => Some(p - gone.len()),
        p => Some(p),
    }
}

/// Chỉ tới một Tài liệu của Hồ sơ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DocumentId(pub u64);

/// Một Tài liệu của Hồ sơ, như [`Case::documents`] trả về.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CaseDocument {
    pub id: DocumentId,
    /// Tên file, ghi trong Bảng đối chiếu.
    pub name: String,
    /// Các trang của Tài liệu, tính theo trang của Hồ sơ.
    pub pages: Range<usize>,
    /// Đã có văn bản OCR. Chưa có (OCR chưa xong hay thất bại) thì trang của nó
    /// không có chữ nào: chỉ vẽ Vùng che tay được.
    pub has_text: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct DocumentEntry {
    pub(super) id: DocumentId,
    pub(super) name: String,
    pub(super) pages: usize,
    pub(super) has_text: bool,
}

impl Default for Case {
    fn default() -> Self {
        Self::empty()
    }
}

impl Case {
    /// Hồ sơ chưa có Tài liệu nào.
    pub fn empty() -> Self {
        Self::with_text(DocumentText::default(), Vec::new())
    }

    /// Thêm một Tài liệu đã OCR xong vào cuối Hồ sơ, rồi Che đồng loạt các
    /// Thực thể đã có vào nó (trừ khi đang đánh dấu Dữ liệu chuẩn, khi đó chỉ
    /// dùng được với Hồ sơ chưa có Tài liệu nào).
    pub fn add_document(&mut self, name: impl Into<String>, text: DocumentText) -> Result<DocumentId> {
        let id = self.push_document(name.into(), text.normalized().pages, true)?;
        self.propagate_after_new_entity();
        self.check_wanted();
        Ok(id)
    }

    /// Thêm một Tài liệu chưa có văn bản OCR vào cuối Hồ sơ, để nó giữ chỗ theo
    /// thứ tự thêm vào trong lúc OCR; `pages`: các trang của file PDF. Khi OCR xong
    /// thì gọi [`Case::set_document_text`].
    pub fn add_document_awaiting_ocr(&mut self, name: impl Into<String>, pages: &[PageInfo]) -> Result<DocumentId> {
        let pages = pages.iter().map(|p| PageText { width_pt: p.width_pt, height_pt: p.height_pt, words: Vec::new() });
        self.push_document(name.into(), pages.collect(), false)
    }

    /// OCR xong một Tài liệu chưa có văn bản: gắn văn bản vào, rồi Che đồng loạt
    /// các Thực thể đã có vào nó (trừ khi đang đánh dấu Dữ liệu chuẩn).
    pub fn set_document_text(&mut self, doc: DocumentId, text: DocumentText) -> Result<()> {
        let range = self.document_pages(doc)?;
        let entry = self.entry(doc)?;
        if entry.has_text {
            return Err(Error::DocumentHasText);
        }
        let text = text.normalized();
        if text.pages.len() != range.len() {
            return Err(Error::PageCountMismatch { expected: range.len(), got: text.pages.len() });
        }
        Arc::make_mut(&mut self.text).pages.splice(range, text.pages);
        self.entry_mut(doc)?.has_text = true;
        self.propagate_after_new_entity();
        self.check_wanted();
        Ok(())
    }

    /// Gỡ Tài liệu: bỏ trang, Lần nhắc, chỗ đã xoá và chỗ Chưa chắc của nó;
    /// Thực thể không còn Lần nhắc ở Tài liệu nào thì mất theo. Trang các Tài
    /// liệu sau nó đánh số lại, nên Tên nhãn có thể đánh số lại. Khi Duyệt thì
    /// gọi qua [`crate::Review::remove_document`] (cả Vùng che vẽ tay, lịch sử).
    pub(crate) fn remove_document(&mut self, doc: DocumentId) -> Result<()> {
        let gone = self.document_pages(doc)?;
        let renumber = |p: usize| if p == UNPLACED.0 { p } else { page_after_removal(p, &gone).unwrap_or(p) };
        let on_gone = |m: &Mention| {
            m.spans.iter().map(|s| s.page).chain(m.regions.iter().map(|r| r.page)).any(|p| gone.contains(&p))
        };
        let keep = |mentions: &mut Vec<Mention>| {
            mentions.retain(|m| !on_gone(m));
            for m in mentions.iter_mut() {
                m.map_pages(renumber);
            }
        };
        for e in &mut self.entities {
            keep(&mut e.mentions);
        }
        self.entities.retain(|e| !e.mentions.is_empty());
        keep(&mut self.rejected);
        for places in [&mut self.needs_review, &mut self.confirmed] {
            *places = places.iter().filter(|p| !gone.contains(&p.0)).map(|&(p, w, c)| (renumber(p), w, c)).collect();
        }
        Arc::make_mut(&mut self.text).pages.drain(gone);
        self.documents.retain(|d| d.id != doc);
        Ok(())
    }

    /// Trạng thái cũ (trong lịch sử Hoàn tác) nhận các Tài liệu thêm vào, hay OCR
    /// xong, ở `current` sau khi nó được lưu, rồi Che đồng loạt vào chúng (trừ
    /// khi đang đánh dấu Dữ liệu chuẩn). Các Tài liệu của trạng thái cũ luôn là
    /// phần đầu các Tài liệu của `current`: gỡ Tài liệu thì lịch sử bị xoá.
    pub(crate) fn catch_up_documents(&mut self, current: &Case) {
        let mut changed = false;
        for d in current.documents() {
            let newer = &current.text.pages[d.pages.clone()];
            match self.documents().into_iter().find(|o| o.id == d.id) {
                None => {
                    self.documents.push(DocumentEntry {
                        id: d.id,
                        name: d.name,
                        pages: d.pages.len(),
                        has_text: d.has_text,
                    });
                    Arc::make_mut(&mut self.text).pages.extend_from_slice(newer);
                    changed |= d.has_text;
                }
                Some(old) if d.has_text && !old.has_text => {
                    Arc::make_mut(&mut self.text).pages.splice(old.pages, newer.iter().cloned());
                    self.entry_mut(d.id).expect("vừa tìm thấy").has_text = true;
                    changed = true;
                }
                Some(_) => {}
            }
        }
        self.next_document = self.next_document.max(current.next_document);
        if changed {
            self.propagate_after_new_entity();
            self.check_wanted();
        }
    }

    /// Các Tài liệu của Hồ sơ, theo thứ tự thêm vào.
    pub fn documents(&self) -> Vec<CaseDocument> {
        let mut start = 0;
        self.documents
            .iter()
            .map(|d| {
                let pages = start..start + d.pages;
                start = pages.end;
                CaseDocument { id: d.id, name: d.name.clone(), pages, has_text: d.has_text }
            })
            .collect()
    }

    /// Các trang của Tài liệu `doc`, tính theo trang của Hồ sơ.
    pub fn document_pages(&self, doc: DocumentId) -> Result<Range<usize>> {
        self.documents().into_iter().find(|d| d.id == doc).map(|d| d.pages).ok_or(Error::UnknownDocument(doc))
    }

    /// Tài liệu `doc` có trong Hồ sơ và đã có văn bản OCR.
    pub fn has_text(&self, doc: DocumentId) -> bool {
        self.entry(doc).is_ok_and(|d| d.has_text)
    }

    /// Văn bản OCR của riêng Tài liệu `doc`, trang đánh số từ 0 như trong file
    /// của nó. Chưa có văn bản OCR thì báo [`Error::NoOcrText`].
    pub fn document_text(&self, doc: DocumentId) -> Result<DocumentText> {
        let pages = self.document_pages(doc)?;
        if !self.has_text(doc) {
            return Err(Error::NoOcrText);
        }
        Ok(DocumentText { pages: self.text.pages[pages].to_vec() })
    }

    /// Các trang của Tài liệu chứa trang `page` của Hồ sơ (rỗng khi không có).
    pub(super) fn pages_of_document_at(&self, page: usize) -> Range<usize> {
        self.documents().into_iter().map(|d| d.pages).find(|r| r.contains(&page)).unwrap_or(page..page)
    }

    /// Trang đầu của mỗi Tài liệu sau Tài liệu đầu tiên: tìm kiếm không khớp
    /// một cụm nằm vắt qua hai Tài liệu.
    pub(super) fn document_starts(&self) -> Vec<usize> {
        self.documents().into_iter().skip(1).map(|d| d.pages.start).collect()
    }

    fn push_document(&mut self, name: String, pages: Vec<PageText>, has_text: bool) -> Result<DocumentId> {
        if self.marking_ground_truth && !self.documents.is_empty() {
            return Err(Error::GroundTruthNeedsOneDocument);
        }
        let id = DocumentId(self.next_document);
        self.next_document += 1;
        self.documents.push(DocumentEntry { id, name, pages: pages.len(), has_text });
        Arc::make_mut(&mut self.text).pages.extend(pages);
        Ok(id)
    }

    fn entry(&self, doc: DocumentId) -> Result<&DocumentEntry> {
        self.documents.iter().find(|d| d.id == doc).ok_or(Error::UnknownDocument(doc))
    }

    fn entry_mut(&mut self, doc: DocumentId) -> Result<&mut DocumentEntry> {
        self.documents.iter_mut().find(|d| d.id == doc).ok_or(Error::UnknownDocument(doc))
    }
}
