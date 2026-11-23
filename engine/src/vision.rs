//! Apple Vision: engine OCR có sẵn trong macOS, chạy hoàn toàn trên máy.
//! Vision trả chữ theo dòng; khung từng từ lấy bằng cách hỏi khung của đoạn
//! chữ ứng với từ đó trong dòng. Trên hệ điều hành khác không tạo được.

// Phần xếp dòng, chia khung dưới đây chỉ dùng trên macOS.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

#[cfg(target_os = "macos")]
pub use macos::AppleVision;
#[cfg(not(target_os = "macos"))]
pub use other::AppleVision;

use crate::Rect;

/// Một dòng Vision đọc được: khung cả dòng và các từ (chữ, khung), điểm PDF.
struct Line {
    bbox: Rect,
    confidence: f32,
    words: Vec<(String, Rect)>,
}

/// Xếp các dòng theo thứ tự đọc. Vision không bảo đảm thứ tự: với phần đầu
/// bản án chia hai cột (tên Tòa án, số bản án bên trái; quốc hiệu, ngày bên
/// phải), nó có thể đọc cột trái, rồi thân bài, rồi mới tới cột phải. Ở đây,
/// như Tesseract, mỗi khối hai cột được đọc hết cột trái rồi tới cột phải.
///
/// Khối hai cột bắt đầu ở hai dòng cùng độ cao, đứng tách nhau trái phải
/// (phần đầu, khối chữ ký), và gồm cả các dòng tiếp theo nằm gọn một bên cột.
/// Gặp dòng vắt qua cả hai cột (thân bài) thì khối kết thúc.
fn reading_order(mut lines: Vec<Line>) -> Vec<Line> {
    lines.sort_by(|a, b| a.bbox.y.total_cmp(&b.bbox.y));
    // Ranh giới hai cột của mỗi dòng có dòng đứng cạnh nó.
    let splits: Vec<Option<f32>> = (0..lines.len())
        .map(|i| {
            let a = &lines[i].bbox;
            lines.iter().map(|l| &l.bbox).find(|b| side_by_side(a, b)).map(|b| {
                let (left, right) = if a.x < b.x { (a, b) } else { (b, a) };
                (left.right() + right.x) / 2.0
            })
        })
        .collect();

    let mut out = Vec::with_capacity(lines.len());
    let mut block: Vec<Line> = Vec::new();
    let mut split: Option<f32> = None;
    for (line, own) in lines.into_iter().zip(splits) {
        let one_side = |x: f32| line.bbox.right() < x || line.bbox.x > x;
        match (own, split) {
            (Some(x), _) => split = Some(split.unwrap_or(x)),
            (None, Some(x)) if one_side(x) => {}
            _ => {
                flush(&mut block, &mut out, split.take());
                out.push(line);
                continue;
            }
        }
        block.push(line);
    }
    flush(&mut block, &mut out, split);
    out
}

/// Hai dòng cùng độ cao (chồng nhau quá nửa chiều cao) và không chồng nhau
/// theo chiều ngang.
fn side_by_side(a: &Rect, b: &Rect) -> bool {
    let overlap = a.bottom().min(b.bottom()) - a.y.max(b.y);
    overlap > a.height.min(b.height) / 2.0 && (a.right() < b.x || b.right() < a.x)
}

/// Một khối hai cột: cột trái trước, mỗi cột từ trên xuống.
fn flush(block: &mut Vec<Line>, out: &mut Vec<Line>, split: Option<f32>) {
    if let Some(x) = split {
        block.sort_by_key(|l| l.bbox.x > x); // sắp xếp ổn định: giữ thứ tự trên xuống
    }
    out.append(block);
}

/// Khung ước theo vị trí của đoạn `start..end` (đơn vị UTF-16) trong dòng dài
/// `len`, khi Vision không trả khung cho một từ: thà che rộng còn hơn bỏ sót từ.
fn share_of(line: &Rect, start: usize, end: usize, len: usize) -> Rect {
    let len = len.max(1) as f32;
    Rect {
        x: line.x + line.width * start as f32 / len,
        width: line.width * (end - start) as f32 / len,
        ..*line
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::io::Cursor;

    use image::GrayImage;
    use objc2::AnyThread;
    use objc2::rc::{Retained, autoreleasepool};
    use objc2_core_foundation::CGRect;
    use objc2_foundation::{NSArray, NSData, NSDictionary, NSProcessInfo, NSRange, NSString};
    use objc2_vision::{
        VNImageRequestHandler, VNRecognizeTextRequest, VNRecognizeTextRequestRevision3, VNRequest,
        VNRequestTextRecognitionLevel,
    };
    use unicode_normalization::UnicodeNormalization;

    use super::{Line, reading_order, share_of};
    use crate::{Error, OcrEngine, Rect, Result, Word};

    /// Đổi khi cách đọc kết quả Vision đổi (thứ tự đọc, tách từ), để không
    /// dùng lại kết quả OCR đã lưu của cách cũ.
    const VERSION: u32 = 2;

    /// OCR bằng Apple Vision: revision 3, chế độ accurate, tiếng Việt, không tự
    /// sửa chính tả (đo trên 6 Tài liệu mẫu: bật lên không phủ thêm mà chậm gấp
    /// đôi; xem `docs/research/so-sanh-tesseract-va-apple-vision.md`).
    pub struct AppleVision {
        /// Mã ngôn ngữ tiếng Việt mà Vision trên máy này nhận (ví dụ "vi-VT").
        language: String,
    }

    impl AppleVision {
        /// Lỗi khi Vision trên máy này không đọc được tiếng Việt (macOS cũ).
        pub fn new() -> Result<Self> {
            autoreleasepool(|_| {
                let languages = unsafe { request().supportedRecognitionLanguagesAndReturnError() }
                    .map_err(|e| Error::Ocr(format!("Apple Vision: {}", e.localizedDescription())))?;
                let language = languages
                    .iter()
                    .map(|l| l.to_string())
                    .find(|l| l.starts_with("vi"))
                    .ok_or_else(|| Error::Ocr("Apple Vision trên máy này không đọc được tiếng Việt".into()))?;
                Ok(Self { language })
            })
        }
    }

    /// Yêu cầu nhận dạng chữ, chưa đặt ngôn ngữ.
    fn request() -> Retained<VNRecognizeTextRequest> {
        let request = VNRecognizeTextRequest::new();
        unsafe { request.setRevision(VNRecognizeTextRequestRevision3) };
        request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
        request.setUsesLanguageCorrection(false);
        request
    }

    impl OcrEngine for AppleVision {
        fn recognize(&self, image: &GrayImage, dpi: f32) -> Result<Vec<Word>> {
            let mut tiff = Vec::new();
            image.write_to(&mut Cursor::new(&mut tiff), image::ImageFormat::Tiff)?;
            let pt_per_px = 72.0 / dpi;
            let page = (image.width() as f32 * pt_per_px, image.height() as f32 * pt_per_px);
            let lines = autoreleasepool(|_| {
                let request = request();
                request.setRecognitionLanguages(&NSArray::from_retained_slice(&[NSString::from_str(&self.language)]));
                let handler = VNImageRequestHandler::initWithData_options(
                    VNImageRequestHandler::alloc(),
                    &NSData::with_bytes(&tiff),
                    &NSDictionary::new(),
                );
                let base: &VNRequest = &request;
                handler
                    .performRequests_error(&NSArray::from_slice(&[base]))
                    .map_err(|e| Error::Ocr(format!("Apple Vision: {}", e.localizedDescription())))?;

                let mut lines = Vec::new();
                for observation in request.results().unwrap_or_default().iter() {
                    let Some(best) = observation.topCandidates(1).firstObject() else { continue };
                    let bbox = to_points(unsafe { observation.boundingBox() }, page);
                    let text = best.string().to_string();
                    let len = text.encode_utf16().count();
                    let words = word_ranges(&text)
                        .into_iter()
                        .map(|(range, word)| {
                            let found = unsafe { best.boundingBoxForRange_error(range) };
                            let word_box = match found {
                                Ok(r) => to_points(unsafe { r.boundingBox() }, page),
                                Err(_) => share_of(&bbox, range.location, range.end(), len),
                            };
                            (word.nfc().collect(), word_box)
                        })
                        .collect();
                    lines.push(Line { bbox, confidence: best.confidence() * 100.0, words });
                }
                Ok::<_, Error>(lines)
            })?;

            let mut words = Vec::new();
            for (n, line) in reading_order(lines).into_iter().enumerate() {
                for (text, bbox) in line.words {
                    words.push(Word { text, bbox, confidence: line.confidence, line: n as u32 });
                }
            }
            Ok(words)
        }

        fn fingerprint(&self) -> String {
            let os = NSProcessInfo::processInfo().operatingSystemVersionString();
            format!("apple-vision|v{VERSION}|rev3|accurate|{}|không sửa chính tả|{os}", self.language)
        }
    }

    /// Các từ (chuỗi không có khoảng trắng) của dòng, kèm vị trí tính theo
    /// UTF-16 như Vision.
    fn word_ranges(line: &str) -> Vec<(NSRange, &str)> {
        let mut out = Vec::new();
        let mut start: Option<(usize, usize)> = None; // (byte, utf16)
        let mut utf16 = 0;
        for (byte, c) in line.char_indices().chain(std::iter::once((line.len(), ' '))) {
            match (c.is_whitespace(), start) {
                (false, None) => start = Some((byte, utf16)),
                (true, Some((b, u))) => {
                    out.push((NSRange::new(u, utf16 - u), &line[b..byte]));
                    start = None;
                }
                _ => {}
            }
            utf16 += c.len_utf16();
        }
        out
    }

    /// Khung Vision (tỉ lệ theo ảnh, gốc dưới-trái) sang điểm PDF (gốc trên-trái).
    fn to_points(r: CGRect, (width_pt, height_pt): (f32, f32)) -> Rect {
        let (x, y, w, h) = (r.origin.x as f32, r.origin.y as f32, r.size.width as f32, r.size.height as f32);
        Rect { x: x * width_pt, y: (1.0 - y - h) * height_pt, width: w * width_pt, height: h * height_pt }
    }
}

#[cfg(not(target_os = "macos"))]
mod other {
    use image::GrayImage;

    use crate::{Error, OcrEngine, Result, Word};

    /// Apple Vision chỉ có trên macOS: ở đây không tạo được.
    pub enum AppleVision {}

    impl AppleVision {
        pub fn new() -> Result<Self> {
            Err(Error::Ocr("Apple Vision chỉ có trên macOS".into()))
        }
    }

    impl OcrEngine for AppleVision {
        fn recognize(&self, _: &GrayImage, _: f32) -> Result<Vec<Word>> {
            match *self {}
        }

        fn fingerprint(&self) -> String {
            match *self {}
        }
    }
}
