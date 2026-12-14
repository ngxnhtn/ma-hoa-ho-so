//! Bảng đối chiếu: Tên nhãn và Giá trị gốc của mọi Thực thể trong Hồ sơ (mọi Tài
//! liệu của nó), để tra một Tên nhãn trên Bản đã che là ai. Chỉ xuất ra file riêng (XLSX, CSV, TXT), không bao
//! giờ vào Bản đã che. Chứa Giá trị gốc dạng chữ: phải giữ kín như hồ sơ gốc.

use std::path::{Path, PathBuf};

use crate::{EntityType, LabeledEntity, Result, document_sibling};

/// Định dạng file của Bảng đối chiếu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TableFormat {
    Xlsx,
    Csv,
    Txt,
}

impl TableFormat {
    pub const ALL: [TableFormat; 3] = [Self::Xlsx, Self::Csv, Self::Txt];

    /// Định dạng theo đuôi file ("bang.XLSX"); `None` khi đuôi khác.
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_string_lossy().to_lowercase();
        Self::ALL.into_iter().find(|f| f.extension() == ext)
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Xlsx => "xlsx",
            Self::Csv => "csv",
            Self::Txt => "txt",
        }
    }
}

/// Đường dẫn mặc định của Bảng đối chiếu: `<tên gốc>_doi-chieu.<đuôi>`, cùng thư
/// mục với Tài liệu (hay Bản đã che, khi `document` là đường dẫn trong thư mục xuất).
pub fn reference_table_path(document: &Path, format: TableFormat) -> PathBuf {
    document_sibling(document, &format!("_doi-chieu.{}", format.extension()))
}

/// Bảng đối chiếu của một Hồ sơ.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceTable {
    /// Tên Hồ sơ, in ở đầu bản TXT.
    pub case_name: String,
    /// Tên các Tài liệu của Hồ sơ. Có từ hai Tài liệu thì mỗi dòng ghi thêm các
    /// Tài liệu nhắc tới Thực thể đó.
    pub documents: Vec<String>,
    /// Theo thứ tự danh sách Thực thể.
    pub rows: Vec<ReferenceRow>,
}

/// Một Thực thể trong Bảng đối chiếu.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceRow {
    /// `None` khi Giữ lại (không bị che, không có Tên nhãn).
    pub label: Option<String>,
    pub entity_type: EntityType,
    /// Nhãn che tự đặt của Thực thể Khác.
    pub category: Option<String>,
    /// Vai trò tố tụng của Người; Thực thể khác luôn `None`.
    pub role: Option<String>,
    /// Giá trị gốc.
    pub value: String,
    pub kept: bool,
    /// Số Lần nhắc, trên cả Hồ sơ.
    pub mentions: usize,
    /// Tên các Tài liệu có Lần nhắc của Thực thể, theo thứ tự trong Hồ sơ.
    pub documents: Vec<String>,
}

impl ReferenceRow {
    /// Dòng của Thực thể `e`, nhắc tới trong các Tài liệu `documents`.
    pub(crate) fn new(e: LabeledEntity, documents: Vec<String>) -> Self {
        Self {
            label: e.label,
            entity_type: e.entity_type,
            category: e.category,
            value: e.value,
            kept: e.kept,
            role: e.role,
            mentions: e.mentions.len(),
            documents,
        }
    }
}

/// Các cột chữ, theo thứ tự; tiếp theo là [`MENTIONS_COLUMN`] (số), rồi
/// [`DOCUMENTS_COLUMN`] khi Hồ sơ có từ hai Tài liệu.
const TEXT_COLUMNS: [&str; 6] = ["Tên nhãn", "Nhãn che", "Nhãn che tự đặt", "Vai trò", "Giá trị gốc", "Giữ lại"];
const MENTIONS_COLUMN: &str = "Số Lần nhắc";
const DOCUMENTS_COLUMN: &str = "Tài liệu";

impl ReferenceRow {
    /// Các ô chữ của dòng, theo [`TEXT_COLUMNS`].
    fn text_cells(&self) -> [String; 6] {
        [
            self.label.clone().unwrap_or_default(),
            self.entity_type.name().to_string(),
            self.category.clone().unwrap_or_default(),
            self.role.clone().unwrap_or_default(),
            self.value.clone(),
            if self.kept { "Có".into() } else { String::new() },
        ]
    }
}

impl ReferenceTable {
    /// Hồ sơ có từ hai Tài liệu: mỗi dòng ghi thêm các Tài liệu của Thực thể.
    fn several_documents(&self) -> bool {
        self.documents.len() > 1
    }

    /// Nội dung file theo `format`.
    pub fn encode(&self, format: TableFormat) -> Result<Vec<u8>> {
        match format {
            TableFormat::Xlsx => self.to_xlsx(),
            TableFormat::Csv => Ok(self.to_csv()),
            TableFormat::Txt => Ok(self.to_txt()),
        }
    }

    /// CSV có BOM UTF-8 (Excel mới đọc đúng tiếng Việt), xuống dòng CRLF, ô có
    /// dấu phẩy, ngoặc kép hay xuống dòng thì nằm trong ngoặc kép.
    pub fn to_csv(&self) -> Vec<u8> {
        let line = |text: [String; 6], mentions: String, documents: String| {
            let documents = self.several_documents().then_some(documents);
            let cells = text.into_iter().chain([mentions]).chain(documents);
            cells.map(|c| csv_cell(&c)).collect::<Vec<_>>().join(",")
        };
        let mut out = String::from("\u{feff}");
        out.push_str(&line(TEXT_COLUMNS.map(String::from), MENTIONS_COLUMN.to_string(), DOCUMENTS_COLUMN.to_string()));
        for row in &self.rows {
            out.push_str("\r\n");
            out.push_str(&line(row.text_cells(), row.mentions.to_string(), row.documents.join("; ")));
        }
        out.push_str("\r\n");
        out.into_bytes()
    }

    /// Bảng tính Excel: một trang "Bảng đối chiếu", dòng tiêu đề in đậm, cố định khi
    /// cuộn; số Lần nhắc là số.
    pub fn to_xlsx(&self) -> Result<Vec<u8>> {
        use rust_xlsxwriter::{Format, Workbook};
        let mut book = Workbook::new();
        let sheet = book.add_worksheet().set_name("Bảng đối chiếu")?;
        let bold = Format::new().set_bold();
        let mentions_col = TEXT_COLUMNS.len() as u16;
        for (c, name) in TEXT_COLUMNS.iter().enumerate() {
            sheet.write_string_with_format(0, c as u16, *name, &bold)?;
        }
        sheet.write_string_with_format(0, mentions_col, MENTIONS_COLUMN, &bold)?;
        if self.several_documents() {
            sheet.write_string_with_format(0, mentions_col + 1, DOCUMENTS_COLUMN, &bold)?;
        }
        for (r, row) in self.rows.iter().enumerate() {
            let r = r as u32 + 1;
            for (c, cell) in row.text_cells().iter().enumerate() {
                // Ghi kiểu chữ: chữ OCR mở đầu bằng "=" không thành công thức.
                if !cell.is_empty() {
                    sheet.write_string(r, c as u16, cell)?;
                }
            }
            sheet.write_number(r, mentions_col, row.mentions as f64)?;
            if self.several_documents() {
                sheet.write_string(r, mentions_col + 1, row.documents.join("; "))?;
            }
        }
        sheet.set_freeze_panes(1, 0)?;
        sheet.autofit();
        Ok(book.save_to_buffer()?)
    }

    /// Văn bản đọc được trong mọi trình soạn thảo: mỗi Thực thể một dòng
    /// ("Người #1: Nguyễn Văn An (Tên người, Bị can, 5 Lần nhắc)"; Giữ lại: "(Giữ lại) …";
    /// Hồ sơ nhiều Tài liệu: "(Tên người, 5 Lần nhắc; cao-trang.pdf, ban-an.pdf)"),
    /// xuống dòng CRLF.
    pub fn to_txt(&self) -> Vec<u8> {
        let mut out = format!("Bảng đối chiếu: {}\r\n\r\n", self.case_name);
        for r in &self.rows {
            let head = r.label.as_ref().map_or("(Giữ lại) ".to_string(), |l| format!("{l}: "));
            let kind = match &r.category {
                Some(c) => format!("{}: {c}", r.entity_type.name()),
                None => r.entity_type.name().to_string(),
            };
            let kind = match &r.role {
                Some(role) => format!("{kind}, {role}"),
                None => kind,
            };
            let documents =
                if self.several_documents() { format!("; {}", r.documents.join(", ")) } else { String::new() };
            out.push_str(&format!("{head}{} ({kind}, {} Lần nhắc{documents})\r\n", r.value, r.mentions));
        }
        out.into_bytes()
    }
}

/// Ký tự mà Excel đọc là đầu một công thức khi đứng đầu ô.
const FORMULA_STARTS: [char; 6] = ['=', '+', '-', '@', '\t', '\r'];

/// Một ô CSV. Chữ OCR là dữ liệu từ bên ngoài ("=HYPERLINK(…)"): ký tự công thức ở
/// mọi chỗ có thể là đầu ô thì thêm dấu "'" trước để Excel coi là chữ. Đầu ô là đầu
/// giá trị, và cả sau ";" hay xuống dòng: Excel đặt khu vực Việt Nam tách cột bằng
/// ";" và không biết ngoặc kép giữa ô.
fn csv_cell(cell: &str) -> String {
    let mut safe = String::with_capacity(cell.len() + 1);
    let mut at_start = true;
    for c in cell.chars() {
        if at_start && FORMULA_STARTS.contains(&c) {
            safe.push('\'');
        }
        safe.push(c);
        at_start = matches!(c, ';' | '\n' | '\r');
    }
    if safe.contains([',', ';', '"', '\n', '\r']) { format!("\"{}\"", safe.replace('"', "\"\"")) } else { safe }
}
