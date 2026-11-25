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

                ui.label("Mode");
                if self.is_playing() {
                    ui.label(
                        RichText::new("Play")
                            .color(egui::Color32::LIGHT_GREEN)
                            .strong(),
                    );
                } else {
                    ui.label("Edit");
                }
                ui.end_row();

                if let Some(play) = &self.play {
                    ui.label("Play time");
                    ui.label(format!("{:.2} s", play.elapsed));
                    ui.end_row();

                    ui.label("Player");
                    if self.scene.is_valid(play.player) {
                        ui.label(format!(
                            "{} (id {})",
                            self.scene.get_entity_name(play.player),
                            play.player
                        ));
                    } else {
                        ui.label(RichText::new("none").weak());
                    }
                    ui.end_row();
                }

                ui.label("Scene");
                ui.label(&self.scene.name);
                ui.end_row();

                ui.label("Entities");
                ui.label(self.scene.entity_count().to_string());
                ui.end_row();

                ui.label("Sprites");
                ui.label(self.scene.sprites.len().to_string());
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
