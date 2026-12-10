//! Tổ chức: Tên nhãn theo Nghị quyết 03/2017/NQ-HĐTP, giữ loại hình như viết
//! trong văn bản và thay tên riêng bằng chữ cái đầu ("Công ty TNHH Bình Minh" →
//! "Công ty TNHH B").

use crate::case::given_name;
use crate::fold;

/// Dấu hiệu mở đầu tên một Tổ chức, để tự nhận diện (bỏ dấu, từng chữ). Loại
/// hình đầy đủ để đặt Tên nhãn là [`FORMS`].
pub(crate) const CUES: &[&[&str]] =
    &[&["doanh", "nghiep", "tu", "nhan"], &["hop", "tac", "xa"], &["cong", "ty"], &["ngan", "hang"]];

/// Loại hình tổ chức (bỏ dấu, từng chữ), dài trước.
const FORMS: &[&[&str]] = &[
    &["cong", "ty", "trach", "nhiem", "huu", "han", "mot", "thanh", "vien"],
    &["cong", "ty", "trach", "nhiem", "huu", "han"],
    &["cong", "ty", "tnhh", "mot", "thanh", "vien"],
    &["cong", "ty", "tnhh", "mtv"],
    &["cong", "ty", "tnhh"],
    &["cong", "ty", "co", "phan"],
    &["cong", "ty", "cp"],
    &["cong", "ty", "hop", "danh"],
    &["cong", "ty"],
    &["doanh", "nghiep", "tu", "nhan"],
    &["hop", "tac", "xa"],
    &["ngan", "hang", "thuong", "mai", "co", "phan"],
    &["ngan", "hang", "tmcp"],
    &["ngan", "hang"],
];

/// Tên nhãn chưa đánh số của Tổ chức có Giá trị gốc `value`: loại hình như viết
/// trong văn bản, rồi chữ cái đầu của chữ đầu tiên sau loại hình, viết hoa không
/// dấu ("Công ty TNHH Xây dựng Hùng Vương" → "Công ty TNHH X"). `None` khi không
/// nhận ra loại hình, hoặc sau loại hình không có tên.
pub(crate) fn letter_label(value: &str) -> Option<String> {
    let words: Vec<&str> = value.split_whitespace().collect();
    let folded: Vec<String> =
        words.iter().map(|w| fold(w).chars().filter(|c| c.is_alphanumeric()).collect()).collect();
    let form = FORMS.iter().find(|f| folded.len() > f.len() && folded.iter().zip(f.iter()).all(|(w, f)| w == f))?;
    let letter = given_name::initial(words[form.len()])?;
    Some(format!("{} {letter}", words[..form.len()].join(" ")))
}
