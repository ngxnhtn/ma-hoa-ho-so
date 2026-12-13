//! Kho Hồ sơ của app: một file SQLite ở thư mục dữ liệu, lưu bản sao PDF, kết
//! quả OCR và toàn bộ trạng thái Duyệt của mọi Hồ sơ (ticket 31, ADR-0003). Không
//! mã hoá; Xoá Hồ sơ xoá sạch dữ liệu của nó. Ghi theo giao dịch, nên tắt app hay
//! mất điện giữa chừng không làm hỏng kho. Lịch sử Hoàn tác không lưu.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use crate::{DocumentText, Error, PersonRedaction, Result, ReviewState};

/// Giờ UTC (ISO 8601) ghi vào `modified_at` mỗi lần Hồ sơ đổi.
const MODIFIED_NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";

/// Số phiên bản lược đồ của kho. Kho số nhỏ hơn chỉ đọc được: bản app này không
/// ghi lên kho của bản app cũ hơn (đỡ lo làm hỏng dữ liệu nó chưa biết đọc).
pub const SCHEMA_VERSION: i64 = 1;

/// Một Hồ sơ trong danh sách.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CaseSummary {
    pub id: CaseId,
    pub name: String,
    /// Số Tài liệu của Hồ sơ.
    pub document_count: usize,
    /// Số chỗ Chưa chắc còn lại, tính trên mọi Tài liệu.
    pub needs_review_count: usize,
    /// Lần sửa gần nhất (ngày giờ UTC, ISO 8601), mới sửa lên đầu.
    pub modified_at: String,
}

/// Chỉ tới một Hồ sơ trong kho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CaseId(pub u64);

/// Chỉ tới một Tài liệu trong kho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DocId(pub u64);

/// Thông tin cần để tạo một Hồ sơ.
#[derive(Debug, Clone)]
pub struct NewCase {
    pub name: String,
    pub person_redaction: PersonRedaction,
}

/// Thông tin cần để thêm một Tài liệu: bản sao PDF nội dung gốc, `pages` là số
/// trang của nó (Tài liệu giữ chỗ từ lúc thêm, OCR xong gọi [`Store::set_ocr`]).
#[derive(Debug, Clone)]
pub struct NewDocument {
    pub name: String,
    pub pdf: Vec<u8>,
    pub pages: usize,
}

/// Lần xuất gần nhất của một Tài liệu.
#[derive(Debug, Clone, PartialEq)]
pub enum ExportInfo {
    /// Chưa xuất lần nào.
    NotYet,
    /// Đã xuất; `fingerprint` của kế hoạch xuất lúc đó: so về sau để biết "Đã
    /// sửa sau lần xuất".
    Exported { fingerprint: String },
}

/// Một Tài liệu của Hồ sơ mở lại.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredDocument {
    pub id: DocId,
    pub name: String,
    /// Kết quả OCR đã lưu; `None`: OCR chưa xong (hay thất bại) — OCR lại từ đầu.
    pub ocr: Option<DocumentText>,
    pub export: ExportInfo,
}

/// Một Hồ sơ mở lại: đủ thứ để dựng lại đúng lúc đóng app.
#[derive(Debug, Clone, PartialEq)]
pub struct ReopenedCase {
    pub name: String,
    pub person_redaction: PersonRedaction,
    pub documents: Vec<StoredDocument>,
    /// Trạng thái Duyệt lưu gần nhất (Hồ sơ, Vùng che vẽ tay, chỗ Đề xuất con
    /// dấu, chỗ Chưa chắc…). `None`: chưa có gì để khôi phục.
    pub review: Option<ReviewState>,
    /// Thư mục xuất lần trước của Hồ sơ.
    pub export_dir: Option<PathBuf>,
}

pub struct Store {
    conn: Mutex<Connection>,
}

impl Store {
    /// Mở kho ở `path`, tạo file và các bảng khi chưa có. Kho số phiên bản cũ
    /// hơn chỉ đọc được. File hỏng (không phải SQLite) thì báo lỗi, không treo app.
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path).map_err(|e| Error::Store(e.to_string()))?;
        conn.execute("PRAGMA foreign_keys = ON", []).map_err(|e| Error::Store(e.to_string()))?;
        let store = Self { conn: Mutex::new(conn) };
        store.init()?;
        Ok(store)
    }

    fn init(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(&format!(
            "CREATE TABLE IF NOT EXISTS meta (schema_version INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS cases (
                 id INTEGER PRIMARY KEY,
                 name TEXT NOT NULL,
                 person_redaction TEXT NOT NULL,
                 export_dir TEXT,
                 modified_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
             );
             CREATE TABLE IF NOT EXISTS documents (
                 id INTEGER PRIMARY KEY,
                 case_id INTEGER NOT NULL REFERENCES cases(id) ON DELETE CASCADE,
                 name TEXT NOT NULL,
                 pdf BLOB NOT NULL,
                 pdf_hash BLOB NOT NULL,
                 pages INTEGER NOT NULL,
                 ocr TEXT,
                 export_fingerprint TEXT,
                 position INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS documents_by_case ON documents(case_id, position);
             CREATE INDEX IF NOT EXISTS documents_by_hash ON documents(pdf_hash);
             CREATE TABLE IF NOT EXISTS review_state (case_id INTEGER PRIMARY KEY REFERENCES cases(id) ON DELETE CASCADE, json TEXT NOT NULL);
             INSERT INTO meta (schema_version) SELECT {ver} WHERE NOT EXISTS (SELECT 1 FROM meta);",
            ver = SCHEMA_VERSION,
        ))
        .map_err(|e| Error::Store(e.to_string()))?;
        Ok(())
    }

    /// Số phiên bản lược đồ của kho.
    pub fn schema_version(&self) -> i64 {
        self.conn
            .lock()
            .unwrap()
            .query_row("SELECT schema_version FROM meta LIMIT 1", [], |row| row.get(0))
            .expect("kho có meta")
    }

    /// Giả lập kho cũ trong test tích hợp: hạ số phiên bản lược đồ.
    #[doc(hidden)]
    pub fn force_schema_version_for_test(&self, version: i64) {
        self.conn.lock().unwrap().execute("UPDATE meta SET schema_version = ?1", [version]).unwrap();
    }

    fn writable(&self) -> Result<()> {
        if self.schema_version() == SCHEMA_VERSION {
            Ok(())
        } else {
            Err(Error::Store(format!(
                "kho là phiên bản lược đồ {} cũ hơn {} của app này: chỉ đọc được, không ghi",
                self.schema_version(),
                SCHEMA_VERSION
            )))
        }
    }

    /// Các Hồ sơ, mới sửa lên đầu. Số chỗ Chưa chắc đếm trong Rust từ trạng
    /// thái Duyệt đã lưu (không thò SQL vào JSON): đổi tên trường trong Hồ sơ
    /// không làm số liệu lặng lẽ thành 0.
    pub fn list_cases(&self) -> Result<Vec<CaseSummary>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT c.id, c.name, c.modified_at, state.json,
                        (SELECT COUNT(*) FROM documents d WHERE d.case_id = c.id)
                 FROM cases c LEFT JOIN review_state state ON state.case_id = c.id
                 ORDER BY c.modified_at DESC, c.id DESC",
            )
            .map_err(|e| Error::Store(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })
            .map_err(|e| Error::Store(e.to_string()))?
            .collect::<std::result::Result<Vec<(i64, String, String, Option<String>, i64)>, _>>()
            .map_err(|e| Error::Store(e.to_string()))?;
        drop(stmt);
        drop(conn);
        let mut out = Vec::with_capacity(rows.len());
        for (id, name, modified_at, json, count) in rows {
            let needs_review_count = json
                .map(|j| serde_json::from_str::<ReviewState>(&j).map(|s| s.case().uncertain_count()))
                .transpose()
                .map_err(|e| Error::Store(e.to_string()))?
                .unwrap_or(0);
            out.push(CaseSummary {
                id: CaseId(id as u64),
                name,
                document_count: count as usize,
                needs_review_count,
                modified_at,
            });
        }
        Ok(out)
    }

    /// Tạo Hồ sơ trống.
    pub fn create_case(&self, case: NewCase) -> Result<CaseId> {
        self.writable()?;
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO cases (name, person_redaction) VALUES (?1, ?2)",
            rusqlite::params![case.name, serde_json::to_string(&case.person_redaction).expect("Cách che Người ghi ra JSON được")],
        )
        .map_err(|e| Error::Store(e.to_string()))?;
        Ok(CaseId(conn.last_insert_rowid() as u64))
    }

    /// Đổi tên Hồ sơ.
    pub fn rename_case(&self, id: CaseId, name: &str) -> Result<()> {
        self.writable()?;
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE cases SET name = ?2, modified_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = ?1",
            rusqlite::params![id.0 as i64, name],
        )
        .map_err(|e| Error::Store(e.to_string()))?;
        Ok(())
    }

    /// Xoá Hồ sơ: xoá sạch bản sao PDF, kết quả OCR, trạng thái Duyệt của nó
    /// (khóa ngoài `ON DELETE CASCADE`, đã bật lúc mở kho).
    pub fn delete_case(&self, id: CaseId) -> Result<()> {
        self.writable()?;
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM cases WHERE id = ?1", [id.0 as i64]).map_err(|e| Error::Store(e.to_string()))?;
        Ok(())
    }

    /// Thêm Tài liệu vào cuối Hồ sơ: chép PDF vào kho. PDF cùng nội dung (so mã
    /// băm rồi so byte, nhận theo nội dung chứ không theo đường dẫn) đã có
    /// trong Hồ sơ thì trả về Tài liệu đã có; ở Hồ sơ khác thì vẫn thêm, mỗi Hồ
    /// sơ một bản sao.
    pub fn add_document(&self, case: CaseId, doc: NewDocument) -> Result<DocId> {
        self.writable()?;
        let hash = pdf_hash(&doc.pdf);
        let conn = self.conn.lock().unwrap();
        let existing: Option<(i64, Vec<u8>)> = conn
            .query_row(
                "SELECT id, pdf FROM documents WHERE case_id = ?1 AND pdf_hash = ?2 LIMIT 1",
                rusqlite::params![case.0 as i64, hash],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .ok()
            .filter(|(_, pdf): &(i64, Vec<u8>)| *pdf == doc.pdf);
        if let Some((id, _)) = existing {
            return Ok(DocId(id as u64));
        }
        let position: i64 = conn
            .query_row("SELECT COALESCE(MAX(position), 0) + 1 FROM documents WHERE case_id = ?1", [case.0 as i64], |row| row.get::<_, i64>(0))
            .map_err(|e| Error::Store(e.to_string()))?;
        conn.execute(
            "INSERT INTO documents (case_id, name, pdf, pdf_hash, pages, position) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![case.0 as i64, doc.name, doc.pdf, hash, doc.pages as i64, position],
        )
        .map_err(|e| Error::Store(e.to_string()))?;
        Ok(DocId(conn.last_insert_rowid() as u64))
    }

    /// Các Tài liệu của Hồ sơ, theo thứ tự thêm vào.
    pub fn documents(&self, case: CaseId) -> Result<Vec<StoredDocument>> {
        let conn = self.conn.lock().unwrap();
        Self::read_documents(&conn, case.0 as i64).map_err(|e| Error::Store(e.to_string()))
    }

    fn read_documents(conn: &Connection, case: i64) -> rusqlite::Result<Vec<StoredDocument>> {
        let mut stmt = conn.prepare(
            "SELECT id, name, ocr, export_fingerprint FROM documents WHERE case_id = ?1 ORDER BY position",
        )?;
        stmt.query_map([case], |row| {
            let ocr: Option<String> = row.get(2)?;
            let export: Option<String> = row.get(3)?;
            Ok(StoredDocument {
                id: DocId(row.get::<_, i64>(0)? as u64),
                name: row.get(1)?,
                ocr: ocr.map(|j| serde_json::from_str(&j).expect("OCR đã lưu đọc lại được")),
                export: export.map_or(ExportInfo::NotYet, |f| ExportInfo::Exported { fingerprint: f }),
            })
        })?
        .collect()
    }

    /// Bản sao PDF của Tài liệu.
    pub fn document_pdf(&self, doc: DocId) -> Result<Vec<u8>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT pdf FROM documents WHERE id = ?1", [doc.0 as i64], |row| row.get::<_, Vec<u8>>(0))
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Error::Store("không có trong kho".into()),
                other => Error::Store(other.to_string()),
            })
    }

    /// Gỡ Tài liệu: xoá bản sao PDF và kết quả OCR của nó khỏi kho, đồng thời bỏ
    /// các Lần nhắc, Vùng che và chỗ Chưa chắc của nó khỏi trạng thái Duyệt đã
    /// lưu (đúng GLOSSARY "Gỡ Tài liệu"). Ghi trong giao dịch.
    pub fn remove_document(&self, case: CaseId, doc: DocId) -> Result<()> {
        self.writable()?;
        let conn = self.conn.lock().unwrap();
        let tx = conn.unchecked_transaction().map_err(|e| Error::Store(e.to_string()))?;
        // Ánh xạ Tài liệu trong kho sang Tài liệu trong Hồ sơ đã lưu: cả hai đều
        // theo thứ tự thêm vào.
        let stored = Self::read_documents(&tx, case.0 as i64).map_err(|e| Error::Store(e.to_string()))?;
        let index = stored.iter().position(|d| d.id == doc).ok_or_else(|| Error::Store("không có Tài liệu".into()))?;
        if let Ok(json) = tx.query_row("SELECT json FROM review_state WHERE case_id = ?1", [case.0 as i64], |row| {
            row.get::<_, String>(0)
        }) {
            let mut state: ReviewState = serde_json::from_str(&json).map_err(|e| Error::Store(e.to_string()))?;
            if let Some(engine_doc) = state.case().documents().get(index) {
                let id = engine_doc.id;
                state.remove_document(id).map_err(|_| Error::Store("không gỡ được Tài liệu".into()))?;
                let json = serde_json::to_string(&state).map_err(|e| Error::Store(e.to_string()))?;
                tx.execute("UPDATE review_state SET json = ?2 WHERE case_id = ?1", rusqlite::params![case.0 as i64, json])
                    .map_err(|e| Error::Store(e.to_string()))?;
            }
        }
        tx.execute("DELETE FROM documents WHERE id = ?1 AND case_id = ?2", rusqlite::params![doc.0 as i64, case.0 as i64])
            .map_err(|e| Error::Store(e.to_string()))?;
        tx.execute(&format!("UPDATE cases SET modified_at = {MODIFIED_NOW} WHERE id = ?1"), [case.0 as i64])
            .map_err(|e| Error::Store(e.to_string()))?;
        tx.commit().map_err(|e| Error::Store(e.to_string()))?;
        Ok(())
    }

    /// OCR xong Tài liệu: lưu kết quả. Ghi trong giao dịch.
    pub fn set_ocr(&self, case: CaseId, doc: DocId, text: &DocumentText) -> Result<()> {
        self.writable()?;
        let json = serde_json::to_string(text).map_err(|e| Error::Store(e.to_string()))?;
        let conn = self.conn.lock().unwrap();
        let tx = conn.unchecked_transaction().map_err(|e| Error::Store(e.to_string()))?;
        tx.execute(
            "UPDATE documents SET ocr = ?3 WHERE id = ?1 AND case_id = ?2",
            rusqlite::params![doc.0 as i64, case.0 as i64, json],
        )
        .map_err(|e| Error::Store(e.to_string()))?;
        tx.commit().map_err(|e| Error::Store(e.to_string()))?;
        Ok(())
    }

    /// Lưu trạng thái Duyệt của Hồ sơ (không lịch sử Hoàn tác). Ghi trong giao
    /// dịch.
    pub fn set_review(&self, case: CaseId, state: &ReviewState) -> Result<()> {
        self.writable()?;
        let json = serde_json::to_string(state).map_err(|e| Error::Store(e.to_string()))?;
        let conn = self.conn.lock().unwrap();
        let tx = conn.unchecked_transaction().map_err(|e| Error::Store(e.to_string()))?;
        tx.execute(
            "INSERT INTO review_state (case_id, json) VALUES (?1, ?2)
             ON CONFLICT(case_id) DO UPDATE SET json = excluded.json",
            rusqlite::params![case.0 as i64, json],
        )
        .map_err(|e| Error::Store(e.to_string()))?;
        tx.execute(&format!("UPDATE cases SET modified_at = {MODIFIED_NOW} WHERE id = ?1"), [case.0 as i64])
            .map_err(|e| Error::Store(e.to_string()))?;
        tx.commit().map_err(|e| Error::Store(e.to_string()))?;
        Ok(())
    }

    /// Tên Hồ sơ.
    pub fn case_name(&self, id: CaseId) -> Result<String> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT name FROM cases WHERE id = ?1", [id.0 as i64], |row| row.get(0)).map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => Error::Store("không có trong kho".into()),
            other => Error::Store(other.to_string()),
        })
    }

    /// Thư mục xuất lần trước của Hồ sơ (`None`: chưa xuất lần nào).
    pub fn export_dir(&self, id: CaseId) -> Result<Option<PathBuf>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT export_dir FROM cases WHERE id = ?1", [id.0 as i64], |row| {
            row.get::<_, Option<String>>(0)
        })
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => Error::Store("không có trong kho".into()),
            other => Error::Store(other.to_string()),
        })
        .map(|dir| dir.map(PathBuf::from))
    }

    /// Mở Hồ sơ: dựng lại đủ Tài liệu, OCR, trạng thái Duyệt, Cách che Người như
    /// lúc đóng app.
    pub fn open_case(&self, id: CaseId) -> Result<ReopenedCase> {
        let conn = self.conn.lock().unwrap();
        let (name, redaction, export_dir): (String, String, Option<String>) = conn
            .query_row("SELECT name, person_redaction, export_dir FROM cases WHERE id = ?1", [id.0 as i64], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Error::Store("không có trong kho".into()),
                other => Error::Store(other.to_string()),
            })?;
        let documents = Self::read_documents(&conn, id.0 as i64).map_err(|e| Error::Store(e.to_string()))?;
        let review: Option<ReviewState> = conn
            .query_row("SELECT json FROM review_state WHERE case_id = ?1", [id.0 as i64], |row| row.get::<_, String>(0))
            .ok()
            .map(|j| serde_json::from_str(&j).expect("trạng thái Duyệt đã lưu đọc lại được"));
        Ok(ReopenedCase {
            name,
            person_redaction: serde_json::from_str(&redaction).expect("Cách che Người đã lưu đọc lại được"),
            documents,
            review,
            export_dir: export_dir.map(PathBuf::from),
        })
    }

    /// Nhớ lần xuất gần nhất của Tài liệu: `fingerprint` của kế hoạch xuất lúc
    /// đó, để báo "Đã sửa sau lần xuất".
    pub fn set_exported(&self, doc: DocId, fingerprint: &str) -> Result<()> {
        self.writable()?;
        let conn = self.conn.lock().unwrap();
        conn.execute("UPDATE documents SET export_fingerprint = ?2 WHERE id = ?1", rusqlite::params![doc.0 as i64, fingerprint])
            .map_err(|e| Error::Store(e.to_string()))?;
        Ok(())
    }

    /// Lần xuất gần nhất đã nhớ của Tài liệu (`None`: chưa xuất lần nào).
    pub fn export_fingerprint(&self, doc: DocId) -> Result<Option<String>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT export_fingerprint FROM documents WHERE id = ?1", [doc.0 as i64], |row| {
            row.get::<_, Option<String>>(0)
        })
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => Error::Store("không có trong kho".into()),
            other => Error::Store(other.to_string()),
        })
    }

    /// Nhớ thư mục xuất lần trước của Hồ sơ. Đường dẫn không phải UTF-8 thì báo
    /// lỗi chứ không lặng lẽ bỏ (kho lưu chữ).
    pub fn set_export_dir(&self, case: CaseId, dir: &Path) -> Result<()> {
        self.writable()?;
        let dir = dir.to_str().ok_or_else(|| Error::Store("đường dẫn thư mục xuất không phải UTF-8".into()))?;
        let conn = self.conn.lock().unwrap();
        conn.execute("UPDATE cases SET export_dir = ?2 WHERE id = ?1", rusqlite::params![case.0 as i64, dir])
            .map_err(|e| Error::Store(e.to_string()))?;
        Ok(())
    }

    /// Ghi cả Hồ sơ trong một giao dịch: kết quả OCR, trạng thái Duyệt, lần
    /// xuất, ngày sửa. Tắt app giữa chừng thì lần lưu trọn vẹn gần nhất còn
    /// nguyên.
    pub fn save_case(&self, case: CaseId, state: &ReviewState, ocr: &[(DocId, DocumentText)]) -> Result<()> {
        self.writable()?;
        let json = serde_json::to_string(state).map_err(|e| Error::Store(e.to_string()))?;
        let conn = self.conn.lock().unwrap();
        let tx = conn.unchecked_transaction().map_err(|e| Error::Store(e.to_string()))?;
        tx.execute(
            "INSERT INTO review_state (case_id, json) VALUES (?1, ?2)
             ON CONFLICT(case_id) DO UPDATE SET json = excluded.json",
            rusqlite::params![case.0 as i64, json],
        )
        .map_err(|e| Error::Store(e.to_string()))?;
        for (doc, text) in ocr {
            let json = serde_json::to_string(text).map_err(|e| Error::Store(e.to_string()))?;
            tx.execute("UPDATE documents SET ocr = ?2 WHERE id = ?1", rusqlite::params![doc.0 as i64, json]).map_err(|e| Error::Store(e.to_string()))?;
        }
        tx.execute(&format!("UPDATE cases SET modified_at = {MODIFIED_NOW} WHERE id = ?1"), [case.0 as i64])
            .map_err(|e| Error::Store(e.to_string()))?;
        tx.commit().map_err(|e| Error::Store(e.to_string()))?;
        Ok(())
    }
}

/// Mã băm nội dung PDF (FNV-1a hai biến 64 bit lệch pha, đủ phân biệt trùng
/// PDF ở quy mô của app), nhận trùng PDF theo nội dung chứ không theo đường dẫn.
fn pdf_hash(pdf: &[u8]) -> [u8; 16] {
    let (mut hi, mut lo) = (0xcbf2_9ce4_8422_2325_u64, 0x9e37_79b9_7f4a_7c15_u64);
    for b in pdf {
        hi = (hi ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        lo = (lo ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut out = [0u8; 16];
    out[..8].copy_from_slice(&hi.to_be_bytes());
    out[8..].copy_from_slice(&lo.to_be_bytes());
    out
}
