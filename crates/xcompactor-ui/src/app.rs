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
use crate::icons::{paint_icon, Icon};
use crate::theme::{apply_theme, install_fonts, Palette, TEXT_MD, TEXT_SM};
use eframe::egui::FontFamily;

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
    #[cfg(target_os = "android")]
    OutputExported(String, Option<String>),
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

fn inset_pts(v: f32) -> i8 {
    v.round().clamp(0.0, 100.0) as i8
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
        crate::platform_android::open_downloads();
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

fn ratio_bar_width(
    ui: &mut egui::Ui,
    width: f32,
    ratio: f32,
    color: Color32,
    bg: Color32,
    border: Option<Color32>,
) {
    let width = width.max(20.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
    let painter = ui.painter();
    let track = rect.shrink(0.5);
    painter.rect_filled(track, 2.0, bg);
    if let Some(border) = border {
        painter.rect_stroke(
            track,
            2.0,
            Stroke::new(1.0_f32, border),
            egui::StrokeKind::Inside,
        );
    }
    let r = ratio.clamp(0.0, 1.0);
    if r > 0.0 {
        let mut fill = track;
        fill.set_width((track.width() * r).max(2.0));
        painter.rect_filled(fill, 2.0, color);
    }
}

fn round_progress_bar(ui: &mut egui::Ui, ratio: f32, color: Color32, bg: Color32) {
    let width = ui.available_width().max(20.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 6.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 3.0, bg);
    let r = ratio.clamp(0.0, 1.0);
    if r > 0.0 {
        let mut fill = rect;
        fill.set_width((rect.width() * r).max(3.0));
        painter.rect_filled(fill, 3.0, color);
    }
}

fn is_compact(ui: &egui::Ui) -> bool {
    ui.ctx().screen_rect().width() < 1024.0
}

fn font_semibold(size: f32) -> egui::FontId {
    egui::FontId::new(size, crate::theme::semibold())
}

fn surface_button(ui: &mut egui::Ui, label: &str, p: Palette) -> bool {
    let compact = is_compact(ui);
    let height = if compact { 42.0 } else { 38.0 };
    let size = if compact { 12.0 } else { 14.0 };
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(14.0, 8.0);
        ui.spacing_mut().interact_size.y = height;
        ui.add(
            egui::Button::new(
                RichText::new(label)
                    .size(size)
                    .family(crate::theme::semibold())
                    .color(p.fg),
            )
            .fill(p.surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(8)
            .min_size(egui::vec2(0.0, height)),
        )
        .clicked()
    })
    .inner
}

fn add_files_button(ui: &mut egui::Ui, label: &str, p: Palette) -> bool {
    let compact = is_compact(ui);
    let height = if compact { 42.0 } else { 38.0 };
    let size = if compact { 12.0 } else { 14.0 };
    let font = font_semibold(size);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), p.fg);
    let width = 14.0 + 6.0 + galley.size().x + 28.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let fill = if response.hovered() {
        p.hover
    } else {
        p.surface
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, fill);
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0_f32, p.border),
        egui::StrokeKind::Inside,
    );
    let plus_rect = egui::Rect::from_center_size(
        egui::Pos2::new(rect.left() + 14.0 + 7.0, rect.center().y),
        egui::Vec2::splat(16.0),
    );
    paint_icon(painter, Icon::Plus, plus_rect, p.accent, 1.7);
    painter.galley(
        egui::Pos2::new(
            rect.left() + 14.0 + 14.0 + 6.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        p.fg,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

fn icon_button(ui: &mut egui::Ui, icon: Icon, p: Palette, danger_hover: bool) -> bool {
    let compact = is_compact(ui);
    let size = if compact { 40.0 } else { 32.0 };
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::click());
    let hovered = response.hovered();
    let bg = if hovered {
        if danger_hover {
            p.danger_soft
        } else {
            p.hover
        }
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, bg);
    let fg = if hovered {
        if danger_hover {
            p.danger
        } else {
            p.fg
        }
    } else {
        p.muted
    };
    let icon_rect = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(16.0));
    paint_icon(painter, icon, icon_rect, fg, 1.7);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

fn row_action_icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    p: Palette,
    origin: &str,
    danger_hover: bool,
) -> bool {
    let compact = is_compact(ui);
    let size = if compact { 36.0 } else { 32.0 };
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(size), egui::Sense::click());
    let hovered = response.hovered();
    let bg = if hovered {
        if danger_hover {
            p.danger_soft
        } else {
            p.hover
        }
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, bg);
    let fg = if hovered {
        if danger_hover {
            p.danger
        } else {
            p.fg
        }
    } else {
        p.muted
    };
    let icon_rect = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(16.0));
    paint_icon(painter, icon, icon_rect, fg, 1.7);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.on_hover_text(origin).clicked()
}

fn link_icon_button(ui: &mut egui::Ui, icon: Icon, label: &str, p: Palette) -> bool {
    let compact = is_compact(ui);
    let height = if compact { 32.0 } else { 28.0 };
    let font = egui::FontId::new(TEXT_SM, crate::theme::semibold());
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, p.muted);
    let width = 14.0 + 4.0 + galley.size().x;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let fg = if response.hovered() {
        p.accent
    } else {
        p.muted
    };
    let painter = ui.painter();
    let icon_rect = egui::Rect::from_center_size(
        egui::Pos2::new(rect.left() + 7.0, rect.center().y),
        egui::Vec2::splat(14.0),
    );
    paint_icon(painter, icon, icon_rect, fg, 1.6);
    painter.galley(
        egui::Pos2::new(rect.left() + 18.0, rect.center().y - galley.size().y / 2.0),
        galley,
        fg,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

fn filter_chip(ui: &mut egui::Ui, label: &str, selected: bool, p: Palette) -> bool {
    let font = egui::FontId::new(TEXT_SM, crate::theme::semibold());
    let color = if selected { p.bg } else { p.muted };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), color);
    let width = galley.size().x + 20.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::click());
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 6.0, p.fg);
    } else if response.hovered() {
        painter.rect_filled(rect, 6.0, p.hover);
    }
    let fg = if selected {
        p.bg
    } else if response.hovered() {
        p.fg
    } else {
        p.muted
    };
    let galley = painter.layout_no_wrap(label.to_owned(), font, fg);
    painter.galley(
        egui::Pos2::new(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0),
        galley,
        fg,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

fn draw_filter_chips(
    ui: &mut egui::Ui,
    queue: &[UiItem],
    lang: Lang,
    p: Palette,
    filter_cat: &mut Option<FileCategory>,
) {
    let all_label = format!("{} ({})", tr(lang, "Todos", "All"), queue.len());
    if filter_chip(ui, &all_label, filter_cat.is_none(), p) {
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
            if filter_chip(ui, &label, *filter_cat == Some(cat), p) {
                *filter_cat = Some(cat);
            }
        }
    }
}

fn primary_button(ui: &mut egui::Ui, label: &str, p: Palette, enabled: bool) -> bool {
    let compact = is_compact(ui);
    let height = if compact { 44.0 } else { 40.0 };
    let font = font_semibold(if compact { 14.0 } else { 14.0 });
    let text_color = if enabled { p.accent_fg } else { p.bg };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, text_color);
    let width = 14.0 + 8.0 + galley.size().x + 44.0;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width.max(if compact { 168.0 } else { 148.0 }), height),
        egui::Sense::click(),
    );
    let fill = if !enabled {
        Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 102)
    } else if response.hovered() {
        p.accent_hover
    } else {
        p.accent
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, fill);
    let content_w = 14.0 + 8.0 + galley.size().x;
    let start_x = rect.center().x - content_w / 2.0;
    let play_rect = egui::Rect::from_center_size(
        egui::Pos2::new(start_x + 7.0, rect.center().y),
        egui::Vec2::splat(14.0),
    );
    paint_icon(painter, Icon::Play, play_rect, text_color, 1.5);
    painter.galley(
        egui::Pos2::new(start_x + 22.0, rect.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && response.clicked()
}

fn square_button(ui: &mut egui::Ui, label: &str, p: Palette) -> bool {
    let compact = is_compact(ui);
    let height = if compact { 44.0 } else { 40.0 };
    let size = if compact { 14.0 } else { 14.0 };
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(20.0, 10.0);
        ui.spacing_mut().interact_size.y = height;
        ui.add(
            egui::Button::new(
                RichText::new(label)
                    .size(size)
                    .family(crate::theme::semibold())
                    .color(Color32::WHITE),
            )
            .fill(p.danger)
            .stroke(Stroke::new(1.0_f32, p.danger))
            .corner_radius(8)
            .min_size(egui::vec2(0.0, height)),
        )
        .clicked()
    })
    .inner
}

fn row_category_icon(cat: FileCategory) -> Icon {
    match cat {
        FileCategory::Video => Icon::Film,
        FileCategory::Image => Icon::Image,
        FileCategory::Audio => Icon::Music,
        FileCategory::Pdf => Icon::FileText,
        FileCategory::Document => Icon::FileCode,
        FileCategory::Archive => Icon::Archive,
        FileCategory::Other => Icon::File,
    }
}

fn pill(ui: &mut egui::Ui, text: &str, p: Palette) {
    let font = egui::FontId::new(11.0, FontFamily::Monospace);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, p.subtle);
    let width = galley.size().x + 12.0;
    let height = galley.size().y + 4.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0_f32, p.border),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        egui::pos2(rect.left() + 6.0, rect.center().y - galley.size().y / 2.0),
        galley,
        p.subtle,
    );
}

fn inline_icon_label(ui: &mut egui::Ui, icon: Icon, label: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(14.0), egui::Sense::hover());
        paint_icon(ui.painter(), icon, rect, color, 1.6);
        ui.label(
            RichText::new(label)
                .size(TEXT_SM)
                .family(crate::theme::semibold())
                .color(color),
        );
    });
}

fn outline_icon_button(ui: &mut egui::Ui, icon: Icon, label: &str, p: Palette) -> bool {
    let font = font_semibold(TEXT_SM);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), p.fg);
    let width = 12.0 + 12.0 + 4.0 + galley.size().x + 20.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::click());
    let painter = ui.painter();
    let fill = if response.hovered() {
        p.hover
    } else {
        p.raised
    };
    painter.rect_filled(rect, 6.0, fill);
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0_f32, p.border),
        egui::StrokeKind::Inside,
    );
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 18.0, rect.center().y),
        egui::Vec2::splat(12.0),
    );
    paint_icon(painter, icon, icon_rect, p.fg, 1.6);
    painter.galley(
        egui::pos2(
            rect.left() + 12.0 + 12.0 + 4.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        p.fg,
    );
    response.clicked()
}

fn paint_right_fade(ui: &egui::Ui, rect: egui::Rect, color: Color32) {
    let fade_width = 40.0;
    let painter = ui.painter();
    let steps = 8;
    for i in 0..steps {
        let t = (i + 1) as f32 / steps as f32;
        let x = rect.right() - fade_width + fade_width * (i as f32 / steps as f32);
        let slice = egui::Rect::from_min_max(
            egui::Pos2::new(x, rect.top()),
            egui::Pos2::new(x + fade_width / steps as f32 + 0.5, rect.bottom()),
        );
        painter.rect_filled(
            slice,
            0.0,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), (t * 255.0) as u8),
        );
    }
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
    safe_top: f32,
    safe_bottom: f32,
    safe_left: f32,
    safe_right: f32,
    #[cfg(target_os = "android")]
    android_pick_pending: bool,
    #[cfg(target_os = "android")]
    android_light_bars: Option<bool>,
    #[cfg(target_os = "android")]
    android_last_poll: Instant,
    #[cfg(target_os = "android")]
    android_polled: bool,
}

impl XCompactorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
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
            active_category = FileCategory::Video;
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
            safe_top: 0.0,
            safe_bottom: 0.0,
            safe_left: 0.0,
            safe_right: 0.0,
            #[cfg(target_os = "android")]
            android_pick_pending: false,
            #[cfg(target_os = "android")]
            android_light_bars: None,
            #[cfg(target_os = "android")]
            android_last_poll: Instant::now(),
            #[cfg(target_os = "android")]
            android_polled: false,
        }
    }

    fn poll_android(&mut self, ctx: &egui::Context) {
        #[cfg(target_os = "android")]
        {
            let now = Instant::now();
            let interval = if self.android_pick_pending {
                Duration::from_millis(120)
            } else {
                Duration::from_millis(400)
            };
            if !self.android_polled || now.duration_since(self.android_last_poll) >= interval {
                self.android_polled = true;
                self.android_last_poll = now;
                let ins = crate::platform_android::insets_dp();
                self.safe_left = ins[0];
                self.safe_top = ins[1];
                self.safe_right = ins[2];
                self.safe_bottom = ins[3];

                let light_bars = !self.dark;
                if self.android_light_bars != Some(light_bars) {
                    self.android_light_bars = Some(light_bars);
                    crate::platform_android::set_light_system_bars(light_bars);
                }

                if self.android_pick_pending {
                    let paths = crate::platform_android::take_picked_files();
                    if !paths.is_empty() {
                        self.android_pick_pending = false;
                        self.spawn_add_paths(paths);
                    } else if !crate::platform_android::is_picker_active() {
                        self.android_pick_pending = false;
                    }
                }
            }
            ctx.request_repaint_after(interval);
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = ctx;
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
                    #[cfg(target_os = "android")]
                    if matches!(result.status, JobStatus::Done) {
                        if let Some(path) = result.output_path.clone() {
                            let id = result.id.clone();
                            let tx = self.tx.clone();
                            std::thread::spawn(move || {
                                let exported = Path::new(&path)
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .and_then(|name| {
                                        crate::platform_android::export_to_downloads(&path, name)
                                    });
                                let _ = tx.send(AppEvent::OutputExported(id, exported));
                            });
                        }
                    }
                }
                #[cfg(target_os = "android")]
                AppEvent::OutputExported(id, exported) => {
                    if let Some(path) = exported {
                        if let Some(item) = self.queue.iter_mut().find(|i| i.entry.id == id) {
                            item.output_path = Some(path.clone());
                        }
                        if let Some(item) = self.history.iter_mut().find(|i| i.entry.id == id) {
                            item.output_path = Some(path);
                        }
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
        #[cfg(target_os = "android")]
        {
            if !self.android_pick_pending {
                self.android_pick_pending = true;
                crate::platform_android::pick_files();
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
        let desktop = ctx.screen_rect().width() >= 1024.0;
        let top_i = inset_pts(self.safe_top);
        let left_i = inset_pts(self.safe_left);
        let right_i = inset_pts(self.safe_right);
        let side_base = if desktop { 24 } else { 16 };
        egui::TopBottomPanel::top("header")
            .exact_height(52.0 + top_i as f32)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(egui::Margin {
                        left: (side_base + left_i).min(127),
                        right: (side_base + right_i).min(127),
                        top: top_i,
                        bottom: 0,
                    }),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let logo_rect = egui::Rect::from_center_size(
                        egui::pos2(
                            ui.cursor().left() + 14.0,
                            ui.available_rect_before_wrap().center().y,
                        ),
                        egui::Vec2::splat(28.0),
                    );
                    let logo_resp = ui.allocate_rect(logo_rect, egui::Sense::hover());
                    ui.painter().image(
                        self.logo.id(),
                        logo_resp.rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("XCompactor")
                            .size(if desktop { 16.0 } else { 15.0 })
                            .family(crate::theme::semibold())
                            .color(p.fg),
                    );
                    if self.is_demo && desktop {
                        egui::Frame::new()
                            .fill(p.raised)
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .corner_radius(4)
                            .inner_margin(egui::Margin::symmetric(8, 3))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(tr(self.lang, "Dados de exemplo", "Sample data"))
                                        .size(11.0)
                                        .color(p.muted),
                                );
                            });
                    }
                    if self.is_adding {
                        ui.label(
                            RichText::new(tr(self.lang, "lendo arquivos...", "reading files..."))
                                .size(11.0)
                                .color(p.muted),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if desktop {
                            if icon_button(ui, Icon::Settings, p, false) {
                                self.show_settings = true;
                            }
                            let theme_icon = if self.dark { Icon::Sun } else { Icon::Moon };
                            if icon_button(ui, theme_icon, p, false) {
                                self.dark = !self.dark;
                            }
                            let lang_label = if self.lang == Lang::Pt { "PT" } else { "EN" };
                            let font = font_semibold(TEXT_SM);
                            let galley = ui.painter().layout_no_wrap(
                                lang_label.to_string(),
                                font.clone(),
                                p.muted,
                            );
                            let width = 16.0 + 8.0 + galley.size().x + 22.0;
                            let (rect, resp) = ui
                                .allocate_exact_size(egui::vec2(width, 36.0), egui::Sense::click());
                            if resp.hovered() {
                                ui.painter().rect_filled(rect, 8.0, p.hover);
                            }
                            let fg = if resp.hovered() { p.fg } else { p.muted };
                            let icon_rect = egui::Rect::from_center_size(
                                egui::pos2(rect.left() + 16.0, rect.center().y),
                                egui::Vec2::splat(16.0),
                            );
                            paint_icon(ui.painter(), Icon::Globe, icon_rect, fg, 1.6);
                            let galley =
                                ui.painter()
                                    .layout_no_wrap(lang_label.to_string(), font, fg);
                            ui.painter().galley(
                                egui::pos2(
                                    rect.left() + 29.0,
                                    rect.center().y - galley.size().y / 2.0,
                                ),
                                galley,
                                fg,
                            );
                            if resp.clicked() {
                                self.lang.toggle();
                            }
                        } else {
                            let theme_icon = if self.dark { Icon::Sun } else { Icon::Moon };
                            if icon_button(ui, theme_icon, p, false) {
                                self.dark = !self.dark;
                            }
                        }
                    });
                });
            });
    }

    fn draw_preset_strip(&mut self, ctx: &egui::Context, p: Palette) {
        let width = ctx.screen_rect().width();
        let desktop = width >= 1024.0;
        let show_desc = width >= 1280.0;
        let left_i = inset_pts(self.safe_left);
        let right_i = inset_pts(self.safe_right);
        let side_base = if desktop { 24 } else { 16 };
        egui::TopBottomPanel::top("preset_strip")
            .exact_height(60.0)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(egui::Margin {
                        left: (side_base + left_i).min(127),
                        right: (side_base + right_i).min(127),
                        top: 8,
                        bottom: 8,
                    }),
            )
            .show(ctx, |ui| {
                let strip_rect = ui.available_rect_before_wrap();
                let mut scroll = egui::ScrollArea::horizontal()
                    .id_salt("preset_scroll")
                    .auto_shrink([false, true]);
                if !desktop {
                    scroll = scroll.scroll_bar_visibility(
                        egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                    );
                }
                scroll.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if desktop {
                            ui.label(
                                RichText::new(tr(self.lang, "Modo", "Mode"))
                                    .size(TEXT_SM)
                                    .color(p.subtle),
                            );
                            ui.add_space(2.0);
                        }
                        for preset in PRESETS {
                            let active = self.config.preset == preset;
                            let (name, desc) = preset_info(self.lang, preset);
                            let name_font = font_semibold(TEXT_SM);
                            let desc_font = egui::FontId::proportional(11.0);
                            let name_color = if active { p.accent } else { p.muted };
                            let name_galley = ui.painter().layout_no_wrap(
                                name.to_string(),
                                name_font.clone(),
                                name_color,
                            );
                            let desc_galley = if desktop && show_desc {
                                Some(ui.painter().layout_no_wrap(
                                    desc.to_string(),
                                    desc_font,
                                    p.subtle,
                                ))
                            } else {
                                None
                            };
                            let text_w = name_galley
                                .size()
                                .x
                                .max(desc_galley.as_ref().map(|g| g.size().x).unwrap_or(0.0));
                            let btn_w = text_w + 24.0;
                            let (rect, response) = ui
                                .allocate_exact_size(egui::vec2(btn_w, 40.0), egui::Sense::click());
                            let painter = ui.painter();
                            if active || response.hovered() {
                                let fill = if active { p.accent_soft } else { p.hover };
                                painter.rect_filled(rect, 8.0, fill);
                                if active {
                                    painter.rect_stroke(
                                        rect,
                                        8.0,
                                        Stroke::new(1.0_f32, p.accent_border),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                            }
                            if let Some(desc_galley) = desc_galley {
                                let name_h = name_galley.size().y;
                                let total_h = name_h + 2.0 + desc_galley.size().y;
                                let top = rect.center().y - total_h / 2.0;
                                painter.galley(
                                    egui::pos2(rect.left() + 12.0, top),
                                    name_galley,
                                    name_color,
                                );
                                painter.galley(
                                    egui::pos2(rect.left() + 12.0, top + name_h + 2.0),
                                    desc_galley,
                                    p.subtle,
                                );
                            } else {
                                painter.galley(
                                    egui::pos2(
                                        rect.left() + 12.0,
                                        rect.center().y - name_galley.size().y / 2.0,
                                    ),
                                    name_galley,
                                    name_color,
                                );
                            }
                            if response.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if response.clicked() {
                                self.config = preset_to_config(preset, &self.config);
                                self.max_size_text = format_mb_number(self.config.max_size_mb);
                            }
                        }
                    });
                });
                if !desktop {
                    paint_right_fade(ui, strip_rect, p.surface);
                }
            });
    }

    fn draw_desktop_inspector(&mut self, ui: &mut egui::Ui, p: Palette) {
        let (preset_name, _) = preset_info(self.lang, self.config.preset);
        let engine = if !self.caps_ready {
            tr(self.lang, "detectando...", "detecting...")
        } else if self.caps.ffmpeg_available {
            "FFmpeg"
        } else {
            tr(self.lang, "Motor Rust", "Rust Core")
        };
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(16, 10))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(egui::Vec2::splat(16.0), egui::Sense::hover());
                    paint_icon(ui.painter(), Icon::Sliders, icon_rect, p.accent, 1.7);
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(preset_name)
                            .size(TEXT_MD)
                            .family(crate::theme::semibold())
                            .color(p.fg),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(engine)
                                .size(11.0)
                                .family(FontFamily::Monospace)
                                .color(p.muted),
                        );
                    });
                });
            });
        let (line_rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().rect_filled(line_rect, 0.0, p.border_subtle);
        let panel_w = ui.available_width();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::same(16))
                    .show(ui, |ui| {
                        ui.set_min_width((panel_w - 40.0).max(120.0));
                        draw_config_panel(
                            ui,
                            &mut self.config,
                            &mut self.active_category,
                            self.lang,
                            p,
                            &self.caps.available_hw_accels,
                            &mut self.max_size_text,
                            false,
                        );
                        ui.add_space(12.0);
                    });
            });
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
        let is_done = matches!(item.status, JobStatus::Done);
        let is_running = matches!(item.status, JobStatus::Running);
        let is_queued = matches!(item.status, JobStatus::Queued);
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.spacing_mut().interact_size.y = 18.0;
        ui.horizontal_top(|ui| {
            let col_w = if compact { 36.0 } else { 40.0 };
            ui.allocate_ui_with_layout(
                egui::vec2(col_w, 34.0),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(egui::Vec2::splat(16.0), egui::Sense::hover());
                    paint_icon(
                        ui.painter(),
                        row_category_icon(item.entry.category),
                        icon_rect,
                        p.muted,
                        1.6,
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(&ext)
                            .family(FontFamily::Monospace)
                            .size(10.0)
                            .color(p.subtle),
                    );
                },
            );

            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(&item.entry.name)
                                .size(TEXT_MD)
                                .family(crate::theme::semibold())
                                .color(p.fg),
                        )
                        .truncate(),
                    )
                    .on_hover_text(&item.entry.name);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if is_running {
                            if row_action_icon_button(
                                ui,
                                Icon::X,
                                p,
                                tr(self.lang, "Cancelar item", "Cancel item"),
                                true,
                            ) {
                                actions.push(QueueAction::Cancel(item.entry.id.clone()));
                            }
                        } else {
                            if row_action_icon_button(
                                ui,
                                Icon::X,
                                p,
                                tr(self.lang, "Remover da fila", "Remove from queue"),
                                true,
                            ) {
                                actions.push(QueueAction::Remove(item.entry.id.clone()));
                            }
                            if row_action_icon_button(
                                ui,
                                Icon::Sliders,
                                p,
                                tr(self.lang, "Ajuste individual", "Per-file override"),
                                false,
                            ) {
                                actions.push(QueueAction::Override(item.entry.id.clone()));
                            }
                        }
                    });
                });

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.spacing_mut().item_spacing.y = 4.0;
                    let mono = FontFamily::Monospace;
                    if is_done {
                        if let Some(comp) = item.compressed_size {
                            let mut job = egui::text::LayoutJob::default();
                            let fmt = |color: Color32| egui::TextFormat {
                                font_id: egui::FontId::new(TEXT_SM, mono.clone()),
                                color,
                                ..Default::default()
                            };
                            job.append(
                                &format_bytes(Some(item.entry.size_bytes)),
                                0.0,
                                fmt(p.muted),
                            );
                            job.append(" → ", 0.0, fmt(p.subtle));
                            job.append(&format_bytes(Some(comp)), 0.0, {
                                let mut f = fmt(p.saved);
                                f.font_id = egui::FontId::new(TEXT_SM, crate::theme::semibold());
                                f
                            });
                            ui.label(job);
                        }
                    } else {
                        ui.label(
                            RichText::new(format_bytes(Some(item.entry.size_bytes)))
                                .size(TEXT_SM)
                                .family(FontFamily::Monospace)
                                .color(p.muted),
                        );
                    }
                    if is_done {
                        if let Some(pct) = item.saved_percent {
                            let text = if pct > 0.0 {
                                format!("-{pct:.1}%")
                            } else {
                                format!("{pct:.1}%")
                            };
                            ui.label(
                                RichText::new(text)
                                    .size(TEXT_SM)
                                    .family(crate::theme::semibold())
                                    .color(if pct > 0.0 { p.saved } else { p.muted }),
                            );
                        }
                    }
                    if let Some(probe) = &item.entry.probe {
                        if let (Some(w), Some(h)) = (probe.width, probe.height) {
                            ui.label(
                                RichText::new(format!("{w}x{h}"))
                                    .size(TEXT_SM)
                                    .family(FontFamily::Monospace)
                                    .color(p.subtle),
                            );
                        }
                        let dur = format_duration(probe.duration_secs);
                        if !dur.is_empty() {
                            ui.label(
                                RichText::new(dur)
                                    .size(TEXT_SM)
                                    .family(FontFamily::Monospace)
                                    .color(p.subtle),
                            );
                        }
                    }
                    let hint = queue_target_hint(self.lang, item, effective);
                    if !item.stage.is_empty() {
                        pill(ui, &item.stage, p);
                    } else if is_queued && !hint.is_empty() {
                        pill(ui, &hint, p);
                    }
                    if item.override_config.is_some() {
                        ui.label(
                            RichText::new(tr(self.lang, "ajuste individual", "per-file override"))
                                .size(11.0)
                                .family(crate::theme::semibold())
                                .color(p.accent),
                        );
                    }
                });

                match item.status {
                    JobStatus::Done => {
                        ui.add_space(6.0);
                        let ratio = if item.entry.size_bytes > 0 {
                            item.compressed_size.unwrap_or(item.entry.size_bytes) as f32
                                / item.entry.size_bytes as f32
                        } else {
                            1.0
                        };
                        let kept_pct = (ratio * 100.0).round() as i32;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            let caption = format!(
                                "{kept_pct}% {}",
                                tr(self.lang, "do original", "of original")
                            );
                            let font = egui::FontId::new(11.0, FontFamily::Monospace);
                            let galley =
                                ui.painter().layout_no_wrap(caption.clone(), font, p.subtle);
                            let label_w = galley.size().x;
                            let bar_w = (ui.available_width() - label_w - 10.0).max(60.0);
                            ratio_bar_width(
                                ui,
                                bar_w,
                                ratio.clamp(0.03, 1.0),
                                p.saved_bar,
                                p.raised,
                                Some(p.border_subtle),
                            );
                            ui.label(
                                RichText::new(caption)
                                    .size(11.0)
                                    .family(FontFamily::Monospace)
                                    .color(p.subtle),
                            );
                        });
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 16.0;
                            ui.spacing_mut().item_spacing.y = 4.0;
                            inline_icon_label(
                                ui,
                                Icon::CheckCircle,
                                tr(self.lang, "Concluído", "Done"),
                                p.saved,
                            );
                            if let Some(msg) = &item.message {
                                if !msg.is_empty() {
                                    inline_icon_label(ui, Icon::AlertCircle, msg, p.muted);
                                }
                            }
                            if let Some(out) = &item.output_path {
                                if !out.is_empty()
                                    && link_icon_button(
                                        ui,
                                        Icon::FolderOpen,
                                        tr(self.lang, "Abrir pasta", "Open folder"),
                                        p,
                                    )
                                {
                                    actions.push(QueueAction::Reveal(out.clone()));
                                }
                            }
                        });
                    }
                    JobStatus::Running => {
                        ui.add_space(6.0);
                        let ratio = (item.progress / 100.0) as f32;
                        round_progress_bar(ui, ratio.max(0.02), p.accent, p.raised);
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.add(egui::Spinner::new().size(14.0).color(p.accent));
                            ui.label(
                                RichText::new(format!("{:.0}%", item.progress))
                                    .size(TEXT_SM)
                                    .family(FontFamily::Monospace)
                                    .color(p.muted),
                            );
                            if let Some(speed) = &item.speed {
                                ui.label(
                                    RichText::new(speed)
                                        .size(TEXT_SM)
                                        .family(FontFamily::Monospace)
                                        .color(p.subtle),
                                );
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if let Some(eta) = item.eta_secs {
                                        ui.label(
                                            RichText::new(format!("ETA {}s", eta.round()))
                                                .size(TEXT_SM)
                                                .family(FontFamily::Monospace)
                                                .color(p.subtle),
                                        );
                                    }
                                },
                            );
                        });
                    }
                    JobStatus::Queued => {
                        ui.add_space(2.0);
                        inline_icon_label(
                            ui,
                            Icon::Clock,
                            tr(self.lang, "Na fila", "Queued"),
                            p.subtle,
                        );
                    }
                    JobStatus::SkippedKeptOriginal => {
                        ui.label(
                            RichText::new(item.message.clone().unwrap_or_else(|| {
                                tr(self.lang, "Original mantido", "Kept original").to_string()
                            }))
                            .size(TEXT_SM)
                            .color(p.warn),
                        );
                    }
                    JobStatus::Cancelled => {
                        ui.label(
                            RichText::new(tr(self.lang, "Cancelado", "Cancelled"))
                                .size(TEXT_SM)
                                .color(p.warn),
                        );
                    }
                    JobStatus::Error => {
                        ui.add_space(2.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let (rect, _) = ui
                                .allocate_exact_size(egui::Vec2::splat(14.0), egui::Sense::hover());
                            paint_icon(ui.painter(), Icon::AlertCircle, rect, p.danger, 1.6);
                            ui.label(
                                RichText::new(
                                    item.error.clone().unwrap_or_else(|| {
                                        tr(self.lang, "Erro", "Error").to_string()
                                    }),
                                )
                                .size(TEXT_SM)
                                .color(p.danger),
                            );
                            if outline_icon_button(
                                ui,
                                Icon::RotateCcw,
                                tr(self.lang, "Tentar de novo", "Retry"),
                                p,
                            ) {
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
        let screen_w = ui.ctx().screen_rect().width();

        // Docked bottom action bar (full width of the queue column, like the previous UI).
        let action_h = if compact { 68.0 } else { 64.0 };
        egui::TopBottomPanel::bottom("queue_actions")
            .exact_height(action_h)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(egui::Margin::symmetric(if compact { 16 } else { 24 }, 12)),
            )
            .show_inside(ui, |ui| {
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
                let wide = screen_w >= 640.0;

                let mut cancel_clicked = false;
                let mut start_clicked = false;
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = if compact { 16.0 } else { 24.0 };
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.label(
                                    RichText::new(if done_partial {
                                        tr(self.lang, "Concluídos (orig.)", "Completed (orig.)")
                                    } else {
                                        tr(self.lang, "Original", "Original")
                                    })
                                    .size(11.0)
                                    .color(p.subtle),
                                );
                                ui.label(
                                    RichText::new(format_bytes(Some(if done_count == 0 {
                                        total_queue_size
                                    } else {
                                        total_orig_done
                                    })))
                                    .size(TEXT_MD)
                                    .family(crate::theme::semibold())
                                    .color(p.fg),
                                );
                            });
                            if done_count > 0 {
                                if wide {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 1.0;
                                        ui.label(
                                            RichText::new(tr(
                                                self.lang,
                                                "Compactado",
                                                "Compressed",
                                            ))
                                            .size(11.0)
                                            .color(p.subtle),
                                        );
                                        ui.label(
                                            RichText::new(format_bytes(Some(total_comp_done)))
                                                .size(TEXT_MD)
                                                .family(crate::theme::semibold())
                                                .color(p.saved),
                                        );
                                    });
                                }
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(
                                        RichText::new(tr(self.lang, "Economia", "Saved"))
                                            .size(11.0)
                                            .color(p.subtle),
                                    );
                                    ui.label(
                                        RichText::new(if wide {
                                            format!(
                                                "-{:.1}% ({})",
                                                saved_pct,
                                                format_bytes(Some(saved))
                                            )
                                        } else {
                                            format!("-{:.1}%", saved_pct)
                                        })
                                        .size(TEXT_MD)
                                        .family(crate::theme::semibold())
                                        .color(p.saved),
                                    );
                                });
                            }
                        });
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.is_processing {
                            if square_button(ui, tr(self.lang, "Cancelar lote", "Cancel batch"), p)
                            {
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
                });
                if cancel_clicked {
                    self.handle_cancel_all();
                }
                if start_clicked {
                    self.handle_start_batch();
                }
            });

        egui::Frame::new()
            .fill(p.bg)
            .inner_margin(egui::Margin {
                left: if compact { 16 } else { 24 },
                right: if compact { 16 } else { 24 },
                top: 12,
                bottom: 0,
            })
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                // Toolbar
                ui.horizontal(|ui| {
                    if add_files_button(
                        ui,
                        tr(self.lang, "Adicionar arquivos", "Add files"),
                        p,
                    ) {
                        self.pick_files();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !self.queue.is_empty() && !self.is_processing {
                            if icon_button(ui, Icon::Trash, p, true) {
                                self.undo_snapshot = Some(self.queue.clone());
                                self.undo_until = Some(Instant::now() + Duration::from_secs(6));
                                self.queue.clear();
                            }
                        }
                        if !self.queue.is_empty() {
                            if icon_button(ui, Icon::CheckCircle, p, false) {
                                self.queue.retain(|i| {
                                    matches!(i.status, JobStatus::Running | JobStatus::Queued)
                                });
                            }
                        }
                        if !compact {
                            ui.add_space(4.0);
                            // Search box
                            let frame = egui::Frame::new()
                                .fill(p.surface)
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .corner_radius(8)
                                .inner_margin(egui::Margin::symmetric(10, 5));
                            frame.show(ui, |ui| {
                                ui.set_width(190.0);
                                ui.horizontal_centered(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let (rect, _) = ui.allocate_exact_size(
                                        egui::Vec2::splat(14.0),
                                        egui::Sense::hover(),
                                    );
                                    paint_icon(
                                        ui.painter(),
                                        Icon::Search,
                                        rect,
                                        p.subtle,
                                        1.6,
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.search)
                                            .frame(false)
                                            .hint_text(RichText::new(tr(
                                                self.lang,
                                                "Filtrar arquivos...",
                                                "Filter files...",
                                            ))
                                            .size(TEXT_SM)
                                            .color(p.subtle))
                                            .desired_width(f32::INFINITY)
                                            .font(egui::FontId::new(TEXT_SM, FontFamily::Proportional)),
                                    );
                                });
                            });
                        }
                    });
                });

                if !self.queue.is_empty() {
                    ui.add_space(8.0);
                    let lang = self.lang;
                    let filters_rect = ui.available_rect_before_wrap();
                    let mut scroll = egui::ScrollArea::horizontal()
                        .id_salt("filter_scroll")
                        .auto_shrink([false, true]);
                    if compact {
                        scroll = scroll.scroll_bar_visibility(
                            egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                        );
                    }
                    scroll.show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            draw_filter_chips(
                                ui,
                                &self.queue,
                                lang,
                                p,
                                &mut self.filter_cat,
                            );
                            if compact {
                                ui.add_space(28.0);
                            }
                        });
                    });
                    if compact {
                        paint_right_fade(ui, filters_rect, p.bg);
                    }
                    ui.add_space(8.0);
                } else {
                    ui.add_space(8.0);
                }

                // Undo snackbar
                if self.undo_snapshot.is_some() {
                    let count = self.undo_snapshot.as_ref().map(|s| s.len()).unwrap_or(0);
                    egui::Frame::new()
                        .fill(p.raised)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .corner_radius(8)
                        .inner_margin(egui::Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} movido(s) para fora da fila",
                                        count
                                    ))
                                    .size(TEXT_SM)
                                    .color(p.fg),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let btn = egui::Button::new(
                                            RichText::new(tr(
                                                self.lang,
                                                "Desfazer",
                                                "Undo",
                                            ))
                                            .size(TEXT_SM)
                                            .family(crate::theme::semibold())
                                            .color(p.accent_fg),
                                        )
                                        .fill(p.accent)
                                        .stroke(Stroke::new(1.0_f32, p.accent))
                                        .corner_radius(6);
                                        if ui.add(btn).clicked() {
                                            if let Some(snapshot) = self.undo_snapshot.take() {
                                                self.queue = snapshot;
                                            }
                                            self.undo_until = None;
                                        }
                                    },
                                );
                            });
                        });
                    ui.add_space(8.0);
                }

                let scroll_h = ui.available_height() - 12.0;
                egui::ScrollArea::vertical()
                    .max_height(scroll_h.max(100.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let filtered = self.filtered_queue();
                        if self.queue.is_empty() {
                            let drop_frame = egui::Frame::new()
                                .fill(p.surface)
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .corner_radius(12)
                                .inner_margin(egui::Margin::same(32));
                            let inner = drop_frame.show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.set_min_height(300.0);
                                ui.vertical_centered(|ui| {
                                    ui.add_space(40.0);
                                    let (tile, _) = ui.allocate_exact_size(
                                        egui::Vec2::splat(48.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().rect_filled(tile, 8.0, p.raised);
                                    ui.painter().rect_stroke(
                                        tile,
                                        8.0,
                                        Stroke::new(1.0_f32, p.border),
                                        egui::StrokeKind::Inside,
                                    );
                                    let icon_rect = egui::Rect::from_center_size(
                                        tile.center(),
                                        egui::Vec2::splat(20.0),
                                    );
                                    paint_icon(
                                        ui.painter(),
                                        Icon::Upload,
                                        icon_rect,
                                        p.accent,
                                        1.7,
                                    );
                                    ui.add_space(12.0);
                                    ui.label(
                                        RichText::new(if compact {
                                            tr(
                                                self.lang,
                                                "Toque para adicionar arquivos",
                                                "Tap to add files",
                                            )
                                        } else {
                                            tr(self.lang, "Solte arquivos aqui", "Drop files here")
                                        })
                                        .size(TEXT_MD)
                                        .family(crate::theme::semibold())
                                        .color(p.fg),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(tr(
                                            self.lang,
                                            "Vídeos, imagens, áudios, PDFs, Office, SVG, JSON ou qualquer arquivo em lote",
                                            "Videos, images, audio, PDFs, Office, SVG, JSON or any batch of files",
                                        ))
                                        .size(TEXT_SM)
                                        .color(p.muted),
                                    );
                                    ui.add_space(14.0);
                                    ui.label(
                                        RichText::new(
                                            "MP4 / MKV / WebM / PNG / JPG / WebP / AVIF / PDF / DOCX / ZST / 7Z / ZIP",
                                        )
                                        .size(11.0)
                                        .family(FontFamily::Monospace)
                                        .color(p.subtle),
                                    );
                                });
                            });
                            let response = ui.interact(
                                inner.response.rect,
                                ui.make_persistent_id("dropzone"),
                                egui::Sense::click(),
                            );
                            if response.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if response.clicked() {
                                self.pick_files();
                            }
                        } else if filtered.is_empty() {
                            ui.vertical_centered(|ui| {
                                ui.add_space(40.0);
                                ui.label(
                                    RichText::new(tr(
                                        self.lang,
                                        "Nenhum arquivo corresponde ao filtro atual.",
                                        "No files match the current filter.",
                                    ))
                                    .size(TEXT_MD)
                                    .color(p.muted),
                                );
                                ui.add_space(10.0);
                                if surface_button(
                                    ui,
                                    tr(self.lang, "Limpar filtros", "Clear filters"),
                                    p,
                                ) {
                                    self.filter_cat = None;
                                    self.search.clear();
                                }
                            });
                        } else {
                            let mut actions = Vec::new();
                            egui::Frame::new()
                                .fill(p.surface)
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .corner_radius(12)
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
                                            .inner_margin(if compact {
                                                egui::Margin::symmetric(14, 12)
                                            } else {
                                                egui::Margin::symmetric(16, 14)
                                            })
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
                                            self.override_category =
                                                if item.entry.category == FileCategory::Other {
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
                        ui.add_space(12.0);
                    });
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
            if surface_button(ui, tr(lang, "Escolher", "Browse"), p) {
                self.pick_output_folder();
            }
            if self.config.output_dir.is_some()
                && surface_button(ui, tr(lang, "Limpar", "Clear"), p)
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
            if surface_button(ui, "OK", p) {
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
                if surface_button(ui, theme_label, p) {
                    self.dark = !self.dark;
                }
                if surface_button(ui, lang.label(), p) {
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
        let compact = ctx.screen_rect().width() < 1024.0;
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
            .fixed_size([440.0, 420.0])
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(ui.available_width());
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        self.draw_settings(ui, p);
                    });
            });
        self.show_settings = open;
    }

    fn draw_mobile_nav(&mut self, ctx: &egui::Context, p: Palette) {
        let bottom_i = inset_pts(self.safe_bottom);
        let left_i = inset_pts(self.safe_left);
        let right_i = inset_pts(self.safe_right);
        egui::TopBottomPanel::bottom("mobile_nav")
            .exact_height(60.0 + bottom_i as f32)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(egui::Margin {
                        left: left_i,
                        right: right_i,
                        top: 0,
                        bottom: bottom_i,
                    }),
            )
            .show(ctx, |ui| {
                ui.columns(4, |cols| {
                    let tabs = [
                        (
                            MobileTab::Queue,
                            Icon::Layers,
                            tr(self.lang, "Fila", "Queue"),
                        ),
                        (
                            MobileTab::Modes,
                            Icon::Sliders,
                            tr(self.lang, "Modos", "Modes"),
                        ),
                        (
                            MobileTab::History,
                            Icon::History,
                            tr(self.lang, "Histórico", "History"),
                        ),
                        (
                            MobileTab::Settings,
                            Icon::Settings,
                            tr(self.lang, "Ajustes", "Settings"),
                        ),
                    ];
                    for (i, (tab, icon, label)) in tabs.into_iter().enumerate() {
                        let active = self.mobile_tab == tab;
                        let width = cols[i].available_width();
                        let (rect, response) = cols[i]
                            .allocate_exact_size(egui::vec2(width, 60.0), egui::Sense::click());
                        let fg = if active { p.accent } else { p.muted };
                        let painter = cols[i].painter();
                        let icon_rect = egui::Rect::from_center_size(
                            egui::pos2(rect.center().x, rect.top() + 22.0),
                            egui::Vec2::splat(20.0),
                        );
                        paint_icon(painter, icon, icon_rect, fg, 1.7);
                        let font = font_semibold(11.0);
                        let galley = painter.layout_no_wrap(label.to_string(), font, fg);
                        painter.galley(
                            egui::pos2(rect.center().x - galley.size().x / 2.0, rect.top() + 37.0),
                            galley,
                            fg,
                        );
                        if response.hovered() {
                            cols[i]
                                .ctx()
                                .set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if response.clicked() {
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
    done.stage = "libx265".to_string();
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
    done2.stage = "avif".to_string();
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
    done3.stage = "DCTDecode".to_string();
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
        let desktop = width >= 1024.0;
        let compact = !desktop;
        let p = apply_theme(ctx, self.dark, compact);
        self.handle_dropped_files(ctx);
        self.poll_events(ctx);
        self.poll_android(ctx);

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

        let left_i = inset_pts(self.safe_left);
        let right_i = inset_pts(self.safe_right);
        let bottom_i = if desktop {
            inset_pts(self.safe_bottom)
        } else {
            0
        };

        if desktop {
            let side_width = if width >= 1280.0 { 384.0 } else { 360.0 };
            egui::SidePanel::right("config_side")
                .resizable(false)
                .exact_width(side_width)
                .frame(
                    egui::Frame::new()
                        .fill(p.surface)
                        .inner_margin(egui::Margin {
                            left: left_i,
                            right: right_i,
                            top: 0,
                            bottom: bottom_i,
                        }),
                )
                .show(ctx, |ui| {
                    ui.set_min_width(ui.available_width());
                    self.draw_desktop_inspector(ui, p);
                });
        } else {
            self.draw_mobile_nav(ctx, p);
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(egui::Margin {
                left: left_i,
                right: right_i,
                top: 0,
                bottom: bottom_i,
            }))
            .show(ctx, |ui| {
                if desktop || self.mobile_tab == MobileTab::Queue {
                    self.draw_queue_workbench(ui, p);
                } else if self.mobile_tab == MobileTab::Modes {
                    let outer_w = ui.available_width();
                    egui::Frame::new()
                        .fill(p.bg)
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, |ui| {
                            ui.set_min_width((outer_w - 32.0).max(120.0));
                            let scroll_w = (outer_w - 32.0).max(120.0);
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .scroll_bar_visibility(
                                    egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                                )
                                .show(ui, |ui| {
                                    egui::Frame::new()
                                        .fill(p.surface)
                                        .stroke(Stroke::new(1.0_f32, p.border))
                                        .corner_radius(12)
                                        .inner_margin(egui::Margin::same(16))
                                        .show(ui, |ui| {
                                            ui.set_min_width((scroll_w - 32.0).max(120.0));
                                            draw_config_panel(
                                                ui,
                                                &mut self.config,
                                                &mut self.active_category,
                                                self.lang,
                                                p,
                                                &self.caps.available_hw_accels,
                                                &mut self.max_size_text,
                                                true,
                                            );
                                            ui.add_space(8.0);
                                        });
                                });
                        });
                } else if self.mobile_tab == MobileTab::History {
                    egui::Frame::new()
                        .fill(p.bg)
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if self.history.is_empty() {
                                        ui.vertical_centered(|ui| {
                                            ui.add_space(80.0);
                                            ui.label(
                                                RichText::new(tr(
                                                    self.lang,
                                                    "Nenhuma compressão concluída nesta sessão",
                                                    "No completed jobs in this session",
                                                ))
                                                .size(TEXT_MD)
                                                .color(p.muted),
                                            );
                                        });
                                    } else {
                                        let mut actions = Vec::new();
                                        egui::Frame::new()
                                            .fill(p.surface)
                                            .stroke(Stroke::new(1.0_f32, p.border))
                                            .corner_radius(12)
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
                                                        .inner_margin(egui::Margin::symmetric(
                                                            14, 12,
                                                        ))
                                                        .show(ui, |ui| {
                                                            self.draw_queue_row(
                                                                ui,
                                                                item,
                                                                p,
                                                                &mut actions,
                                                            );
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
                        });
                } else if self.mobile_tab == MobileTab::Settings {
                    egui::Frame::new()
                        .fill(p.bg)
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    egui::Frame::new()
                                        .fill(p.surface)
                                        .stroke(Stroke::new(1.0_f32, p.border))
                                        .corner_radius(12)
                                        .inner_margin(egui::Margin::same(16))
                                        .show(ui, |ui| {
                                            ui.set_min_width(ui.available_width());
                                            self.draw_settings(ui, p);
                                        });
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
