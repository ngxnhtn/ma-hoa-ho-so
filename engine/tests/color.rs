//! Màu che: 5 preset, mặc định Người vàng / còn lại đen, tương phản chữ đạt
//! WCAG AA, phân biệt được với người mù màu, kho cũ mở lên đúng mặc định, xuất
//! PDF tô đúng màu, đổi màu là một bước Hoàn tác và đổi dấu vân tay kế hoạch xuất.

mod common;

use common::{add_entity, engine, lines_doc, load, mrc_pdf, region, BLANK, INK};
use engine::{
    Case, ColorMode, EntityType, ExportOptions, LabeledRegion, MentionRef, RedactionColor, RedactionPlan, Review,
};

const DPI: f32 = 300.0;
const SCALE: f32 = DPI / 72.0;

fn doc() -> engine::DocumentText {
    lines_doc(&[&["Bị cáo Nguyễn Văn An và Trần Văn Bình trú tại thôn Phú Xuân.", "Nguyễn Văn An về."]])
}

fn color_of(case: &Case, value: &str) -> RedactionColor {
    case.entities().into_iter().find(|e| e.value == value).unwrap().color
}

fn plan_with(color: RedactionColor, label: Option<&str>, area: common::Area) -> RedactionPlan {
    RedactionPlan {
        regions: vec![LabeledRegion::new(region(0, area), label.map(String::from), None).with_color(color)],
        text: None,
    }
}

fn rendered_region(color: RedactionColor, label: Option<&str>, options: ExportOptions) -> image::RgbImage {
    let eng = engine();
    let plan = plan_with(color, label, BLANK);
    let out = eng.redact_with_options(&load(&eng, &mrc_pdf(1)), &plan, &options, &|_, _| {}).unwrap();
    eng.render_page(&load(&eng, &out), 0, DPI).unwrap()
}

fn region_lumas(img: &image::RgbImage, area: common::Area) -> Vec<f32> {
    let margin = (4.0 * SCALE) as u32;
    let (x0, y0) = ((area.0 * SCALE) as u32 + margin, (area.1 * SCALE) as u32 + margin);
    let (x1, y1) = (((area.0 + area.2) * SCALE) as u32 - margin, ((area.1 + area.3) * SCALE) as u32 - margin);
    (y0..y1)
        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
        .map(|(x, y)| {
            let p = img.get_pixel(x, y).0;
            (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 3.0
        })
        .collect()
}

#[test]
fn defaults_are_yellow_for_people_and_black_for_everything_else() {
    let mut case = Case::new(doc());
    add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    add_entity(&mut case, "thôn Phú Xuân", EntityType::Address);
    assert_eq!(color_of(&case, "Nguyễn Văn An"), RedactionColor::Yellow);
    assert_eq!(color_of(&case, "thôn Phú Xuân"), RedactionColor::Black);

    for t in EntityType::ALL {
        let want = if t == EntityType::Person { RedactionColor::Yellow } else { RedactionColor::Black };
        assert_eq!(RedactionColor::default_for(t), want, "{t:?}");
    }
}

#[test]
fn plan_regions_carry_the_owner_color() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    case.set_color(an, RedactionColor::Blue).unwrap();
    let plan = case.redaction_plan_for(case.documents()[0].id, &[]).unwrap();
    let owned: Vec<_> = plan.regions.iter().filter(|r| r.mention == Some(MentionRef { entity: an, index: 0 })).collect();
    assert!(!owned.is_empty());
    assert!(owned.iter().all(|r| r.color == RedactionColor::Blue));
    // Vùng che vẽ tay không gắn Thực thể vẫn đen.
    let manual = case.redaction_plan(&[region(0, BLANK)]);
    assert!(manual.regions.iter().filter(|r| r.mention.is_none()).all(|r| r.color == RedactionColor::Black));
    assert!(manual.regions.iter().any(|r| r.mention.is_some() && r.color == RedactionColor::Blue));
}

#[test]
fn changing_color_is_one_undo_step() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    let mut review = Review::new(case);
    review.change(|s| s.case_mut().set_color(an, RedactionColor::Green)).unwrap();
    assert_eq!(review.state().case().entities()[0].color, RedactionColor::Green);
    review.undo();
    assert_eq!(review.state().case().entities()[0].color, RedactionColor::Yellow);
}

#[test]
fn merge_keeps_target_color() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    let binh = add_entity(&mut case, "Trần Văn Bình", EntityType::Person);
    case.set_color(an, RedactionColor::Vermilion).unwrap();
    case.set_color(binh, RedactionColor::Blue).unwrap();
    case.merge(binh, an).unwrap();
    let entities = case.entities();
    assert_eq!(entities.iter().find(|e| e.id == an).unwrap().color, RedactionColor::Vermilion);
}

#[test]
fn merge_adopts_source_color_when_target_has_none() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    let binh = add_entity(&mut case, "Trần Văn Bình", EntityType::Person);
    case.set_color(an, RedactionColor::Green).unwrap();
    case.merge(an, binh).unwrap();
    let entities = case.entities();
    assert_eq!(entities.iter().find(|e| e.id == binh).unwrap().color, RedactionColor::Green);
}

#[test]
fn split_keeps_custom_color_for_both_entities() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    case.set_color(an, RedactionColor::Blue).unwrap();
    let fresh = case.split(an, &[1]).unwrap();
    let color = |id| case.entities().into_iter().find(|e| e.id == id).unwrap().color;
    assert_eq!(color(an), RedactionColor::Blue);
    assert_eq!(color(fresh), RedactionColor::Blue, "tách không làm mất màu đã chọn");
}

#[test]
fn old_stored_json_without_color_gets_type_defaults_and_keeps_everything() {
    let mut case = Case::new(doc());
    let an = add_entity(&mut case, "Nguyễn Văn An", EntityType::Person);
    add_entity(&mut case, "thôn Phú Xuân", EntityType::Address);
    case.set_role(an, Some("Bị can")).unwrap();
    case.add_wanted("Người Không Có", Some("Nhân chứng")).unwrap();
    let mut state = engine::ReviewState::default();
    *state.case_mut() = case;
    let mut value = serde_json::to_value(&state).unwrap();
    for entity in value["case"]["entities"].as_array_mut().unwrap() {
        entity.as_object_mut().unwrap().remove("color");
    }
    let back: engine::ReviewState = serde_json::from_value(value).unwrap();
    let entities = back.case().entities();
    assert_eq!(entities.len(), 2, "Thực thể cũ còn nguyên");
    let an_back = entities.iter().find(|e| e.value == "Nguyễn Văn An").unwrap();
    assert_eq!(an_back.color, RedactionColor::Yellow, "Người cũ về vàng");
    assert_eq!(an_back.role.as_deref(), Some("Bị can"), "Vai trò cũ còn nguyên");
    assert_eq!(an_back.mentions.len(), 2, "Lần nhắc cũ còn nguyên");
    let addr = entities.iter().find(|e| e.value == "thôn Phú Xuân").unwrap();
    assert_eq!(addr.color, RedactionColor::Black);
    assert_eq!(
        back.case().wanted().iter().map(|w| (w.name.as_str(), w.role.as_deref())).collect::<Vec<_>>(),
        [("Người Không Có", Some("Nhân chứng"))]
    );
}

#[test]
fn palette_matches_spec_and_text_contrast_meets_wcag_aa() {
    // Hex lấy từ bộ Okabe–Ito (phân biệt được với người mù màu).
    let expected = [
        (RedactionColor::Black, [0x00, 0x00, 0x00]),
        (RedactionColor::Yellow, [0xF0, 0xE4, 0x42]),
        (RedactionColor::Blue, [0x00, 0x72, 0xB2]),
        (RedactionColor::Vermilion, [0xD5, 0x5E, 0x00]),
        (RedactionColor::Green, [0x00, 0x9E, 0x73]),
    ];
    assert_eq!(RedactionColor::ALL.len(), 5);
    for (color, fill) in expected {
        assert_eq!(color.fill(), fill, "{color:?}");
        let ratio = contrast(color.fill(), color.text());
        assert!(ratio >= 4.5, "{color:?}: tương phản chữ/nền {ratio:.2} < 4.5");
    }
    // Chữ trắng trên nền đen, đen trên vàng.
    assert_eq!(RedactionColor::Black.text(), [255, 255, 255]);
    assert_eq!(RedactionColor::Yellow.text(), [0, 0, 0]);
}

/// Tương phản WCAG 2.x giữa hai màu RGB (tính độc lập trong test).
fn contrast(a: [u8; 3], b: [u8; 3]) -> f32 {
    let lum = |c: [u8; 3]| {
        let lin = |v: u8| {
            let s = f32::from(v) / 255.0;
            if s <= 0.03928 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
    };
    let (l1, l2) = (lum(a), lum(b));
    (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
}

#[test]
fn owns_five_colors_stay_distinct_under_common_color_vision_deficiencies() {
    // Mô phỏng Machado et al. 2009 (mức 1.0) trên RGB tuyến tính, rồi đo ΔE Lab.
    let matrices: [[[f32; 3]; 3]; 4] = [
        // Bình thường
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        // Protanopia
        [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
        // Deuteranopia
        [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
        // Tritanopia
        [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]],
    ];
    let to_linear = |v: u8| {
        let s = f32::from(v) / 255.0;
        if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    let to_srgb = |v: f32| {
        let v = v.clamp(0.0, 1.0);
        if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
    };
    let lab = |rgb: [f32; 3]| {
        let (r, g, b) = (rgb[0], rgb[1], rgb[2]);
        let x = 0.4124 * r + 0.3576 * g + 0.1805 * b;
        let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let z = 0.0193 * r + 0.1192 * g + 0.9505 * b;
        let f = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
        let (fx, fy, fz) = (f(x / 0.95047), f(y), f(z / 1.08883));
        [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
    };
    let delta_e = |a: [f32; 3], b: [f32; 3]| {
        let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    };
    for ((m, name), min_de) in matrices.iter().zip(["bình thường", "protan", "deutan", "tritan"]).zip([40.0, 20.0, 30.0, 9.0]) {
        let simulated: Vec<[f32; 3]> = RedactionColor::ALL
            .iter()
            .map(|c| {
                let lin = c.fill().map(|v| to_linear(v));
                let out = [0, 1, 2].map(|i| m[i][0] * lin[0] + m[i][1] * lin[1] + m[i][2] * lin[2]);
                [0, 1, 2].map(|i| to_srgb(out[i]))
            })
            .collect();
        for i in 0..simulated.len() {
            for j in i + 1..simulated.len() {
                let de = delta_e(lab(simulated[i]), lab(simulated[j]));
                assert!(
                    de > min_de,
                    "{name}: {:?} và {:?} quá giống nhau (ΔE {de:.1})",
                    RedactionColor::ALL[i],
                    RedactionColor::ALL[j]
                );
            }
        }
    }
}

#[test]
fn frontend_palette_matches_engine_colors() {
    let ts = include_str!("../../app/src/redactionColors.ts");
    for color in RedactionColor::ALL {
        let fill = color.fill();
        let hex = format!("#{:02x}{:02x}{:02x}", fill[0], fill[1], fill[2]);
        assert!(ts.to_lowercase().contains(&hex), "redactionColors.ts thiếu {hex} của {color:?}");
        let text = color.text();
        let thex = format!("#{:02x}{:02x}{:02x}", text[0], text[1], text[2]);
        assert!(ts.to_lowercase().contains(&thex), "redactionColors.ts thiếu màu chữ {thex} của {color:?}");
    }
}

#[test]
fn fingerprint_changes_with_color_and_accepts_legacy_export_hashes() {
    let at = |color| RedactionPlan {
        regions: vec![LabeledRegion::new(region(0, BLANK), Some("Người #1".into()), None).with_color(color)],
        text: None,
    };
    assert_ne!(at(RedactionColor::Yellow).fingerprint(), at(RedactionColor::Black).fingerprint());
    assert_eq!(at(RedactionColor::Yellow).fingerprint(), at(RedactionColor::Yellow).fingerprint());

    // Vân tay kiểu cũ (trước khi có Màu che) không phụ thuộc màu và vẫn khớp
    // với lần xuất cũ, để hồ sơ cũ không bị báo "đã sửa" oan.
    let yellow = at(RedactionColor::Yellow);
    let legacy = yellow.legacy_fingerprint();
    assert_eq!(legacy, at(RedactionColor::Blue).legacy_fingerprint());
    assert!(yellow.matches_export(&legacy));
    assert!(at(RedactionColor::Blue).matches_export(&legacy));
    assert!(yellow.matches_export(&yellow.fingerprint()));
    assert!(!yellow.matches_export(&at(RedactionColor::Blue).fingerprint()));
}

#[test]
fn export_fills_each_preset_color_and_keeps_the_label_legible() {
    let eng = engine();
    for color in RedactionColor::ALL {
        let plan = plan_with(color, None, BLANK);
        let out = eng
            .redact_with_options(
                &load(&eng, &mrc_pdf(1)),
                &plan,
                &ExportOptions { jpeg_quality: 95, ..Default::default() },
                &|_, _| {},
            )
            .unwrap();
        let img = eng.render_page(&load(&eng, &out), 0, DPI).unwrap();
        let px = img.get_pixel(((120.0 + 30.0) * SCALE) as u32, ((30.0 + 10.0) * SCALE) as u32).0;
        let want = color.fill();
        for ch in 0..3 {
            assert!(
                (i16::from(px[ch]) - i16::from(want[ch])).abs() <= 30,
                "{color:?}: pixel {px:?} khác màu cần {want:?}"
            );
        }
    }

    // Chữ Tên nhãn trên nền ô: đen trên nền sáng, trắng trên nền tối.
    for color in RedactionColor::ALL {
        let img = rendered_region(color, Some("Người #1"), ExportOptions { jpeg_quality: 95, ..Default::default() });
        let lumas = region_lumas(&img, BLANK);
        let min = lumas.iter().copied().fold(f32::MAX, f32::min);
        let max = lumas.iter().copied().fold(f32::MIN, f32::max);
        let text_white = color.text() == [255, 255, 255];
        if text_white {
            assert!(max > 210.0, "{color:?}: phải có chữ Tên nhãn màu trắng (max {max})");
        } else {
            assert!(min < 40.0, "{color:?}: phải có chữ Tên nhãn màu đen (min {min})");
        }
    }
}

#[test]
fn colored_box_still_covers_ink_in_gray_and_black_white_exports() {
    // Trong ảnh xám / đen trắng, ô che kín vùng chữ gốc: cả vùng phủ một màu
    // đều (không còn vệt chữ đen lẫn nền giấy), với mọi preset, kể cả ô vàng.
    let eng = engine();
    for mode in [ColorMode::Gray, ColorMode::BlackWhite] {
        for color in RedactionColor::ALL {
            let plan = plan_with(color, None, INK);
            let out = eng
                .redact_with_options(
                    &load(&eng, &mrc_pdf(1)),
                    &plan,
                    &ExportOptions { color: mode, jpeg_quality: 95, ..Default::default() },
                    &|_, _| {},
                )
                .unwrap();
            let img = eng.render_page(&load(&eng, &out), 0, DPI).unwrap();
            let lumas = region_lumas(&img, INK);
            let min = lumas.iter().copied().fold(f32::MAX, f32::min);
            let max = lumas.iter().copied().fold(f32::MIN, f32::max);
            assert!(max - min < 30.0, "{mode:?} {color:?}: vùng che còn lẫn chữ gốc ({min}..{max})");
        }
    }
}
