//! OCR bằng Tesseract `vie` (cần Tesseract trên PATH và vendor/tessdata).

mod common;

use common::*;
use engine::OcrEngine;

#[test]
fn tesseract_reads_vietnamese_words_with_their_position_in_points() {
    let fx = text_image(&["Bị cáo Nguyễn Văn Thành", "sinh năm 1986, trú tại Hà Nội"]);

    let words = tesseract().recognize(&fx.image, TEXT_DPI).unwrap();

    let read: Vec<_> = words.iter().map(|w| (w.text.as_str(), w.line)).collect();
    let drawn: Vec<_> = fx.words.iter().map(|w| (w.text.as_str(), w.line)).collect();
    assert_eq!(read, drawn);
    for (w, d) in words.iter().zip(&fx.words) {
        let (a, b) = (&w.bbox, &d.ink);
        let close = |p: f32, q: f32| (p - q).abs() < 1.5;
        assert!(
            close(a.x, b.x) && close(a.y, b.y) && close(a.right(), b.right()) && close(a.bottom(), b.bottom()),
            "{}: OCR {a:?} ≠ vẽ {b:?}",
            w.text
        );
        assert!(w.confidence > 50.0, "{}: {}", w.text, w.confidence);
    }
}

/// App cài trong thư mục tên tiếng Việt (`%LOCALAPPDATA%\\Ẩn danh hồ sơ` trên
/// Windows, hoặc tên người dùng có dấu): Tesseract vẫn đọc được dữ liệu ở đó.
#[test]
fn tesseract_reads_its_data_from_a_folder_with_a_vietnamese_name() {
    let app_dir = std::env::temp_dir().join(format!("Ẩn danh hồ sơ {}", std::process::id()));
    let tessdata = app_dir.join("tessdata");
    std::fs::create_dir_all(&tessdata).unwrap();
    let data = engine::locate(engine::Bundled::TessData, None).join("vie.traineddata");
    std::fs::copy(data, tessdata.join("vie.traineddata")).unwrap();
    let fx = text_image(&["Bị cáo Nguyễn Văn Thành"]);

    let words = engine::Tesseract::new(engine::locate(engine::Bundled::Tesseract, None), tessdata)
        .recognize(&fx.image, TEXT_DPI);
    std::fs::remove_dir_all(&app_dir).ok();

    let read: Vec<_> = words.unwrap().into_iter().map(|w| w.text).collect();
    assert_eq!(read, ["Bị", "cáo", "Nguyễn", "Văn", "Thành"]);
}

#[test]
fn ocr_document_returns_the_words_and_size_of_every_page() {
    let engine = engine();
    let pdf = text_pdf(&[&["Trang một"], &["Trang hai", "dòng thứ hai"]]);
    let calls = std::sync::atomic::AtomicUsize::new(0);

    let doc = engine
        .ocr_document(
            &load(&engine, &pdf),
            &tesseract(),
            &|_done, total| {
                assert_eq!(total, 2);
                calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            },
            &Default::default(),
        )
        .unwrap();

    let pages: Vec<Vec<&str>> =
        doc.pages.iter().map(|p| p.words.iter().map(|w| w.text.as_str()).collect()).collect();
    assert_eq!(pages, [vec!["Trang", "một"], vec!["Trang", "hai", "dòng", "thứ", "hai"]]);
    assert_eq!(doc.pages[0].width_pt, 420.0);
    assert_eq!(calls.into_inner(), 2, "báo tiến độ sau mỗi trang");
}

#[test]
fn missing_language_data_is_reported_as_an_ocr_error() {
    let fx = text_image(&["Thành"]);
    let ocr = engine::Tesseract::new("tesseract".into(), "/khong/co/tessdata".into());

    let err = ocr.recognize(&fx.image, TEXT_DPI).unwrap_err();

    assert!(matches!(err, engine::Error::Ocr(_)), "{err}");
}

#[test]
fn missing_tesseract_program_is_reported_as_an_ocr_error() {
    let fx = text_image(&["Thành"]);
    let ocr = engine::Tesseract::new("/khong/co/tesseract".into(), "/tmp".into());

    assert!(matches!(ocr.recognize(&fx.image, TEXT_DPI), Err(engine::Error::Ocr(_))));
}

#[test]
fn ocr_document_stops_when_cancelled() {
    let engine = engine();
    let pdf = text_pdf(&[&["Trang một"], &["Trang hai"]]);
    let cancel = std::sync::atomic::AtomicBool::new(true);

    let result = engine.ocr_document(&load(&engine, &pdf), &tesseract(), &|_, _| {}, &cancel);

    assert!(matches!(result, Err(engine::Error::Cancelled)));
}
