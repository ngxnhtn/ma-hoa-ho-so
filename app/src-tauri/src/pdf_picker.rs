//! Hộp chọn Tài liệu PDF để mở. Trên macOS 26, mỗi lần tạo một hộp chọn file
//! mới mất 0,4–4 giây (lần đầu lâu nhất, đo trên máy M1), nên app dựng sẵn một
//! hộp lúc khởi động và dùng lại cho mọi lần mở (~0,1 giây). Hệ điều hành khác
//! dùng hộp của plugin dialog.

use std::path::PathBuf;

use tauri::{AppHandle, WebviewWindow};

/// Dựng sẵn hộp chọn (gọi lúc khởi động, trên luồng chính, trước khi hiện cửa sổ).
pub fn warm_up() {
    #[cfg(target_os = "macos")]
    macos::warm_up();
}

/// Cho người dùng chọn một hoặc nhiều Tài liệu PDF; `None` khi huỷ.
pub async fn pick(window: WebviewWindow, app: AppHandle) -> Result<Option<Vec<PathBuf>>, String> {
    #[cfg(target_os = "macos")]
    {
        let (tx, rx) = std::sync::mpsc::channel();
        // Con trỏ cửa sổ chỉ dùng trên luồng chính; chuyển qua dạng số để gửi sang đó.
        let ns_window = window.ns_window().map_err(|e| e.to_string())? as usize;
        app.run_on_main_thread(move || macos::pick(ns_window, move |paths| drop(tx.send(paths))))
            .map_err(|e| e.to_string())?;
        tauri::async_runtime::spawn_blocking(move || rx.recv().unwrap_or(None)).await.map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "macos"))]
    {
        use tauri_plugin_dialog::DialogExt;
        let files = app.dialog().file().set_parent(&window).add_filter("PDF", &["pdf"]).blocking_pick_files();
        Ok(files.map(|files| files.into_iter().filter_map(|f| f.into_path().ok()).collect()))
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::RefCell;
    use std::path::PathBuf;

    use block2::RcBlock;
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSModalResponse, NSModalResponseOK, NSOpenPanel, NSWindow};
    use objc2_foundation::{NSArray, NSString};
    use objc2_uniform_type_identifiers::UTType;

    thread_local! {
        /// Hộp chọn dùng lại cho mọi lần mở; chỉ dùng trên luồng chính.
        static PANEL: RefCell<Option<Retained<NSOpenPanel>>> = const { RefCell::new(None) };
    }

    /// Hộp chọn PDF, dựng nếu chưa có.
    fn panel(mtm: MainThreadMarker) -> Retained<NSOpenPanel> {
        PANEL.with(|cell| {
            cell.borrow_mut()
                .get_or_insert_with(|| {
                    let panel = NSOpenPanel::openPanel(mtm);
                    panel.setCanChooseFiles(true);
                    panel.setCanChooseDirectories(false);
                    panel.setAllowsMultipleSelection(true);
                    if let Some(pdf) = UTType::typeWithFilenameExtension(&NSString::from_str("pdf")) {
                        panel.setAllowedContentTypes(&NSArray::from_retained_slice(&[pdf]));
                    }
                    panel
                })
                .clone()
        })
    }

    pub fn warm_up() {
        if let Some(mtm) = MainThreadMarker::new() {
            panel(mtm);
        }
    }

    /// Mở hộp chọn dạng sheet trên cửa sổ `ns_window`; `done` nhận các đường
    /// dẫn đã chọn (`None` khi huỷ). Chạy trên luồng chính.
    pub fn pick(ns_window: usize, done: impl FnOnce(Option<Vec<PathBuf>>) + 'static) {
        let Some(mtm) = MainThreadMarker::new() else { return done(None) };
        // SAFETY: con trỏ NSWindow của cửa sổ đang mở, lấy từ Tauri; dùng trên luồng chính.
        let window = unsafe { &*(ns_window as *const NSWindow) };
        let panel = panel(mtm);
        let chosen = panel.clone();
        let done = RefCell::new(Some(done));
        let handler = RcBlock::new(move |response: NSModalResponse| {
            let Some(done) = done.borrow_mut().take() else { return };
            if response != NSModalResponseOK {
                return done(None);
            }
            let urls = chosen.URLs();
            done(Some(urls.iter().filter_map(|url| url.path()).map(|p| PathBuf::from(p.to_string())).collect()));
        });
        panel.beginSheetModalForWindow_completionHandler(window, &handler);
    }
}
