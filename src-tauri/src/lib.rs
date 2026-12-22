use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_opener::OpenerExt;
use xcompactor_core::archive_engine::extract_archive;
use xcompactor_core::batch::{run_batch, BatchCallbacks, BatchCancelHandle};
use xcompactor_core::detect::inspect_file;
use xcompactor_core::ffmpeg::{detect_capabilities, set_custom_ffmpeg_path as core_set_ffmpeg};
use xcompactor_core::presets::config_for_preset;
use xcompactor_core::types::*;

#[derive(Default)]
struct AppState {
    active_cancel: Mutex<Option<BatchCancelHandle>>,
}

struct TauriBatchCallbacks {
    app: AppHandle,
}

impl BatchCallbacks for TauriBatchCallbacks {
    fn on_progress(&self, progress: JobProgress) {
        let _ = self.app.emit("xcompactor:progress", progress);
    }

    fn on_item_done(&self, result: JobResult) {
        let _ = self.app.emit("xcompactor:item_done", result);
    }
}

#[tauri::command]
fn get_system_capabilities() -> SystemCapabilities {
    detect_capabilities()
}

#[tauri::command]
fn set_custom_ffmpeg_path(path: Option<String>) -> SystemCapabilities {
    core_set_ffmpeg(path);
    detect_capabilities()
}

#[tauri::command]
fn get_preset_config(preset: CompressionPreset) -> CompressionConfig {
    config_for_preset(preset)
}

#[tauri::command]
async fn inspect_files(paths: Vec<String>) -> Result<Vec<FileEntry>, String> {
    tokio::task::spawn_blocking(move || {
        let mut entries = Vec::new();
        for p in paths {
            let path = Path::new(&p);
            if path.is_file() {
                if let Ok(entry) = inspect_file(&p, true) {
                    entries.push(entry);
                }
            } else if path.is_dir() {
                for sub in walk_files(path) {
                    if let Ok(entry) = inspect_file(&sub.to_string_lossy(), false) {
                        entries.push(entry);
                    }
                }
            }
        }
        Ok(entries)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn walk_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file() {
                out.push(p);
            } else if p.is_dir() {
                out.extend(walk_files(&p));
            }
        }
    }
    out
}

#[tauri::command]
async fn start_batch_compression(
    app: AppHandle,
    state: State<'_, AppState>,
    items: Vec<BatchItemInput>,
    config: CompressionConfig,
) -> Result<BatchSummary, String> {
    let cancel_handle = BatchCancelHandle::new();
    if let Ok(mut guard) = state.active_cancel.lock() {
        *guard = Some(cancel_handle.clone());
    }

    let callbacks = Arc::new(TauriBatchCallbacks { app: app.clone() });
    let summary = run_batch(items, config, cancel_handle, callbacks).await;

    if let Ok(mut guard) = state.active_cancel.lock() {
        *guard = None;
    }

    let _ = app.emit("xcompactor:batch_done", summary.clone());
    Ok(summary)
}

#[tauri::command]
fn cancel_job(state: State<'_, AppState>, id: String) {
    if let Ok(guard) = state.active_cancel.lock() {
        if let Some(handle) = guard.as_ref() {
            handle.cancel_item(&id);
        }
    }
}

#[tauri::command]
fn cancel_all(state: State<'_, AppState>) {
    if let Ok(guard) = state.active_cancel.lock() {
        if let Some(handle) = guard.as_ref() {
            handle.cancel_all();
        }
    }
}

#[tauri::command]
async fn extract_archives(
    paths: Vec<String>,
    output_dir: Option<String>,
) -> Result<Vec<String>, String> {
    tokio::task::spawn_blocking(move || {
        let mut extracted_dirs = Vec::new();
        for p in paths {
            let input = PathBuf::from(&p);
            let stem = input
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("extracted");
            let base = output_dir
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    input
                        .parent()
                        .unwrap_or_else(|| Path::new("."))
                        .to_path_buf()
                });
            let dest = base.join(format!("{stem}_extracted"));
            extract_archive(&input, &dest).map_err(|e| e.to_string())?;
            extracted_dirs.push(dest.to_string_lossy().to_string());
        }
        Ok(extracted_dirs)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn reveal_in_folder(app: AppHandle, path: String) -> Result<(), String> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        app.opener()
            .reveal_item_in_dir(Path::new(&path))
            .map_err(|e| e.to_string())
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        app.opener()
            .open_path(path, None::<&str>)
            .map_err(|e| e.to_string())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            get_system_capabilities,
            set_custom_ffmpeg_path,
            get_preset_config,
            inspect_files,
            start_batch_compression,
            cancel_job,
            cancel_all,
            extract_archives,
            reveal_in_folder
        ])
        .run(tauri::generate_context!())
        .expect("error while running XCompactor");
}
