use crate::app::EditorApp;
use egui::{RichText, Ui};

impl EditorApp {
    pub fn debug_ui(&mut self, ui: &mut Ui) {
        let delta = ui.ctx().input(|input| input.stable_dt);
        ui.heading("Debug");
        ui.separator();

        egui::Grid::new("alt-debug-grid")
            .num_columns(2)
            .spacing([16.0, 4.0])
            .show(ui, |ui| {
                ui.label("FPS");
                ui.label(if delta > 0.0 {
                    format!("{:.1}", 1.0 / delta)
                } else {
                    "n/a".to_string()
                });
                ui.end_row();

                ui.label("Frame time");
                ui.label(format!("{:.2} ms", delta * 1000.0));
                ui.end_row();

                ui.label("Scene");
                ui.label(&self.scene.scene_name);
                ui.end_row();

                ui.label("Entities");
                ui.label(self.scene.entity_count().to_string());
                ui.end_row();

                ui.label("Sprites");
                ui.label(self.scene.sprite_count().to_string());
                ui.end_row();

                ui.label("Colliders");
                ui.label(self.scene.colliders.len().to_string());
                ui.end_row();

                ui.label("Scripts");
                ui.label(self.scene.scripts.len().to_string());
                ui.end_row();

                ui.label("Camera");
                ui.label(format!(
                    "{:.1}, {:.1} @ {:.0}%",
                    self.camera.center.x,
                    self.camera.center.y,
                    self.camera.zoom * 100.0
                ));
                ui.end_row();

                ui.label("Pointer (world)");
                ui.label(format!(
                    "{:.1}, {:.1}",
                    self.mouse_world.x, self.mouse_world.y
                ));
                ui.end_row();

                ui.label("Selected");
                if self.scene.is_valid(self.selected) {
                    ui.label(format!(
                        "{} (id {})",
                        self.scene.get_entity_name(self.selected),
                        self.selected
                    ));
                } else {
                    ui.label(RichText::new("none").weak());
                }
                ui.end_row();

                ui.label("Renderer");
                ui.label("egui painter");
                ui.end_row();
            });

        ui.separator();
        ui.label(RichText::new(&self.status).weak());
    }
}
