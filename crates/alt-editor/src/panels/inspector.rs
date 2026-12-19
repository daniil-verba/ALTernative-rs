use crate::app::EditorApp;
use crate::history::EditKey;
use crate::tabs::Tab;
use alt_core::components::*;
use alt_core::entity::Entity;
use egui::{DragValue, RichText, Ui};

/// Persistent UI state of the inspector panel.
#[derive(Default)]
pub struct InspectorState;

impl InspectorState {
    pub fn on_selection_changed(&mut self, _entity: Entity) {}
}

impl EditorApp {
    pub fn inspector_ui(&mut self, ui: &mut Ui) {
        let entity = self.selected;
        if !self.scene.is_valid(entity) {
            ui.label(RichText::new("No entity selected").weak());
            return;
        }

        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("ID: {entity}")).weak());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Delete Entity").clicked() {
                    self.delete_selected();
                }
            });
        });

        let mut name = self.scene.get_entity_name(entity);
        ui.horizontal(|ui| {
            ui.label("Name");
            if ui.text_edit_singleline(&mut name).changed() {
                self.scene.set_entity_name(entity, name.clone());
                self.commit_edit_grouped(EditKey::new(entity, "name"));
            }
        });
        ui.separator();

        self.inspector_transform(ui, entity);
        self.inspector_sprite(ui, entity);
        self.inspector_velocity(ui, entity);
        self.inspector_collider(ui, entity);
        self.inspector_health(ui, entity);
        self.inspector_tag(ui, entity);
        self.inspector_script(ui, entity);
        self.inspector_visibility(ui, entity);

        ui.separator();
        self.inspector_add_component(ui, entity);
    }

    fn inspector_transform(&mut self, ui: &mut Ui, entity: Entity) {
        let mut changed = false;
        let mut reset = false;
        let mut unparent = false;
        let parent = self.scene.get_parent(entity);
        let parent_name = parent.map(|parent| self.scene.get_entity_name(parent));
        let world = self.scene.world_transform(entity);

        egui::CollapsingHeader::new("Transform")
            .default_open(true)
            .show(ui, |ui| {
                let Some(transform) = self.scene.transforms.get_mut(&entity) else {
                    ui.label(RichText::new("Missing transform").weak());
                    return;
                };

                ui.horizontal(|ui| {
                    ui.label("Position");
                    changed |= ui
                        .add(DragValue::new(&mut transform.position.x).speed(1.0))
                        .changed();
                    changed |= ui
                        .add(DragValue::new(&mut transform.position.y).speed(1.0))
                        .changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Rotation");
                    changed |= ui
                        .add(
                            DragValue::new(&mut transform.rotation)
                                .speed(1.0)
                                .suffix("°"),
                        )
                        .changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Scale");
                    changed |= ui
                        .add(DragValue::new(&mut transform.scale.x).speed(0.05))
                        .changed();
                    changed |= ui
                        .add(DragValue::new(&mut transform.scale.y).speed(0.05))
                        .changed();
                });

                if let (Some(parent_name), Some(world)) = (&parent_name, world) {
                    ui.separator();
                    ui.label(
                        RichText::new(format!("Parent: {parent_name}"))
                            .small()
                            .weak(),
                    );
                    ui.label(
                        RichText::new(format!(
                            "World position: {:.1}, {:.1}",
                            world.position.x, world.position.y
                        ))
                        .small()
                        .weak(),
                    );
                    if ui.button("Unparent").clicked() {
                        unparent = true;
                    }
                }

                if ui.button("Reset Transform").clicked() {
                    transform.position = Vec2::ZERO;
                    transform.rotation = 0.0;
                    transform.scale = Vec2::ONE;
                    reset = true;
                }
            });
        if changed {
            self.commit_edit_grouped(EditKey::new(entity, "transform"));
        }
        if reset {
            self.commit_edit();
        }
        if unparent {
            self.scene.remove_parent(entity);
            self.commit_edit();
        }
    }

    fn inspector_sprite(&mut self, ui: &mut Ui, entity: Entity) {
        let base_path = self.base_path.clone();
        let mut layer_changed = false;
        let mut visible_changed = false;
        let mut tint_changed = false;
        let mut open_texture = false;
        let mut clear_texture = false;
        let mut remove_sprite = false;

        egui::CollapsingHeader::new("Sprite")
            .default_open(true)
            .show(ui, |ui| {
                let Some(sprite) = self.scene.sprites.get_mut(&entity) else {
                    ui.label(RichText::new("No sprite component").weak());
                    if ui.button("Add Sprite").clicked() {
                        open_texture = true;
                    }
                    return;
                };

                if sprite.texture_path.is_empty() {
                    ui.label(RichText::new("No texture assigned").color(egui::Color32::YELLOW));
                } else {
                    ui.label(
                        RichText::new(crate::app::scene_texture_label(
                            &base_path,
                            &sprite.texture_path,
                        ))
                        .small()
                        .weak(),
                    )
                    .on_hover_text(&sprite.texture_path);
                }

                ui.horizontal(|ui| {
                    if ui.button("Change Texture").clicked() {
                        open_texture = true;
                    }
                    if ui.button("Clear").clicked() {
                        clear_texture = true;
                    }
                });

                layer_changed |= ui
                    .add(DragValue::new(&mut sprite.layer).range(-100..=100))
                    .changed();
                visible_changed |= ui.checkbox(&mut sprite.visible, "Visible").changed();

                let mut tint = sprite.tint.to_array();
                ui.horizontal(|ui| {
                    ui.label("Tint");
                    if ui.color_edit_button_rgba_unmultiplied(&mut tint).changed() {
                        sprite.tint = Color::from_array(tint);
                        tint_changed = true;
                    }
                });

                if ui.button("Remove Sprite").clicked() {
                    remove_sprite = true;
                }
            });

        if open_texture {
            if let std::collections::hash_map::Entry::Vacant(entry) =
                self.scene.sprites.entry(entity)
            {
                entry.insert(Sprite::default());
                self.commit_edit();
            }
            self.open_texture_dialog(entity);
        }
        if clear_texture {
            self.apply_texture(entity, None);
        }
        if remove_sprite {
            self.scene.sprites.remove(&entity);
            self.commit_edit();
        }
        if layer_changed {
            self.commit_edit_grouped(EditKey::new(entity, "sprite.layer"));
        }
        if visible_changed {
            self.commit_edit();
        }
        if tint_changed {
            self.commit_edit_grouped(EditKey::new(entity, "sprite.tint"));
        }
    }

    fn inspector_velocity(&mut self, ui: &mut Ui, entity: Entity) {
        let mut changed = false;
        let mut added = false;
        let mut remove = false;
        egui::CollapsingHeader::new("Velocity")
            .default_open(true)
            .show(ui, |ui| {
                let Some(velocity) = self.scene.velocities.get_mut(&entity) else {
                    ui.label(RichText::new("No velocity component").weak());
                    if ui.button("Add Velocity").clicked() {
                        self.scene.velocities.insert(entity, Velocity::default());
                        added = true;
                    }
                    return;
                };

                ui.horizontal(|ui| {
                    ui.label("Velocity");
                    changed |= ui
                        .add(DragValue::new(&mut velocity.velocity.x).speed(10.0))
                        .changed();
                    changed |= ui
                        .add(DragValue::new(&mut velocity.velocity.y).speed(10.0))
                        .changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Max speed");
                    changed |= ui
                        .add(DragValue::new(&mut velocity.max_speed).range(0.0..=10000.0))
                        .changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Damping");
                    changed |= ui
                        .add(DragValue::new(&mut velocity.damping).range(0.0..=1.0))
                        .changed();
                });

                if ui.button("Remove Velocity").clicked() {
                    remove = true;
                }
            });
        if added {
            self.commit_edit();
        }
        if remove {
            self.scene.velocities.remove(&entity);
            self.commit_edit();
        }
        if changed {
            self.commit_edit_grouped(EditKey::new(entity, "velocity"));
        }
    }

    fn inspector_collider(&mut self, ui: &mut Ui, entity: Entity) {
        let mut values_changed = false;
        let mut shape_changed = false;
        let mut toggled = false;
        let mut added = false;
        let mut remove = false;
        egui::CollapsingHeader::new("Collider")
            .default_open(false)
            .show(ui, |ui| {
                let Some(collider) = self.scene.colliders.get_mut(&entity) else {
                    ui.label(RichText::new("No collider component").weak());
                    if ui.button("Add Collider").clicked() {
                        self.scene.colliders.insert(entity, Collider::default());
                        added = true;
                    }
                    return;
                };

                ui.horizontal(|ui| {
                    ui.label("Shape");
                    egui::ComboBox::from_id_salt("alt-collider-shape")
                        .selected_text(collider.shape.label())
                        .show_ui(ui, |ui| {
                            shape_changed |= ui
                                .selectable_value(
                                    &mut collider.shape,
                                    ColliderShape::Rectangle,
                                    "Box",
                                )
                                .changed();
                            shape_changed |= ui
                                .selectable_value(
                                    &mut collider.shape,
                                    ColliderShape::Circle,
                                    "Circle",
                                )
                                .changed();
                        });
                });

                ui.horizontal(|ui| {
                    ui.label("Size");
                    values_changed |= ui
                        .add(DragValue::new(&mut collider.size.x).speed(1.0))
                        .changed();
                    values_changed |= ui
                        .add(DragValue::new(&mut collider.size.y).speed(1.0))
                        .changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Radius");
                    values_changed |= ui
                        .add(DragValue::new(&mut collider.radius).range(0.0..=10000.0))
                        .changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Offset");
                    values_changed |= ui
                        .add(DragValue::new(&mut collider.offset.x).speed(1.0))
                        .changed();
                    values_changed |= ui
                        .add(DragValue::new(&mut collider.offset.y).speed(1.0))
                        .changed();
                });
                toggled |= ui.checkbox(&mut collider.is_trigger, "Trigger").changed();
                toggled |= ui.checkbox(&mut collider.is_static, "Static").changed();

                if ui.button("Remove Collider").clicked() {
                    remove = true;
                }
            });
        if added {
            self.commit_edit();
        }
        if remove {
            self.scene.colliders.remove(&entity);
            self.commit_edit();
        }
        if shape_changed || toggled {
            self.commit_edit();
        }
        if values_changed {
            self.commit_edit_grouped(EditKey::new(entity, "collider"));
        }
    }

    fn inspector_health(&mut self, ui: &mut Ui, entity: Entity) {
        let mut values_changed = false;
        let mut invulnerable_changed = false;
        let mut added = false;
        let mut remove = false;
        egui::CollapsingHeader::new("Health")
            .default_open(false)
            .show(ui, |ui| {
                let Some(health) = self.scene.healths.get_mut(&entity) else {
                    ui.label(RichText::new("No health component").weak());
                    if ui.button("Add Health").clicked() {
                        self.scene.healths.insert(entity, Health::default());
                        added = true;
                    }
                    return;
                };

                let max = health.max_health.max(1.0);
                ui.horizontal(|ui| {
                    ui.label("Health");
                    values_changed |= ui
                        .add(DragValue::new(&mut health.current_health).range(0.0..=max))
                        .changed();
                    ui.label("/");
                    values_changed |= ui
                        .add(DragValue::new(&mut health.max_health).range(1.0..=1_000_000.0))
                        .changed();
                });
                invulnerable_changed |= ui
                    .checkbox(&mut health.is_invulnerable, "Invulnerable")
                    .changed();
                ui.horizontal(|ui| {
                    ui.label("Invulnerability time");
                    values_changed |= ui
                        .add(DragValue::new(&mut health.invulnerability_time).range(0.0..=f32::MAX))
                        .changed();
                });

                if ui.button("Remove Health").clicked() {
                    remove = true;
                }
            });
        if added {
            self.commit_edit();
        }
        if remove {
            self.scene.healths.remove(&entity);
            self.commit_edit();
        }
        if invulnerable_changed {
            self.commit_edit();
        }
        if values_changed {
            self.commit_edit_grouped(EditKey::new(entity, "health"));
        }
    }

    fn inspector_tag(&mut self, ui: &mut Ui, entity: Entity) {
        let mut added = false;
        let mut changed = false;
        egui::CollapsingHeader::new("Tag")
            .default_open(false)
            .show(ui, |ui| {
                let Some(tag) = self.scene.tags.get_mut(&entity) else {
                    ui.label(RichText::new("No tag component").weak());
                    if ui.button("Add Tag").clicked() {
                        self.scene.tags.insert(entity, Tag::default());
                        added = true;
                    }
                    return;
                };
                changed |= ui.text_edit_singleline(&mut tag.0).changed();
            });
        if added {
            self.commit_edit();
        }
        if changed {
            self.commit_edit_grouped(EditKey::new(entity, "tag"));
        }
    }

    fn inspector_script(&mut self, ui: &mut Ui, entity: Entity) {
        let mut name_changed = false;
        let mut enabled_changed = false;
        let mut added = false;
        let mut remove = false;
        let mut open = false;

        egui::CollapsingHeader::new("Script")
            .default_open(false)
            .show(ui, |ui| {
                let Some(script) = self.scene.scripts.get_mut(&entity) else {
                    ui.label(RichText::new("No script component").weak());
                    if ui.button("Add Script").clicked() {
                        self.scene.scripts.insert(entity, Script::default());
                        added = true;
                        open = true;
                    }
                    return;
                };

                name_changed |= ui.text_edit_singleline(&mut script.graph_name).changed();
                enabled_changed |= ui.checkbox(&mut script.enabled, "Enabled").changed();
                ui.label(
                    RichText::new(format!("Graph data: {} bytes", script.graph_data.len()))
                        .small()
                        .weak(),
                );
                if ui.button("Open Script Editor").clicked() {
                    open = true;
                }
                if ui.button("Remove Script").clicked() {
                    remove = true;
                }
            });

        if added {
            self.commit_edit();
        }
        if remove {
            self.scene.scripts.remove(&entity);
            self.commit_edit();
        }
        if open {
            self.script.open(entity);
            self.show_tab(Tab::ScriptEditor);
        }
        if name_changed {
            self.commit_edit_grouped(EditKey::new(entity, "script.name"));
        }
        if enabled_changed {
            self.commit_edit();
        }
    }

    fn inspector_visibility(&mut self, ui: &mut Ui, entity: Entity) {
        let mut added = false;
        let mut changed = false;
        egui::CollapsingHeader::new("Visibility")
            .default_open(false)
            .show(ui, |ui| {
                let Some(visibility) = self.scene.visibilities.get_mut(&entity) else {
                    if ui.button("Add Visibility").clicked() {
                        self.scene
                            .visibilities
                            .insert(entity, Visibility::default());
                        added = true;
                    }
                    return;
                };
                changed |= ui
                    .checkbox(&mut visibility.visible_in_editor, "Visible in editor")
                    .changed();
                changed |= ui
                    .checkbox(&mut visibility.visible_in_game, "Visible in game")
                    .changed();
                changed |= ui
                    .checkbox(
                        &mut visibility.expanded_in_hierarchy,
                        "Expanded in hierarchy",
                    )
                    .changed();
            });
        if added || changed {
            self.commit_edit();
        }
    }

    fn inspector_add_component(&mut self, ui: &mut Ui, entity: Entity) {
        let mut added = false;
        let mut open_texture = false;
        let mut open_script = false;

        ui.menu_button("Add Component", |ui| {
            if !self.scene.sprites.contains_key(&entity) && ui.button("Sprite").clicked() {
                self.scene.sprites.insert(entity, Sprite::default());
                added = true;
                open_texture = true;
                ui.close();
            }
            if !self.scene.velocities.contains_key(&entity) && ui.button("Velocity").clicked() {
                self.scene.velocities.insert(entity, Velocity::default());
                added = true;
                ui.close();
            }
            if !self.scene.colliders.contains_key(&entity) && ui.button("Collider").clicked() {
                self.scene.colliders.insert(entity, Collider::default());
                added = true;
                ui.close();
            }
            if !self.scene.healths.contains_key(&entity) && ui.button("Health").clicked() {
                self.scene.healths.insert(entity, Health::default());
                added = true;
                ui.close();
            }
            if !self.scene.tags.contains_key(&entity) && ui.button("Tag").clicked() {
                self.scene.tags.insert(entity, Tag::default());
                added = true;
                ui.close();
            }
            if !self.scene.scripts.contains_key(&entity) && ui.button("Script").clicked() {
                self.scene.scripts.insert(entity, Script::default());
                added = true;
                open_script = true;
                ui.close();
            }
            if !self.scene.visibilities.contains_key(&entity) && ui.button("Visibility").clicked() {
                self.scene
                    .visibilities
                    .insert(entity, Visibility::default());
                added = true;
                ui.close();
            }
        });

        if added {
            self.commit_edit();
        }
        if open_texture {
            self.open_texture_dialog(entity);
        }
        if open_script {
            self.script.open(entity);
            self.show_tab(Tab::ScriptEditor);
        }
    }
}
