use crate::app::EditorApp;
use alt_core::entity::Entity;
use egui::{Context, Key, RichText, Ui};
use std::collections::HashSet;

/// Persistent UI state of the hierarchy panel.
#[derive(Default)]
pub struct HierarchyState {
    pub search: String,
    pub renaming: Option<(Entity, String)>,
}

struct RowInfo {
    entity: Entity,
    depth: usize,
    has_children: bool,
    expanded: bool,
    name: String,
}

impl EditorApp {
    pub fn hierarchy_ui(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button("+ Entity").clicked() {
                let position = self.camera.center;
                self.create_entity(
                    "Entity".to_string(),
                    position,
                    0.0,
                    alt_core::components::Vec2::ONE,
                    None,
                    false,
                );
            }
            if ui
                .add_enabled(
                    self.scene.is_valid(self.selected),
                    egui::Button::new("Duplicate"),
                )
                .clicked()
            {
                self.duplicate_selected();
            }
            if ui
                .add_enabled(
                    self.scene.is_valid(self.selected),
                    egui::Button::new("Delete"),
                )
                .clicked()
            {
                self.delete_selected();
            }
        });

        ui.horizontal(|ui| {
            ui.label(RichText::new(&self.scene.name).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.hierarchy.search)
                        .hint_text("Search")
                        .desired_width(140.0),
                );
            });
        });
        ui.separator();

        let rows = self.hierarchy_rows();

        egui::ScrollArea::vertical()
            .id_salt("alt-hierarchy-list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if rows.is_empty() {
                    ui.label(RichText::new("No entities").weak());
                }
                for row in &rows {
                    self.hierarchy_row(ui, row);
                }

                ui.add_space(12.0);
                let (_, dropped) = ui.dnd_drop_zone::<Entity, _>(egui::Frame::NONE, |ui| {
                    ui.add_space(4.0);
                    ui.label(RichText::new("Drop here to unparent").small().weak());
                });
                if let Some(entity) = dropped {
                    if self.scene.get_parent(*entity).is_some() {
                        self.scene.remove_parent(*entity);
                        self.commit_edit();
                    }
                }
            });

        self.rename_window(ui.ctx());
    }

    fn hierarchy_rows(&self) -> Vec<RowInfo> {
        let search = self.hierarchy.search.trim().to_lowercase();
        let mut rows = Vec::new();

        if !search.is_empty() {
            for entity in self.scene.entity_ids() {
                let name = self.scene.get_entity_name(entity);
                if name.to_lowercase().contains(&search) {
                    rows.push(RowInfo {
                        entity,
                        depth: 0,
                        has_children: false,
                        expanded: false,
                        name,
                    });
                }
            }
            return rows;
        }

        let mut visited = HashSet::new();
        for root in self.scene.get_root_entities() {
            self.push_row(root, 0, &mut visited, &mut rows);
        }
        rows
    }

    fn push_row(
        &self,
        entity: Entity,
        depth: usize,
        visited: &mut HashSet<Entity>,
        rows: &mut Vec<RowInfo>,
    ) {
        if !visited.insert(entity) {
            return;
        }

        let children = self.scene.get_children(entity);
        let expanded = self
            .scene
            .visibilities
            .get(&entity)
            .map(|visibility| visibility.expanded_in_hierarchy)
            .unwrap_or(true);

        rows.push(RowInfo {
            entity,
            depth,
            has_children: !children.is_empty(),
            expanded,
            name: self.scene.get_entity_name(entity),
        });

        if expanded {
            for child in children {
                self.push_row(child, depth + 1, visited, rows);
            }
        }
    }

    fn hierarchy_row(&mut self, ui: &mut Ui, row: &RowInfo) {
        let selected = self.selected == row.entity;
        let visible = self
            .scene
            .visibilities
            .get(&row.entity)
            .map(|visibility| visibility.visible_in_editor)
            .unwrap_or(true);

        let id = ui.id().with(("alt-hierarchy-row", row.entity));
        let drag = ui.dnd_drag_source(id, row.entity, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(row.depth as f32 * 14.0);
                if row.has_children {
                    let symbol = if row.expanded { "v" } else { ">" };
                    if ui.small_button(symbol).clicked() {
                        let visibility = self.scene.visibilities.entry(row.entity).or_default();
                        visibility.expanded_in_hierarchy = !visibility.expanded_in_hierarchy;
                    }
                } else {
                    ui.add_space(18.0);
                }

                let text = if visible {
                    RichText::new(&row.name)
                } else {
                    RichText::new(&row.name).weak().italics()
                };
                ui.selectable_label(selected, text)
            })
            .inner
        });

        let response = drag.response;
        if response.clicked() {
            self.select(row.entity);
        }
        if response.double_clicked() {
            self.select(row.entity);
            self.focus_selected();
        }

        response.context_menu(|ui| {
            if ui.button("Rename").clicked() {
                self.hierarchy.renaming =
                    Some((row.entity, self.scene.get_entity_name(row.entity)));
                ui.close();
            }
            if ui.button("Duplicate").clicked() {
                self.select(row.entity);
                self.duplicate_selected();
                ui.close();
            }
            if ui.button("Delete").clicked() {
                self.select(row.entity);
                self.delete_selected();
                ui.close();
            }
            ui.separator();
            if ui.button("Create Child").clicked() {
                let child = self.spawn_entity(
                    "Entity".to_string(),
                    self.camera.center,
                    0.0,
                    alt_core::components::Vec2::ONE,
                    None,
                    false,
                );
                if self.scene.set_parent(child, row.entity) {
                    let visibility = self.scene.visibilities.entry(row.entity).or_default();
                    visibility.expanded_in_hierarchy = true;
                }
                self.commit_edit();
                ui.close();
            }
            if ui.button("Unparent").clicked() {
                if self.scene.get_parent(row.entity).is_some() {
                    self.scene.remove_parent(row.entity);
                    self.commit_edit();
                }
                ui.close();
            }
            ui.separator();
            if ui.button("Focus").clicked() {
                self.select(row.entity);
                self.focus_selected();
                ui.close();
            }
            let label = if visible {
                "Hide in Editor"
            } else {
                "Show in Editor"
            };
            if ui.button(label).clicked() {
                let visibility = self.scene.visibilities.entry(row.entity).or_default();
                visibility.visible_in_editor = !visibility.visible_in_editor;
                self.commit_edit();
                ui.close();
            }
        });

        if let Some(dropped) = response.dnd_release_payload::<Entity>() {
            let child = *dropped;
            if child != row.entity {
                if self.scene.set_parent(child, row.entity) {
                    let visibility = self.scene.visibilities.entry(row.entity).or_default();
                    visibility.expanded_in_hierarchy = true;
                    self.commit_edit();
                    self.set_status("Entity reparented");
                } else {
                    self.set_status("Cannot reparent: invalid target or cycle");
                }
            }
        }
    }

    fn rename_window(&mut self, ctx: &Context) {
        let Some((entity, mut name)) = self.hierarchy.renaming.take() else {
            return;
        };
        if !self.scene.is_valid(entity) {
            return;
        }

        let mut commit = false;
        let mut cancel = false;
        let mut open = true;

        egui::Window::new("Rename Entity")
            .id(egui::Id::new("alt-rename-entity"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                let response = ui.text_edit_singleline(&mut name);
                response.request_focus();
                if ui.input(|input| input.key_pressed(Key::Enter)) {
                    commit = true;
                }
                if ui.input(|input| input.key_pressed(Key::Escape)) {
                    cancel = true;
                }
                ui.horizontal(|ui| {
                    if ui.button("Rename").clicked() {
                        commit = true;
                    }
                    if ui.button("Cancel").clicked() {
                        cancel = true;
                    }
                });
            });

        if commit {
            let trimmed = name.trim();
            if !trimmed.is_empty() && self.scene.get_entity_name(entity) != trimmed {
                self.scene.set_entity_name(entity, trimmed.to_string());
                self.commit_edit();
                self.set_status("Entity renamed");
            }
        } else if open && !cancel {
            self.hierarchy.renaming = Some((entity, name));
        }
    }
}
