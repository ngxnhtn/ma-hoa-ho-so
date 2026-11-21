//! Lớp Tauri mỏng: chỉ chuyển lời gọi từ giao diện sang `engine`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Mutex;

use engine::{Engine, PageInfo, RedactionRegion};
use tauri::{Manager, State, ipc::Response};

/// Tài liệu đang mở (ticket 01 chỉ mở một Tài liệu một lúc).
#[derive(Default)]
struct Current(Mutex<Option<Vec<u8>>>);

type CmdResult<T> = Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[tauri::command]
fn open_document(path: PathBuf, engine: State<Engine>, current: State<Current>) -> CmdResult<Vec<PageInfo>> {
    let pdf = std::fs::read(&path).map_err(err)?;
    let pages = engine.pages(&pdf).map_err(err)?;
    *current.0.lock().unwrap() = Some(pdf);
    Ok(pages)
}

/// Ảnh PNG của một trang, dùng để hiển thị.
#[tauri::command]
fn render_page(index: usize, dpi: f32, engine: State<Engine>, current: State<Current>) -> CmdResult<Response> {
    let guard = current.0.lock().unwrap();
    let pdf = guard.as_ref().ok_or("chưa mở Tài liệu")?;
    let img = engine.render_page(pdf, index, dpi).map_err(err)?;
    let mut png = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).map_err(err)?;
    Ok(Response::new(png))
}

#[tauri::command]
fn default_output_path(input: PathBuf) -> PathBuf {
    engine::redacted_file_name(&input)
}

#[tauri::command]
fn export_redacted(
    regions: Vec<RedactionRegion>,
    output: PathBuf,
    engine: State<Engine>,
    current: State<Current>,
) -> CmdResult<()> {
    let guard = current.0.lock().unwrap();
    let pdf = guard.as_ref().ok_or("chưa mở Tài liệu")?;
    let out = engine.redact(pdf, &regions).map_err(err)?;
    std::fs::write(output, out).map_err(err)
}

/// Thứ tự tìm PDFium: biến môi trường, thư mục resource khi đóng gói, `vendor/` khi dev.
fn pdfium_dir(app: &tauri::App) -> PathBuf {
    if let Ok(dir) = std::env::var("PDFIUM_LIB_DIR") {
        return dir.into();
    }
    if cfg!(debug_assertions) {
        return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../vendor/pdfium/lib");
    }
    app.path().resource_dir().unwrap_or_default()
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let engine = Engine::new(&pdfium_dir(app))?;
            app.manage(engine);
            app.manage(Current::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_document,
            render_page,
            default_output_path,
            export_redacted
        ])
        .run(tauri::generate_context!())
        .expect("không khởi động được ứng dụng");
}
