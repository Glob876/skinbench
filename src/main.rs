#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod blur;
mod canvas;
mod color_picker;
mod i18n;
mod icons;
mod m3;
mod settings;
mod skin_model;
mod theme;
mod uv_editor;
mod viewport3d;

use app::SkinBenchApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("SkinBench — Skin Editor")
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([920.0, 600.0]);

    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        depth_buffer: 24,
        ..Default::default()
    };

    eframe::run_native(
        "SkinBench",
        options,
        Box::new(|cc| Ok(Box::new(SkinBenchApp::new(cc)))),
    )
}
