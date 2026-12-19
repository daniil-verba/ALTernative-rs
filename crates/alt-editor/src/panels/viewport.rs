use crate::app::{DragState, EditorApp};
use crate::history::EditKey;
use alt_core::entity::INVALID_ENTITY;
use alt_gfx::{paint_scene, pick_entity, PaintInput, VisibilityMode};
use egui::{PointerButton, Sense, Ui};

impl EditorApp {
    pub fn viewport_ui(&mut self, ui: &mut Ui) {
        if self.is_playing() {
            self.play_viewport_ui(ui);
            return;
        }

        self.viewport_toolbar(ui);
        if self.is_playing() {
            return;
        }
        ui.separator();

        let available = ui.available_size();
        if available.x < 16.0 || available.y < 16.0 {
            return;
        }

        let (response, painter) = ui.allocate_painter(available, Sense::click_and_drag());
        let viewport = response.rect;
        let ctx = ui.ctx().clone();

        let pointer = response.hover_pos();
        if let Some(pointer) = pointer {
            self.mouse_world = self.camera.screen_to_world(viewport, pointer);
            self.hovered = pick_entity(
                &self.scene,
                viewport,
                &self.camera,
                pointer,
                &mut self.textures,
                &ctx,
                VisibilityMode::Editor,
            );
        } else {
            self.hovered = INVALID_ENTITY;
        }

        if response.hovered() {
            let (scroll, zoom_delta) =
                ui.input(|input| (input.smooth_scroll_delta.y, input.zoom_delta()));
            let anchor = pointer.unwrap_or_else(|| viewport.center());
            if scroll.abs() > 0.01 {
                self.camera
                    .zoom_at(viewport, anchor, (scroll * 0.0015).exp());
            }
            if (zoom_delta - 1.0).abs() > 0.0001 {
                self.camera.zoom_at(viewport, anchor, zoom_delta);
            }
        }

        if response.dragged_by(PointerButton::Middle)
            || (response.dragged_by(PointerButton::Primary)
                && ui.input(|input| input.modifiers.alt))
        {
            self.camera.pan(response.drag_delta());
        }

        if response.drag_started_by(PointerButton::Primary)
            && !ui.input(|input| input.modifiers.alt)
        {
            self.history.end_group();
            if self.hovered != INVALID_ENTITY {
                self.select(self.hovered);
                self.drag = DragState::MoveEntity {
                    entity: self.hovered,
                    last_world: self.mouse_world,
                };
            } else {
                self.drag = DragState::None;
            }
        }

        if response.dragged_by(PointerButton::Primary) {
            if let DragState::MoveEntity { entity, last_world } = self.drag {
                let delta = self.mouse_world - last_world;
                if delta.x * delta.x + delta.y * delta.y > 0.0 {
                    let target = self.scene.world_position(entity) + delta;
                    if self.scene.set_world_position(entity, target) {
                        self.commit_edit_grouped(EditKey::new(entity, "position"));
                        self.drag = DragState::MoveEntity {
                            entity,
                            last_world: self.mouse_world,
                        };
                    }
                }
            }
        }

        if response.drag_stopped_by(PointerButton::Primary) {
            self.drag = DragState::None;
            self.history.end_group();
        }

        if response.clicked() {
            self.select(self.hovered);
        }

        if response.double_clicked() && self.hovered != INVALID_ENTITY {
            self.select(self.hovered);
            self.focus_selected();
        }

        let context_world = self.mouse_world;
        response.context_menu(|ui| {
            if ui.button("Create Entity Here").clicked() {
                let entity = self.create_entity(
                    "New Entity".to_string(),
                    context_world,
                    0.0,
                    alt_core::components::Vec2::ONE,
                    None,
                    false,
                );
                self.set_status(format!("Created entity {entity}"));
                ui.close();
            }
            ui.separator();
            if ui
                .add_enabled(
                    self.scene.is_valid(self.selected),
                    egui::Button::new("Duplicate Selected"),
                )
                .clicked()
            {
                self.duplicate_selected();
                ui.close();
            }
            if ui
                .add_enabled(
                    self.scene.is_valid(self.selected),
                    egui::Button::new("Delete Selected"),
                )
                .clicked()
            {
                self.delete_selected();
                ui.close();
            }
            if ui
                .add_enabled(
                    self.scene.is_valid(self.selected),
                    egui::Button::new("Focus Selected"),
                )
                .clicked()
            {
                self.focus_selected();
                ui.close();
            }
            ui.separator();
            if ui.button("Frame All").clicked() {
                self.frame_view();
                ui.close();
            }
            if ui.button("Reset Camera").clicked() {
                self.camera = alt_gfx::Camera::default();
                ui.close();
            }
        });

        let input = PaintInput {
            scene: &self.scene,
            camera: &self.camera,
            settings: &self.paint,
            selected: self.selected,
            hovered: self.hovered,
            mouse_world: Some(self.mouse_world),
            draw_mouse: response.hovered(),
        };
        paint_scene(&painter, viewport, &ctx, &mut self.textures, &input);
    }

    fn viewport_toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui
                .button(egui::RichText::new("Play").strong())
                .on_hover_text("Play the scene in the editor (F5)")
                .clicked()
            {
                self.start_play();
            }
            ui.separator();
            if ui
                .button("Focus")
                .on_hover_text("Focus selected entity (F)")
                .clicked()
            {
                self.focus_selected();
            }
            if ui.button("Frame All").clicked() {
                self.frame_view();
            }
            ui.separator();

            ui.label("Zoom");
            let mut zoom = self.camera.zoom;
            if ui
                .add(
                    egui::Slider::new(
                        &mut zoom,
                        alt_gfx::Camera::MIN_ZOOM..=alt_gfx::Camera::MAX_ZOOM,
                    )
                    .logarithmic(true)
                    .show_value(false),
                )
                .changed()
            {
                self.camera.zoom = zoom;
            }
            if ui.button("100%").clicked() {
                self.camera.zoom = 1.0;
            }
            ui.separator();

            ui.checkbox(&mut self.paint.show_grid, "Grid");
            ui.checkbox(&mut self.paint.show_bounds, "Bounds");
            ui.checkbox(&mut self.paint.show_colliders, "Colliders");
            ui.separator();

            if ui
                .add_enabled(
                    self.scene.is_valid(self.selected),
                    egui::Button::new("Delete"),
                )
                .clicked()
            {
                self.delete_selected();
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.scene.is_valid(self.selected) {
                    ui.label(format!(
                        "Selected: {} (id {})",
                        self.scene.get_entity_name(self.selected),
                        self.selected
                    ));
                } else {
                    ui.label(egui::RichText::new("No selection").weak());
                }
            });
        });
    }
}
