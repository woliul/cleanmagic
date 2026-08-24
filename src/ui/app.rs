use eframe::egui;
use crate::cleaner::{
    temp_files::TempFileCleaner,
    cache_cleaner::CacheCleaner,
    registry_cleaner::RegistryCleaner,
    uninstall_remnants::UninstallRemnansCleaner,
    browser_data::BrowserDataCleaner,
    Cleaner, CleanerStats,
};
use crate::config::Config;

#[derive(Debug, Clone, Copy, PartialEq)]
enum AppTab {
    Dashboard,
    Cleaners,
    Settings,
    About,
}

#[derive(Debug, Clone)]
struct ScanResult {
    cleaner_name: String,
    stats: CleanerStats,
}

pub struct CleanMagicApp {
    current_tab: AppTab,
    config: Config,
    scan_results: Vec<ScanResult>,
    is_scanning: bool,
    is_cleaning: bool,
    selected_cleaners: Vec<bool>,
    total_scanned_space: u64,
}

impl Default for CleanMagicApp {
    fn default() -> Self {
        Self::new()
    }
}

impl CleanMagicApp {
    pub fn new() -> Self {
        let config = Config::load().unwrap_or_default();
        Self {
            current_tab: AppTab::Dashboard,
            config,
            scan_results: Vec::new(),
            is_scanning: false,
            is_cleaning: false,
            selected_cleaners: vec![true; 5],
            total_scanned_space: 0,
        }
    }

    fn render_dashboard(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("📊 Dashboard");
            ui.separator();

            // Summary stats
            ui.horizontal(|ui| {
                ui.label("Total Scanned Space:");
                ui.label(crate::utils::format_bytes(self.total_scanned_space));
            });

            ui.separator();

            // Scan results
            if !self.scan_results.is_empty() {
                ui.label("Recent Scan Results:");
                for result in &self.scan_results {
                    ui.horizontal(|ui| {
                        ui.label(format!("{}:", result.cleaner_name));
                        ui.label(format!(
                            "{} items, {}",
                            result.stats.items_found,
                            crate::utils::format_bytes(result.stats.space_to_free)
                        ));
                    });
                }
            } else {
                ui.label("No scans performed yet");
            }

            ui.separator();

            // Action buttons
            ui.horizontal(|ui| {
                if ui.button("🔍 Scan System").clicked() && !self.is_scanning && !self.is_cleaning {
                    self.is_scanning = true;
                    self.scan_system();
                    self.is_scanning = false;
                }

                if ui.button("🧹 Clean Selected").clicked() && !self.is_scanning && !self.is_cleaning {
                    self.is_cleaning = true;
                    self.clean_system();
                    self.is_cleaning = false;
                }

                if ui.button("🔄 Clear Results").clicked() {
                    self.scan_results.clear();
                    self.total_scanned_space = 0;
                }
            });
        });
    }

    fn render_cleaners(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🧹 Available Cleaners");
            ui.separator();

            let cleaner_names = vec![
                "Temporary Files",
                "Application Cache",
                "Registry Cleanup",
                "Uninstall Remnants",
                "Browser Data",
            ];

            for (i, name) in cleaner_names.iter().enumerate() {
                let mut checked = if i < self.selected_cleaners.len() {
                    self.selected_cleaners[i]
                } else {
                    false
                };

                ui.checkbox(&mut checked, *name);

                if i < self.selected_cleaners.len() {
                    self.selected_cleaners[i] = checked;
                }
            }

            ui.separator();
            ui.label("⚠️ Warning: These operations cannot be undone. Ensure you have backups.");
        });
    }

    fn render_settings(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("⚙️ Settings");
            ui.separator();

            ui.checkbox(&mut self.config.auto_backup, "Auto Backup Before Cleaning");
            ui.checkbox(&mut self.config.safe_mode, "Safe Mode (Skip System Files)");

            ui.separator();

            if ui.button("💾 Save Settings").clicked() {
                let _ = self.config.save();
            }
        });
    }

    fn render_about(&self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("ℹ️ About CleanMagic");
            ui.separator();

            ui.label("CleanMagic - Windows System Cleaner");
            ui.label("Version: 1.0.0");
            ui.label("");
            ui.label("A professional-grade system cleaner for Windows");
            ui.label("Clean temporary files, cache, and application remnants");
            ui.label("");
            ui.label("© 2024 CleanMagic Team. All rights reserved.");
        });
    }

    fn scan_system(&mut self) {
        let cleaners: Vec<Box<dyn Cleaner>> = vec![
            Box::new(TempFileCleaner::new()),
            Box::new(CacheCleaner::new()),
            Box::new(RegistryCleaner::new()),
            Box::new(UninstallRemnansCleaner::new()),
            Box::new(BrowserDataCleaner::new()),
        ];

        self.scan_results.clear();
        self.total_scanned_space = 0;

        for (i, cleaner) in cleaners.into_iter().enumerate() {
            if i < self.selected_cleaners.len() && self.selected_cleaners[i] {
                if let Ok(stats) = cleaner.scan() {
                    self.total_scanned_space += stats.space_to_free;
                    self.scan_results.push(ScanResult {
                        cleaner_name: cleaner.get_name(),
                        stats,
                    });
                }
            }
        }
    }

    fn clean_system(&mut self) {
        let cleaners: Vec<Box<dyn Cleaner>> = vec![
            Box::new(TempFileCleaner::new()),
            Box::new(CacheCleaner::new()),
            Box::new(RegistryCleaner::new()),
            Box::new(UninstallRemnansCleaner::new()),
            Box::new(BrowserDataCleaner::new()),
        ];

        for (i, cleaner) in cleaners.into_iter().enumerate() {
            if i < self.selected_cleaners.len() && self.selected_cleaners[i] {
                if let Ok(stats) = cleaner.clean() {
                    log::info!("Cleaned {}: {} items", cleaner.get_name(), stats.items_removed);
                }
            }
        }
    }
}

impl eframe::App for CleanMagicApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render_top_panel(ctx);

        match self.current_tab {
            AppTab::Dashboard => self.render_dashboard(ctx),
            AppTab::Cleaners => self.render_cleaners(ctx),
            AppTab::Settings => self.render_settings(ctx),
            AppTab::About => self.render_about(ctx),
        }
    }
}

impl CleanMagicApp {
    fn render_top_panel(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.selectable_label(self.current_tab == AppTab::Dashboard, "📊 Dashboard")
                    .clicked()
                {
                    self.current_tab = AppTab::Dashboard;
                }
                if ui.selectable_label(self.current_tab == AppTab::Cleaners, "🧹 Cleaners")
                    .clicked()
                {
                    self.current_tab = AppTab::Cleaners;
                }
                if ui.selectable_label(self.current_tab == AppTab::Settings, "⚙️ Settings")
                    .clicked()
                {
                    self.current_tab = AppTab::Settings;
                }
                if ui.selectable_label(self.current_tab == AppTab::About, "ℹ️ About").clicked() {
                    self.current_tab = AppTab::About;
                }
            });
        });
    }
}
