#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod firewall;
mod registry;

use firewall::ComGuard;

fn main() {
    let _com = ComGuard::init().expect("Failed to initialize COM");

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([400.0, 280.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(app::create_window_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Steam Firewall Toggle",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(eframe::egui::Visuals::dark());
            Ok(Box::new(app::App::new()))
        }),
    )
    .expect("Failed to run eframe");
}
