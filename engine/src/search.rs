//! Tìm để che hàng loạt trên văn bản OCR.
//!
//! Câu tìm và văn bản đều được tách thành các "token" là chuỗi chữ/số liền
//! nhau, nên dấu câu dính vào từ ("Nội(Số", "1họ,") không cản việc khớp. Mỗi
//! kết quả là một Lần nhắc ứng viên: các đoạn ký tự đã khớp trong từng từ OCR,
//! cùng Vùng che phủ trọn các từ đó, gộp theo dòng.

use std::ops::Range;

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::{DocumentText, Rect, RedactionRegion, fold};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SearchOptions {
    /// "Thanh" khớp cả "Thành"; "d" khớp "đ".
    pub ignore_diacritics: bool,
    /// Chịu lỗi OCR: coi `I`/`l`/`1`, `0`/`o` là như nhau và cho phép sai
    /// vài ký tự, tính trên cả cụm tìm (cụm càng dài càng được sai nhiều hơn;
    /// mỗi từ sai tối đa 1–2 ký tự, từ một chữ phải khớp đúng).
    pub ocr_tolerant: bool,
}

/// Phần ký tự của một từ OCR thuộc về Lần nhắc.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WordSpan {
    pub page: usize,
    /// Chỉ số từ trong trang.
    pub word: usize,
    /// Khoảng ký tự (theo `char`) trong từ.
    pub chars: Range<usize>,
}

/// Một Lần nhắc: một chỗ Thực thể xuất hiện trong văn bản.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mention {
    /// Chữ đã khớp, như OCR đọc được.
    pub text: String,
    /// Theo thứ tự đọc.
    pub spans: Vec<WordSpan>,
    /// Mỗi dòng một Vùng che, phủ trọn các từ OCR của Lần nhắc.
    pub regions: Vec<RedactionRegion>,
}

impl Mention {
    pub fn overlaps(&self, other: &Mention) -> bool {
        self.spans.iter().any(|a| {
            other.spans.iter().any(|b| {
                a.page == b.page && a.word == b.word && a.chars.start < b.chars.end && b.chars.start < a.chars.end
            })
        })
    }

    /// Đánh số lại trang của mọi đoạn ký tự và Vùng che (khi đổi giữa trang của
    /// một Tài liệu và trang của Hồ sơ).
    pub(crate) fn map_pages(&mut self, page: impl Fn(usize) -> usize) {
        for s in &mut self.spans {
            s.page = page(s.page);
        }
        for r in &mut self.regions {
            r.page = page(r.page);
        }
    }

    /// Trang của Vùng che đầu tiên.
    pub fn first_page(&self) -> usize {
        self.regions.first().map_or(0, |r| r.page)
    }

    /// Chữ quanh Lần nhắc trên cùng trang, để Duyệt xem chỗ này đúng là Thực thể
    /// hay không. Lần nhắc vẽ tay tính từ các từ OCR nằm dưới Vùng che; không có
    /// từ nào thì không có ngữ cảnh.
    pub fn context(&self, text: &DocumentText) -> MentionContext {
        let edges = match (self.spans.first(), self.spans.last()) {
            (Some(first), Some(last)) => Some((
                (first.page, first.word, first.chars.start),
                (last.page, last.word, last.chars.end),
            )),
            _ => self.drawn_edges(text),
        };
        let Some(((start_page, start_word, start_char), (end_page, end_word, end_char))) = edges else {
            return MentionContext::default();
        };
        let words = |page: usize| text.pages.get(page).map_or(&[][..], |p| &p.words[..]);

        let page = words(start_page);
        let start_word = start_word.min(page.len());
        let mut before = page[start_word.saturating_sub(CONTEXT_WORDS)..start_word]
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        if !before.is_empty() {
            before.push(' ');
        }
        // Phần từ dính liền trước Lần nhắc ("(" của "(Bình") đọc liền, không cách.
        if let Some(w) = page.get(start_word) {
            before.extend(w.text.chars().take(start_char));
        }

        let page = words(end_page);
        let mut after: String = page.get(end_word).map_or(String::new(), |w| w.text.chars().skip(end_char).collect());
        for w in page.iter().skip(end_word + 1).take(CONTEXT_WORDS) {
            after.push(' ');
            after.push_str(&w.text);
        }
        MentionContext { before, after }
    }

    /// Đầu và cuối của Lần nhắc vẽ tay: từ OCR đầu tiên dưới Vùng che đầu, từ
    /// cuối cùng dưới Vùng che cuối.
    fn drawn_edges(&self, text: &DocumentText) -> Option<(Place, Place)> {
        let (first, last) = (self.regions.first()?, self.regions.last()?);
        let words = |r: &RedactionRegion| text.pages.get(r.page).map_or(&[][..], |p| &p.words[..]);
        let start = words(first).iter().position(|w| w.is_under(&first.rect))?;
        let end = words(last).iter().rposition(|w| w.is_under(&last.rect))?;
        let end_char = words(last)[end].text.chars().count();
        Some(((first.page, start, 0), (last.page, end, end_char)))
    }
}

/// Một chỗ trong văn bản: (trang, từ, ký tự trong từ).
type Place = (usize, usize, usize);

/// Số từ ngữ cảnh mỗi bên của một Lần nhắc.
const CONTEXT_WORDS: usize = 6;

/// Chữ quanh một Lần nhắc, trong cùng trang: đọc `before`, chữ của Lần nhắc rồi
/// `after` liền nhau thì ra đúng câu trong Tài liệu.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct MentionContext {
    /// Tới sáu từ đứng trước, kể cả phần dính liền trước Lần nhắc ("(" của "(Bình").
    pub before: String,
    /// Phần dính liền sau Lần nhắc ("," của "Dũng,"), rồi tới sáu từ đứng sau.
    pub after: String,
}

/// Tìm mọi Lần nhắc của `query` trong Tài liệu, theo thứ tự đọc. Chữ của
/// Tài liệu phải ở dạng NFC (xem [`DocumentText::normalized`]).
pub fn search(doc: &DocumentText, query: &str, opts: SearchOptions) -> Vec<Mention> {
    search_parts(doc, query, opts, &[])
}

/// Như [`search`], trên văn bản nối từ nhiều phần (các Tài liệu của Hồ sơ):
/// `starts` là trang đầu của mỗi phần sau phần đầu, và một kết quả không vắt qua
/// chỗ nối.
pub(crate) fn search_parts(doc: &DocumentText, query: &str, opts: SearchOptions, starts: &[usize]) -> Vec<Mention> {
    let needle = words(query, opts);
    if needle.is_empty() {
        return Vec::new();
    }
    let hay = doc_tokens(doc, opts);
    let budget = phrase_budget(&needle, opts);
    let crosses = |w: &[Token]| starts.iter().any(|&s| w[0].page < s && s <= w[w.len() - 1].page);

    let mut hits = Vec::new();
    let mut i = 0;
    while i + needle.len() <= hay.len() {
        let window = &hay[i..i + needle.len()];
        if !crosses(window) && matches(window, &needle, budget) {
            hits.push(mention(doc, window));
            i += needle.len();
        } else {
            i += 1;
        }
    }
    hits
}

struct Token {
    page: usize,
    word: usize,
    chars: Range<usize>,
    norm: String,
}

fn doc_tokens(doc: &DocumentText, opts: SearchOptions) -> Vec<Token> {
    let mut out = Vec::new();
    for (page, p) in doc.pages.iter().enumerate() {
        for (word, w) in p.words.iter().enumerate() {
            for (chars, t) in tokens(&w.text) {
                out.push(Token { page, word, chars, norm: normalize(&t, opts) });
            }
        }
    }
    out
}

/// Các chuỗi chữ/số liền nhau, kèm khoảng ký tự của chúng.
fn tokens(s: &str) -> impl Iterator<Item = (Range<usize>, String)> + '_ {
    let chars: Vec<char> = s.nfc().collect();
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in chars.iter().chain(std::iter::once(&' ')).enumerate() {
        match (c.is_alphanumeric(), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                out.push((s..i, chars[s..i].iter().collect()));
                start = None;
            }
            _ => {}
        }
    }
    out.into_iter()
}

fn normalize(token: &str, opts: SearchOptions) -> String {
    let folded: String =
        if opts.ignore_diacritics { fold(token) } else { token.nfc().flat_map(char::to_lowercase).collect() };
    if opts.ocr_tolerant {
        folded
            .chars()
            .map(|c| match c {
                'i' | 'l' | '1' => 'l',
                '0' => 'o',
                c => c,
            })
            .collect()
    } else {
        folded
    }
}

/// Tổng số ký tự được sai trên cả cụm khi chịu lỗi OCR (0 nếu không).
fn phrase_budget(needle: &[String], opts: SearchOptions) -> usize {
    if !opts.ocr_tolerant {
        return 0;
    }
    // Cụm ngắn (một tên ba chữ như "Lan") phải khớp đúng, nếu không sẽ ra cả
    // "Lam", "Can", "Lân"…
    match needle.iter().map(|t| t.chars().count()).sum::<usize>() {
        0..=3 => 0,
        4..=6 => 1,
        7..=12 => 2,
        _ => 3,
    }
}

/// Số ký tự được sai trong một từ: từ một chữ (như "A", "B") phải khớp đúng.
fn token_cap(token: &str) -> usize {
    match token.chars().count() {
        0..=1 => 0,
        2..=5 => 1,
        _ => 2,
    }
}

fn matches(window: &[Token], needle: &[String], budget: usize) -> bool {
    let mut used = 0;
    for (h, n) in window.iter().zip(needle) {
        if h.norm == *n {
            continue;
        }
        let cap = token_cap(n).min(budget - used);
        if cap == 0 {
            return false;
        }
        let d = levenshtein(&h.norm, n);
        if d > cap {
            return false;
        }
        used += d;
    }
    true
}

/// Chữ đem so khi gợi ý Thực thể.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QueryKind {
    /// Gõ trong ô lọc: khớp cả đầu từ ("ng v hung"), chữ cái đầu ("nvh"), trên
    /// Nhãn và Giá trị gốc.
    Typed,
    /// Vừa bôi đen trên trang: phải gần như trùng Giá trị gốc (hoặc một phần
    /// của nó, hoặc chứa nó), để tên chỉ na ná không bị đưa lên.
    Selected,
}

/// Thứ hạng độ giống giữa chữ `query` và chữ `text` của một Thực thể (Nhãn hay
/// Giá trị gốc): 0 là giống nhất, `None` là không khớp. Mỗi kiểu khớp xét đúng
/// dấu trước, rồi bỏ dấu và coi các chữ OCR hay nhầm là như nhau; cuối cùng là
/// sai một ký tự mỗi từ.
pub(crate) fn similarity_rank(query: &str, text: &str, kind: QueryKind) -> Option<u8> {
    let kinds: &[WordsMatch] = match kind {
        QueryKind::Typed => &[same_words, contains_words, word_starts, initials],
        QueryKind::Selected => &[same_words, contains_words, is_inside],
    };
    let mut rank = 0;
    for fits in kinds {
        for opts in [EXACT_FORM, LOOSE_FORM] {
            let (q, t) = (words(query, opts), words(text, opts));
            if !q.is_empty() && fits(&q, &t) {
                return Some(rank);
            }
            rank += 1;
        }
    }
    let (q, t) = (words(query, LOOSE_FORM), words(text, LOOSE_FORM));
    let typo = match kind {
        QueryKind::Typed => in_order(&q, &t, one_typo_at_most),
        QueryKind::Selected => q.len() == t.len() && q.iter().zip(&t).all(|(q, t)| one_typo_at_most(q, t)),
    };
    (!q.is_empty() && typo).then_some(rank)
}

/// Một kiểu khớp giữa các từ tìm và các từ của chữ được so.
type WordsMatch = fn(&[String], &[String]) -> bool;

const EXACT_FORM: SearchOptions = SearchOptions { ignore_diacritics: false, ocr_tolerant: false };
const LOOSE_FORM: SearchOptions = SearchOptions { ignore_diacritics: true, ocr_tolerant: true };

fn words(s: &str, opts: SearchOptions) -> Vec<String> {
    tokens(s).map(|(_, t)| normalize(&t, opts)).collect()
}

/// Cùng các từ, cùng thứ tự.
fn same_words(query: &[String], text: &[String]) -> bool {
    query == text
}

/// Mỗi từ tìm là một từ của `text`, theo thứ tự ("Hùng" trong "Nguyễn Văn Hùng").
fn contains_words(query: &[String], text: &[String]) -> bool {
    in_order(query, text, |q, t| q == t)
}

/// `text` nằm liền trong chữ tìm ("bị cáo Nguyễn Văn Hùng", "sinh năm 1985").
fn is_inside(query: &[String], text: &[String]) -> bool {
    !text.is_empty() && query.windows(text.len()).any(|w| w == text)
}

/// Mỗi từ tìm là đầu một từ của `text`, theo thứ tự ("ng v hung").
fn word_starts(query: &[String], text: &[String]) -> bool {
    in_order(query, text, |q, t| t.starts_with(q))
}

/// Chữ cái đầu của các từ liền nhau trong `text` ("nvh" cho "Nguyễn Văn Hùng").
fn initials(query: &[String], text: &[String]) -> bool {
    let [q] = query else { return false };
    let firsts: String = text.iter().filter_map(|t| t.chars().next()).collect();
    q.chars().count() >= 2 && firsts.contains(q.as_str())
}

/// Sai nhiều nhất một ký tự, chỉ với từ dài từ 4 chữ cái và không có chữ số:
/// từ ngắn ("Hà", "An") hay con số (năm sinh, số văn bản) phải khớp đúng.
fn one_typo_at_most(q: &str, t: &str) -> bool {
    q == t || (q.chars().count() >= 4 && !q.chars().any(|c| c.is_ascii_digit()) && levenshtein(q, t) <= 1)
}

/// Hai từ là một khi bỏ dấu và chịu lỗi OCR: giống nhau sau khi chuẩn hoá như
/// lúc tìm, hoặc từ dài từ 4 chữ cái sai một ký tự.
pub(crate) fn same_word(a: &str, b: &str) -> bool {
    let opts = SearchOptions { ignore_diacritics: true, ocr_tolerant: true };
    one_typo_at_most(&normalize(a, opts), &normalize(b, opts))
}

/// Mỗi từ tìm ứng với một từ khác nhau của `text`, theo thứ tự đọc.
fn in_order(query: &[String], text: &[String], fits: impl Fn(&str, &str) -> bool) -> bool {
    let mut rest = text.iter();
    query.iter().all(|q| rest.any(|t| fits(q, t)))
}

pub(crate) fn levenshtein(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(ca != *cb)).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        prev = cur;
    }
    prev[b.len()]
}

fn mention(doc: &DocumentText, window: &[Token]) -> Mention {
    mention_from_spans(doc, merge_spans(window.iter().map(|t| (t.page, t.word, t.chars.clone()))))
}

/// Gộp các khoảng ký tự liên tiếp thuộc cùng một từ OCR thành một đoạn.
pub(crate) fn merge_spans(parts: impl Iterator<Item = (usize, usize, Range<usize>)>) -> Vec<WordSpan> {
    let mut spans: Vec<WordSpan> = Vec::new();
    for (page, word, chars) in parts {
        match spans.last_mut() {
            Some(s) if s.page == page && s.word == word => s.chars.end = chars.end,
            _ => spans.push(WordSpan { page, word, chars }),
        }
    }
    spans
}

/// Dựng Lần nhắc từ các đoạn ký tự: chữ và Vùng che đều lấy từ văn bản OCR,
/// mỗi dòng một Vùng che phủ trọn các từ. Các đoạn phải hợp lệ với `doc`.
pub(crate) fn mention_from_spans(doc: &DocumentText, spans: Vec<WordSpan>) -> Mention {
    let mut regions: Vec<(usize, u32, Rect)> = Vec::new();
    let mut parts = Vec::with_capacity(spans.len());
    for s in &spans {
        let w = doc.word(s.page, s.word).expect("đoạn hợp lệ");
        parts.push(w.text.chars().skip(s.chars.start).take(s.chars.len()).collect::<String>());
        match regions.last_mut() {
            Some((page, line, rect)) if *page == s.page && *line == w.line => *rect = rect.union(&w.bbox),
            _ => regions.push((s.page, w.line, w.bbox)),
        }
    }
    Mention {
        text: parts.join(" "),
        spans,
        regions: regions.into_iter().map(|(page, _, rect)| RedactionRegion { page, rect }).collect(),
    }
}
