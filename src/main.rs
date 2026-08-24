mod ui;
mod cleaner;
mod scanner;
mod config;
mod utils;

use eframe::egui;
use log::info;

fn main() -> Result<(), eframe::Error> {
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .init();

    info!("Starting CleanMagic System Cleaner");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 700.0]),
        ..Default::default()
    };

    eframe::run_native(
        "CleanMagic - Windows System Cleaner",
        options,
        Box::new(|_cc| Box::new(ui::app::CleanMagicApp::new())),
    )
}
