use egui::{Color32, Context, FontFamily, FontId, Stroke, TextStyle, Vec2};

const ACCENT: Color32 = Color32::from_rgb(64, 120, 214);

/// Applies the editor's dark theme.
pub fn apply(ctx: &Context) {
    ctx.all_styles_mut(|style| {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(30, 31, 36);
        visuals.window_fill = Color32::from_rgb(38, 39, 45);
        visuals.extreme_bg_color = Color32::from_rgb(20, 20, 24);
        visuals.faint_bg_color = Color32::from_rgb(43, 44, 50);
        visuals.selection.bg_fill = ACCENT;
        visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        visuals.hyperlink_color = Color32::from_rgb(110, 170, 255);
        visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(38, 39, 45);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(52, 53, 61);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(64, 66, 76);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
        visuals.widgets.active.bg_fill = ACCENT;

        style.visuals = visuals;
        style.spacing.item_spacing = Vec2::new(7.0, 5.0);
        style.spacing.button_padding = Vec2::new(8.0, 4.0);
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(11.0, FontFamily::Proportional),
        );
    });
}
