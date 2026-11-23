//! Che Tên gọi: mỗi Lần nhắc của Người chỉ bị che Tên gọi, họ và tên đệm vẫn
//! đọc được; Nhãn là chữ cái đầu của Tên gọi ("Phạm Văn Bách" → "Phạm Văn B").

use serde::{Deserialize, Serialize};

use crate::search::{Mention, mention_from_spans, same_word};
use crate::{DocumentText, fold};

/// Cách che Người của một Hồ sơ. `Case::new` Che cả họ tên (CLI, test); app
/// mặc định Che Tên gọi, lấy từ Cài đặt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PersonRedaction {
    /// Che cả họ tên, Nhãn `Người #1`.
    #[default]
    FullName,
    /// Che Tên gọi: họ và tên đệm vẫn đọc được, Nhãn là chữ cái đầu của Tên gọi.
    GivenName,
}

/// Chữ cái đầu của Tên gọi, viết hoa không dấu ("Đức" → "D", "Ước" → "U").
pub(crate) fn initial(value: &str) -> Option<String> {
    let given = value.split_whitespace().last()?;
    fold(given).chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().collect())
}

/// Phần bị che của Lần nhắc `m` của Người có Giá trị gốc `value`: bỏ các từ đầu
/// khớp (chịu lỗi OCR) với họ, tên đệm liên tiếp; không chắc thì che cả Lần nhắc.
pub(super) fn covered_part(text: &DocumentText, value: &str, m: &Mention) -> Mention {
    let words: Vec<&str> = value.split_whitespace().collect();
    let family = &words[..words.len().saturating_sub(1)];
    let span_text = |i: usize| -> String {
        let s = &m.spans[i];
        let word = text.word(s.page, s.word).map_or("", |w| w.text.as_str());
        word.chars().skip(s.chars.start).take(s.chars.len()).filter(|c| c.is_alphanumeric()).collect()
    };
    let fits = |i: usize, f: &str| {
        let t = span_text(i);
        !t.is_empty() && same_word(&t, f)
    };
    // Số đoạn đầu Lần nhắc là họ, tên đệm: để lại cho đọc được.
    let visible = match (!m.spans.is_empty()).then(|| family.iter().position(|f| fits(0, f))).flatten() {
        Some(start) => (0..m.spans.len()).take_while(|&i| family.get(start + i).is_some_and(|f| fits(i, f))).count(),
        None => 0,
    };
    // Cả Lần nhắc khớp họ, tên đệm: không thấy Tên gọi đâu, che hết.
    if visible == 0 || visible == m.spans.len() {
        return m.clone();
    }
    mention_from_spans(text, m.spans[visible..].to_vec())
}
