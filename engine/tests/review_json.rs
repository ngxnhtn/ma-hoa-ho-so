//! Lưu trạng thái Duyệt (Hồ sơ + Vùng che vẽ tay + chỗ Đề xuất con dấu) ra JSON
//! và dựng lại; lịch sử Hoàn tác không lưu (ADR-0003).

mod common;

use engine::{ManualRegion, PersonRedaction, Review, ReviewState};

/// Hồ sơ một Tài liệu giữ chỗ chưa OCR, một Vùng che vẽ tay và một con dấu đã Đề xuất.
fn sample_state() -> ReviewState {
    let mut case = engine::Case::empty();
    case.add_document_awaiting_ocr("ban-an.pdf", &[engine::PageInfo { width_pt: 600.0, height_pt: 800.0, native_dpi: 300.0 }])
        .unwrap();
    case.set_person_redaction(PersonRedaction::GivenName);
    let mut state = ReviewState::default();
    *state.case_mut() = case;
    state.add_manual_region(ManualRegion {
        id: "vung-1".into(),
        region: engine::RedactionRegion { page: 0, rect: engine::Rect { x: 10.0, y: 20.0, width: 30.0, height: 12.0 } },
        seal: false,
    });
    state.suggest_seals(vec![engine::RedactionRegion {
        page: 0,
        rect: engine::Rect { x: 150.0, y: 65.0, width: 40.0, height: 25.0 },
    }]);
    state
}

#[test]
fn review_state_round_trips_through_json() {
    let state = sample_state();
    let json = serde_json::to_string(&state).expect("trạng thái Duyệt ghi ra JSON được");
    let back: ReviewState = serde_json::from_str(&json).expect("JSON dựng lại được trạng thái");

    assert_eq!(back, state, "Hồ sơ, Vùng che vẽ tay và chỗ Đề xuất con dấu dựng lại y nguyên");
    assert_eq!(back.case().person_redaction(), PersonRedaction::GivenName);
    assert_eq!(back.manual_regions().len(), 2);
    assert_eq!(back.manual_regions()[1].id, "dau-1");
    assert!(back.manual_regions()[1].seal);
}

/// Trạng thái Duyệt có bước Hoàn tác: một Vùng che vẽ tay đã thêm qua `change`
/// trên trạng thái mẫu đầy đủ.
fn reviewed() -> Review {
    let mut review = Review::new(sample_case());
    for r in sample_state().manual_regions().to_vec() {
        review.change(|s| {
            s.add_manual_region(r.clone());
            Ok(())
        }).unwrap();
    }
    review
        .change(|s| {
            s.add_manual_region(ManualRegion {
                id: "vung-2".into(),
                region: engine::RedactionRegion { page: 0, rect: engine::Rect { x: 50.0, y: 20.0, width: 20.0, height: 12.0 } },
                seal: false,
            });
            Ok(())
        })
        .unwrap();
    review
}

fn sample_case() -> engine::Case {
    sample_state().case().clone()
}

#[test]
fn a_reopened_review_starts_with_empty_undo_history() {
    let review = reviewed();
    assert!(review.can_undo(), "có bước Hoàn tác trước khi lưu");
    assert_eq!(review.state().manual_regions().len(), 3, "hai Vùng che vẽ tay + con dấu đã Đề xuất");

    let json = serde_json::to_string(&review).expect("Duyệt ghi ra JSON được");
    let back: Review = serde_json::from_str(&json).expect("JSON dựng lại được Duyệt");
    assert!(!back.can_undo() && !back.can_redo(), "lịch sử Hoàn tác không lưu (ADR-0003)");
    assert_eq!(back.state().manual_regions().len(), 3, "Vùng che giữ nguyên");
}

#[test]
fn from_state_reopens_a_saved_state_without_undo_history() {
    let state = sample_state();
    let review = Review::from_state(state.clone());
    assert_eq!(review.state(), &state);
    assert!(!review.can_undo() && !review.can_redo());
}
