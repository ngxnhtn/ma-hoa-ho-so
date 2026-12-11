//! Tìm để che hàng loạt, trên văn bản OCR dựng tay (không gọi Tesseract).

mod common;

use common::{EXACT, lines_doc as doc};
use engine::{Mention, SearchOptions, search};

const NO_DIACRITICS: SearchOptions = SearchOptions { ignore_diacritics: true, ocr_tolerant: false };
const OCR_TOLERANT: SearchOptions = SearchOptions { ignore_diacritics: false, ocr_tolerant: true };

fn texts(hits: &[Mention]) -> Vec<&str> {
    hits.iter().map(|h| h.text.as_str()).collect()
}

#[test]
fn exact_search_is_case_insensitive_and_matches_whole_words_only() {
    let d = doc(&[&["Bị cáo Khuất Văn Thanh, sinh năm 1986", "bị cáo THANH và Thanhs"]]);

    let hits = search(&d, "thanh", EXACT);

    assert_eq!(texts(&hits), ["Thanh", "THANH"]);
}

#[test]
fn exact_search_distinguishes_diacritics() {
    let d = doc(&[&["Thanh và Thành"]]);

    assert_eq!(texts(&search(&d, "Thanh", EXACT)), ["Thanh"]);
}

#[test]
fn ignoring_diacritics_matches_thanh_and_thanh_with_accent_and_d_with_stroke() {
    let d = doc(&[&["Thanh và Thành ở Đông Anh"]]);

    assert_eq!(texts(&search(&d, "Thanh", NO_DIACRITICS)), ["Thanh", "Thành"]);
    assert_eq!(texts(&search(&d, "dong anh", NO_DIACRITICS)), ["Đông Anh"]);
}

#[test]
fn ocr_tolerant_search_matches_confusable_i_l_1_and_one_wrong_letter() {
    let d = doc(&[&["Phúc 1họ, xã Phúc lIòa, Khuât Văn Thanh"]]);

    assert_eq!(texts(&search(&d, "Phúc Thọ", OCR_TOLERANT)), ["Phúc 1họ"]);
    assert_eq!(texts(&search(&d, "Khuất Văn Thanh", OCR_TOLERANT)), ["Khuât Văn Thanh"]);
    assert_eq!(texts(&search(&d, "Phúc lloa", OCR_TOLERANT)), ["Phúc lIòa"]);
}

#[test]
fn ocr_tolerant_search_spreads_the_error_budget_over_the_whole_phrase() {
    // Thực tế OCR: "Hà Nội" đọc thành "[Tà Nội" — sai ở một từ chỉ có hai chữ.
    let d = doc(&[&["Công an thành phố [Tà Nội xét xử, Tà Lùng"]]);

    assert_eq!(texts(&search(&d, "Hà Nội", OCR_TOLERANT)), ["Tà Nội"]);
    // Một từ ngắn đứng riêng thì phải khớp đúng, tránh kết quả rác.
    assert!(search(&d, "Hà", OCR_TOLERANT).is_empty());
}

#[test]
fn ocr_tolerant_search_does_not_fuzz_very_short_words() {
    let d = doc(&[&["Nguyễn Văn A và Nguyễn Văn B"]]);

    assert_eq!(texts(&search(&d, "Nguyễn Văn A", OCR_TOLERANT)), ["Nguyễn Văn A"]);
}

#[test]
fn punctuation_attached_to_a_word_is_not_part_of_the_match_but_the_whole_word_is_covered() {
    let d = doc(&[&["thành phố Hà Nội(Số giam: 956)"]]);

    let hits = search(&d, "Hà Nội", EXACT);

    assert_eq!(texts(&hits), ["Hà Nội"]);
    let span = hits[0].spans.last().unwrap();
    assert_eq!(span.chars, 0..3, "chỉ phần 'Nội' trong 'Nội(Số'");
    // Vùng che phủ trọn từ OCR "Nội(Số" (che thừa an toàn hơn che hở).
    let r = &hits[0].regions[0];
    let noi_so = &d.pages[0].words[3].bbox;
    assert_eq!(r.rect.x + r.rect.width, noi_so.x + noi_so.width);
}

#[test]
fn a_name_broken_across_two_lines_is_one_mention_with_one_region_per_line() {
    let d = doc(&[&["Mẹ đẻ: Khuất Thị", "Bình, sinh năm 1963"]]);

    let hits = search(&d, "Khuất Thị Bình", EXACT);

    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].text, "Khuất Thị Bình");
    assert_eq!(hits[0].regions.len(), 2);
    let (a, b) = (&hits[0].regions[0], &hits[0].regions[1]);
    // Dòng 1: "Khuất Thị" — từ x=92 tới hết "Thị".
    assert_eq!((a.page, a.rect.x, a.rect.y), (0, 92.0, 100.0));
    assert_eq!(a.rect.width, 6.0 * 5.0 + 6.0 + 6.0 * 3.0);
    assert_eq!((b.page, b.rect.x, b.rect.y), (0, 50.0, 120.0));
}

#[test]
fn hits_are_returned_in_reading_order_across_pages() {
    let d = doc(&[&["Thanh"], &["Thanh", "Thanh"]]);

    let hits = search(&d, "Thanh", EXACT);

    let pages: Vec<_> = hits.iter().map(|h| h.regions[0].page).collect();
    assert_eq!(pages, [0, 1, 1]);
}

#[test]
fn empty_or_punctuation_only_query_finds_nothing() {
    let d = doc(&[&["Thanh"]]);

    assert!(search(&d, "", EXACT).is_empty());
    assert!(search(&d, " ,. ", EXACT).is_empty());
}

#[test]
fn ocr_tolerance_does_not_turn_a_short_name_into_its_neighbours() {
    let d = doc(&[&["Lan và Lam, Can, Làn, Lân"]]);

    assert_eq!(texts(&search(&d, "Lan", OCR_TOLERANT)), ["Lan"]);
}

#[test]
fn a_mention_reads_with_six_words_of_context_either_side_and_its_attached_punctuation() {
    let d = doc(&[&["Thành phần gồm có: Bị hại là ông Phạm Quốc Dũng, sinh năm 1985, trú tại thôn Đông, xã An Hòa."]]);
    let hit = search(&d, "Phạm Quốc Dũng", EXACT).remove(0);

    let context = hit.context(&d);

    assert_eq!(context.before, "gồm có: Bị hại là ông ");
    assert_eq!(context.after, ", sinh năm 1985, trú tại thôn");
}

#[test]
fn the_context_of_a_mention_stays_on_its_page() {
    let d = doc(&[&["Bị cáo (Bình)"], &["Bình khai"]]);
    let hits = search(&d, "Bình", EXACT);

    let contexts: Vec<(String, String)> = hits.iter().map(|h| h.context(&d)).map(|c| (c.before, c.after)).collect();

    assert_eq!(contexts, [("Bị cáo (".into(), ")".into()), ("".into(), " khai".into())]);
}

#[test]
fn a_hand_drawn_mention_reads_with_the_words_around_the_words_under_it() {
    let d = doc(&[&["Bị hại là ông Phạm Quốc Dũng, sinh năm 1985"]]);
    let hit = search(&d, "Phạm Quốc Dũng", EXACT).remove(0);
    let drawn = Mention { spans: Vec::new(), ..hit };

    let context = drawn.context(&d);

    assert_eq!((context.before.as_str(), context.after.as_str()), ("Bị hại là ông ", " sinh năm 1985"));
}
