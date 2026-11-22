//! Apple Vision: engine OCR có sẵn trong macOS, chạy hoàn toàn trên máy.
//! Vision trả chữ theo dòng; khung từng từ lấy bằng cách hỏi khung của đoạn
//! chữ ứng với từ đó trong dòng.

use std::io::Cursor;

use image::GrayImage;
use objc2::AnyThread;
use objc2::rc::autoreleasepool;
use objc2_core_foundation::CGRect;
use objc2_foundation::{NSArray, NSData, NSDictionary, NSProcessInfo, NSRange, NSString};
use objc2_vision::{
    VNImageRequestHandler, VNRecognizeTextRequest, VNRecognizeTextRequestRevision3, VNRequest,
    VNRequestTextRecognitionLevel,
};
use unicode_normalization::UnicodeNormalization;

use crate::{Error, OcrEngine, Rect, Result, Word};

/// OCR bằng Apple Vision: revision 3, chế độ accurate, tiếng Việt.
pub struct AppleVision {
    /// Mã ngôn ngữ tiếng Việt mà Vision trên máy này nhận (ví dụ "vi-VT").
    language: String,
    /// Cho Vision tự sửa chữ theo từ điển.
    language_correction: bool,
}

impl AppleVision {
    /// Lỗi khi Vision trên máy này không đọc được tiếng Việt (macOS cũ).
    pub fn new(language_correction: bool) -> Result<Self> {
        autoreleasepool(|_| {
            let request = request(language_correction);
            let languages = unsafe { request.supportedRecognitionLanguagesAndReturnError() }
                .map_err(|e| Error::Ocr(format!("Apple Vision: {}", e.localizedDescription())))?;
            let language = languages
                .iter()
                .map(|l| l.to_string())
                .find(|l| l.starts_with("vi"))
                .ok_or_else(|| Error::Ocr("Apple Vision trên máy này không đọc được tiếng Việt".into()))?;
            Ok(Self { language, language_correction })
        })
    }
}

/// Yêu cầu nhận dạng chữ, chưa đặt ngôn ngữ.
fn request(language_correction: bool) -> objc2::rc::Retained<VNRecognizeTextRequest> {
    let request = VNRecognizeTextRequest::new();
    unsafe { request.setRevision(VNRecognizeTextRequestRevision3) };
    request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
    request.setUsesLanguageCorrection(language_correction);
    request
}

impl OcrEngine for AppleVision {
    fn recognize(&self, image: &GrayImage, dpi: f32) -> Result<Vec<Word>> {
        let mut tiff = Vec::new();
        image.write_to(&mut Cursor::new(&mut tiff), image::ImageFormat::Tiff)?;
        let pt_per_px = 72.0 / dpi;
        let page = (image.width() as f32 * pt_per_px, image.height() as f32 * pt_per_px);
        autoreleasepool(|_| {
            let request = request(self.language_correction);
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

            let mut words = Vec::new();
            for (line, observation) in request.results().unwrap_or_default().iter().enumerate() {
                let Some(best) = observation.topCandidates(1).firstObject() else { continue };
                let text = best.string().to_string();
                for (range, word) in word_ranges(&text) {
                    let Ok(box_) = (unsafe { best.boundingBoxForRange_error(range) }) else { continue };
                    words.push(Word {
                        text: word.nfc().collect(),
                        bbox: to_points(unsafe { box_.boundingBox() }, page),
                        confidence: best.confidence() * 100.0,
                        line: line as u32,
                    });
                }
            }
            Ok(words)
        })
    }

    fn fingerprint(&self) -> String {
        let os = NSProcessInfo::processInfo().operatingSystemVersionString();
        let correction = if self.language_correction { "sửa chính tả" } else { "không sửa chính tả" };
        format!("apple-vision|rev3|accurate|{}|{correction}|{os}", self.language)
    }
}

/// Các từ (chuỗi không có khoảng trắng) của dòng, kèm vị trí tính theo UTF-16
/// như Vision.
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
