#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! AppCraft Native Studio GUI.
//!
//! Visual application factory studio with template picker, domain blueprints,
//! stigmergic worker monitors, and 1-click single-binary compilation.
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::unimplemented)]
#![deny(clippy::todo)]

use appcraft_core::{dispatch, Command, APP_VERSION};
use databasecraft_store::DatabaseStore;
use eframe::egui::{self, Color32, Vec2};
use serde_json::Value;
use std::sync::Arc;
use tokio::runtime::Runtime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Studio,
    Blueprints,
    StigmergyLedger,
    Compiler,
}

pub struct AppCraftGui {
    pub store: Arc<DatabaseStore>,
    pub runtime: Arc<Runtime>,
    pub active_tab: ActiveTab,
    pub app_name: String,
    pub selected_template: String,
    pub selected_blueprint: String,
    pub seed_sample_data: bool,
    pub init_result: Option<Value>,
    pub stigmergy_summary: Option<Value>,
    pub compilation_result: Option<Value>,
    pub last_emit_dir: Option<String>,
    pub status_message: String,
    pub locale: appcraft_core::i18n::AppLocale,
    pub is_dark_theme: bool,
    pub show_about_dialog: bool,
}

impl AppCraftGui {
    pub fn new(store: Arc<DatabaseStore>, runtime: Arc<Runtime>) -> Self {
        let mut app = Self {
            store,
            runtime,
            active_tab: ActiveTab::Studio,
            app_name: "MyLocalApp".to_string(),
            selected_template: "desktop_egui".to_string(),
            selected_blueprint: "surgery".to_string(),
            seed_sample_data: true,
            init_result: None,
            stigmergy_summary: None,
            compilation_result: None,
            last_emit_dir: None,
            status_message: format!("AppCraft v{APP_VERSION} ready"),
            locale: appcraft_core::i18n::AppLocale::default(),
            is_dark_theme: true,
            show_about_dialog: false,
        };
        app.refresh_stigmergy();
        app
    }

    pub fn refresh_stigmergy(&mut self) {
        let res = self
            .runtime
            .block_on(dispatch(Command::StigmergySummary, &self.store));
        self.stigmergy_summary = Some(res);
    }

    pub fn init_application(&mut self) {
        let name = self.app_name.clone();
        let tmpl = self.selected_template.clone();
        let bp = self.selected_blueprint.clone();
        let seed = self.seed_sample_data;
        let out_dir = output_dir(&appcraft_templates::slugify(&name));

        let res = self.runtime.block_on(dispatch(
            Command::InitApp {
                name: name.clone(),
                template_id: tmpl,
                blueprint_id: Some(bp.clone()),
                seed_data: Some(seed),
                out_dir: Some(out_dir.clone()),
            },
            &self.store,
        ));

        self.init_result = Some(res.clone());
        self.refresh_stigmergy();
        if succeeded(&res) {
            self.status_message = format!("'{name}' created from '{bp}' in {out_dir}");
            self.last_emit_dir = Some(out_dir);
        } else {
            self.status_message = format!("'{name}' was not created: {}", error_of(&res));
            self.last_emit_dir = None;
        }
    }

    pub fn compile_application(&mut self) {
        let name = self.app_name.clone();
        let out = self.last_emit_dir.clone();
        let res = self.runtime.block_on(dispatch(
            Command::CompileArtifact {
                app_name: name.clone(),
                target_platform: "windows-x86_64".to_string(),
                out_dir: out,
            },
            &self.store,
        ));
        let ok = res
            .get("success")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let secs = res
            .get("elapsed_secs")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        self.compilation_result = Some(res);
        self.status_message = if ok {
            format!("Built '{name}' in {secs}s - run it from the emitted dir.")
        } else {
            format!("Build failed for '{name}' - see compilation result, no fake COMPILED.")
        };
    }
}

/// Generated apps go to the user's own folder, never into the program folder.
fn output_dir(slug: &str) -> String {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    home.join("AppCraft").join(slug).display().to_string()
}

fn succeeded(result: &Value) -> bool {
    result["success"].as_bool() == Some(true)
}

fn error_of(result: &Value) -> &str {
    result["error"].as_str().unwrap_or("see the result below")
}

/// A green line only for what worked.
fn outcome(ui: &mut egui::Ui, result: &Value, done: &str, failed: &str) {
    let (color, text) = if succeeded(result) {
        (Color32::from_rgb(16, 185, 129), done)
    } else {
        (Color32::from_rgb(239, 68, 68), failed)
    };
    ui.colored_label(color, text);
}

fn harsh_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();
    let ink = egui::Color32::from_rgb(242, 246, 252);
    visuals.override_text_color = Some(ink);
    visuals.weak_text_color = Some(egui::Color32::from_rgb(203, 213, 225));
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, ink);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, ink);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);
    visuals
}

fn crisp_light_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::light();
    let ink = egui::Color32::BLACK;
    visuals.override_text_color = Some(ink);
    visuals.weak_text_color = Some(ink);
    visuals.panel_fill = egui::Color32::WHITE;
    visuals.window_fill = egui::Color32::WHITE;
    visuals.extreme_bg_color = egui::Color32::WHITE;
    visuals.faint_bg_color = egui::Color32::WHITE;
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, ink);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, ink);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, ink);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, ink);
    visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0, ink);
    visuals
}

impl eframe::App for AppCraftGui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.is_dark_theme {
            ui.ctx().set_visuals(harsh_visuals());
        } else {
            ui.ctx().set_visuals(crisp_light_visuals());
        }

        let emerald = Color32::from_rgb(16, 185, 129);

        // 0. Desktop Menu Bar
        egui::Panel::top("desktop_menu_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                let loc = self.locale;
                ui.menu_button(
                    appcraft_core::i18n::t(appcraft_core::i18n::I18nKey::File, loc),
                    |ui| {
                        if ui
                            .button(appcraft_core::i18n::t(
                                appcraft_core::i18n::I18nKey::ScaffoldNewProject,
                                loc,
                            ))
                            .clicked()
                        {
                            self.active_tab = ActiveTab::Studio;
                            ui.close();
                        }
                        if ui
                            .button(appcraft_core::i18n::t(
                                appcraft_core::i18n::I18nKey::CompileStandaloneExe,
                                loc,
                            ))
                            .clicked()
                        {
                            self.active_tab = ActiveTab::Compiler;
                            self.compile_application();
                            ui.close();
                        }
                        ui.separator();
                        if ui
                            .button(appcraft_core::i18n::t(
                                appcraft_core::i18n::I18nKey::Exit,
                                loc,
                            ))
                            .clicked()
                        {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    },
                );

                ui.menu_button(
                    appcraft_core::i18n::t(appcraft_core::i18n::I18nKey::Workspaces, loc),
                    |ui| {
                        if ui
                            .button(appcraft_core::i18n::t(
                                appcraft_core::i18n::I18nKey::StudioConfig,
                                loc,
                            ))
                            .clicked()
                        {
                            self.active_tab = ActiveTab::Studio;
                            ui.close();
                        }
                        if ui
                            .button(appcraft_core::i18n::t(
                                appcraft_core::i18n::I18nKey::DomainBlueprints,
                                loc,
                            ))
                            .clicked()
                        {
                            self.active_tab = ActiveTab::Blueprints;
                            ui.close();
                        }
                        if ui
                            .button(appcraft_core::i18n::t(
                                appcraft_core::i18n::I18nKey::StigmergicLedger,
                                loc,
                            ))
                            .clicked()
                        {
                            self.active_tab = ActiveTab::StigmergyLedger;
                            self.refresh_stigmergy();
                            ui.close();
                        }
                        if ui
                            .button(appcraft_core::i18n::t(
                                appcraft_core::i18n::I18nKey::BinaryCompiler,
                                loc,
                            ))
                            .clicked()
                        {
                            self.active_tab = ActiveTab::Compiler;
                            ui.close();
                        }
                    },
                );

                ui.menu_button(
                    appcraft_core::i18n::t(appcraft_core::i18n::I18nKey::View, loc),
                    |ui| {
                        let theme_label = if self.is_dark_theme {
                            "☀ Switch to Light Theme"
                        } else {
                            "🌙 Switch to Dark Theme"
                        };
                        if ui.button(theme_label).clicked() {
                            self.is_dark_theme = !self.is_dark_theme;
                            ui.close();
                        }
                    },
                );

                ui.menu_button(
                    appcraft_core::i18n::t(appcraft_core::i18n::I18nKey::Help, loc),
                    |ui| {
                        if ui
                            .button(appcraft_core::i18n::t(
                                appcraft_core::i18n::I18nKey::AboutAppCraft,
                                loc,
                            ))
                            .clicked()
                        {
                            self.show_about_dialog = true;
                            ui.close();
                        }
                    },
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let cur_loc = self.locale;
                    let loc_label = format!("{} {}", cur_loc.flag(), cur_loc.code().to_uppercase());
                    egui::ComboBox::from_id_salt("topbar_locale_selector")
                        .selected_text(loc_label)
                        .show_ui(ui, |ui| {
                            for loc_item in appcraft_core::i18n::AppLocale::all() {
                                let text =
                                    format!("{} {}", loc_item.flag(), loc_item.display_name());
                                let _ = ui.selectable_value(&mut self.locale, *loc_item, text);
                            }
                        });

                    let (icon, label) = if self.is_dark_theme {
                        ("☀", "Light")
                    } else {
                        ("🌙", "Dark")
                    };
                    if ui.small_button(format!("{icon} {label}")).clicked() {
                        self.is_dark_theme = !self.is_dark_theme;
                    }
                });
            });
        });

        // 1. Top Control Bar
        egui::Panel::top("top_header").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(
                    egui::RichText::new("⚡ APPCRAFT STUDIO")
                        .color(emerald)
                        .size(16.0),
                );
                ui.separator();
                ui.label(format!("v{APP_VERSION}"));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("🚀 Compile Standalone .exe").clicked() {
                        self.active_tab = ActiveTab::Compiler;
                        self.compile_application();
                    }
                });
            });
        });

        // 2. Bottom Status Bar
        egui::Panel::bottom("bottom_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.colored_label(emerald, "●");
                ui.label(&self.status_message);
            });
        });

        // 3. Navigation Rail
        egui::Panel::left("nav_panel")
            .min_size(200.0)
            .show(ui, |ui| {
                ui.add_space(8.0);
                ui.strong("WORKSPACES");
                ui.add_space(4.0);

                let nav_btn = |ui: &mut egui::Ui, active: bool, text: &str| -> bool {
                    let rich = egui::RichText::new(text).color(if active {
                        emerald
                    } else {
                        ui.visuals().text_color()
                    });
                    ui.selectable_label(active, rich).clicked()
                };

                if nav_btn(ui, self.active_tab == ActiveTab::Studio, "🛠️ Studio Config") {
                    self.active_tab = ActiveTab::Studio;
                }
                if nav_btn(
                    ui,
                    self.active_tab == ActiveTab::Blueprints,
                    "🏛️ 10 Domain Blueprints",
                ) {
                    self.active_tab = ActiveTab::Blueprints;
                }
                if nav_btn(
                    ui,
                    self.active_tab == ActiveTab::StigmergyLedger,
                    "🐝 Stigmergic Ledger",
                ) {
                    self.active_tab = ActiveTab::StigmergyLedger;
                    self.refresh_stigmergy();
                }
                if nav_btn(
                    ui,
                    self.active_tab == ActiveTab::Compiler,
                    "📦 Single-Binary Compiler",
                ) {
                    self.active_tab = ActiveTab::Compiler;
                }
            });

        // 4. Central Panel
        egui::CentralPanel::default().show(ui, |ui| match self.active_tab {
            ActiveTab::Studio => {
                ui.heading("🛠️ Application Generation Studio");
                ui.label("Scaffold sovereign applications with zero recurring subscriptions and 100% data ownership.");
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label("Application Name:");
                    ui.text_edit_singleline(&mut self.app_name);
                });

                ui.add_space(8.0);
                ui.strong("Select Architecture Stack:");
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.selected_template, "desktop_egui".to_string(), "🦀 Native Rust Desktop (egui)");
                    ui.add_enabled(false, egui::Button::new("🐍 FastAPI + React / Tailwind (planned)"));
                    ui.add_enabled(false, egui::Button::new("📦 Single-Binary Axum Webview (planned)"));
                });

                ui.add_space(8.0);
                ui.strong("Select Domain Blueprint (from DatabaseCraft):");
                egui::ComboBox::from_label("Domain Archetype")
                    .selected_text(&self.selected_blueprint)
                    .show_ui(ui, |ui| {
                        let domains = [
                            ("small_business", "🏢 Small Business & Invoicing"),
                            ("club", "🏆 Club & Association Membership"),
                            ("surgery", "🩺 Medical & Dental Surgery Clinic"),
                            ("creative_agency", "🎨 Creative Studio & Projects"),
                            ("real_estate", "🏡 Property & Lease Management"),
                            ("field_service", "🔧 Field Service & Trades"),
                            ("hospitality", "🍽️ Restaurant & Dining Reservations"),
                            ("legal", "⚖️ Legal Case & Practice Docket"),
                            ("automotive", "🚗 Auto Garage & Fleet Workshop"),
                            ("education", "🎓 Academy & Tutoring Center"),
                        ];
                        for (id, label) in domains {
                            ui.selectable_value(&mut self.selected_blueprint, id.to_string(), label);
                        }
                    });

                ui.checkbox(&mut self.seed_sample_data, "Seed Realistic Starter Records (instant working demo)");

                ui.add_space(12.0);
                if ui.button(egui::RichText::new("🚀 Initialize Stigmergic Generation").color(emerald).strong()).clicked() {
                    self.init_application();
                }

                if let Some(ref res) = self.init_result {
                    ui.add_space(12.0);
                    ui.group(|ui| {
                        outcome(ui, res, "App created", "The app was not created");
                        ui.monospace(serde_json::to_string_pretty(res).unwrap_or_default());
                    });
                }
            }
            ActiveTab::Blueprints => {
                ui.heading("🏛️ DatabaseCraft Domain Blueprints Catalog");
                ui.label("Pre-validated, zero-panic relational schemas with primary keys, foreign keys, and indexes.");
                ui.separator();
                ui.label(format!("Currently selected for scaffolding: {}", self.selected_blueprint));
            }
            ActiveTab::StigmergyLedger => {
                ui.heading("🐝 Decentralized Stigmergy Task Ledger");
                ui.label("Decoupled agents sense pending tasks directly in SQLite, eliminating hierarchical prompt bottlenecks.");
                ui.separator();

                if let Some(ref sum) = self.stigmergy_summary {
                    if let Some(ledger) = sum.get("ledger") {
                        ui.columns(4, |cols| {
                            cols[0].group(|ui| {
                                ui.colored_label(Color32::from_rgb(251, 191, 36), "⏳ PENDING");
                                ui.heading(format!("{}", ledger["pending"]));
                            });
                            cols[1].group(|ui| {
                                ui.colored_label(Color32::from_rgb(96, 165, 250), "⚙️ CLAIMED");
                                ui.heading(format!("{}", ledger["claimed"]));
                            });
                            cols[2].group(|ui| {
                                ui.colored_label(Color32::from_rgb(52, 211, 153), "✔ COMPLETED");
                                ui.heading(format!("{}", ledger["completed"]));
                            });
                            cols[3].group(|ui| {
                                ui.colored_label(Color32::from_rgb(248, 113, 113), "✖ FAILED");
                                ui.heading(format!("{}", ledger["failed"]));
                            });
                        });
                    }
                }
            }
            ActiveTab::Compiler => {
                ui.heading("📦 Sovereign Single-Binary Compiler");
                ui.label("Package the database, backend, and user interface into a standalone zero-runtime-tax executable.");
                ui.separator();

                if let Some(ref res) = self.compilation_result {
                    ui.group(|ui| {
                        outcome(ui, res, "Build succeeded", "The build failed");
                        ui.monospace(serde_json::to_string_pretty(res).unwrap_or_default());
                    });
                } else {
                    ui.label("Click 'Compile Standalone .exe' to generate portable client binaries.");
                }
            }
        });

        // Modal: About Dialog
        if self.show_about_dialog {
            egui::Window::new("ℹ About AppCraft")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.heading("AppCraft Native Studio");
                    ui.label("Sovereign zero-runtime-tax native app factory.");
                    ui.label(format!("Version: v{APP_VERSION}"));
                    ui.separator();
                    ui.label(
                        "Subsumes cloud app-builders into local single-file compiled binaries.",
                    );
                    ui.add_space(8.0);
                    if ui.button("Close").clicked() {
                        self.show_about_dialog = false;
                    }
                });
        }
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let rt = Arc::new(Runtime::new().unwrap_or_else(|e| {
        eprintln!("Failed to init tokio runtime: {e}");
        std::process::exit(1);
    }));

    let store = Arc::new(DatabaseStore::open_in_memory().unwrap_or_else(|e| {
        eprintln!("Failed to open in-memory store: {e}");
        std::process::exit(1);
    }));

    // Headless smoke test
    if args.contains(&"--smoke".to_string()) {
        println!("[appcraft] Running headless smoke verification...");
        let status = rt.block_on(dispatch(Command::Status, &store));
        println!("[appcraft] Smoke OK: {status}");
        return Ok(());
    }

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(Vec2::new(1024.0, 720.0))
            .with_title(format!("AppCraft Studio v{APP_VERSION}")),
        ..Default::default()
    };

    eframe::run_native(
        "AppCraft Studio",
        native_options,
        Box::new(|_cc| Ok(Box::new(AppCraftGui::new(store, rt)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_failed_step_is_not_reported_as_success() {
        assert!(succeeded(&json!({ "success": true })));
        assert!(!succeeded(
            &json!({ "success": false, "error": "no cargo" })
        ));
        assert!(!succeeded(&json!({})));
        assert_eq!(error_of(&json!({ "error": "no cargo" })), "no cargo");
    }

    #[test]
    fn generated_apps_go_to_the_users_folder() {
        let dir = std::path::PathBuf::from(output_dir("my-app"));
        assert!(dir.is_absolute());
        assert!(dir.ends_with("AppCraft/my-app"));
    }
}
