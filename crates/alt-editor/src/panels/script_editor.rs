use crate::app::EditorApp;
use alt_core::entity::{Entity, INVALID_ENTITY};
use egui::{RichText, Ui};

/// Persistent UI state of the script editor.
#[derive(Default)]
pub struct ScriptEditorState {
    pub selected: Option<Entity>,
}

impl ScriptEditorState {
    pub fn reset(&mut self) {
        self.selected = None;
    }

    pub fn open(&mut self, entity: Entity) {
        self.selected = Some(entity);
    }
}

impl EditorApp {
    pub fn script_editor_ui(&mut self, ui: &mut Ui) {
        let entity = match self
            .script
            .selected
            .filter(|entity| self.scene.is_valid(*entity))
        {
            Some(entity) => entity,
            None => {
                if self.scene.is_valid(self.selected) {
                    self.selected
                } else {
                    INVALID_ENTITY
                }
            }
        };

        if entity == INVALID_ENTITY {
            ui.label(RichText::new("Select an entity with a Script component").weak());
            return;
        }

        let vacant_script = matches!(
            self.scene.scripts.entry(entity),
            std::collections::hash_map::Entry::Vacant(_)
        );
        if vacant_script {
            ui.label(RichText::new("The selected entity has no Script component").weak());
            if ui.button("Add Script Component").clicked() {
                self.scene
                    .scripts
                    .insert(entity, alt_core::components::ScriptComponent::new());
                self.script.open(entity);
                self.mark_modified();
            }
            return;
        }

        let entity_name = self.scene.get_entity_name(entity);
        let graph_name = self
            .scene
            .scripts
            .get(&entity)
            .map(|script| script.graph_name.clone())
            .unwrap_or_default();
        ui.horizontal(|ui| {
            ui.heading(format!("Script: {entity_name}"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(format!("Entity {entity}")).weak());
                ui.label(RichText::new(&graph_name).small().weak());
            });
        });
        ui.separator();

        let mut changed = false;
        if let Some(script) = self.scene.scripts.get_mut(&entity) {
            ui.horizontal(|ui| {
                ui.label("Graph name");
                changed |= ui.text_edit_singleline(&mut script.graph_name).changed();
                changed |= ui.checkbox(&mut script.enabled, "Enabled").changed();
            });

            ui.separator();
            ui.label(RichText::new("Graph data (JSON)").strong());
            let response = ui.add(
                egui::TextEdit::multiline(&mut script.graph_data)
                    .desired_width(f32::INFINITY)
                    .desired_rows(14)
                    .font(egui::TextStyle::Monospace)
                    .hint_text("{\"nodes\": [], \"links\": []}"),
            );
            changed |= response.changed();
        }
        if changed {
            self.mark_modified();
        }

        ui.separator();
        ui.label(
            RichText::new(
                "The full node canvas will be implemented in Phase 5. \
                 For now the graph is stored as JSON inside the scene.",
            )
            .weak(),
        );
    }
}
