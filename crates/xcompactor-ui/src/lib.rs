mod app;
mod config_panel;
mod i18n;
mod icons;
#[cfg(target_os = "android")]
mod platform_android;
mod theme;

pub use app::XCompactorApp;

use eframe::egui;
use std::sync::Arc;

fn app_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(include_bytes!("../../../assets/icon.png"))
        .ok()?
        .to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn base_options() -> eframe::NativeOptions {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1240.0, 820.0])
        .with_min_inner_size([360.0, 640.0])
        .with_title("XCompactor");
    if let Some(icon) = app_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }
    eframe::NativeOptions {
        viewport,
        ..Default::default()
    }
}

pub fn run_desktop() -> eframe::Result<()> {
    eframe::run_native(
        "XCompactor",
        base_options(),
        Box::new(|cc| Ok(Box::new(XCompactorApp::new(cc)))),
    )
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    platform_android::set_app(app.clone());
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..base_options()
    };
    let _ = eframe::run_native(
        "XCompactor",
        options,
        Box::new(|cc| Ok(Box::new(XCompactorApp::new(cc)))),
    );
}
