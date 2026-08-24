use eframe::egui;

pub struct Styles;

impl Styles {
    pub fn configure(ctx: &egui::Context) {
        let mut style = ctx.style().as_ref().clone();

        // Configure colors
        style.visuals.dark_mode = true;
        style.visuals.window_fill = egui::Color32::from_rgb(30, 30, 40);
        style.visuals.panel_fill = egui::Color32::from_rgb(25, 25, 35);
        style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(45, 45, 55);
        style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(60, 120, 200);

        ctx.set_style(style);
    }
}
