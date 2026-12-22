use eframe::egui::{self, Color32, RichText, Stroke};
use xcompactor_core::types::*;

use crate::i18n::{cat_label, tr, Lang, CONFIG_CATEGORIES};
use crate::theme::{Palette, TEXT_MD, TEXT_SM, TEXT_XS};

const SIZE_LIMIT_PRESETS: [(f64, &str); 5] = [
    (8.0, "8 MB Discord"),
    (10.0, "10 MB"),
    (16.0, "16 MB WhatsApp"),
    (25.0, "25 MB Email"),
    (50.0, "50 MB"),
];

fn field_label(ui: &mut egui::Ui, p: Palette, text: &str) {
    ui.label(RichText::new(text).size(TEXT_XS).color(p.muted));
}

fn preset_chip(ui: &mut egui::Ui, label: &str, selected: bool, p: Palette) -> bool {
    let btn = egui::Button::new(RichText::new(label).size(TEXT_SM).color(if selected {
        p.accent
    } else {
        p.muted
    }))
    .fill(if selected { p.accent_soft } else { p.surface })
    .stroke(Stroke::new(
        1.0_f32,
        if selected { p.accent_border } else { p.border },
    ))
    .corner_radius(6);
    ui.add(btn).clicked()
}

fn enum_combo<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut T,
    options: &[(T, &'static str)],
) -> bool {
    let before = *value;
    let current = options
        .iter()
        .find(|(v, _)| *v == *value)
        .map(|(_, l)| *l)
        .unwrap_or("");
    egui::ComboBox::from_id_salt(id)
        .selected_text(current)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for (v, l) in options {
                ui.selectable_value(value, *v, *l);
            }
        });
    *value != before
}

fn summary_row(
    ui: &mut egui::Ui,
    p: Palette,
    label: &str,
    value: String,
    value_color: Option<Color32>,
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(TEXT_XS).color(p.subtle));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(value)
                    .size(TEXT_XS)
                    .color(value_color.unwrap_or(p.fg))
                    .monospace(),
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

    ui.label(
        RichText::new(tr(lang, "Ajustes de compressão", "Compression settings"))
            .size(TEXT_MD)
            .strong()
            .color(p.fg),
    );
    ui.add_space(2.0);

    // Global size limit parameter: deliberately rendered before the category tabs so it is
    // available for every format (video, image, audio, PDF, docs, archives).
    let limit_frame = egui::Frame::new()
        .fill(p.raised)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(8)
        .inner_margin(egui::Margin::same(12));
    limit_frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = if compact { 4.0 } else { 6.0 };
        let check = ui.checkbox(
            &mut cfg.size_limit_enabled,
            RichText::new(tr(lang, "Limite máximo de tamanho", "Max file size limit"))
                .size(TEXT_SM)
                .strong()
                .color(p.fg),
        );
        if check.changed() {
            changed = true;
            if cfg.size_limit_enabled {
                *max_size_text = format_mb_value(cfg.max_size_mb);
            }
        }
        ui.label(
            RichText::new(tr(
                lang,
                "Todos os formatos. Reencoda para caber no limite.",
                "Every format. Re-encodes to fit the limit.",
            ))
            .size(TEXT_XS)
            .color(p.muted),
        );

        if cfg.size_limit_enabled {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let resp = ui.add(
                    egui::TextEdit::singleline(max_size_text)
                        .desired_width(if compact { 120.0 } else { 96.0 })
                        .font(egui::TextStyle::Monospace),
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
                ui.label(RichText::new("MB").size(TEXT_XS).color(p.subtle));
            });
            ui.add_space(2.0);
            let compact_labels = ["8 Discord", "10 MB", "16 WhatsApp", "25 Email", "50 MB"];
            ui.horizontal_wrapped(|ui| {
                for (idx, (mb, label)) in SIZE_LIMIT_PRESETS.iter().enumerate() {
                    let visible_label = if compact { compact_labels[idx] } else { *label };
                    let selected = (cfg.max_size_mb - *mb).abs() < 0.001;
                    if preset_chip(ui, visible_label, selected, p) {
                        cfg.size_limit_enabled = true;
                        cfg.max_size_mb = *mb;
                        *max_size_text = format_mb_value(*mb);
                        changed = true;
                    }
                }
            });
        }
    });

    ui.add_space(6.0);

    // Category tabs
    for row in CONFIG_CATEGORIES.chunks(3) {
        ui.horizontal(|ui| {
            let total = ui.available_width();
            let gap = 6.0;
            let w = ((total - gap * 2.0) / 3.0).max(70.0);
            for cat in row {
                let selected = *active_category == *cat;
                let btn = egui::Button::new(
                    RichText::new(cat_label(lang, *cat))
                        .size(TEXT_SM)
                        .color(if selected { p.accent } else { p.muted }),
                )
                .fill(if selected { p.accent_soft } else { p.raised })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected {
                        p.accent_border
                    } else {
                        p.border_subtle
                    },
                ))
                .corner_radius(6);
                if ui
                    .add_sized([w, if compact { 48.0 } else { 36.0 }], btn)
                    .clicked()
                {
                    *active_category = *cat;
                }
            }
        });
    }

    ui.add_space(6.0);

    match *active_category {
        FileCategory::Video => {
            ui.columns(2, |cols| {
                field_label(&mut cols[0], p, tr(lang, "Formato", "Container"));
                changed |= enum_combo(
                    &mut cols[0],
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
                );
                field_label(&mut cols[1], p, "Codec");
                changed |= enum_combo(
                    &mut cols[1],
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
                );
            });
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                field_label(
                    &mut cols[0],
                    p,
                    tr(lang, "Controle de taxa", "Rate control"),
                );
                changed |= enum_combo(
                    &mut cols[0],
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
                );
                field_label(&mut cols[1], p, tr(lang, "Resolução", "Resolution"));
                changed |= enum_combo(
                    &mut cols[1],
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
                );
            });

            if cfg.video.rate_mode == VideoRateMode::Crf && cfg.video.codec != VideoCodec::Copy {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("CRF {}", cfg.video.crf))
                            .size(11.0)
                            .color(p.muted)
                            .monospace(),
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
                changed |= ui
                    .add(egui::Slider::new(&mut cfg.video.crf, 0..=51).show_value(false))
                    .changed();
            }

            if cfg.video.rate_mode == VideoRateMode::BitrateKbps
                || cfg.video.rate_mode == VideoRateMode::TargetSizeMb
            {
                ui.horizontal(|ui| {
                    field_label(ui, p, "Bitrate (kbps)");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut cfg.video.bitrate_kbps)
                                .range(100..=50000)
                                .speed(50),
                        )
                        .changed();
                });
            }

            if cfg.video.resolution == VideoResolution::Custom {
                ui.columns(2, |cols| {
                    field_label(
                        &mut cols[0],
                        p,
                        tr(lang, "Largura máx. (px)", "Max width (px)"),
                    );
                    let mut w = cfg.video.custom_width.unwrap_or(1280);
                    if cols[0]
                        .add(egui::DragValue::new(&mut w).range(16..=16384).speed(4))
                        .changed()
                    {
                        cfg.video.custom_width = Some(w);
                        changed = true;
                    }
                    field_label(
                        &mut cols[1],
                        p,
                        tr(lang, "Altura máx. (px)", "Max height (px)"),
                    );
                    let mut h = cfg.video.custom_height.unwrap_or(720);
                    if cols[1]
                        .add(egui::DragValue::new(&mut h).range(16..=16384).speed(4))
                        .changed()
                    {
                        cfg.video.custom_height = Some(h);
                        changed = true;
                    }
                });
            }

            ui.add_space(4.0);
            egui::CollapsingHeader::new(
                RichText::new(tr(lang, "Controles avançados", "Advanced controls"))
                    .size(12.0)
                    .color(p.muted),
            )
            .id_salt("video_advanced")
            .default_open(false)
            .show(ui, |ui| {
                ui.columns(2, |cols| {
                    field_label(&mut cols[0], p, tr(lang, "Aceleração GPU", "HW accel"));
                    changed |= enum_combo(
                        &mut cols[0],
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
                    );
                    field_label(&mut cols[1], p, tr(lang, "Velocidade", "Speed preset"));
                    changed |= enum_combo(
                        &mut cols[1],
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
                    );
                });
                ui.columns(2, |cols| {
                    field_label(&mut cols[0], p, "FPS");
                    changed |= enum_combo(
                        &mut cols[0],
                        "v_fps",
                        &mut cfg.video.fps,
                        &[
                            (VideoFps::Original, "Original"),
                            (VideoFps::Fps60, "60 fps"),
                            (VideoFps::Fps30, "30 fps"),
                            (VideoFps::Fps24, "24 fps"),
                            (VideoFps::Fps15, "15 fps"),
                        ],
                    );
                    field_label(&mut cols[1], p, "Pixel format");
                    changed |= enum_combo(
                        &mut cols[1],
                        "v_pix",
                        &mut cfg.video.pixel_format,
                        &[
                            (VideoPixelFormat::Original, "Original"),
                            (VideoPixelFormat::Yuv420p, "8-bit (yuv420p)"),
                            (VideoPixelFormat::Yuv420p10le, "10-bit (yuv420p10le)"),
                        ],
                    );
                });
                ui.columns(2, |cols| {
                    field_label(&mut cols[0], p, tr(lang, "Codec de áudio", "Audio codec"));
                    changed |= enum_combo(
                        &mut cols[0],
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
                    );
                    field_label(&mut cols[1], p, "Audio kbps");
                    changed |= cols[1]
                        .add(
                            egui::DragValue::new(&mut cfg.video.audio_bitrate_kbps)
                                .range(24..=512)
                                .speed(8),
                        )
                        .changed();
                });
                changed |= ui
                    .checkbox(
                        &mut cfg.video.two_pass,
                        tr(
                            lang,
                            "Encoding em 2 passagens (2-pass)",
                            "Two-pass encoding",
                        ),
                    )
                    .changed();
                changed |= ui
                    .checkbox(&mut cfg.video.faststart, "Faststart (streaming web MP4)")
                    .changed();
                changed |= ui
                    .checkbox(
                        &mut cfg.video.strip_metadata,
                        tr(lang, "Remover metadados", "Strip metadata"),
                    )
                    .changed();
                let _ = available_hw_accels;
            });
        }
        FileCategory::Image => {
            ui.columns(2, |cols| {
                field_label(
                    &mut cols[0],
                    p,
                    tr(lang, "Formato de saída", "Output format"),
                );
                changed |= enum_combo(
                    &mut cols[0],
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
                );
                cols[1].add_space(16.0);
                changed |= cols[1]
                    .checkbox(&mut cfg.image.lossless, "Lossless")
                    .changed();
            });
            if !cfg.image.lossless {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{}: {}%",
                            tr(lang, "Qualidade", "Quality"),
                            cfg.image.quality
                        ))
                        .size(11.0)
                        .color(p.muted),
                    );
                });
                changed |= ui
                    .add(egui::Slider::new(&mut cfg.image.quality, 5..=100).show_value(false))
                    .changed();
            }
            egui::CollapsingHeader::new(
                RichText::new(tr(lang, "Controles avançados", "Advanced controls"))
                    .size(12.0)
                    .color(p.muted),
            )
            .id_salt("image_advanced")
            .default_open(false)
            .show(ui, |ui| {
                ui.columns(2, |cols| {
                    field_label(&mut cols[0], p, "Oxipng (0-6)");
                    changed |= cols[0]
                        .add(egui::DragValue::new(&mut cfg.image.oxipng_level).range(0..=6))
                        .changed();
                    field_label(&mut cols[1], p, "AVIF speed (1-10)");
                    changed |= cols[1]
                        .add(egui::DragValue::new(&mut cfg.image.avif_speed).range(1..=10))
                        .changed();
                });
                field_label(ui, p, tr(lang, "Redimensionar", "Resize"));
                changed |= enum_combo(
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
                );
                match cfg.image.resize_mode {
                    ImageResizeMode::Percentage => {
                        ui.label(
                            RichText::new(format!("{}%", cfg.image.scale_percent))
                                .size(11.0)
                                .color(p.muted),
                        );
                        changed |= ui
                            .add(
                                egui::Slider::new(&mut cfg.image.scale_percent, 10..=100)
                                    .show_value(false),
                            )
                            .changed();
                    }
                    ImageResizeMode::MaxDimensions => {
                        ui.columns(2, |cols| {
                            field_label(
                                &mut cols[0],
                                p,
                                tr(lang, "Largura máx. (px)", "Max width (px)"),
                            );
                            changed |= cols[0]
                                .add(
                                    egui::DragValue::new(&mut cfg.image.max_width)
                                        .range(16..=16384)
                                        .speed(4),
                                )
                                .changed();
                            field_label(
                                &mut cols[1],
                                p,
                                tr(lang, "Altura máx. (px)", "Max height (px)"),
                            );
                            changed |= cols[1]
                                .add(
                                    egui::DragValue::new(&mut cfg.image.max_height)
                                        .range(16..=16384)
                                        .speed(4),
                                )
                                .changed();
                        });
                    }
                    ImageResizeMode::None => {}
                }
                changed |= ui
                    .checkbox(
                        &mut cfg.image.zopfli,
                        tr(
                            lang,
                            "Zopfli (PNG extra, mais lento)",
                            "Zopfli (extra PNG, slower)",
                        ),
                    )
                    .changed();
                changed |= ui
                    .checkbox(
                        &mut cfg.image.progressive_jpeg,
                        tr(lang, "JPEG progressivo", "Progressive JPEG"),
                    )
                    .changed();
                changed |= ui
                    .checkbox(
                        &mut cfg.image.grayscale,
                        tr(lang, "Escala de cinza", "Grayscale"),
                    )
                    .changed();
                changed |= ui
                    .checkbox(
                        &mut cfg.image.strip_metadata,
                        tr(lang, "Remover EXIF/metadados", "Strip EXIF/metadata"),
                    )
                    .changed();
            });
        }
        FileCategory::Audio => {
            ui.columns(2, |cols| {
                field_label(&mut cols[0], p, tr(lang, "Formato", "Format"));
                changed |= enum_combo(
                    &mut cols[0],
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
                );
                field_label(&mut cols[1], p, "Bitrate (kbps)");
                changed |= cols[1]
                    .add(
                        egui::DragValue::new(&mut cfg.audio.bitrate_kbps)
                            .range(16..=512)
                            .speed(8),
                    )
                    .changed();
            });
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                field_label(&mut cols[0], p, tr(lang, "Canais", "Channels"));
                changed |= enum_combo(
                    &mut cols[0],
                    "a_ch",
                    &mut cfg.audio.channels,
                    &[
                        (AudioChannels::Original, "Original"),
                        (AudioChannels::Mono, "Mono"),
                        (AudioChannels::Stereo, "Stereo"),
                    ],
                );
                field_label(&mut cols[1], p, "Sample rate");
                changed |= enum_combo(
                    &mut cols[1],
                    "a_sr",
                    &mut cfg.audio.sample_rate,
                    &[
                        (AudioSampleRate::Original, "Original"),
                        (AudioSampleRate::Hz48000, "48 kHz"),
                        (AudioSampleRate::Hz44100, "44.1 kHz"),
                        (AudioSampleRate::Hz24000, "24 kHz"),
                    ],
                );
            });
            changed |= ui
                .checkbox(
                    &mut cfg.audio.strip_metadata,
                    tr(lang, "Remover metadados", "Strip metadata"),
                )
                .changed();
        }
        FileCategory::Pdf => {
            field_label(ui, p, tr(lang, "Modo PDF", "PDF mode"));
            changed |= enum_combo(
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
            );
            if cfg.pdf.mode != PdfMode::Lossless {
                ui.label(
                    RichText::new(format!(
                        "{}: {}%",
                        tr(lang, "Qualidade das imagens", "Image quality"),
                        cfg.pdf.image_quality
                    ))
                    .size(11.0)
                    .color(p.muted),
                );
                if ui
                    .add(egui::Slider::new(&mut cfg.pdf.image_quality, 15..=95).show_value(false))
                    .changed()
                {
                    cfg.pdf.mode = PdfMode::Custom;
                    changed = true;
                }
                field_label(
                    ui,
                    p,
                    tr(lang, "Dimensão máx. imagem (px)", "Max image dim (px)"),
                );
                if ui
                    .add(
                        egui::DragValue::new(&mut cfg.pdf.max_image_dimension)
                            .range(400..=3600)
                            .speed(50),
                    )
                    .changed()
                {
                    cfg.pdf.mode = PdfMode::Custom;
                    changed = true;
                }
            }
            changed |= ui
                .checkbox(
                    &mut cfg.pdf.grayscale,
                    tr(lang, "Converter imagens para P&B", "Grayscale images"),
                )
                .changed();
            changed |= ui
                .checkbox(
                    &mut cfg.pdf.strip_metadata,
                    tr(lang, "Remover metadados do PDF", "Strip PDF metadata"),
                )
                .changed();
        }
        FileCategory::Document => {
            changed |= ui
                .checkbox(
                    &mut cfg.document.recompress_office_media,
                    tr(
                        lang,
                        "Recomprimir imagens internas (DOCX/PPTX/XLSX/EPUB)",
                        "Recompress embedded media",
                    ),
                )
                .changed();
            changed |= ui
                .checkbox(
                    &mut cfg.document.minify_svg_json,
                    tr(lang, "Minificar SVG e JSON", "Minify SVG and JSON"),
                )
                .changed();
            ui.label(
                RichText::new(format!(
                    "{}: {}%",
                    tr(lang, "Qualidade das imagens", "Image quality"),
                    cfg.document.image_quality
                ))
                .size(11.0)
                .color(p.muted),
            );
            changed |= ui
                .add(egui::Slider::new(&mut cfg.document.image_quality, 20..=95).show_value(false))
                .changed();
        }
        FileCategory::Archive => {
            ui.columns(2, |cols| {
                field_label(&mut cols[0], p, tr(lang, "Algoritmo", "Format"));
                changed |= enum_combo(
                    &mut cols[0],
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
                );
                let max_level = match cfg.archive.format {
                    ArchiveFormat::Zst | ArchiveFormat::TarZst => 22,
                    ArchiveFormat::Br => 11,
                    _ => 9,
                };
                field_label(
                    &mut cols[1],
                    p,
                    &format!("{} {}", tr(lang, "Nível", "Level"), cfg.archive.level),
                );
                changed |= cols[1]
                    .add(egui::Slider::new(&mut cfg.archive.level, 1..=max_level).show_value(false))
                    .changed();
            });
            if cfg.archive.format == ArchiveFormat::Zip {
                field_label(ui, p, tr(lang, "Método ZIP", "ZIP method"));
                changed |= enum_combo(
                    ui,
                    "ar_zm",
                    &mut cfg.archive.zip_method,
                    &[
                        (ZipMethod::Zstd, "Zstd"),
                        (ZipMethod::Deflate, "Deflate"),
                        (ZipMethod::Bzip2, "BZip2"),
                        (ZipMethod::Store, "Store"),
                    ],
                );
            }
            changed |= ui
                .checkbox(
                    &mut cfg.force_archive_all,
                    tr(
                        lang,
                        "Empacotar tudo (.zst/.7z/.zip)",
                        "Pack all into archive (.zst/.7z/.zip)",
                    ),
                )
                .changed();
            changed |= ui
                .checkbox(
                    &mut cfg.archive.extract_mode,
                    tr(
                        lang,
                        "Extrair arquivos (descompactar)",
                        "Extract archives (decompress)",
                    ),
                )
                .changed();
            if cfg.force_archive_all {
                field_label(ui, p, tr(lang, "Saída", "Output"));
                changed |= enum_combo(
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
                );
                if cfg.archive.bundle_mode == ArchiveBundleMode::SingleArchive {
                    field_label(ui, p, tr(lang, "Nome do pacote", "Bundle name"));
                    changed |= ui
                        .add(
                            egui::TextEdit::singleline(&mut cfg.archive.bundle_name)
                                .desired_width(f32::INFINITY),
                        )
                        .changed();
                }
            }
        }
        FileCategory::Other => {}
    }

    ui.add_space(8.0);
    ui.separator();
    ui.label(
        RichText::new(tr(lang, "Resumo atual", "Active config"))
            .size(11.0)
            .strong()
            .color(p.subtle),
    );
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
