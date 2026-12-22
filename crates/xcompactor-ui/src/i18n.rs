use xcompactor_core::types::{CompressionPreset, FileCategory};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Pt,
    En,
}

impl Lang {
    pub fn toggle(&mut self) {
        *self = match self {
            Lang::Pt => Lang::En,
            Lang::En => Lang::Pt,
        };
    }

    pub fn label(&self) -> &'static str {
        match self {
            Lang::Pt => "PT-BR",
            Lang::En => "EN",
        }
    }
}

pub fn tr(lang: Lang, pt: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Pt => pt,
        Lang::En => en,
    }
}

pub const PRESETS: [CompressionPreset; 6] = [
    CompressionPreset::Lossless,
    CompressionPreset::VisuallyLossless,
    CompressionPreset::Balanced,
    CompressionPreset::HighCompression,
    CompressionPreset::Extreme,
    CompressionPreset::Custom,
];

pub fn preset_info(lang: Lang, preset: CompressionPreset) -> (&'static str, &'static str) {
    match (lang, preset) {
        (Lang::Pt, CompressionPreset::Lossless) => ("Sem perda", "Zero perda"),
        (Lang::En, CompressionPreset::Lossless) => ("Lossless", "Zero loss"),
        (Lang::Pt, CompressionPreset::VisuallyLossless) => ("Visual intacto", "Alta fidelidade"),
        (Lang::En, CompressionPreset::VisuallyLossless) => ("Near-lossless", "High fidelity"),
        (Lang::Pt, CompressionPreset::Balanced) => ("Equilibrado", "Uso geral"),
        (Lang::En, CompressionPreset::Balanced) => ("Balanced", "General use"),
        (Lang::Pt, CompressionPreset::HighCompression) => ("Alta", "Bem menor"),
        (Lang::En, CompressionPreset::HighCompression) => ("High", "Much smaller"),
        (Lang::Pt, CompressionPreset::Extreme) => ("Agressivo", "Redução máxima"),
        (Lang::En, CompressionPreset::Extreme) => ("Aggressive", "Max reduction"),
        (Lang::Pt, CompressionPreset::TargetSize) => ("Tamanho alvo", "Limite em MB"),
        (Lang::En, CompressionPreset::TargetSize) => ("Target size", "MB cap"),
        (Lang::Pt, CompressionPreset::Custom) => ("Manual", "Por parâmetro"),
        (Lang::En, CompressionPreset::Custom) => ("Custom", "Per parameter"),
    }
}

pub const CONFIG_CATEGORIES: [FileCategory; 6] = [
    FileCategory::Video,
    FileCategory::Image,
    FileCategory::Audio,
    FileCategory::Pdf,
    FileCategory::Document,
    FileCategory::Archive,
];

pub fn cat_label(lang: Lang, cat: FileCategory) -> &'static str {
    match (lang, cat) {
        (Lang::Pt, FileCategory::Video) => "Vídeo",
        (Lang::En, FileCategory::Video) => "Video",
        (Lang::Pt, FileCategory::Image) => "Imagem",
        (Lang::En, FileCategory::Image) => "Image",
        (Lang::Pt, FileCategory::Audio) => "Áudio",
        (Lang::En, FileCategory::Audio) => "Audio",
        (Lang::Pt, FileCategory::Pdf) => "PDF",
        (Lang::En, FileCategory::Pdf) => "PDF",
        (Lang::Pt, FileCategory::Document) => "Docs",
        (Lang::En, FileCategory::Document) => "Docs",
        (Lang::Pt, FileCategory::Archive) => "Arquivos",
        (Lang::En, FileCategory::Archive) => "Archives",
        (Lang::Pt, FileCategory::Other) => "Outros",
        (Lang::En, FileCategory::Other) => "Other",
    }
}

pub fn format_bytes(bytes: Option<u64>) -> String {
    match bytes {
        None => "—".to_string(),
        Some(0) => "0 B".to_string(),
        Some(bytes) => {
            let units = ["B", "KB", "MB", "GB", "TB"];
            let abs = bytes as f64;
            let idx = ((abs.ln() / 1024f64.ln()).floor() as usize).min(units.len() - 1);
            let val = abs / 1024f64.powi(idx as i32);
            if val >= 100.0 || idx == 0 {
                format!("{val:.0} {}", units[idx])
            } else {
                format!("{val:.1} {}", units[idx])
            }
        }
    }
}

pub fn format_duration(secs: Option<f64>) -> String {
    match secs {
        Some(s) if s.is_finite() && s > 0.0 => {
            let total = s.round() as u64;
            let h = total / 3600;
            let m = (total % 3600) / 60;
            let sec = total % 60;
            if h > 0 {
                format!("{h}:{m:02}:{sec:02}")
            } else {
                format!("{m}:{sec:02}")
            }
        }
        _ => String::new(),
    }
}
