use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke};
use std::sync::Arc;

pub const BG_DARK: Color32 = Color32::from_rgb(0x0c, 0x0f, 0x14);
pub const SURFACE_DARK: Color32 = Color32::from_rgb(0x12, 0x16, 0x1f);
pub const RAISED_DARK: Color32 = Color32::from_rgb(0x18, 0x1e, 0x29);
pub const HOVER_DARK: Color32 = Color32::from_rgb(0x1f, 0x27, 0x35);
pub const BORDER_DARK: Color32 = Color32::from_rgb(0x2a, 0x33, 0x42);
pub const BORDER_SUBTLE_DARK: Color32 = Color32::from_rgb(0x1e, 0x25, 0x31);
pub const FG_DARK: Color32 = Color32::from_rgb(0xee, 0xf2, 0xf6);
pub const MUTED_DARK: Color32 = Color32::from_rgb(0xa3, 0xb0, 0xc2);
pub const SUBTLE_DARK: Color32 = Color32::from_rgb(0x80, 0x90, 0xa6);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(0x22, 0xd3, 0xee);
pub const ACCENT_HOVER_DARK: Color32 = Color32::from_rgb(0x67, 0xe8, 0xf9);
pub const SAVED_DARK: Color32 = Color32::from_rgb(0x34, 0xd3, 0x99);
pub const WARN_DARK: Color32 = Color32::from_rgb(0xfb, 0xbf, 0x24);
pub const DANGER_DARK: Color32 = Color32::from_rgb(0xf8, 0x71, 0x71);

pub const BG_LIGHT: Color32 = Color32::from_rgb(0xf4, 0xf6, 0xf8);
pub const SURFACE_LIGHT: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
pub const RAISED_LIGHT: Color32 = Color32::from_rgb(0xee, 0xf1, 0xf5);
pub const HOVER_LIGHT: Color32 = Color32::from_rgb(0xe6, 0xea, 0xef);
pub const BORDER_LIGHT: Color32 = Color32::from_rgb(0xd5, 0xdb, 0xe3);
pub const BORDER_SUBTLE_LIGHT: Color32 = Color32::from_rgb(0xe4, 0xe8, 0xee);
pub const FG_LIGHT: Color32 = Color32::from_rgb(0x11, 0x18, 0x27);
pub const MUTED_LIGHT: Color32 = Color32::from_rgb(0x4b, 0x55, 0x63);
pub const SUBTLE_LIGHT: Color32 = Color32::from_rgb(0x64, 0x74, 0x8b);
pub const ACCENT_LIGHT: Color32 = Color32::from_rgb(0x08, 0x91, 0xb2);
pub const ACCENT_HOVER_LIGHT: Color32 = Color32::from_rgb(0x0e, 0x74, 0x90);
pub const SAVED_LIGHT: Color32 = Color32::from_rgb(0x04, 0x78, 0x57);
pub const SAVED_BAR: Color32 = Color32::from_rgb(0x10, 0xb9, 0x81);
pub const WARN_LIGHT: Color32 = Color32::from_rgb(0xb4, 0x53, 0x09);
pub const DANGER_LIGHT: Color32 = Color32::from_rgb(0xb9, 0x1c, 0x1c);

pub const TEXT_SM: f32 = 12.0;
pub const TEXT_MD: f32 = 14.0;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub raised: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub border_subtle: Color32,
    pub fg: Color32,
    pub muted: Color32,
    pub subtle: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub accent_border: Color32,
    pub accent_fg: Color32,
    pub saved: Color32,
    pub saved_bar: Color32,
    pub warn: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                bg: BG_DARK,
                surface: SURFACE_DARK,
                raised: RAISED_DARK,
                hover: HOVER_DARK,
                border: BORDER_DARK,
                border_subtle: BORDER_SUBTLE_DARK,
                fg: FG_DARK,
                muted: MUTED_DARK,
                subtle: SUBTLE_DARK,
                accent: ACCENT_DARK,
                accent_hover: ACCENT_HOVER_DARK,
                accent_soft: Color32::from_rgba_unmultiplied(0x22, 0xd3, 0xee, 33),
                accent_border: Color32::from_rgba_unmultiplied(0x22, 0xd3, 0xee, 115),
                accent_fg: Color32::from_rgb(0x07, 0x13, 0x19),
                saved: SAVED_DARK,
                saved_bar: SAVED_BAR,
                warn: WARN_DARK,
                danger: DANGER_DARK,
                danger_soft: Color32::from_rgba_unmultiplied(0xef, 0x44, 0x44, 36),
            }
        } else {
            Self {
                bg: BG_LIGHT,
                surface: SURFACE_LIGHT,
                raised: RAISED_LIGHT,
                hover: HOVER_LIGHT,
                border: BORDER_LIGHT,
                border_subtle: BORDER_SUBTLE_LIGHT,
                fg: FG_LIGHT,
                muted: MUTED_LIGHT,
                subtle: SUBTLE_LIGHT,
                accent: ACCENT_LIGHT,
                accent_hover: ACCENT_HOVER_LIGHT,
                accent_soft: Color32::from_rgba_unmultiplied(0x08, 0x91, 0xb2, 31),
                accent_border: Color32::from_rgba_unmultiplied(0x08, 0x91, 0xb2, 107),
                accent_fg: Color32::WHITE,
                saved: SAVED_LIGHT,
                saved_bar: SAVED_BAR,
                warn: WARN_LIGHT,
                danger: DANGER_LIGHT,
                danger_soft: Color32::from_rgba_unmultiplied(0xef, 0x44, 0x44, 31),
            }
        }
    }
}

pub fn semibold() -> FontFamily {
    FontFamily::Name("xcompactor_semibold".into())
}

fn first_readable(paths: &[&str]) -> Option<Vec<u8>> {
    paths.iter().find_map(|path| std::fs::read(path).ok())
}

/// Loads the same system font family used by the previous desktop UI (Segoe UI on Windows,
/// with sensible fallbacks on Linux) so the egui interface keeps the same typographic voice.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let prop_fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mono_fallback = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    #[cfg(target_os = "windows")]
    let (regular_paths, semibold_paths, mono_paths): (&[&str], &[&str], &[&str]) = (
        &["C:\\Windows\\Fonts\\segoeui.ttf"],
        &[
            "C:\\Windows\\Fonts\\seguisb.ttf",
            "C:\\Windows\\Fonts\\segoeuib.ttf",
        ],
        &[
            "C:\\Windows\\Fonts\\consola.ttf",
            "C:\\Windows\\Fonts\\CascadiaMono.ttf",
        ],
    );
    #[cfg(target_os = "linux")]
    let (regular_paths, semibold_paths, mono_paths): (&[&str], &[&str], &[&str]) = (
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        ],
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
        ],
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
        ],
    );
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    let (regular_paths, semibold_paths, mono_paths): (&[&str], &[&str], &[&str]) = (&[], &[], &[]);

    if let Some(bytes) = first_readable(regular_paths) {
        fonts
            .font_data
            .insert("xc_regular".into(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "xc_regular".into());
    }

    let mut semi_family = Vec::new();
    if let Some(bytes) = first_readable(semibold_paths) {
        fonts
            .font_data
            .insert("xc_semibold".into(), Arc::new(FontData::from_owned(bytes)));
        semi_family.push("xc_semibold".to_string());
    }
    semi_family.extend(prop_fallback);
    fonts.families.insert(semibold(), semi_family);

    if let Some(bytes) = first_readable(mono_paths) {
        fonts
            .font_data
            .insert("xc_mono".into(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "xc_mono".into());
    } else {
        let _ = mono_fallback;
    }

    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &egui::Context, dark: bool, compact: bool) -> Palette {
    let p = Palette::new(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.dark_mode = dark;
    visuals.override_text_color = Some(p.fg);
    visuals.panel_fill = p.surface;
    visuals.window_fill = p.surface;
    visuals.window_stroke = Stroke::new(1.0_f32, p.border);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.menu_corner_radius = CornerRadius::same(8);
    visuals.extreme_bg_color = p.bg;
    visuals.faint_bg_color = p.raised;
    visuals.code_bg_color = p.raised;
    visuals.hyperlink_color = p.accent;
    visuals.warn_fg_color = p.warn;
    visuals.error_fg_color = p.danger;
    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);
    visuals.slider_trailing_fill = true;

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = p.surface;
    widgets.noninteractive.weak_bg_fill = p.surface;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.fg);
    widgets.noninteractive.corner_radius = CornerRadius::same(8);

    widgets.inactive.bg_fill = p.bg;
    widgets.inactive.weak_bg_fill = p.bg;
    widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.fg);
    widgets.inactive.corner_radius = CornerRadius::same(8);

    widgets.hovered.bg_fill = p.bg;
    widgets.hovered.weak_bg_fill = p.bg;
    widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.subtle);
    widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.fg);
    widgets.hovered.corner_radius = CornerRadius::same(8);

    widgets.active.bg_fill = p.bg;
    widgets.active.weak_bg_fill = p.bg;
    widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent_border);
    widgets.active.fg_stroke = Stroke::new(1.0_f32, p.fg);
    widgets.active.corner_radius = CornerRadius::same(8);

    widgets.open.bg_fill = p.surface;
    widgets.open.weak_bg_fill = p.surface;
    widgets.open.bg_stroke = Stroke::new(1.0_f32, p.border);
    widgets.open.fg_stroke = Stroke::new(1.0_f32, p.fg);
    widgets.open.corner_radius = CornerRadius::same(8);

    let mut style = (*ctx.style()).clone();
    style.visuals = visuals;
    if compact {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        style.spacing.interact_size = egui::vec2(34.0, 24.0);
    } else {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        style.spacing.interact_size = egui::vec2(34.0, 24.0);
    }
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.indent = 14.0;
    style.spacing.slider_width = 180.0;
    style.spacing.combo_width = 120.0;
    ctx.set_style(style);
    p
}
