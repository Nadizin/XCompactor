use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, RichText, Stroke};
use xcompactor_core::batch::{run_batch, BatchCallbacks, BatchCancelHandle};
use xcompactor_core::detect::inspect_file;
use xcompactor_core::ffmpeg::{detect_capabilities, set_custom_ffmpeg_path};
use xcompactor_core::presets::config_for_preset;
use xcompactor_core::types::*;

use crate::config_panel::draw_config_panel;
use crate::i18n::{cat_label, format_bytes, format_duration, preset_info, tr, Lang, PRESETS};
use crate::theme::{apply_theme, Palette, TEXT_LG, TEXT_MD, TEXT_SM, TEXT_XS};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, PartialEq, Eq)]
enum MobileTab {
    Queue,
    Modes,
    History,
    Settings,
}

enum AppEvent {
    Progress(JobProgress),
    ItemDone(JobResult),
    BatchDone,
    EntriesAdded(Vec<FileEntry>),
    CapsUpdated(SystemCapabilities),
}

fn placeholder_caps() -> SystemCapabilities {
    SystemCapabilities {
        cpu_count: std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4),
        os: std::env::consts::OS.to_string(),
        is_mobile: cfg!(any(target_os = "android", target_os = "ios")),
        ffmpeg_available: false,
        ffmpeg_path: None,
        ffprobe_path: None,
        ffmpeg_version: None,
        available_video_encoders: Vec::new(),
        available_audio_encoders: Vec::new(),
        available_hw_accels: Vec::new(),
        encoder_flags: std::collections::HashMap::new(),
    }
}

struct ChannelCallbacks {
    tx: Mutex<Sender<AppEvent>>,
}

impl BatchCallbacks for ChannelCallbacks {
    fn on_progress(&self, progress: JobProgress) {
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(AppEvent::Progress(progress));
        }
    }

    fn on_item_done(&self, result: JobResult) {
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(AppEvent::ItemDone(result));
        }
    }
}

#[derive(Clone)]
struct UiItem {
    entry: FileEntry,
    status: JobStatus,
    progress: f64,
    stage: String,
    speed: Option<String>,
    eta_secs: Option<f64>,
    output_path: Option<String>,
    compressed_size: Option<u64>,
    saved_percent: Option<f64>,
    message: Option<String>,
    error: Option<String>,
    override_config: Option<CompressionConfig>,
}

impl UiItem {
    fn from_entry(entry: FileEntry) -> Self {
        Self {
            entry,
            status: JobStatus::Queued,
            progress: 0.0,
            stage: String::new(),
            speed: None,
            eta_secs: None,
            output_path: None,
            compressed_size: None,
            saved_percent: None,
            message: None,
            error: None,
            override_config: None,
        }
    }
}

enum QueueAction {
    Remove(String),
    Cancel(String),
    Retry(String),
    Override(String),
    Reveal(String),
}

fn preset_to_config(preset: CompressionPreset, current: &CompressionConfig) -> CompressionConfig {
    if preset == CompressionPreset::Custom {
        let mut cfg = current.clone();
        cfg.preset = CompressionPreset::Custom;
        return cfg;
    }
    let mut base = config_for_preset(preset);
    base.output_dir = current.output_dir.clone();
    base.output_suffix = current.output_suffix.clone();
    base.concurrency = current.concurrency;
    base.overwrite = current.overwrite;
    base.force_archive_all = current.force_archive_all;
    base.size_limit_enabled = current.size_limit_enabled;
    base.max_size_mb = current.max_size_mb;
    base
}

fn format_mb_number(mb: f64) -> String {
    if (mb - mb.round()).abs() < 0.005 {
        format!("{mb:.0}")
    } else {
        format!("{mb:.1}")
    }
}

fn reveal_in_folder(path: &str) {
    let p = Path::new(path);
    #[cfg(target_os = "windows")]
    {
        let target = if p.is_dir() {
            p.to_path_buf()
        } else {
            p.parent().unwrap_or(Path::new(".")).to_path_buf()
        };
        let _ = std::process::Command::new("explorer").arg(target).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let target = if p.is_dir() {
            p.to_path_buf()
        } else {
            p.parent().unwrap_or(Path::new(".")).to_path_buf()
        };
        let _ = std::process::Command::new("xdg-open").arg(target).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg("-R").arg(p).spawn();
    }
    #[cfg(target_os = "android")]
    {
        let _ = path;
    }
}

fn collect_path(path: &Path, with_probe: bool, entries: &mut Vec<FileEntry>) {
    if path.is_file() {
        if let Ok(entry) = inspect_file(&path.to_string_lossy(), with_probe) {
            entries.push(entry);
        }
    } else if path.is_dir() {
        if let Ok(read) = std::fs::read_dir(path) {
            for entry in read.flatten() {
                collect_path(&entry.path(), false, entries);
            }
        }
    }
}

fn ratio_bar_width(ui: &mut egui::Ui, width: f32, ratio: f32, color: Color32, bg: Color32) {
    let width = width.max(20.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::same(4), bg);
    let r = ratio.clamp(0.0, 1.0);
    if r > 0.0 {
        let mut fill = rect;
        fill.set_width((rect.width() * r).max(2.0));
        painter.rect_filled(fill, egui::CornerRadius::same(4), color);
    }
}

fn ratio_bar(ui: &mut egui::Ui, ratio: f32, color: Color32, bg: Color32) {
    let width = ui.available_width().max(20.0);
    ratio_bar_width(ui, width, ratio, color, bg);
}

fn is_compact(ui: &egui::Ui) -> bool {
    ui.ctx().screen_rect().width() < 900.0
}

fn small_button(ui: &mut egui::Ui, label: &str, p: Palette) -> bool {
    let compact = is_compact(ui);
    ui.add(
        egui::Button::new(RichText::new(label).size(TEXT_SM).color(p.fg))
            .fill(p.raised)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(6)
            .min_size(egui::vec2(0.0, if compact { 48.0 } else { 0.0 })),
    )
    .clicked()
}

fn quiet_button(ui: &mut egui::Ui, label: &str, p: Palette) -> bool {
    let compact = is_compact(ui);
    let resp = ui.add(
        egui::Button::new(RichText::new(label).size(TEXT_XS).color(p.muted))
            .frame(false)
            .min_size(egui::vec2(0.0, if compact { 44.0 } else { 0.0 })),
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn chip_button(ui: &mut egui::Ui, label: &str, selected: bool, p: Palette) -> bool {
    let compact = is_compact(ui);
    let btn = egui::Button::new(RichText::new(label).size(TEXT_SM).color(if selected {
        p.accent
    } else {
        p.muted
    }))
    .fill(if selected {
        p.accent_soft
    } else {
        Color32::TRANSPARENT
    })
    .stroke(Stroke::new(
        1.0_f32,
        if selected {
            p.accent_border
        } else {
            p.border_subtle
        },
    ))
    .corner_radius(6)
    .min_size(egui::vec2(0.0, if compact { 48.0 } else { 0.0 }));
    ui.add(btn).clicked()
}

fn draw_filter_chips(
    ui: &mut egui::Ui,
    queue: &[UiItem],
    lang: Lang,
    p: Palette,
    filter_cat: &mut Option<FileCategory>,
) {
    let all_label = format!("{} ({})", tr(lang, "Todos", "All"), queue.len());
    if chip_button(ui, &all_label, filter_cat.is_none(), p) {
        *filter_cat = None;
    }
    let mut counts = std::collections::HashMap::new();
    for item in queue {
        *counts.entry(item.entry.category).or_insert(0usize) += 1;
    }
    for cat in [
        FileCategory::Video,
        FileCategory::Image,
        FileCategory::Audio,
        FileCategory::Pdf,
        FileCategory::Document,
        FileCategory::Archive,
    ] {
        if let Some(count) = counts.get(&cat) {
            let label = format!("{} ({})", cat_label(lang, cat), count);
            if chip_button(ui, &label, *filter_cat == Some(cat), p) {
                *filter_cat = Some(cat);
            }
        }
    }
}

fn primary_button(ui: &mut egui::Ui, label: &str, p: Palette, enabled: bool) -> bool {
    let compact = is_compact(ui);
    let text_color = if enabled { p.accent_fg } else { p.subtle };
    let btn = egui::Button::new(
        RichText::new(label)
            .size(TEXT_MD)
            .strong()
            .color(text_color),
    )
    .fill(if enabled { p.accent } else { p.raised })
    .stroke(Stroke::new(
        1.0_f32,
        if enabled { p.accent } else { p.border },
    ))
    .corner_radius(8)
    .min_size(egui::vec2(0.0, if compact { 48.0 } else { 0.0 }));
    ui.add_enabled(enabled, btn).clicked()
}

pub struct XCompactorApp {
    logo: egui::TextureHandle,
    lang: Lang,
    dark: bool,
    is_demo: bool,
    caps_ready: bool,
    config: CompressionConfig,
    max_size_text: String,
    active_category: FileCategory,
    queue: Vec<UiItem>,
    history: Vec<UiItem>,
    search: String,
    filter_cat: Option<FileCategory>,
    is_processing: bool,
    is_adding: bool,
    cancel_handle: Option<BatchCancelHandle>,
    tx: Sender<AppEvent>,
    rx: Receiver<AppEvent>,
    mobile_tab: MobileTab,
    show_settings: bool,
    override_item: Option<String>,
    override_draft: Option<CompressionConfig>,
    override_category: FileCategory,
    override_max_size_text: String,
    caps: SystemCapabilities,
    ffmpeg_input: String,
    undo_snapshot: Option<Vec<UiItem>>,
    undo_until: Option<Instant>,
}

impl XCompactorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = mpsc::channel();
        let logo_img = image::load_from_memory(include_bytes!("../../../assets/icon.png"))
            .expect("embedded app icon")
            .to_rgba8();
        let (logo_w, logo_h) = logo_img.dimensions();
        let logo = cc.egui_ctx.load_texture(
            "xcompactor_logo",
            egui::ColorImage::from_rgba_unmultiplied(
                [logo_w as usize, logo_h as usize],
                logo_img.as_raw(),
            ),
            egui::TextureOptions::LINEAR,
        );
        let args: Vec<String> = std::env::args().collect();
        let demo = args.iter().any(|a| a == "--demo");
        let demo_modes = args.iter().any(|a| a == "--demo-modes");
        let light = args.iter().any(|a| a == "--light");
        let mut config = CompressionConfig::default();
        let active_category;
        let queue;
        if demo {
            config.size_limit_enabled = true;
            config.preset = CompressionPreset::Custom;
            config.max_size_mb = 10.0;
            active_category = FileCategory::Image;
            queue = demo_queue();
        } else {
            active_category = FileCategory::Video;
            queue = Vec::new();
        }
        let max_size_text = format_mb_number(config.max_size_mb);
        let caps = placeholder_caps();
        let ffmpeg_input = String::new();

        let caps_tx = tx.clone();
        std::thread::spawn(move || {
            let caps = detect_capabilities();
            let _ = caps_tx.send(AppEvent::CapsUpdated(caps));
        });

        Self {
            logo,
            lang: Lang::Pt,
            dark: !light,
            is_demo: demo,
            caps_ready: false,
            config,
            max_size_text,
            active_category,
            queue,
            history: Vec::new(),
            search: String::new(),
            filter_cat: None,
            is_processing: false,
            is_adding: false,
            cancel_handle: None,
            tx,
            rx,
            mobile_tab: if demo_modes {
                MobileTab::Modes
            } else {
                MobileTab::Queue
            },
            show_settings: false,
            override_item: None,
            override_draft: None,
            override_category: FileCategory::Video,
            override_max_size_text: String::new(),
            caps,
            ffmpeg_input,
            undo_snapshot: None,
            undo_until: None,
        }
    }

    fn poll_events(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                AppEvent::Progress(prog) => {
                    if let Some(item) = self.queue.iter_mut().find(|i| i.entry.id == prog.id) {
                        item.status = prog.status;
                        item.progress = prog.percent;
                        item.stage = prog.stage;
                        item.speed = prog.speed;
                        item.eta_secs = prog.eta_secs;
                    }
                }
                AppEvent::ItemDone(result) => {
                    let mut history_item = None;
                    if let Some(item) = self.queue.iter_mut().find(|i| i.entry.id == result.id) {
                        item.status = result.status.clone();
                        if matches!(result.status, JobStatus::Done) {
                            item.progress = 100.0;
                        }
                        item.output_path = result.output_path.clone();
                        item.compressed_size = Some(result.compressed_size);
                        item.saved_percent = Some(result.saved_percent);
                        item.message = result.message.clone();
                        item.error = result.error.clone();
                        if matches!(
                            result.status,
                            JobStatus::Done | JobStatus::SkippedKeptOriginal
                        ) {
                            history_item = Some(item.clone());
                        }
                    }
                    if let Some(h) = history_item {
                        self.history.retain(|i| i.entry.id != h.entry.id);
                        self.history.insert(0, h);
                        self.history.truncate(100);
                    }
                }
                AppEvent::BatchDone => {
                    self.is_processing = false;
                    self.cancel_handle = None;
                }
                AppEvent::EntriesAdded(entries) => {
                    self.is_adding = false;
                    self.add_entries(entries);
                }
                AppEvent::CapsUpdated(caps) => {
                    self.caps_ready = true;
                    self.ffmpeg_input = caps.ffmpeg_path.clone().unwrap_or_default();
                    self.caps = caps;
                }
            }
        }
        if self.is_processing || self.is_adding || !self.caps_ready {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if let Some(until) = self.undo_until {
            if Instant::now() >= until {
                self.undo_snapshot = None;
                self.undo_until = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
        }
    }

    fn add_entries(&mut self, entries: Vec<FileEntry>) {
        let mut existing: std::collections::HashSet<(String, u64)> = self
            .queue
            .iter()
            .map(|i| (i.entry.path.clone(), i.entry.size_bytes))
            .collect();
        let mut first_cat = None;
        for entry in entries {
            let key = (entry.path.clone(), entry.size_bytes);
            if existing.insert(key) {
                if first_cat.is_none() && entry.category != FileCategory::Other {
                    first_cat = Some(entry.category);
                }
                self.queue.push(UiItem::from_entry(entry));
            }
        }
        if let Some(cat) = first_cat {
            self.active_category = cat;
            self.filter_cat = None;
        }
        self.mobile_tab = MobileTab::Queue;
    }

    fn spawn_add_paths(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        self.is_adding = true;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let mut entries = Vec::new();
            for p in paths {
                collect_path(&p, true, &mut entries);
            }
            let _ = tx.send(AppEvent::EntriesAdded(entries));
        });
    }

    fn pick_files(&mut self) {
        #[cfg(not(target_os = "android"))]
        {
            if let Some(paths) = rfd::FileDialog::new().pick_files() {
                self.spawn_add_paths(paths);
            }
        }
    }

    fn pick_folder(&mut self) {
        #[cfg(not(target_os = "android"))]
        {
            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                self.spawn_add_paths(vec![dir]);
            }
        }
    }

    fn pick_output_folder(&mut self) {
        #[cfg(not(target_os = "android"))]
        {
            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                self.config.output_dir = Some(dir.to_string_lossy().to_string());
            }
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let paths: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !paths.is_empty() {
            self.spawn_add_paths(paths);
        }
    }

    fn start_ids(&mut self, ids: Vec<String>) {
        if ids.is_empty() || self.is_processing {
            return;
        }
        let mut items = Vec::new();
        for id in &ids {
            if let Some(item) = self.queue.iter_mut().find(|i| i.entry.id == *id) {
                item.status = JobStatus::Running;
                item.progress = 2.0;
                item.stage = "...".to_string();
                item.error = None;
                items.push(BatchItemInput {
                    id: item.entry.id.clone(),
                    path: item.entry.path.clone(),
                    override_config: item.override_config.clone(),
                });
            }
        }
        if items.is_empty() {
            return;
        }
        let config = self.config.clone();
        let cancel = BatchCancelHandle::new();
        self.cancel_handle = Some(cancel.clone());
        self.is_processing = true;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            let callbacks = Arc::new(ChannelCallbacks {
                tx: Mutex::new(tx.clone()),
            });
            let _ = rt.block_on(run_batch(items, config, cancel, callbacks));
            let _ = tx.send(AppEvent::BatchDone);
        });
    }

    fn handle_start_batch(&mut self) {
        let ids: Vec<String> = self
            .queue
            .iter()
            .filter(|i| {
                matches!(
                    i.status,
                    JobStatus::Queued | JobStatus::Error | JobStatus::Cancelled
                )
            })
            .map(|i| i.entry.id.clone())
            .collect();
        self.start_ids(ids);
    }

    fn handle_cancel_all(&mut self) {
        if let Some(handle) = &self.cancel_handle {
            handle.cancel_all();
        }
    }

    fn filtered_queue(&self) -> Vec<&UiItem> {
        let q = self.search.trim().to_lowercase();
        self.queue
            .iter()
            .filter(|item| {
                if let Some(cat) = self.filter_cat {
                    if item.entry.category != cat {
                        return false;
                    }
                }
                if !q.is_empty() && !item.entry.name.to_lowercase().contains(&q) {
                    return false;
                }
                true
            })
            .collect()
    }

    fn draw_header(&mut self, ctx: &egui::Context, p: Palette) {
        let desktop = ctx.screen_rect().width() >= 900.0;
        egui::TopBottomPanel::top("header")
            .exact_height(if desktop { 56.0 } else { 64.0 })
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let icon = egui::Image::from_texture(egui::load::SizedTexture::new(
                        self.logo.id(),
                        egui::vec2(28.0, 28.0),
                    ));
                    ui.add(icon);
                    ui.label(
                        RichText::new("XCompactor")
                            .size(TEXT_LG)
                            .strong()
                            .color(p.fg),
                    );
                    if self.is_demo && ctx.screen_rect().width() >= 380.0 {
                        egui::Frame::new()
                            .fill(p.raised)
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .corner_radius(6)
                            .inner_margin(egui::Margin::symmetric(8, 3))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(tr(self.lang, "Dados de exemplo", "Sample data"))
                                        .size(TEXT_XS)
                                        .color(p.muted),
                                );
                            });
                    }
                    if self.is_adding {
                        ui.label(
                            RichText::new(tr(self.lang, "lendo arquivos...", "reading files..."))
                                .size(TEXT_XS)
                                .color(p.muted),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if desktop && small_button(ui, tr(self.lang, "Ajustes", "Settings"), p) {
                            self.show_settings = true;
                        }
                        let theme_label = if self.dark {
                            tr(self.lang, "Claro", "Light")
                        } else {
                            tr(self.lang, "Escuro", "Dark")
                        };
                        if small_button(ui, theme_label, p) {
                            self.dark = !self.dark;
                        }
                        if small_button(ui, self.lang.label(), p) {
                            self.lang.toggle();
                        }
                    });
                });
            });
    }

    fn draw_preset_strip(&mut self, ctx: &egui::Context, p: Palette) {
        let desktop = ctx.screen_rect().width() >= 900.0;
        egui::TopBottomPanel::top("preset_strip")
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(egui::Margin::symmetric(if desktop { 16 } else { 12 }, 8)),
            )
            .show(ctx, |ui| {
                if desktop {
                    egui::ScrollArea::horizontal()
                        .id_salt("preset_scroll")
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(tr(self.lang, "Modo", "Mode"))
                                        .size(TEXT_XS)
                                        .color(p.subtle),
                                );
                                for preset in PRESETS {
                                    let active = self.config.preset == preset;
                                    let (name, desc) = preset_info(self.lang, preset);
                                    let label = if ui.available_width() > 720.0 {
                                        format!("{name}\n{desc}")
                                    } else {
                                        name.to_string()
                                    };
                                    let btn = egui::Button::new(
                                        RichText::new(label).size(TEXT_SM).color(if active {
                                            p.accent
                                        } else {
                                            p.muted
                                        }),
                                    )
                                    .fill(if active {
                                        p.accent_soft
                                    } else {
                                        Color32::TRANSPARENT
                                    })
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        if active {
                                            p.accent_border
                                        } else {
                                            Color32::TRANSPARENT
                                        },
                                    ))
                                    .corner_radius(8);
                                    if ui.add(btn).clicked() {
                                        self.config = preset_to_config(preset, &self.config);
                                        self.max_size_text =
                                            format_mb_number(self.config.max_size_mb);
                                    }
                                }
                            });
                        });
                } else {
                    let lang = self.lang;
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(tr(lang, "Modo", "Mode"))
                                .size(TEXT_XS)
                                .color(p.subtle),
                        );
                        let (name, desc) = preset_info(lang, self.config.preset);
                        let mut selected = self.config.preset;
                        let mut changed = false;
                        egui::ComboBox::from_id_salt("preset_combo")
                            .selected_text(format!("{name} ({desc})"))
                            .width((ui.available_width() - 4.0).max(160.0))
                            .show_ui(ui, |ui| {
                                for preset in PRESETS {
                                    let (n, d) = preset_info(lang, preset);
                                    if ui
                                        .selectable_value(
                                            &mut selected,
                                            preset,
                                            format!("{n} ({d})"),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                }
                            });
                        if changed {
                            self.config = preset_to_config(selected, &self.config);
                            self.max_size_text = format_mb_number(self.config.max_size_mb);
                        }
                    });
                }
            });
    }

    fn draw_config_side(&mut self, ui: &mut egui::Ui, p: Palette, compact: bool) {
        let (preset_name, _) = preset_info(self.lang, self.config.preset);
        let engine = if !self.caps_ready {
            tr(self.lang, "detectando...", "detecting...")
        } else if self.caps.ffmpeg_available {
            "FFmpeg"
        } else {
            tr(self.lang, "Motor Rust", "Rust Core")
        };
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(preset_name)
                    .size(TEXT_MD)
                    .strong()
                    .color(p.fg),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(engine).size(TEXT_XS).color(p.muted));
            });
        });
        ui.separator();
        draw_config_panel(
            ui,
            &mut self.config,
            &mut self.active_category,
            self.lang,
            p,
            &self.caps.available_hw_accels,
            &mut self.max_size_text,
            compact,
        );
    }

    fn draw_queue_row(
        &self,
        ui: &mut egui::Ui,
        item: &UiItem,
        p: Palette,
        actions: &mut Vec<QueueAction>,
    ) {
        let effective = item.override_config.as_ref().unwrap_or(&self.config);
        let compact = is_compact(ui);
        let ext = if item.entry.extension.is_empty() {
            item.entry.category_str(self.lang).to_uppercase()
        } else {
            item.entry.extension.to_uppercase()
        };
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.spacing_mut().interact_size.y = 18.0;
        ui.horizontal_top(|ui| {
            if !compact {
                ui.vertical(|ui| {
                    ui.set_min_width(40.0);
                    ui.label(RichText::new(&ext).monospace().size(10.0).color(p.subtle));
                });
            }

            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if compact {
                        ui.label(RichText::new(&ext).monospace().size(10.0).color(p.subtle));
                    }
                    ui.add(
                        egui::Label::new(
                            RichText::new(&item.entry.name)
                                .size(TEXT_MD)
                                .strong()
                                .color(p.fg),
                        )
                        .truncate(),
                    )
                    .on_hover_text(&item.entry.name);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if matches!(item.status, JobStatus::Running) {
                            if small_button(ui, tr(self.lang, "Cancelar", "Cancel"), p) {
                                actions.push(QueueAction::Cancel(item.entry.id.clone()));
                            }
                        } else {
                            if quiet_button(ui, tr(self.lang, "Remover", "Remove"), p) {
                                actions.push(QueueAction::Remove(item.entry.id.clone()));
                            }
                            if small_button(ui, tr(self.lang, "Ajustar", "Adjust"), p) {
                                actions.push(QueueAction::Override(item.entry.id.clone()));
                            }
                        }
                    });
                });

                ui.horizontal_wrapped(|ui| {
                    let mut size_text = format_bytes(Some(item.entry.size_bytes));
                    if matches!(item.status, JobStatus::Done) {
                        if let Some(comp) = item.compressed_size {
                            size_text.push_str(&format!(" → {}", format_bytes(Some(comp))));
                        }
                    }
                    ui.label(RichText::new(size_text).size(TEXT_SM).monospace().color(
                        if matches!(item.status, JobStatus::Done) {
                            p.saved
                        } else {
                            p.muted
                        },
                    ));
                    if let Some(pct) = item.saved_percent {
                        if matches!(item.status, JobStatus::Done) {
                            ui.label(
                                RichText::new(format!("-{pct:.1}%"))
                                    .size(TEXT_SM)
                                    .strong()
                                    .monospace()
                                    .color(p.saved),
                            );
                        }
                    }
                    if let Some(probe) = &item.entry.probe {
                        if let (Some(w), Some(h)) = (probe.width, probe.height) {
                            ui.label(
                                RichText::new(format!("{w}x{h}"))
                                    .size(TEXT_XS)
                                    .monospace()
                                    .color(p.subtle),
                            );
                        }
                        let dur = format_duration(probe.duration_secs);
                        if !dur.is_empty() {
                            ui.label(RichText::new(dur).size(TEXT_XS).monospace().color(p.subtle));
                        }
                    }
                    let hint = queue_target_hint(self.lang, item, effective);
                    if !hint.is_empty() && matches!(item.status, JobStatus::Queued) {
                        ui.label(
                            RichText::new(hint)
                                .size(TEXT_XS)
                                .monospace()
                                .color(p.subtle),
                        );
                    }
                    if !item.stage.is_empty() && matches!(item.status, JobStatus::Running) {
                        ui.label(
                            RichText::new(&item.stage)
                                .size(TEXT_XS)
                                .monospace()
                                .color(p.subtle),
                        );
                    }
                    if item.override_config.is_some() {
                        ui.label(
                            RichText::new(tr(self.lang, "ajuste individual", "per-file override"))
                                .size(TEXT_XS)
                                .color(p.accent),
                        );
                    }
                });

                match item.status {
                    JobStatus::Done => {
                        let ratio = if item.entry.size_bytes > 0 {
                            item.compressed_size.unwrap_or(item.entry.size_bytes) as f32
                                / item.entry.size_bytes as f32
                        } else {
                            1.0
                        };
                        let kept_pct = (ratio * 100.0).round() as i32;
                        ui.horizontal(|ui| {
                            let caption = format!(
                                "{kept_pct}% {}",
                                tr(self.lang, "do original", "of original")
                            );
                            let bar_w = (ui.available_width() - 124.0).max(80.0);
                            ratio_bar_width(ui, bar_w, ratio, p.saved, p.raised);
                            ui.label(
                                RichText::new(caption)
                                    .size(TEXT_XS)
                                    .monospace()
                                    .color(p.subtle),
                            );
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(tr(self.lang, "Concluído", "Done"))
                                    .size(TEXT_XS)
                                    .color(p.saved),
                            );
                            if let Some(out) = &item.output_path {
                                if small_button(ui, tr(self.lang, "Abrir pasta", "Open folder"), p)
                                    && !out.is_empty()
                                {
                                    actions.push(QueueAction::Reveal(out.clone()));
                                }
                            }
                            if let Some(msg) = &item.message {
                                if !msg.is_empty() {
                                    ui.label(RichText::new(msg).size(TEXT_XS).color(p.warn));
                                }
                            }
                        });
                    }
                    JobStatus::Running => {
                        let ratio = (item.progress / 100.0) as f32;
                        ratio_bar(ui, ratio, p.accent, p.raised);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{:.0}% {}",
                                    item.progress,
                                    item.speed.clone().unwrap_or_default()
                                ))
                                .size(TEXT_XS)
                                .monospace()
                                .color(p.muted),
                            );
                            if let Some(eta) = item.eta_secs {
                                ui.label(
                                    RichText::new(format!("ETA {}s", eta.round()))
                                        .size(TEXT_XS)
                                        .monospace()
                                        .color(p.subtle),
                                );
                            }
                        });
                    }
                    JobStatus::Queued => {
                        ui.label(
                            RichText::new(tr(self.lang, "Na fila", "Queued"))
                                .size(TEXT_XS)
                                .color(p.subtle),
                        );
                    }
                    JobStatus::SkippedKeptOriginal => {
                        ui.label(
                            RichText::new(item.message.clone().unwrap_or_else(|| {
                                tr(self.lang, "Original mantido", "Kept original").to_string()
                            }))
                            .size(TEXT_XS)
                            .color(p.warn),
                        );
                    }
                    JobStatus::Cancelled => {
                        ui.label(
                            RichText::new(tr(self.lang, "Cancelado", "Cancelled"))
                                .size(TEXT_XS)
                                .color(p.warn),
                        );
                    }
                    JobStatus::Error => {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(
                                    item.error.clone().unwrap_or_else(|| {
                                        tr(self.lang, "Erro", "Error").to_string()
                                    }),
                                )
                                .size(TEXT_XS)
                                .color(p.danger),
                            );
                            if small_button(ui, tr(self.lang, "Tentar de novo", "Retry"), p) {
                                actions.push(QueueAction::Retry(item.entry.id.clone()));
                            }
                        });
                    }
                }
            });
        });
    }

    fn draw_queue_workbench(&mut self, ui: &mut egui::Ui, p: Palette) {
        let compact = is_compact(ui);
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(tr(self.lang, "+ Adicionar arquivos", "+ Add files"))
                .clicked()
            {
                self.pick_files();
            }
            if ui.button(tr(self.lang, "Pasta", "Folder")).clicked() {
                self.pick_folder();
            }
            if !compact {
                ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text(tr(self.lang, "Filtrar arquivos...", "Filter files..."))
                        .desired_width(180.0),
                );
            }
            if !self.queue.is_empty() && !self.is_processing {
                if !compact && small_button(ui, tr(self.lang, "Limpar concluídos", "Clear done"), p)
                {
                    self.queue
                        .retain(|i| matches!(i.status, JobStatus::Running | JobStatus::Queued));
                }
                if small_button(ui, tr(self.lang, "Limpar fila", "Clear queue"), p) {
                    self.undo_snapshot = Some(self.queue.clone());
                    self.undo_until = Some(Instant::now() + Duration::from_secs(6));
                    self.queue.clear();
                }
            }
        });

        if !self.queue.is_empty() {
            ui.add_space(2.0);
            let lang = self.lang;
            if compact {
                let mut counts = std::collections::HashMap::new();
                for item in &self.queue {
                    *counts.entry(item.entry.category).or_insert(0usize) += 1;
                }
                let total_len = self.queue.len();
                let mut filter_cat = self.filter_cat;
                let selected_label = match filter_cat {
                    None => format!("{} ({})", tr(lang, "Todos", "All"), total_len),
                    Some(cat) => format!(
                        "{} ({})",
                        cat_label(lang, cat),
                        counts.get(&cat).copied().unwrap_or(0)
                    ),
                };
                egui::ComboBox::from_id_salt("filter_combo")
                    .selected_text(selected_label)
                    .width((ui.available_width() - 4.0).clamp(140.0, 240.0))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut filter_cat,
                            None,
                            format!("{} ({})", tr(lang, "Todos", "All"), total_len),
                        );
                        for cat in [
                            FileCategory::Video,
                            FileCategory::Image,
                            FileCategory::Audio,
                            FileCategory::Pdf,
                            FileCategory::Document,
                            FileCategory::Archive,
                        ] {
                            if let Some(count) = counts.get(&cat) {
                                ui.selectable_value(
                                    &mut filter_cat,
                                    Some(cat),
                                    format!("{} ({})", cat_label(lang, cat), count),
                                );
                            }
                        }
                    });
                self.filter_cat = filter_cat;
            } else {
                ui.horizontal_wrapped(|ui| {
                    draw_filter_chips(ui, &self.queue, lang, p, &mut self.filter_cat);
                });
            }
        }

        // Undo snackbar
        if self.undo_snapshot.is_some() {
            let count = self.undo_snapshot.as_ref().map(|s| s.len()).unwrap_or(0);
            egui::Frame::new()
                .fill(p.raised)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(8)
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{} movido(s) para fora da fila", count))
                                .size(TEXT_SM)
                                .color(p.fg),
                        );
                        if small_button(ui, tr(self.lang, "Desfazer", "Undo"), p) {
                            if let Some(snapshot) = self.undo_snapshot.take() {
                                self.queue = snapshot;
                            }
                            self.undo_until = None;
                        }
                    });
                });
        }

        let avail_h = ui.available_height();
        let bottom_h = 56.0;
        let scroll_h = (avail_h - bottom_h).max(100.0);

        egui::ScrollArea::vertical()
            .max_height(scroll_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let filtered = self.filtered_queue();
                if self.queue.is_empty() {
                    let drop_frame = egui::Frame::new()
                        .fill(p.surface)
                        .stroke(Stroke::new(1.5_f32, p.border))
                        .corner_radius(12)
                        .inner_margin(egui::Margin::same(28));
                    drop_frame.show(ui, |ui| {
                        ui.set_min_height(240.0);
                        ui.vertical_centered(|ui| {
                            ui.add_space(50.0);
                            ui.label(
                                RichText::new(tr(self.lang, "Solte arquivos aqui", "Drop files here"))
                                    .size(TEXT_LG)
                                    .strong()
                                    .color(p.fg),
                            );
                            ui.label(
                                RichText::new(tr(
                                    self.lang,
                                    "Vídeos, imagens, áudios, PDFs, Office, SVG, JSON ou qualquer arquivo em lote",
                                    "Videos, images, audio, PDFs, Office, SVG, JSON or any batch of files",
                                ))
                                .size(TEXT_SM)
                                .color(p.muted),
                            );
                            ui.add_space(18.0);
                            if ui
                                .button(tr(self.lang, "+ Adicionar arquivos", "+ Add files"))
                                .clicked()
                            {
                                self.pick_files();
                            }
                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(
                                    "MP4 / MKV / WebM / PNG / JPG / WebP / AVIF / PDF / DOCX / ZST / 7Z / ZIP",
                                )
                                .size(TEXT_XS)
                                .monospace()
                                .color(p.subtle),
                            );
                        });
                    });
                } else if filtered.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(40.0);
                        ui.label(
                            RichText::new(tr(
                                self.lang,
                                "Nenhum arquivo corresponde ao filtro atual.",
                                "No files match the current filter.",
                            ))
                            .color(p.muted),
                        );
                        if ui.button(tr(self.lang, "Limpar filtros", "Clear filters")).clicked() {
                            self.filter_cat = None;
                            self.search.clear();
                        }
                    });
                } else {
                    let mut actions = Vec::new();
                    egui::Frame::new()
                        .fill(p.surface)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .corner_radius(8)
                        .inner_margin(egui::Margin::same(0))
                        .show(ui, |ui| {
                            for (idx, item) in filtered.iter().enumerate() {
                                if idx > 0 {
                                    let (rect, _) = ui.allocate_exact_size(
                                        egui::vec2(ui.available_width(), 1.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().rect_filled(rect, 0.0, p.border_subtle);
                                }
                                egui::Frame::new()
                                    .inner_margin(egui::Margin::symmetric(12, 8))
                                    .show(ui, |ui| {
                                        self.draw_queue_row(ui, item, p, &mut actions);
                                    });
                            }
                        });
                    for action in actions {
                        match action {
                            QueueAction::Remove(id) => {
                                if !self.is_processing {
                                    self.queue.retain(|i| i.entry.id != id);
                                }
                            }
                            QueueAction::Cancel(id) => {
                                if let Some(handle) = &self.cancel_handle {
                                    handle.cancel_item(&id);
                                }
                            }
                            QueueAction::Retry(id) => {
                                self.start_ids(vec![id]);
                            }
                            QueueAction::Override(id) => {
                                if let Some(item) =
                                    self.queue.iter().find(|i| i.entry.id == id).cloned()
                                {
                                    let draft = item
                                        .override_config
                                        .clone()
                                        .unwrap_or_else(|| self.config.clone());
                                    self.override_max_size_text =
                                        format_mb_number(draft.max_size_mb);
                                    self.override_category = if item.entry.category
                                        == FileCategory::Other
                                    {
                                        FileCategory::Archive
                                    } else {
                                        item.entry.category
                                    };
                                    self.override_draft = Some(draft);
                                    self.override_item = Some(id);
                                }
                            }
                            QueueAction::Reveal(path) => reveal_in_folder(&path),
                        }
                    }
                }
                ui.add_space(6.0);
            });

        ui.separator();
        let done_count = self
            .queue
            .iter()
            .filter(|i| matches!(i.status, JobStatus::Done))
            .count();
        let total_orig_done: u64 = self
            .queue
            .iter()
            .filter(|i| matches!(i.status, JobStatus::Done))
            .map(|i| i.entry.size_bytes)
            .sum();
        let total_comp_done: u64 = self
            .queue
            .iter()
            .filter(|i| matches!(i.status, JobStatus::Done))
            .map(|i| i.compressed_size.unwrap_or(i.entry.size_bytes))
            .sum();
        let saved = total_orig_done.saturating_sub(total_comp_done);
        let saved_pct = if total_orig_done > 0 {
            (saved as f64 / total_orig_done as f64) * 100.0
        } else {
            0.0
        };
        let total_queue_size: u64 = self.queue.iter().map(|i| i.entry.size_bytes).sum();
        let queued_count = self
            .queue
            .iter()
            .filter(|i| {
                matches!(
                    i.status,
                    JobStatus::Queued | JobStatus::Error | JobStatus::Cancelled
                )
            })
            .count();

        let done_partial = done_count > 0 && done_count < self.queue.len();
        let wide = ui.available_width() > 560.0;
        ui.horizontal(|ui| {
            let left_w = (ui.available_width() - 190.0).max(120.0);
            ui.allocate_ui_with_layout(
                egui::vec2(left_w, 44.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(if done_partial {
                                tr(self.lang, "Concluídos (orig.)", "Completed (orig.)")
                            } else {
                                tr(self.lang, "Original", "Original")
                            })
                            .size(TEXT_XS)
                            .color(p.subtle),
                        );
                        ui.label(
                            RichText::new(format_bytes(Some(if done_count == 0 {
                                total_queue_size
                            } else {
                                total_orig_done
                            })))
                            .size(TEXT_MD)
                            .strong()
                            .monospace()
                            .color(p.fg),
                        );
                    });
                    if done_count > 0 {
                        if wide {
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(tr(self.lang, "Compactado", "Compressed"))
                                        .size(TEXT_XS)
                                        .color(p.subtle),
                                );
                                ui.label(
                                    RichText::new(format_bytes(Some(total_comp_done)))
                                        .size(TEXT_MD)
                                        .strong()
                                        .monospace()
                                        .color(p.saved),
                                );
                            });
                        }
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(tr(self.lang, "Economia", "Saved"))
                                    .size(TEXT_XS)
                                    .color(p.subtle),
                            );
                            ui.label(
                                RichText::new(if wide {
                                    format!("-{:.1}% ({})", saved_pct, format_bytes(Some(saved)))
                                } else {
                                    format!("-{:.1}%", saved_pct)
                                })
                                .size(TEXT_MD)
                                .strong()
                                .monospace()
                                .color(p.saved),
                            );
                        });
                    }
                },
            );
            let mut cancel_clicked = false;
            let mut start_clicked = false;
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.is_processing {
                    let btn = egui::Button::new(
                        RichText::new(tr(self.lang, "Cancelar lote", "Cancel batch"))
                            .size(TEXT_MD)
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(p.danger)
                    .stroke(Stroke::new(1.0_f32, p.danger))
                    .corner_radius(8);
                    if ui.add(btn).clicked() {
                        cancel_clicked = true;
                    }
                } else {
                    let label = if queued_count > 0 {
                        format!(
                            "{} ({})",
                            tr(self.lang, "Compactar", "Compress"),
                            queued_count
                        )
                    } else {
                        tr(self.lang, "Compactar", "Compress").to_string()
                    };
                    if primary_button(ui, &label, p, queued_count > 0) && queued_count > 0 {
                        start_clicked = true;
                    }
                }
            });
            if cancel_clicked {
                self.handle_cancel_all();
            }
            if start_clicked {
                self.handle_start_batch();
            }
        });
    }

    fn draw_settings(&mut self, ui: &mut egui::Ui, p: Palette) {
        let lang = self.lang;
        ui.label(
            RichText::new(tr(lang, "Pasta de saída", "Output folder"))
                .size(12.0)
                .color(p.muted),
        );
        ui.horizontal(|ui| {
            let text = self.config.output_dir.clone().unwrap_or_else(|| {
                tr(lang, "Mesma pasta do arquivo", "Same folder as input").to_string()
            });
            ui.add(egui::Label::new(RichText::new(text).size(12.0).color(p.muted)).truncate());
            if small_button(ui, tr(lang, "Escolher", "Browse"), p) {
                self.pick_output_folder();
            }
            if self.config.output_dir.is_some() && small_button(ui, tr(lang, "Limpar", "Clear"), p)
            {
                self.config.output_dir = None;
            }
        });
        ui.add_space(4.0);
        ui.columns(2, |cols| {
            cols[0].label(
                RichText::new(tr(lang, "Sufixo de saída", "Output suffix"))
                    .size(12.0)
                    .color(p.muted),
            );
            cols[0].add(
                egui::TextEdit::singleline(&mut self.config.output_suffix)
                    .desired_width(f32::INFINITY),
            );
            cols[1].label(
                RichText::new(tr(lang, "Threads simultâneas", "Parallel workers"))
                    .size(12.0)
                    .color(p.muted),
            );
            egui::ComboBox::from_id_salt("settings_workers")
                .selected_text(if self.config.concurrency == 0 {
                    format!("Auto ({} cores)", self.caps.cpu_count)
                } else {
                    self.config.concurrency.to_string()
                })
                .show_ui(&mut cols[1], |ui| {
                    ui.selectable_value(&mut self.config.concurrency, 0, "Auto");
                    for n in [1usize, 2, 4, 6, 8] {
                        ui.selectable_value(&mut self.config.concurrency, n, n.to_string());
                    }
                });
        });
        ui.add_space(4.0);
        ui.checkbox(
            &mut self.config.keep_smaller_only,
            tr(
                lang,
                "Manter original se não diminuir",
                "Keep original if not smaller",
            ),
        );
        ui.checkbox(
            &mut self.config.overwrite,
            tr(
                lang,
                "Sobrescrever arquivo existente",
                "Overwrite existing file",
            ),
        );

        ui.add_space(4.0);
        ui.separator();
        if !self.caps_ready {
            ui.label(
                RichText::new(tr(lang, "Detectando FFmpeg...", "Detecting FFmpeg..."))
                    .size(TEXT_SM)
                    .color(p.muted),
            );
        } else if self.caps.ffmpeg_available {
            ui.label(
                RichText::new(tr(lang, "FFmpeg disponível", "FFmpeg available"))
                    .size(TEXT_SM)
                    .color(p.saved),
            );
        } else {
            ui.label(
                RichText::new(tr(
                    lang,
                    "FFmpeg não encontrado (vídeo e áudio exigem FFmpeg)",
                    "FFmpeg not found (video and audio need FFmpeg)",
                ))
                .size(TEXT_SM)
                .color(p.warn),
            );
        }
        ui.label(
            RichText::new(tr(
                lang,
                "Caminho personalizado do FFmpeg",
                "Custom FFmpeg path",
            ))
            .size(11.0)
            .color(p.muted),
        );
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.ffmpeg_input)
                    .hint_text("C:\\ffmpeg\\bin\\ffmpeg.exe")
                    .desired_width((ui.available_width() - 60.0).max(120.0)),
            );
            if small_button(ui, "OK", p) {
                let val = self.ffmpeg_input.trim();
                set_custom_ffmpeg_path(if val.is_empty() {
                    None
                } else {
                    Some(val.to_string())
                });
                self.caps = detect_capabilities();
                self.ffmpeg_input = self.caps.ffmpeg_path.clone().unwrap_or_default();
            }
        });

        ui.add_space(6.0);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("XCompactor v{VERSION} · @Nadizin"))
                    .size(11.0)
                    .monospace()
                    .color(p.subtle),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let theme_label = if self.dark {
                    tr(lang, "Claro", "Light")
                } else {
                    tr(lang, "Escuro", "Dark")
                };
                if small_button(ui, theme_label, p) {
                    self.dark = !self.dark;
                }
                if small_button(ui, lang.label(), p) {
                    self.lang.toggle();
                }
            });
        });
    }

    fn draw_override_window(&mut self, ctx: &egui::Context, p: Palette) {
        let item_name = self
            .override_item
            .as_ref()
            .and_then(|id| self.queue.iter().find(|i| i.entry.id == *id))
            .map(|i| i.entry.name.clone())
            .unwrap_or_default();
        let lang = self.lang;
        let hw = self.caps.available_hw_accels.clone();
        let compact = ctx.screen_rect().width() < 900.0;
        let mut draft = self.override_draft.take();
        let mut cat = self.override_category;
        let mut max_text = std::mem::take(&mut self.override_max_size_text);
        let mut apply = false;
        let mut reset = false;
        let mut close = false;

        if let Some(cfg) = draft.as_mut() {
            egui::Window::new(format!(
                "{} — {}",
                tr(lang, "Ajuste individual", "Per-file override"),
                item_name
            ))
            .collapsible(false)
            .resizable(true)
            .default_width(430.0)
            .max_height(640.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(500.0)
                    .show(ui, |ui| {
                        draw_config_panel(ui, cfg, &mut cat, lang, p, &hw, &mut max_text, compact);
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .button(tr(lang, "Usar padrão global", "Use global config"))
                        .clicked()
                    {
                        reset = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(tr(lang, "Aplicar", "Apply")).clicked() {
                            apply = true;
                        }
                        if ui.button(tr(lang, "Fechar", "Close")).clicked() {
                            close = true;
                        }
                    });
                });
            });
        }

        self.override_draft = draft;
        self.override_category = cat;
        self.override_max_size_text = max_text;

        if apply {
            if let (Some(id), Some(cfg)) = (&self.override_item, &self.override_draft) {
                if let Some(item) = self.queue.iter_mut().find(|i| i.entry.id == *id) {
                    item.override_config = Some(cfg.clone());
                }
            }
            self.override_item = None;
            self.override_draft = None;
        } else if reset {
            if let Some(id) = &self.override_item {
                if let Some(item) = self.queue.iter_mut().find(|i| i.entry.id == *id) {
                    item.override_config = None;
                }
            }
            self.override_item = None;
            self.override_draft = None;
        } else if close {
            self.override_item = None;
            self.override_draft = None;
        }
    }

    fn draw_settings_window(&mut self, ctx: &egui::Context, p: Palette) {
        let mut open = self.show_settings;
        egui::Window::new(tr(self.lang, "Ajustes", "Settings"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(430.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                self.draw_settings(ui, p);
            });
        self.show_settings = open;
    }

    fn draw_mobile_nav(&mut self, ctx: &egui::Context, p: Palette) {
        egui::TopBottomPanel::bottom("mobile_nav")
            .exact_height(64.0)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(egui::Margin::symmetric(8, 8)),
            )
            .show(ctx, |ui| {
                ui.columns(4, |cols| {
                    let tabs = [
                        (MobileTab::Queue, tr(self.lang, "Fila", "Queue")),
                        (MobileTab::Modes, tr(self.lang, "Modos", "Modes")),
                        (MobileTab::History, tr(self.lang, "Histórico", "History")),
                        (MobileTab::Settings, tr(self.lang, "Ajustes", "Settings")),
                    ];
                    for (i, (tab, label)) in tabs.into_iter().enumerate() {
                        let active = self.mobile_tab == tab;
                        let btn = egui::Button::new(
                            RichText::new(label).size(TEXT_SM).color(if active {
                                p.accent
                            } else {
                                p.muted
                            }),
                        )
                        .fill(if active {
                            p.accent_soft
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if active {
                                p.accent_border
                            } else {
                                Color32::TRANSPARENT
                            },
                        ))
                        .corner_radius(8);
                        if cols[i]
                            .add_sized([cols[i].available_width(), 48.0], btn)
                            .clicked()
                        {
                            self.mobile_tab = tab;
                        }
                    }
                });
            });
    }
}

trait EntryCategoryLabel {
    fn category_str(&self, lang: Lang) -> &'static str;
}

impl EntryCategoryLabel for FileEntry {
    fn category_str(&self, lang: Lang) -> &'static str {
        match self.category {
            FileCategory::Video => tr(lang, "Vídeo", "Video"),
            FileCategory::Image => tr(lang, "Imagem", "Image"),
            FileCategory::Audio => tr(lang, "Áudio", "Audio"),
            FileCategory::Pdf => "PDF",
            FileCategory::Document => "DOC",
            FileCategory::Archive => "ARQ",
            FileCategory::Other => "FILE",
        }
    }
}

fn demo_entry(
    id: &str,
    path: &str,
    name: &str,
    extension: &str,
    size_bytes: u64,
    category: FileCategory,
    probe: Option<MediaProbeInfo>,
) -> FileEntry {
    FileEntry {
        id: id.to_string(),
        path: path.to_string(),
        name: name.to_string(),
        extension: extension.to_string(),
        size_bytes,
        category,
        probe,
    }
}

fn demo_queue() -> Vec<UiItem> {
    let mut items = Vec::new();
    let mut done = UiItem::from_entry(demo_entry(
        "demo-1",
        "C:/Videos/gameplay_match_4k.mp4",
        "gameplay_match_4k.mp4",
        "mp4",
        184_549_376,
        FileCategory::Video,
        Some(MediaProbeInfo {
            duration_secs: Some(142.0),
            width: Some(3840),
            height: Some(2160),
            fps: Some(60.0),
            video_codec: Some("h264".to_string()),
            audio_codec: None,
            bitrate_bps: None,
            format_name: None,
        }),
    ));
    done.status = JobStatus::Done;
    done.progress = 100.0;
    done.compressed_size = Some(42_991_616);
    done.saved_percent = Some(76.7);
    done.output_path = Some("C:/Videos/gameplay_match_4k_xc.mp4".to_string());
    items.push(done);

    let mut done2 = UiItem::from_entry(demo_entry(
        "demo-2",
        "C:/Photos/banner_raw_render.png",
        "banner_raw_render.png",
        "png",
        14_680_064,
        FileCategory::Image,
        None,
    ));
    done2.status = JobStatus::Done;
    done2.progress = 100.0;
    done2.compressed_size = Some(1_992_294);
    done2.saved_percent = Some(86.4);
    done2.output_path = Some("C:/Photos/banner_raw_render_xc.avif".to_string());
    items.push(done2);

    let mut done3 = UiItem::from_entry(demo_entry(
        "demo-3",
        "C:/Docs/relatorio_anual_2026.pdf",
        "relatorio_anual_2026.pdf",
        "pdf",
        28_311_552,
        FileCategory::Pdf,
        None,
    ));
    done3.status = JobStatus::Done;
    done3.progress = 100.0;
    done3.compressed_size = Some(6_815_744);
    done3.saved_percent = Some(75.9);
    done3.output_path = Some("C:/Docs/relatorio_anual_2026_xc.pdf".to_string());
    items.push(done3);

    let mut running = UiItem::from_entry(demo_entry(
        "demo-4",
        "C:/Audio/podcast_ep12_master.wav",
        "podcast_ep12_master.wav",
        "wav",
        96_468_992,
        FileCategory::Audio,
        Some(MediaProbeInfo {
            duration_secs: Some(540.0),
            width: None,
            height: None,
            fps: None,
            video_codec: None,
            audio_codec: Some("pcm_s16le".to_string()),
            bitrate_bps: None,
            format_name: None,
        }),
    ));
    running.status = JobStatus::Running;
    running.progress = 64.0;
    running.stage = "opus".to_string();
    running.speed = Some("14.2x".to_string());
    running.eta_secs = Some(13.0);
    items.push(running);

    items.push(UiItem::from_entry(demo_entry(
        "demo-5",
        "C:/Backups/projeto_assets_bundle.tar",
        "projeto_assets_bundle.tar",
        "tar",
        245_366_784,
        FileCategory::Archive,
        None,
    )));
    items
}

fn queue_target_hint(lang: Lang, item: &UiItem, cfg: &CompressionConfig) -> String {
    let base = if cfg.force_archive_all {
        Some(format!("{:?}", cfg.archive.format).to_lowercase())
    } else {
        match item.entry.category {
            FileCategory::Video => Some(match cfg.video.codec {
                VideoCodec::Auto => "auto".to_string(),
                VideoCodec::H264 => "h264".to_string(),
                VideoCodec::H265 => "h265".to_string(),
                VideoCodec::Av1 => "av1".to_string(),
                VideoCodec::Vp9 => "vp9".to_string(),
                VideoCodec::Copy => "copy".to_string(),
                VideoCodec::Gif => "gif".to_string(),
            }),
            FileCategory::Image => Some(format!("{:?}", cfg.image.format).to_lowercase()),
            FileCategory::Audio => Some(format!("{:?}", cfg.audio.format).to_lowercase()),
            FileCategory::Pdf => Some(format!("{:?}", cfg.pdf.mode).to_lowercase()),
            FileCategory::Document => None,
            FileCategory::Archive | FileCategory::Other => {
                Some(format!("{:?}", cfg.archive.format).to_lowercase())
            }
        }
    };
    let _ = lang;
    match (base, cfg.size_limit_enabled) {
        (Some(b), true) => format!("{b} · ≤ {} MB", format_mb_number(cfg.max_size_mb)),
        (Some(b), false) => b,
        (None, true) => format!("≤ {} MB", format_mb_number(cfg.max_size_mb)),
        (None, false) => String::new(),
    }
}

impl eframe::App for XCompactorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let width = ctx.screen_rect().width();
        let desktop = width >= 900.0;
        let compact = !desktop;
        let p = apply_theme(ctx, self.dark, compact);
        self.handle_dropped_files(ctx);
        self.poll_events(ctx);

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.show_settings {
                self.show_settings = false;
            } else if self.override_item.is_some() {
                self.override_item = None;
                self.override_draft = None;
            }
        }

        self.draw_header(ctx, p);
        self.draw_preset_strip(ctx, p);

        if desktop {
            egui::SidePanel::right("config_side")
                .resizable(false)
                .exact_width(372.0)
                .frame(
                    egui::Frame::new()
                        .fill(p.surface)
                        .inner_margin(egui::Margin::same(12)),
                )
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            self.draw_config_side(ui, p, compact);
                        });
                });
        } else {
            self.draw_mobile_nav(ctx, p);
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.bg)
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ctx, |ui| {
                if desktop || self.mobile_tab == MobileTab::Queue {
                    self.draw_queue_workbench(ui, p);
                } else if self.mobile_tab == MobileTab::Modes {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .scroll_bar_visibility(
                            egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
                        )
                        .show(ui, |ui| {
                            egui::Frame::new()
                                .fill(p.surface)
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .corner_radius(10)
                                .inner_margin(egui::Margin::same(12))
                                .show(ui, |ui| {
                                    self.draw_config_side(ui, p, compact);
                                    ui.add_space(16.0);
                                });
                        });
                } else if self.mobile_tab == MobileTab::History {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .scroll_bar_visibility(
                            egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
                        )
                        .show(ui, |ui| {
                            if self.history.is_empty() {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(50.0);
                                    ui.label(
                                        RichText::new(tr(
                                            self.lang,
                                            "Nenhuma compressão concluída nesta sessão",
                                            "No completed jobs in this session",
                                        ))
                                        .color(p.muted),
                                    );
                                });
                            } else {
                                let mut actions = Vec::new();
                                egui::Frame::new()
                                    .fill(p.surface)
                                    .stroke(Stroke::new(1.0_f32, p.border))
                                    .corner_radius(8)
                                    .inner_margin(egui::Margin::same(0))
                                    .show(ui, |ui| {
                                        for (idx, item) in self.history.iter().enumerate() {
                                            if idx > 0 {
                                                let (rect, _) = ui.allocate_exact_size(
                                                    egui::vec2(ui.available_width(), 1.0),
                                                    egui::Sense::hover(),
                                                );
                                                ui.painter().rect_filled(
                                                    rect,
                                                    0.0,
                                                    p.border_subtle,
                                                );
                                            }
                                            egui::Frame::new()
                                                .inner_margin(egui::Margin::symmetric(12, 8))
                                                .show(ui, |ui| {
                                                    self.draw_queue_row(ui, item, p, &mut actions);
                                                });
                                        }
                                    });
                                for action in actions {
                                    if let QueueAction::Reveal(path) = action {
                                        reveal_in_folder(&path);
                                    }
                                }
                            }
                        });
                } else if self.mobile_tab == MobileTab::Settings {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            egui::Frame::new()
                                .fill(p.surface)
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .corner_radius(10)
                                .inner_margin(egui::Margin::same(12))
                                .show(ui, |ui| {
                                    self.draw_settings(ui, p);
                                });
                        });
                }
            });

        if self.show_settings && desktop {
            self.draw_settings_window(ctx, p);
        }
        if self.override_item.is_some() && self.override_draft.is_some() {
            self.draw_override_window(ctx, p);
        }
    }
}
