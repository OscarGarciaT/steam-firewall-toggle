use std::path::PathBuf;

use eframe::egui;

use crate::firewall::{self, BlockStatus};
use crate::registry;

struct StatusInfo {
    color: egui::Color32,
    label: &'static str,
    description: &'static str,
    button_text: &'static str,
}

fn status_info(status: BlockStatus) -> StatusInfo {
    match status {
        BlockStatus::NoRules => StatusInfo {
            color: egui::Color32::GRAY,
            label: "NO RULES",
            description: "No firewall rules exist yet. Click below to create them.",
            button_text: "Create Rules",
        },
        BlockStatus::Unblocked => StatusInfo {
            color: egui::Color32::from_rgb(50, 200, 50),
            label: "UNBLOCKED",
            description: "Firewall rules exist but are inactive. Steam can connect.",
            button_text: "Block Steam",
        },
        BlockStatus::Blocked => StatusInfo {
            color: egui::Color32::from_rgb(220, 50, 50),
            label: "BLOCKED",
            description: "Firewall rules are active. Steam is blocked from connecting.",
            button_text: "Unblock Steam",
        },
        BlockStatus::Inconsistent => StatusInfo {
            color: egui::Color32::from_rgb(220, 180, 50),
            label: "INCONSISTENT",
            description: "Rules are in an unexpected state. Click below to recreate them.",
            button_text: "Recreate Rules",
        },
    }
}

pub struct App {
    steam_exe: Option<PathBuf>,
    status: BlockStatus,
    error: Option<String>,
}

impl App {
    pub fn new() -> Self {
        let steam_exe = registry::detect_steam_path();
        let mut app = Self {
            steam_exe,
            status: BlockStatus::NoRules,
            error: None,
        };
        app.refresh_status();
        app
    }

    fn refresh_status(&mut self) {
        let Some(ref exe) = self.steam_exe else {
            self.status = BlockStatus::NoRules;
            return;
        };
        match firewall::get_block_status(exe) {
            Ok(s) => {
                self.status = s;
                self.error = None;
            }
            Err(e) => self.error = Some(format!("Failed to query firewall: {e}")),
        }
    }

    fn browse_for_steam(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Select steam.exe")
            .add_filter("Executable", &["exe"])
            .pick_file()
        else {
            return;
        };

        if path.file_name().and_then(|f| f.to_str()) == Some("steam.exe") {
            self.steam_exe = Some(path);
            self.error = None;
            self.refresh_status();
        } else {
            self.error = Some("Selected file must be steam.exe".into());
        }
    }

    fn perform_action(&mut self) {
        let Some(ref exe) = self.steam_exe else {
            self.error = Some("No steam.exe selected".into());
            return;
        };

        let result = match self.status {
            BlockStatus::NoRules | BlockStatus::Inconsistent => {
                firewall::create_block_rules(exe)
            }
            BlockStatus::Blocked => firewall::set_rules_enabled(false),
            BlockStatus::Unblocked => firewall::set_rules_enabled(true),
        };

        match result {
            Ok(()) => {
                self.error = None;
                self.refresh_status();
            }
            Err(e) => self.error = Some(format!("Firewall error: {e}")),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                ui.heading("Steam Firewall Toggle");
                ui.add_space(12.0);
            });

            self.render_path_section(ui);
            ui.add_space(16.0);
            self.render_status_section(ui);
            self.render_error(ui);
            self.render_credits(ui);
        });
    }
}

impl App {
    fn render_path_section(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Steam:");
            let path_text = self
                .steam_exe
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| "Not found — use Browse to select".into());
            ui.monospace(&path_text);
        });

        ui.horizontal(|ui| {
            if ui.button("Browse...").clicked() {
                self.browse_for_steam();
            }
            if ui.button("Refresh").clicked() {
                self.refresh_status();
            }
        });
    }

    fn render_status_section(&mut self, ui: &mut egui::Ui) {
        let info = status_info(self.status);

        ui.vertical_centered(|ui| {
            // Status indicator
            ui.horizontal(|ui| {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                ui.painter().circle_filled(rect.center(), 7.0, info.color);
                ui.colored_label(
                    info.color,
                    egui::RichText::new(info.label).size(18.0).strong(),
                );
            });

            ui.add_space(4.0);
            ui.label(info.description);
            ui.add_space(12.0);

            // Action button
            let enabled = self.steam_exe.is_some();
            let button = egui::Button::new(egui::RichText::new(info.button_text).size(16.0))
                .min_size(egui::vec2(200.0, 40.0));

            if ui.add_enabled(enabled, button).clicked() {
                self.perform_action();
            }
        });
    }

    fn render_error(&self, ui: &mut egui::Ui) {
        if let Some(ref err) = self.error {
            ui.add_space(8.0);
            ui.colored_label(egui::Color32::from_rgb(255, 80, 80), err);
        }
    }

    fn render_credits(&self, ui: &mut egui::Ui) {
        ui.with_layout(egui::Layout::bottom_up(egui::Align::RIGHT), |ui| {
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new("OscarGarciaT")
                    .size(9.0)
                    .color(egui::Color32::from_rgb(100, 100, 100)),
            );
        });
    }
}

/// Generate a simple 32x32 prohibition-sign icon for the window titlebar.
pub fn create_window_icon() -> egui::IconData {
    let size = 32u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    let center = size as f32 / 2.0;
    let radius = 13.0f32;
    let stroke = 2.8f32;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center + 0.5;
            let dy = y as f32 - center + 0.5;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = ((y * size + x) * 4) as usize;

            let on_circle = (dist - radius).abs() < stroke;
            let on_line = dist < radius - 1.0 && (dx + dy).abs() < stroke;

            if on_circle || on_line {
                rgba[idx] = 220;
                rgba[idx + 1] = 50;
                rgba[idx + 2] = 50;
                rgba[idx + 3] = 255;
            }
        }
    }

    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}
