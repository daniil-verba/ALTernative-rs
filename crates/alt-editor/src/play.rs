use crate::app::{DragState, EditorApp};
use alt_core::entity::{Entity, INVALID_ENTITY};
use alt_core::systems::{drive_entity, find_player_entity, movement_update, MovementInput};
use alt_core::Scene;
use alt_gfx::{paint_scene, Camera, PaintInput, PaintSettings, VisibilityMode};
use egui::{Align2, Color32, FontId, Key, RichText, Sense, Ui};

const MAX_FRAME_TIME: f32 = 0.1;
const FIXED_STEP: f32 = 1.0 / 60.0;
const MAX_STEPS_PER_FRAME: u32 = 5;
const PLAYER_SPEED: f32 = 300.0;

/// Runtime state of Play-in-Editor mode.
///
/// The editor scene itself is simulated while playing; the snapshot is restored
/// when playback stops, so play sessions never modify the saved scene.
pub struct PlayState {
    pub player: Entity,
    pub elapsed: f32,
    accumulator: f32,
    snapshot: Scene,
    selected_before: Entity,
    camera_before: Camera,
}

impl EditorApp {
    /// Starts Play-in-Editor, snapshotting the scene for later restoration.
    pub fn start_play(&mut self) {
        if self.play.is_some() {
            return;
        }
        self.history.end_group();

        let snapshot = self.scene.clone();
        let selected_before = self.selected;
        let camera_before = self.camera.clone();
        let player = find_player_entity(&self.scene);

        if self.scene.is_valid(player) {
            self.camera.center = self.scene.world_position(player);
            self.selected = player;
        }

        self.play = Some(PlayState {
            player,
            elapsed: 0.0,
            accumulator: 0.0,
            snapshot,
            selected_before,
            camera_before,
        });
        self.drag = DragState::None;
        self.hovered = INVALID_ENTITY;

        if self.scene.is_valid(player) {
            self.set_status(format!(
                "Playing as \"{}\" — WASD/arrows to move, F5 to stop",
                self.scene.get_entity_name(player)
            ));
        } else {
            self.set_status(
                "Playing scene without a player entity (tag or name \"Player\") — F5 to stop",
            );
        }
    }

    /// Stops Play-in-Editor and restores the pre-play snapshot.
    pub fn stop_play(&mut self) {
        let Some(play) = self.play.take() else {
            return;
        };

        self.scene = play.snapshot;
        self.camera = play.camera_before;
        self.selected = if self.scene.is_valid(play.selected_before) {
            play.selected_before
        } else {
            self.scene
                .entity_ids()
                .first()
                .copied()
                .unwrap_or(INVALID_ENTITY)
        };
        self.drag = DragState::None;
        self.hovered = INVALID_ENTITY;
        self.set_status("Stopped play mode — scene restored");
    }

    pub fn toggle_play(&mut self) {
        if self.play.is_some() {
            self.stop_play();
        } else {
            self.start_play();
        }
    }

    pub fn is_playing(&self) -> bool {
        self.play.is_some()
    }

    /// Centers the camera on the player entity of the current play session.
    pub fn focus_player(&mut self) {
        if let Some(play) = &self.play {
            if self.scene.is_valid(play.player) {
                self.camera.center = self.scene.world_position(play.player);
            }
        }
    }

    pub fn play_viewport_ui(&mut self, ui: &mut Ui) {
        let mut stop_requested = false;

        ui.horizontal(|ui| {
            if ui
                .add(
                    egui::Button::new(RichText::new("Stop").strong())
                        .min_size(egui::vec2(72.0, 24.0)),
                )
                .on_hover_text("Stop play mode (F5)")
                .clicked()
            {
                stop_requested = true;
            }

            ui.label(RichText::new("PLAY").color(Color32::LIGHT_GREEN).strong());

            if let Some(play) = &self.play {
                ui.label(format!("{:.1}s", play.elapsed));
                ui.separator();
                if self.scene.is_valid(play.player) {
                    ui.label(format!(
                        "Player: {} (id {})",
                        self.scene.get_entity_name(play.player),
                        play.player
                    ));
                } else {
                    ui.label(
                        RichText::new("No player entity (tag or name \"Player\")")
                            .color(Color32::YELLOW),
                    );
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new("F5 / Stop to return to editing").weak());
            });
        });
        ui.separator();

        if stop_requested || ui.input(|input| input.key_pressed(Key::Escape)) {
            self.stop_play();
            return;
        }

        let available = ui.available_size();
        if available.x < 16.0 || available.y < 16.0 {
            return;
        }
        let (response, painter) = ui.allocate_painter(available, Sense::hover());
        let viewport = response.rect;
        let ctx = ui.ctx().clone();

        if response.hovered() {
            let (scroll, zoom_delta) =
                ui.input(|input| (input.smooth_scroll_delta.y, input.zoom_delta()));
            let anchor = response.hover_pos().unwrap_or_else(|| viewport.center());
            if scroll.abs() > 0.01 {
                self.camera
                    .zoom_at(viewport, anchor, (scroll * 0.0015).exp());
            }
            if (zoom_delta - 1.0).abs() > 0.0001 {
                self.camera.zoom_at(viewport, anchor, zoom_delta);
            }
        }

        let typing = ctx.memory(|memory| memory.focused().is_some());
        let input = if typing {
            MovementInput::default()
        } else {
            movement_input(ui)
        };
        let frame_time = ui.input(|input| input.stable_dt).clamp(0.0, MAX_FRAME_TIME);

        if let Some(play) = self.play.as_mut() {
            drive_entity(&mut self.scene, play.player, input, PLAYER_SPEED);

            play.accumulator = (play.accumulator + frame_time).min(MAX_FRAME_TIME);
            let mut steps = 0;
            while play.accumulator >= FIXED_STEP && steps < MAX_STEPS_PER_FRAME {
                movement_update(&mut self.scene, FIXED_STEP);
                play.accumulator -= FIXED_STEP;
                play.elapsed += FIXED_STEP;
                steps += 1;
            }
            if steps == MAX_STEPS_PER_FRAME {
                play.accumulator = 0.0;
            }

            if self.scene.is_valid(play.player) {
                self.camera.center = self.scene.world_position(play.player);
            }
        }

        let settings = PaintSettings {
            show_grid: false,
            show_bounds: false,
            show_colliders: false,
            visibility: VisibilityMode::Game,
            background: Color32::from_rgb(24, 25, 30),
            ..self.paint.clone()
        };
        let paint_input = PaintInput {
            scene: &self.scene,
            camera: &self.camera,
            settings: &settings,
            selected: INVALID_ENTITY,
            hovered: INVALID_ENTITY,
            mouse_world: None,
            draw_mouse: false,
        };
        paint_scene(&painter, viewport, &ctx, &mut self.textures, &paint_input);

        painter.text(
            viewport.left_top() + egui::vec2(12.0, 10.0),
            Align2::LEFT_TOP,
            "PLAY MODE",
            FontId::proportional(14.0),
            Color32::from_rgb(130, 220, 150),
        );

        ctx.request_repaint();
    }
}

fn movement_input(ui: &Ui) -> MovementInput {
    ui.input(|input| {
        let mut movement = MovementInput::default();
        if input.key_down(Key::A) || input.key_down(Key::ArrowLeft) {
            movement.horizontal -= 1.0;
        }
        if input.key_down(Key::D) || input.key_down(Key::ArrowRight) {
            movement.horizontal += 1.0;
        }
        if input.key_down(Key::W) || input.key_down(Key::ArrowUp) {
            movement.vertical -= 1.0;
        }
        if input.key_down(Key::S) || input.key_down(Key::ArrowDown) {
            movement.vertical += 1.0;
        }
        movement
    })
}
