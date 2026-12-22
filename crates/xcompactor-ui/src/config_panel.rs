use eframe::egui::{self, Color32, FontFamily, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use xcompactor_core::types::*;

use crate::i18n::{cat_label, tr, Lang, CONFIG_CATEGORIES};
use crate::icons::{paint_icon, Icon};
use crate::theme::{semibold, Palette, TEXT_MD, TEXT_SM};

const SIZE_LIMIT_PRESETS: [(f64, &str); 5] = [
    (8.0, "8 MB Discord"),
    (10.0, "10 MB"),
    (16.0, "16 MB WhatsApp"),
    (25.0, "25 MB Email"),
    (50.0, "50 MB"),
];

fn category_icon(cat: FileCategory) -> Icon {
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

fn field_label(ui: &mut egui::Ui, p: Palette, text: &str) {
    ui.label(RichText::new(text).size(TEXT_SM).color(p.muted));
}

fn two_columns(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui, &mut egui::Ui)) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.columns(2, |cols| {
            let (left, right) = cols.split_at_mut(1);
            add_contents(&mut left[0], &mut right[0]);
        });
    });
}

fn enum_combo<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut T,
    options: &[(T, &'static str)],
    compact: bool,
) -> bool {
    let before = *value;
    let current = options
        .iter()
        .find(|(v, _)| *v == *value)
        .map(|(_, l)| *l)
        .unwrap_or("");
    let text_size = if compact { 16.0 } else { 14.0 };
    let height = if compact { 42.0 } else { 38.0 };
    let mut changed = false;
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = height;
        ui.spacing_mut().button_padding = egui::vec2(12.0, 7.0);
        egui::ComboBox::from_id_salt(id)
            .selected_text(RichText::new(current).size(text_size).color(p_dummy_fg(ui)))
            .width(ui.available_width())
            .height(320.0)
            .show_ui(ui, |ui| {
                for (v, l) in options {
                    if ui
                        .selectable_value(value, *v, RichText::new(*l).size(14.0))
                        .changed()
                    {
                        changed = true;
                    }
                }
            });
    });
    let _ = changed;
    *value != before
}

fn p_dummy_fg(ui: &egui::Ui) -> Color32 {
    ui.visuals().text_color()
}

fn old_slider(
    ui: &mut egui::Ui,
    value: &mut f64,
    min: f64,
    max: f64,
    step: f64,
    p: Palette,
) -> bool {
    let width = ui.available_width().max(40.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::click_and_drag());
    let mut changed = false;
    if let Some(pos) = response.interact_pointer_pos() {
        if response.dragged() || response.clicked() {
            let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
            let raw = min + ratio * (max - min);
            let snapped = if step > 0.0 {
                ((raw / step).round() * step).clamp(min, max)
            } else {
                raw.clamp(min, max)
            };
            if (snapped - *value).abs() > f64::EPSILON {
                *value = snapped;
                changed = true;
            }
        }
    }
    let cy = rect.center().y;
    let track = Rect::from_min_max(
        Pos2::new(rect.left() + 7.0, cy - 3.0),
        Pos2::new(rect.right() - 7.0, cy + 3.0),
    );
    let ratio = if max > min {
        ((*value - min) / (max - min)).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let painter = ui.painter();
    painter.rect_filled(track, 3.0, p.border);
    let mut filled = track;
    filled.set_right(track.left() + track.width() * ratio);
    painter.rect_filled(filled, 3.0, p.accent);
    let handle = Pos2::new(track.left() + track.width() * ratio, cy);
    painter.circle_filled(
        handle,
        if response.hovered() || response.dragged() {
            8.0
        } else {
            7.0
        },
        p.accent,
    );
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    changed
}

fn toggle_row(ui: &mut egui::Ui, value: &mut bool, label: &str, p: Palette) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let text_resp = ui.add(
            egui::Label::new(RichText::new(label).size(TEXT_MD).color(p.fg)).sense(Sense::click()),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(44.0, 24.0), Sense::click());
            let clicked = resp.clicked() || text_resp.clicked();
            if clicked {
                *value = !*value;
                changed = true;
            }
            let painter = ui.painter();
            let radius = 12.0;
            if *value {
                painter.rect_filled(rect, radius, p.accent);
                painter.rect_stroke(
                    rect,
                    radius,
                    Stroke::new(1.0_f32, p.accent),
                    egui::StrokeKind::Inside,
                );
                let knob = egui::Rect::from_center_size(
                    Pos2::new(rect.right() - 12.0, rect.center().y),
                    Vec2::splat(16.0),
                );
                painter.circle_filled(knob.center(), 8.0, p.accent_fg);
            } else {
                painter.rect_filled(rect, radius, p.raised);
                painter.rect_stroke(
                    rect,
                    radius,
                    Stroke::new(1.0_f32, p.border),
                    egui::StrokeKind::Inside,
                );
                let knob = egui::Rect::from_center_size(
                    Pos2::new(rect.left() + 12.0, rect.center().y),
                    Vec2::splat(16.0),
                );
                painter.circle_filled(knob.center(), 8.0, p.muted);
            }
        });
    });
    if ui.available_width() >= 0.0 {
        // keeps layout stable
    }
    changed
}

fn checkbox_square(ui: &mut egui::Ui, checked: bool, p: Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
    let painter = ui.painter();
    let r = rect.shrink(0.5);
    if checked {
        painter.rect_filled(r, 3.0, p.accent);
        painter.add(egui::Shape::line(
            vec![
                Pos2::new(r.left() + 3.5, r.center().y),
                Pos2::new(r.left() + 6.8, r.bottom() - 4.2),
                Pos2::new(r.right() - 3.4, r.top() + 4.0),
            ],
            Stroke::new(1.8_f32, p.accent_fg),
        ));
    } else {
        painter.rect_filled(r, 3.0, p.bg);
        painter.rect_stroke(
            r,
            3.0,
            Stroke::new(1.0_f32, p.border),
            egui::StrokeKind::Inside,
        );
    }
    resp
}

fn preset_chip(ui: &mut egui::Ui, label: &str, selected: bool, p: Palette) -> bool {
    let font = FontId::new(TEXT_SM, semibold());
    let fg = if selected { p.accent } else { p.muted };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), fg);
    let width = galley.size().x + 20.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::click());
    let painter = ui.painter();
    let fill = if selected {
        p.accent_soft
    } else if response.hovered() {
        p.hover
    } else {
        p.surface
    };
    painter.rect_filled(rect, 6.0, fill);
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0_f32, if selected { p.accent_border } else { p.border }),
        egui::StrokeKind::Inside,
    );
    let galley = painter.layout_no_wrap(label.to_owned(), font, fg);
    painter.galley(
        Pos2::new(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0),
        galley,
        fg,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

fn category_tab(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    active: bool,
    p: Palette,
    width: f32,
    height: f32,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let (fill, border, fg) = if active {
        (p.accent_soft, p.accent_border, p.accent)
    } else if response.hovered() {
        (p.hover, p.border, p.fg)
    } else {
        (p.raised, p.border_subtle, p.muted)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, fill);
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );
    let font_id = FontId::new(TEXT_SM, semibold());
    let galley = painter.layout_no_wrap(label.to_owned(), font_id, fg);
    let gap = 6.0;
    let icon_size = 14.0;
    let total = icon_size + gap + galley.size().x;
    let start = Pos2::new(rect.center().x - total / 2.0, rect.center().y);
    let icon_rect = Rect::from_min_size(
        Pos2::new(start.x, rect.center().y - icon_size / 2.0),
        Vec2::splat(icon_size),
    );
    paint_icon(painter, icon, icon_rect, fg, 1.6);
    painter.galley(
        Pos2::new(
            start.x + icon_size + gap,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        fg,
    );
    response.clicked()
}

fn advanced_toggle(ui: &mut egui::Ui, p: Palette, label: &str, id: &str) -> (bool, bool) {
    let pid = ui.make_persistent_id(id);
    let mut open = ui.data(|d| d.get_temp::<bool>(pid).unwrap_or(false));
    let before = open;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
    let (fill, border, fg) = if response.hovered() {
        (p.hover, p.border, p.fg)
    } else {
        (p.raised, p.border_subtle, p.muted)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, fill);
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 24.0, rect.center().y),
        Vec2::splat(14.0),
    );
    paint_icon(painter, Icon::Sliders, icon_rect, fg, 1.6);
    let font_id = FontId::new(TEXT_SM, semibold());
    let galley = painter.layout_no_wrap(label.to_owned(), font_id, fg);
    painter.galley(
        Pos2::new(rect.left() + 38.0, rect.center().y - galley.size().y / 2.0),
        galley,
        fg,
    );
    let chevron = Rect::from_center_size(
        Pos2::new(rect.right() - 22.0, rect.center().y),
        Vec2::splat(14.0),
    );
    let c = chevron.center();
    let pts = if open {
        vec![
            Pos2::new(c.x - 4.0, c.y + 2.0),
            Pos2::new(c.x, c.y - 2.0),
            Pos2::new(c.x + 4.0, c.y + 2.0),
        ]
    } else {
        vec![
            Pos2::new(c.x - 4.0, c.y - 2.0),
            Pos2::new(c.x, c.y + 2.0),
            Pos2::new(c.x + 4.0, c.y - 2.0),
        ]
    };
    painter.add(egui::Shape::line(pts, Stroke::new(1.5_f32, fg)));
    if response.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(pid, open));
    }
    (before != open, open)
}

fn summary_row(
    ui: &mut egui::Ui,
    p: Palette,
    label: &str,
    value: String,
    value_color: Option<Color32>,
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(TEXT_SM).color(p.subtle));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(value)
                    .size(TEXT_SM)
                    .color(value_color.unwrap_or(p.fg))
                    .family(FontFamily::Monospace),
            );
        });
    });
}

fn format_mb_value(mb: f64) -> String {
    if (mb - mb.round()).abs() < 0.005 {
        format!("{mb:.0}")
    } else {
        format!("{mb:.1}")
    }
}

pub fn draw_config_panel(
    ui: &mut egui::Ui,
    cfg: &mut CompressionConfig,
    active_category: &mut FileCategory,
    lang: Lang,
    p: Palette,
    available_hw_accels: &[String],
    max_size_text: &mut String,
    compact: bool,
) -> bool {
    let before = cfg.clone();
    let mut changed = false;
    let _ = available_hw_accels;
    let panel_w = ui.available_width().max(120.0);

    // 1) Category tabs (3x2 grid, same as the previous UI).
    for row in CONFIG_CATEGORIES.chunks(3) {
        ui.horizontal(|ui| {
            let total = ui.available_width();
            let gap = 6.0;
            let w = ((total - gap * 2.0) / 3.0).max(68.0);
            ui.spacing_mut().item_spacing.x = gap;
            for cat in row {
                let selected = *active_category == *cat;
                if category_tab(
                    ui,
                    category_icon(*cat),
                    cat_label(lang, *cat),
                    selected,
                    p,
                    w,
                    40.0,
                ) {
                    *active_category = *cat;
                }
            }
        });
    }

    ui.add_space(5.0);

    // 2) Global max size limit card.
    let limit_frame = egui::Frame::new()
        .fill(if cfg.size_limit_enabled {
            p.accent_soft
        } else {
            p.raised
        })
        .stroke(Stroke::new(
            1.0_f32,
            if cfg.size_limit_enabled {
                p.accent_border
            } else {
                p.border_subtle
            },
        ))
        .corner_radius(8)
        .inner_margin(egui::Margin::same(12));
    let card_inner_w = (panel_w - 24.0).max(70.0);
    limit_frame.show(ui, |ui| {
        ui.set_min_width(card_inner_w);
        ui.spacing_mut().interact_size.y = 18.0;
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.horizontal(|ui| {
            let cb = checkbox_square(ui, cfg.size_limit_enabled, p);
            let title_resp = ui.horizontal(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                paint_icon(ui.painter(), Icon::Gauge, icon_rect, p.accent, 1.6);
                ui.label(
                    RichText::new(tr(lang, "Limite máximo de tamanho", "Max file size limit"))
                        .size(TEXT_SM)
                        .family(semibold())
                        .color(p.fg),
                );
            });
            if cb.clicked() || title_resp.response.clicked() {
                cfg.size_limit_enabled = !cfg.size_limit_enabled;
                changed = true;
                if cfg.size_limit_enabled {
                    *max_size_text = format_mb_value(cfg.max_size_mb);
                }
            }
        });
        ui.label(
            RichText::new(tr(
                lang,
                "Se o arquivo passar do limite, o XCompactor reencoda automaticamente para caber.",
                "If the output exceeds the limit, XCompactor re-encodes it automatically to fit.",
            ))
            .size(11.0)
            .color(p.subtle),
        );

        if cfg.size_limit_enabled {
            ui.add_space(10.0);
            let input_frame = egui::Frame::new()
                .fill(p.bg)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(8)
                .inner_margin(egui::Margin::symmetric(12, if compact { 9 } else { 7 }));
            let inner_w = (card_inner_w - 26.0).max(60.0);
            input_frame.show(ui, |ui| {
                ui.set_min_width(inner_w);
                ui.horizontal(|ui| {
                    ui.spacing_mut().interact_size.y = 22.0;
                    let text_size = if compact { 16.0 } else { 14.0 };
                    let text_w = (inner_w - 36.0).max(50.0);
                    let resp = ui.add(
                        egui::TextEdit::singleline(max_size_text)
                            .frame(false)
                            .desired_width(text_w)
                            .font(FontId::new(text_size, FontFamily::Monospace)),
                    );
                    if resp.changed() {
                        let normalized = max_size_text.trim().replace(',', ".");
                        if let Ok(v) = normalized.parse::<f64>() {
                            if v.is_finite() && v > 0.0 {
                                cfg.max_size_mb = (v * 10.0).round() / 10.0;
                                changed = true;
                            }
                        }
                    }
                    ui.label(RichText::new("MB").size(TEXT_SM).color(p.subtle));
                });
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for (mb, label) in SIZE_LIMIT_PRESETS {
                    let selected = (cfg.max_size_mb - mb).abs() < 0.001;
                    if preset_chip(ui, label, selected, p) {
                        cfg.size_limit_enabled = true;
                        cfg.max_size_mb = mb;
                        *max_size_text = format_mb_value(mb);
                        changed = true;
                    }
                }
            });
        }
    });

    ui.add_space(12.0);

    // 3) Category controls.
    let render_field = |ui: &mut egui::Ui,
                        label: &str,
                        changed: &mut bool,
                        f: &mut dyn FnMut(&mut egui::Ui, &mut bool)| {
        field_label(ui, p, label);
        ui.add_space(2.0);
        f(ui, changed);
    };

    match *active_category {
        FileCategory::Video => {
            two_columns(ui, |left, right| {
                render_field(
                    left,
                    tr(lang, "Formato", "Container"),
                    &mut changed,
                    &mut |ui, ch| {
                        *ch |= enum_combo(
                            ui,
                            "v_container",
                            &mut cfg.video.container,
                            &[
                                (VideoContainer::Same, tr(lang, "Mesmo", "Same")),
                                (VideoContainer::Mp4, "MP4"),
                                (VideoContainer::Mkv, "MKV"),
                                (VideoContainer::Webm, "WebM"),
                                (VideoContainer::Mov, "MOV"),
                                (VideoContainer::Avi, "AVI"),
                                (VideoContainer::Gif, "GIF"),
                            ],
                            compact,
                        );
                    },
                );
                render_field(right, "Codec", &mut changed, &mut |ui, ch| {
                    *ch |= enum_combo(
                        ui,
                        "v_codec",
                        &mut cfg.video.codec,
                        &[
                            (VideoCodec::Auto, "Auto (H.264)"),
                            (VideoCodec::H264, "H.264 (AVC)"),
                            (VideoCodec::H265, "H.265 (HEVC)"),
                            (VideoCodec::Av1, "AV1 (SVT-AV1)"),
                            (VideoCodec::Vp9, "VP9"),
                            (VideoCodec::Copy, tr(lang, "Copiar (Remux)", "Copy (Remux)")),
                            (VideoCodec::Gif, "GIF (palette)"),
                        ],
                        compact,
                    );
                });
            });
            ui.add_space(12.0);
            two_columns(ui, |left, right| {
                render_field(
                    left,
                    tr(lang, "Controle de taxa", "Rate control"),
                    &mut changed,
                    &mut |ui, ch| {
                        *ch |= enum_combo(
                            ui,
                            "v_rate",
                            &mut cfg.video.rate_mode,
                            &[
                                (
                                    VideoRateMode::Crf,
                                    tr(lang, "Qualidade (CRF)", "Quality (CRF)"),
                                ),
                                (VideoRateMode::BitrateKbps, "Bitrate (kbps)"),
                                (VideoRateMode::Lossless, tr(lang, "Sem perda", "Lossless")),
                            ],
                            compact,
                        );
                    },
                );
                render_field(
                    right,
                    tr(lang, "Resolução", "Resolution"),
                    &mut changed,
                    &mut |ui, ch| {
                        *ch |= enum_combo(
                            ui,
                            "v_res",
                            &mut cfg.video.resolution,
                            &[
                                (VideoResolution::Original, "Original"),
                                (VideoResolution::P2160, "4K (2160p)"),
                                (VideoResolution::P1440, "1440p"),
                                (VideoResolution::P1080, "1080p"),
                                (VideoResolution::P720, "720p"),
                                (VideoResolution::P480, "480p"),
                                (VideoResolution::P360, "360p"),
                                (VideoResolution::Custom, tr(lang, "Personalizada", "Custom")),
                            ],
                            compact,
                        );
                    },
                );
            });

            if cfg.video.rate_mode == VideoRateMode::Crf && cfg.video.codec != VideoCodec::Copy {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("CRF").size(TEXT_SM).color(p.muted));
                    ui.label(
                        RichText::new(cfg.video.crf.to_string())
                            .size(TEXT_SM)
                            .family(FontFamily::Monospace)
                            .color(p.fg),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "0 sem perda / 51 menor arquivo",
                                "0 lossless / 51 smallest",
                            ))
                            .size(11.0)
                            .color(p.subtle),
                        );
                    });
                });
                let mut val = cfg.video.crf as f64;
                if old_slider(ui, &mut val, 0.0, 51.0, 1.0, p) {
                    cfg.video.crf = val.round().clamp(0.0, 51.0) as u8;
                    changed = true;
                }
            }

            if cfg.video.rate_mode == VideoRateMode::BitrateKbps {
                ui.add_space(12.0);
                render_field(ui, "Bitrate (kbps)", &mut changed, &mut |ui, ch| {
                    let mut val = cfg.video.bitrate_kbps as f64;
                    if ui
                        .add(
                            egui::DragValue::new(&mut val)
                                .range(100.0..=50000.0)
                                .speed(50.0),
                        )
                        .changed()
                    {
                        cfg.video.bitrate_kbps = val.round() as u32;
                        *ch = true;
                    }
                });
            }

            if cfg.video.resolution == VideoResolution::Custom {
                ui.add_space(12.0);
                two_columns(ui, |left, right| {
                    render_field(
                        left,
                        tr(lang, "Largura máx. (px)", "Max width (px)"),
                        &mut changed,
                        &mut |ui, ch| {
                            let mut w = cfg.video.custom_width.unwrap_or(1280) as f64;
                            if ui
                                .add(
                                    egui::DragValue::new(&mut w)
                                        .range(16.0..=16384.0)
                                        .speed(4.0),
                                )
                                .changed()
                            {
                                cfg.video.custom_width = Some(w.round() as u32);
                                *ch = true;
                            }
                        },
                    );
                    render_field(
                        right,
                        tr(lang, "Altura máx. (px)", "Max height (px)"),
                        &mut changed,
                        &mut |ui, ch| {
                            let mut h = cfg.video.custom_height.unwrap_or(720) as f64;
                            if ui
                                .add(
                                    egui::DragValue::new(&mut h)
                                        .range(16.0..=16384.0)
                                        .speed(4.0),
                                )
                                .changed()
                            {
                                cfg.video.custom_height = Some(h.round() as u32);
                                *ch = true;
                            }
                        },
                    );
                });
            }

            ui.add_space(12.0);
            let (toggled, open) = advanced_toggle(
                ui,
                p,
                tr(lang, "Controles avançados", "Advanced controls"),
                "video_advanced",
            );
            let _ = toggled;
            if open {
                ui.add_space(12.0);
                two_columns(ui, |left, right| {
                    render_field(
                        left,
                        tr(lang, "Aceleração GPU", "HW accel"),
                        &mut changed,
                        &mut |ui, ch| {
                            *ch |= enum_combo(
                                ui,
                                "v_hw",
                                &mut cfg.video.hw_accel,
                                &[
                                    (HwAccel::Auto, "Auto"),
                                    (HwAccel::Cpu, "CPU"),
                                    (HwAccel::Nvenc, "NVIDIA NVENC"),
                                    (HwAccel::Amf, "AMD AMF"),
                                    (HwAccel::Qsv, "Intel QSV"),
                                    (HwAccel::Vaapi, "VAAPI (Linux)"),
                                ],
                                compact,
                            );
                        },
                    );
                    render_field(
                        right,
                        tr(lang, "Velocidade", "Speed preset"),
                        &mut changed,
                        &mut |ui, ch| {
                            *ch |= enum_combo(
                                ui,
                                "v_speed",
                                &mut cfg.video.speed_preset,
                                &[
                                    (VideoSpeedPreset::Ultrafast, "ultrafast"),
                                    (VideoSpeedPreset::Superfast, "superfast"),
                                    (VideoSpeedPreset::Veryfast, "veryfast"),
                                    (VideoSpeedPreset::Faster, "faster"),
                                    (VideoSpeedPreset::Fast, "fast"),
                                    (VideoSpeedPreset::Medium, "medium"),
                                    (VideoSpeedPreset::Slow, "slow"),
                                    (VideoSpeedPreset::Slower, "slower"),
                                    (VideoSpeedPreset::Veryslow, "veryslow"),
                                ],
                                compact,
                            );
                        },
                    );
                });
                ui.add_space(12.0);
                two_columns(ui, |left, right| {
                    render_field(left, "FPS", &mut changed, &mut |ui, ch| {
                        *ch |= enum_combo(
                            ui,
                            "v_fps",
                            &mut cfg.video.fps,
                            &[
                                (VideoFps::Original, "Original"),
                                (VideoFps::Fps60, "60 fps"),
                                (VideoFps::Fps30, "30 fps"),
                                (VideoFps::Fps24, "24 fps"),
                                (VideoFps::Fps15, "15 fps"),
                            ],
                            compact,
                        );
                    });
                    render_field(right, "Pixel format", &mut changed, &mut |ui, ch| {
                        *ch |= enum_combo(
                            ui,
                            "v_pix",
                            &mut cfg.video.pixel_format,
                            &[
                                (VideoPixelFormat::Original, "Original"),
                                (VideoPixelFormat::Yuv420p, "8-bit (yuv420p)"),
                                (VideoPixelFormat::Yuv420p10le, "10-bit (yuv420p10le)"),
                            ],
                            compact,
                        );
                    });
                });
                ui.add_space(12.0);
                two_columns(ui, |left, right| {
                    render_field(
                        left,
                        tr(lang, "Codec de áudio", "Audio codec"),
                        &mut changed,
                        &mut |ui, ch| {
                            *ch |= enum_combo(
                                ui,
                                "v_acodec",
                                &mut cfg.video.audio_codec,
                                &[
                                    (VideoAudioCodec::Copy, tr(lang, "Copiar", "Copy")),
                                    (VideoAudioCodec::Aac, "AAC"),
                                    (VideoAudioCodec::Opus, "Opus"),
                                    (VideoAudioCodec::Mp3, "MP3"),
                                    (VideoAudioCodec::Flac, "FLAC"),
                                    (VideoAudioCodec::None, tr(lang, "Remover áudio", "Mute")),
                                ],
                                compact,
                            );
                        },
                    );
                    render_field(right, "Audio kbps", &mut changed, &mut |ui, ch| {
                        let mut val = cfg.video.audio_bitrate_kbps as f64;
                        if ui
                            .add(
                                egui::DragValue::new(&mut val)
                                    .range(24.0..=512.0)
                                    .speed(8.0),
                            )
                            .changed()
                        {
                            cfg.video.audio_bitrate_kbps = val.round() as u32;
                            *ch = true;
                        }
                    });
                });
                ui.add_space(6.0);
                changed |= toggle_row(
                    ui,
                    &mut cfg.video.two_pass,
                    tr(
                        lang,
                        "Encoding em 2 passagens (2-pass)",
                        "Two-pass encoding",
                    ),
                    p,
                );
                changed |= toggle_row(
                    ui,
                    &mut cfg.video.faststart,
                    "Faststart (streaming web MP4)",
                    p,
                );
                changed |= toggle_row(
                    ui,
                    &mut cfg.video.strip_metadata,
                    tr(lang, "Remover metadados", "Strip metadata"),
                    p,
                );
            }
        }
        FileCategory::Image => {
            two_columns(ui, |left, right| {
                render_field(
                    left,
                    tr(lang, "Formato de saída", "Output format"),
                    &mut changed,
                    &mut |ui, ch| {
                        *ch |= enum_combo(
                            ui,
                            "i_fmt",
                            &mut cfg.image.format,
                            &[
                                (ImageOutputFormat::Same, tr(lang, "Mesmo", "Same")),
                                (ImageOutputFormat::Webp, "WebP"),
                                (ImageOutputFormat::Avif, "AVIF"),
                                (ImageOutputFormat::Jpeg, "JPEG"),
                                (ImageOutputFormat::Png, "PNG"),
                                (ImageOutputFormat::Png8, "PNG-8 (quantizado)"),
                                (ImageOutputFormat::Qoi, "QOI"),
                                (ImageOutputFormat::Tiff, "TIFF"),
                                (ImageOutputFormat::Bmp, "BMP"),
                                (ImageOutputFormat::Ico, "ICO"),
                            ],
                            compact,
                        );
                    },
                );
                right.add_space(18.0);
                changed |= toggle_row(right, &mut cfg.image.lossless, "Lossless", p);
            });
            if !cfg.image.lossless {
                ui.add_space(12.0);
                ui.label(
                    RichText::new(format!(
                        "{}: {}%",
                        tr(lang, "Qualidade", "Quality"),
                        cfg.image.quality
                    ))
                    .size(TEXT_SM)
                    .color(p.muted),
                );
                let mut val = cfg.image.quality as f64;
                if old_slider(ui, &mut val, 5.0, 100.0, 1.0, p) {
                    cfg.image.quality = val.round().clamp(5.0, 100.0) as u8;
                    changed = true;
                }
            }
            ui.add_space(12.0);
            let (_, open) = advanced_toggle(
                ui,
                p,
                tr(lang, "Controles avançados", "Advanced controls"),
                "image_advanced",
            );
            if open {
                ui.add_space(12.0);
                two_columns(ui, |left, right| {
                    render_field(left, "Oxipng (0-6)", &mut changed, &mut |ui, ch| {
                        let mut v = cfg.image.oxipng_level as f64;
                        if ui
                            .add(egui::DragValue::new(&mut v).range(0.0..=6.0))
                            .changed()
                        {
                            cfg.image.oxipng_level = v.round() as u8;
                            *ch = true;
                        }
                    });
                    render_field(right, "AVIF speed (1-10)", &mut changed, &mut |ui, ch| {
                        let mut v = cfg.image.avif_speed as f64;
                        if ui
                            .add(egui::DragValue::new(&mut v).range(1.0..=10.0))
                            .changed()
                        {
                            cfg.image.avif_speed = v.round() as u8;
                            *ch = true;
                        }
                    });
                });
                ui.add_space(12.0);
                render_field(
                    ui,
                    tr(lang, "Redimensionar", "Resize"),
                    &mut changed,
                    &mut |ui, ch| {
                        *ch |= enum_combo(
                            ui,
                            "i_resize",
                            &mut cfg.image.resize_mode,
                            &[
                                (
                                    ImageResizeMode::None,
                                    tr(lang, "Manter original", "Keep original"),
                                ),
                                (
                                    ImageResizeMode::Percentage,
                                    tr(lang, "Porcentagem", "Percentage"),
                                ),
                                (
                                    ImageResizeMode::MaxDimensions,
                                    tr(lang, "Dimensão máxima", "Max dimensions"),
                                ),
                            ],
                            compact,
                        );
                    },
                );
                match cfg.image.resize_mode {
                    ImageResizeMode::Percentage => {
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!("{}%", cfg.image.scale_percent))
                                .size(TEXT_SM)
                                .family(FontFamily::Monospace)
                                .color(p.fg),
                        );
                        let mut val = cfg.image.scale_percent as f64;
                        if old_slider(ui, &mut val, 10.0, 100.0, 1.0, p) {
                            cfg.image.scale_percent = val.round() as u8;
                            changed = true;
                        }
                    }
                    ImageResizeMode::MaxDimensions => {
                        ui.add_space(12.0);
                        two_columns(ui, |left, right| {
                            render_field(
                                left,
                                tr(lang, "Largura máx. (px)", "Max width (px)"),
                                &mut changed,
                                &mut |ui, ch| {
                                    let mut v = cfg.image.max_width as f64;
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut v)
                                                .range(16.0..=16384.0)
                                                .speed(4.0),
                                        )
                                        .changed()
                                    {
                                        cfg.image.max_width = v.round() as u32;
                                        *ch = true;
                                    }
                                },
                            );
                            render_field(
                                right,
                                tr(lang, "Altura máx. (px)", "Max height (px)"),
                                &mut changed,
                                &mut |ui, ch| {
                                    let mut v = cfg.image.max_height as f64;
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut v)
                                                .range(16.0..=16384.0)
                                                .speed(4.0),
                                        )
                                        .changed()
                                    {
                                        cfg.image.max_height = v.round() as u32;
                                        *ch = true;
                                    }
                                },
                            );
                        });
                    }
                    ImageResizeMode::None => {}
                }
                ui.add_space(6.0);
                changed |= toggle_row(
                    ui,
                    &mut cfg.image.zopfli,
                    tr(
                        lang,
                        "Zopfli (PNG extra, mais lento)",
                        "Zopfli (extra PNG, slower)",
                    ),
                    p,
                );
                changed |= toggle_row(
                    ui,
                    &mut cfg.image.progressive_jpeg,
                    tr(lang, "JPEG progressivo", "Progressive JPEG"),
                    p,
                );
                changed |= toggle_row(
                    ui,
                    &mut cfg.image.grayscale,
                    tr(lang, "Escala de cinza", "Grayscale"),
                    p,
                );
                changed |= toggle_row(
                    ui,
                    &mut cfg.image.strip_metadata,
                    tr(lang, "Remover EXIF/metadados", "Strip EXIF/metadata"),
                    p,
                );
            }
        }
        FileCategory::Audio => {
            two_columns(ui, |left, right| {
                render_field(
                    left,
                    tr(lang, "Formato", "Format"),
                    &mut changed,
                    &mut |ui, ch| {
                        *ch |= enum_combo(
                            ui,
                            "a_fmt",
                            &mut cfg.audio.format,
                            &[
                                (AudioOutputFormat::Same, tr(lang, "Mesmo", "Same")),
                                (AudioOutputFormat::Opus, "Opus"),
                                (AudioOutputFormat::Mp3, "MP3"),
                                (AudioOutputFormat::Aac, "AAC (M4A)"),
                                (AudioOutputFormat::Flac, "FLAC (lossless)"),
                                (AudioOutputFormat::Ogg, "OGG Vorbis"),
                                (AudioOutputFormat::Wav, "WAV"),
                            ],
                            compact,
                        );
                    },
                );
                render_field(right, "Bitrate (kbps)", &mut changed, &mut |ui, ch| {
                    let mut val = cfg.audio.bitrate_kbps as f64;
                    if ui
                        .add(
                            egui::DragValue::new(&mut val)
                                .range(16.0..=512.0)
                                .speed(8.0),
                        )
                        .changed()
                    {
                        cfg.audio.bitrate_kbps = val.round() as u32;
                        *ch = true;
                    }
                });
            });
            ui.add_space(12.0);
            two_columns(ui, |left, right| {
                render_field(
                    left,
                    tr(lang, "Canais", "Channels"),
                    &mut changed,
                    &mut |ui, ch| {
                        *ch |= enum_combo(
                            ui,
                            "a_ch",
                            &mut cfg.audio.channels,
                            &[
                                (AudioChannels::Original, "Original"),
                                (AudioChannels::Mono, "Mono"),
                                (AudioChannels::Stereo, "Stereo"),
                            ],
                            compact,
                        );
                    },
                );
                render_field(right, "Sample rate", &mut changed, &mut |ui, ch| {
                    *ch |= enum_combo(
                        ui,
                        "a_sr",
                        &mut cfg.audio.sample_rate,
                        &[
                            (AudioSampleRate::Original, "Original"),
                            (AudioSampleRate::Hz48000, "48 kHz"),
                            (AudioSampleRate::Hz44100, "44.1 kHz"),
                            (AudioSampleRate::Hz24000, "24 kHz"),
                        ],
                        compact,
                    );
                });
            });
            ui.add_space(6.0);
            changed |= toggle_row(
                ui,
                &mut cfg.audio.strip_metadata,
                tr(lang, "Remover metadados", "Strip metadata"),
                p,
            );
        }
        FileCategory::Pdf => {
            render_field(
                ui,
                tr(lang, "Modo PDF", "PDF mode"),
                &mut changed,
                &mut |ui, ch| {
                    *ch |= enum_combo(
                        ui,
                        "p_mode",
                        &mut cfg.pdf.mode,
                        &[
                            (
                                PdfMode::Lossless,
                                tr(lang, "Sem perda (streams)", "Lossless (streams)"),
                            ),
                            (
                                PdfMode::Balanced,
                                tr(lang, "Equilibrado (72%)", "Balanced (72%)"),
                            ),
                            (PdfMode::High, tr(lang, "Alta (52%)", "High (52%)")),
                            (
                                PdfMode::Extreme,
                                tr(lang, "Agressivo (30% P&B)", "Extreme (30% gray)"),
                            ),
                            (PdfMode::Custom, tr(lang, "Manual", "Custom")),
                        ],
                        compact,
                    );
                },
            );
            if cfg.pdf.mode != PdfMode::Lossless {
                ui.add_space(12.0);
                ui.label(
                    RichText::new(format!(
                        "{}: {}%",
                        tr(lang, "Qualidade das imagens", "Image quality"),
                        cfg.pdf.image_quality
                    ))
                    .size(TEXT_SM)
                    .color(p.muted),
                );
                let mut val = cfg.pdf.image_quality as f64;
                if old_slider(ui, &mut val, 15.0, 95.0, 1.0, p) {
                    cfg.pdf.image_quality = val.round().clamp(15.0, 95.0) as u8;
                    cfg.pdf.mode = PdfMode::Custom;
                    changed = true;
                }
                ui.add_space(8.0);
                render_field(
                    ui,
                    tr(lang, "Dimensão máx. imagem (px)", "Max image dim (px)"),
                    &mut changed,
                    &mut |ui, ch| {
                        let mut v = cfg.pdf.max_image_dimension as f64;
                        if ui
                            .add(
                                egui::DragValue::new(&mut v)
                                    .range(400.0..=3600.0)
                                    .speed(50.0),
                            )
                            .changed()
                        {
                            cfg.pdf.max_image_dimension = v.round() as u32;
                            cfg.pdf.mode = PdfMode::Custom;
                            *ch = true;
                        }
                    },
                );
            }
            ui.add_space(6.0);
            changed |= toggle_row(
                ui,
                &mut cfg.pdf.grayscale,
                tr(lang, "Converter imagens para P&B", "Grayscale images"),
                p,
            );
            changed |= toggle_row(
                ui,
                &mut cfg.pdf.strip_metadata,
                tr(lang, "Remover metadados do PDF", "Strip PDF metadata"),
                p,
            );
        }
        FileCategory::Document => {
            changed |= toggle_row(
                ui,
                &mut cfg.document.recompress_office_media,
                tr(
                    lang,
                    "Recomprimir imagens internas (DOCX/PPTX/XLSX/EPUB)",
                    "Recompress embedded media",
                ),
                p,
            );
            changed |= toggle_row(
                ui,
                &mut cfg.document.minify_svg_json,
                tr(lang, "Minificar SVG e JSON", "Minify SVG and JSON"),
                p,
            );
            ui.add_space(12.0);
            ui.label(
                RichText::new(format!(
                    "{}: {}%",
                    tr(lang, "Qualidade das imagens", "Image quality"),
                    cfg.document.image_quality
                ))
                .size(TEXT_SM)
                .color(p.muted),
            );
            let mut val = cfg.document.image_quality as f64;
            if old_slider(ui, &mut val, 20.0, 95.0, 1.0, p) {
                cfg.document.image_quality = val.round().clamp(20.0, 95.0) as u8;
                changed = true;
            }
        }
        FileCategory::Archive => {
            two_columns(ui, |left, right| {
                render_field(
                    left,
                    tr(lang, "Algoritmo", "Format"),
                    &mut changed,
                    &mut |ui, ch| {
                        *ch |= enum_combo(
                            ui,
                            "ar_fmt",
                            &mut cfg.archive.format,
                            &[
                                (ArchiveFormat::Zst, "Zstandard (.zst)"),
                                (ArchiveFormat::Sevenz, "7-Zip LZMA2 (.7z)"),
                                (ArchiveFormat::Zip, "ZIP (.zip)"),
                                (ArchiveFormat::Xz, "XZ / LZMA (.xz)"),
                                (ArchiveFormat::Br, "Brotli (.br)"),
                                (ArchiveFormat::Gz, "Gzip (.gz)"),
                                (ArchiveFormat::Bz2, "BZip2 (.bz2)"),
                                (ArchiveFormat::TarZst, "TAR + Zstd (.tar.zst)"),
                                (ArchiveFormat::TarXz, "TAR + XZ (.tar.xz)"),
                                (ArchiveFormat::TarGz, "TAR + Gzip (.tar.gz)"),
                            ],
                            compact,
                        );
                    },
                );
                let max_level = match cfg.archive.format {
                    ArchiveFormat::Zst | ArchiveFormat::TarZst => 22.0,
                    ArchiveFormat::Br => 11.0,
                    _ => 9.0,
                };
                render_field(
                    right,
                    &format!("{} {}", tr(lang, "Nível", "Level"), cfg.archive.level),
                    &mut changed,
                    &mut |ui, ch| {
                        let mut val = cfg.archive.level as f64;
                        if old_slider(ui, &mut val, 1.0, max_level, 1.0, p) {
                            cfg.archive.level = val.round().clamp(1.0, max_level) as u8;
                            *ch = true;
                        }
                    },
                );
            });
            if cfg.archive.format == ArchiveFormat::Zip {
                ui.add_space(12.0);
                render_field(
                    ui,
                    tr(lang, "Método ZIP", "ZIP method"),
                    &mut changed,
                    &mut |ui, ch| {
                        *ch |= enum_combo(
                            ui,
                            "ar_zm",
                            &mut cfg.archive.zip_method,
                            &[
                                (ZipMethod::Zstd, "Zstd"),
                                (ZipMethod::Deflate, "Deflate"),
                                (ZipMethod::Bzip2, "BZip2"),
                                (ZipMethod::Store, "Store"),
                            ],
                            compact,
                        );
                    },
                );
            }
            ui.add_space(6.0);
            changed |= toggle_row(
                ui,
                &mut cfg.force_archive_all,
                tr(
                    lang,
                    "Empacotar tudo (.zst/.7z/.zip)",
                    "Pack all into archive (.zst/.7z/.zip)",
                ),
                p,
            );
            changed |= toggle_row(
                ui,
                &mut cfg.archive.extract_mode,
                tr(
                    lang,
                    "Extrair arquivos (descompactar)",
                    "Extract archives (decompress)",
                ),
                p,
            );
            if cfg.force_archive_all {
                ui.add_space(12.0);
                render_field(
                    ui,
                    tr(lang, "Saída", "Output"),
                    &mut changed,
                    &mut |ui, ch| {
                        *ch |= enum_combo(
                            ui,
                            "ar_bm",
                            &mut cfg.archive.bundle_mode,
                            &[
                                (
                                    ArchiveBundleMode::Individual,
                                    tr(lang, "Um por arquivo", "One per file"),
                                ),
                                (
                                    ArchiveBundleMode::SingleArchive,
                                    tr(lang, "Pacote único", "Single bundle"),
                                ),
                            ],
                            compact,
                        );
                    },
                );
                if cfg.archive.bundle_mode == ArchiveBundleMode::SingleArchive {
                    ui.add_space(12.0);
                    render_field(
                        ui,
                        tr(lang, "Nome do pacote", "Bundle name"),
                        &mut changed,
                        &mut |ui, ch| {
                            *ch |= ui
                                .add(
                                    egui::TextEdit::singleline(&mut cfg.archive.bundle_name)
                                        .desired_width(f32::INFINITY),
                                )
                                .changed();
                        },
                    );
                }
            }
        }
        FileCategory::Other => {}
    }

    ui.add_space(4.0);
    ui.separator();
    ui.add_space(8.0);
    ui.spacing_mut().interact_size.y = 18.0;
    ui.spacing_mut().item_spacing.y = 2.0;
    ui.label(
        RichText::new(tr(lang, "Resumo atual", "Active config"))
            .size(TEXT_SM)
            .family(semibold())
            .color(p.subtle),
    );
    ui.add_space(4.0);
    match *active_category {
        FileCategory::Video => {
            let out = format!(
                "{} / {}",
                match cfg.video.container {
                    VideoContainer::Same => "same",
                    VideoContainer::Mp4 => "mp4",
                    VideoContainer::Mkv => "mkv",
                    VideoContainer::Webm => "webm",
                    VideoContainer::Mov => "mov",
                    VideoContainer::Avi => "avi",
                    VideoContainer::Gif => "gif",
                }
                .to_uppercase(),
                match cfg.video.codec {
                    VideoCodec::Auto => "auto",
                    VideoCodec::H264 => "h264",
                    VideoCodec::H265 => "h265",
                    VideoCodec::Av1 => "av1",
                    VideoCodec::Vp9 => "vp9",
                    VideoCodec::Copy => "copy",
                    VideoCodec::Gif => "gif",
                }
            );
            summary_row(ui, p, tr(lang, "Saída", "Output"), out, None);
            let rate = match cfg.video.rate_mode {
                VideoRateMode::Crf => format!("CRF {}", cfg.video.crf),
                VideoRateMode::TargetSizeMb => format!("{} MB", cfg.video.target_size_mb),
                VideoRateMode::BitrateKbps => format!("{} kbps", cfg.video.bitrate_kbps),
                VideoRateMode::Lossless => "lossless".to_string(),
            };
            summary_row(ui, p, tr(lang, "Taxa", "Rate"), rate, None);
            let audio = match cfg.video.audio_codec {
                VideoAudioCodec::None => "muted".to_string(),
                VideoAudioCodec::Copy => "copy".to_string(),
                _ => format!(
                    "{} {}k",
                    match cfg.video.audio_codec {
                        VideoAudioCodec::Aac => "aac",
                        VideoAudioCodec::Opus => "opus",
                        VideoAudioCodec::Mp3 => "mp3",
                        VideoAudioCodec::Flac => "flac",
                        _ => "",
                    },
                    cfg.video.audio_bitrate_kbps
                ),
            };
            summary_row(ui, p, tr(lang, "Áudio", "Audio"), audio, None);
        }
        FileCategory::Image => {
            summary_row(
                ui,
                p,
                tr(lang, "Saída", "Output"),
                format!("{:?}", cfg.image.format).to_uppercase(),
                None,
            );
            summary_row(
                ui,
                p,
                tr(lang, "Qualidade", "Quality"),
                if cfg.image.lossless {
                    "lossless".to_string()
                } else {
                    format!("{}%", cfg.image.quality)
                },
                None,
            );
        }
        FileCategory::Audio => {
            summary_row(
                ui,
                p,
                tr(lang, "Saída", "Output"),
                format!("{:?} {}k", cfg.audio.format, cfg.audio.bitrate_kbps).to_lowercase(),
                None,
            );
        }
        FileCategory::Pdf => {
            summary_row(
                ui,
                p,
                tr(lang, "Modo", "Mode"),
                format!("{:?} ({}%)", cfg.pdf.mode, cfg.pdf.image_quality).to_lowercase(),
                None,
            );
        }
        FileCategory::Document => {
            summary_row(
                ui,
                p,
                tr(lang, "Imagens", "Images"),
                if cfg.document.recompress_office_media {
                    format!("{}%", cfg.document.image_quality)
                } else {
                    "off".to_string()
                },
                None,
            );
        }
        FileCategory::Archive => {
            summary_row(
                ui,
                p,
                tr(lang, "Formato", "Format"),
                format!("{:?} (L{})", cfg.archive.format, cfg.archive.level).to_lowercase(),
                None,
            );
        }
        FileCategory::Other => {}
    }
    summary_row(
        ui,
        p,
        tr(lang, "Limite", "Size cap"),
        if cfg.size_limit_enabled {
            format!("≤ {} MB", format_mb_value(cfg.max_size_mb))
        } else {
            tr(lang, "Sem limite", "No limit").to_string()
        },
        Some(if cfg.size_limit_enabled {
            p.accent
        } else {
            p.muted
        }),
    );
    summary_row(
        ui,
        p,
        tr(lang, "Sufixo de saída", "Output suffix"),
        if cfg.overwrite {
            tr(lang, "sobrescrever", "overwrite").to_string()
        } else {
            cfg.output_suffix.clone()
        },
        None,
    );
    summary_row(
        ui,
        p,
        tr(lang, "Proteção", "Guard"),
        if cfg.keep_smaller_only {
            tr(lang, "mantém menor", "keep smaller").to_string()
        } else {
            tr(lang, "sempre salvar", "always save").to_string()
        },
        None,
    );

    if cfg != &before {
        changed = true;
    }
    if changed && cfg.preset != CompressionPreset::Custom {
        cfg.preset = CompressionPreset::Custom;
    }
    changed
}
