use crate::build::BuildDialog;
use crate::dialogs::{CreateEntityDialog, FileDialog, FileDialogMode, TextureDialog};
use crate::history::{EditKey, History, Snapshot};
use crate::panels::content_browser::ContentBrowserState;
use crate::panels::hierarchy::HierarchyState;
use crate::panels::inspector::InspectorState;
use crate::panels::script_editor::ScriptEditorState;
use crate::play::PlayState;
use crate::tabs::Tab;
use alt_core::components::*;
use alt_core::entity::{Entity, INVALID_ENTITY};
use alt_core::resources;
use alt_core::serialization;
use alt_core::Scene;
use alt_gfx::{Camera, PaintSettings, TextureCache};
use egui::{Color32, Context, FontId, Key, Modifiers, RichText, Ui};
use egui_dock::{DockArea, DockState, NodeIndex, Style, TabViewer};
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Clone, Debug, PartialEq)]
pub enum DragState {
    None,
    MoveEntity { entity: Entity, last_world: Vec2 },
}

#[derive(Clone, Debug)]
pub enum PendingAction {
    NewScene,
    OpenScene(PathBuf),
    Exit,
}

pub struct EditorApp {
    pub scene: Scene,
    pub selected: Entity,
    pub camera: Camera,
    pub textures: TextureCache,
    pub paint: PaintSettings,
    pub dock: DockState<Tab>,
    pub hovered: Entity,
    pub mouse_world: Vec2,
    pub drag: DragState,
    pub history: History,
    pub status: String,
    pub base_path: PathBuf,
    pub scene_path: Option<PathBuf>,
    pub modified: bool,
    pub hierarchy: HierarchyState,
    pub inspector: InspectorState,
    pub content: ContentBrowserState,
    pub script: ScriptEditorState,
    pub create_dialog: Option<CreateEntityDialog>,
    pub texture_dialog: Option<TextureDialog>,
    pub file_dialog: Option<FileDialog>,
    pub build: BuildDialog,
    pub play: Option<PlayState>,
    pub pending: Option<PendingAction>,
    pub after_save_action: Option<PendingAction>,
    pub show_about: bool,
    pub show_shortcuts: bool,
    pub allow_close: bool,
    pub script_canvas_hovered: bool,
    pub frame: u64,
}

impl EditorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let base_path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

        let mut app = Self {
            scene: Scene::new("Untitled"),
            selected: INVALID_ENTITY,
            camera: Camera::default(),
            textures: TextureCache::new(base_path.clone()),
            paint: PaintSettings::default(),
            dock: default_dock(),
            hovered: INVALID_ENTITY,
            mouse_world: Vec2::ZERO,
            drag: DragState::None,
            history: History::new(),
            status: "Ready".to_string(),
            base_path: base_path.clone(),
            scene_path: None,
            modified: false,
            hierarchy: HierarchyState::default(),
            inspector: InspectorState,
            content: ContentBrowserState::new(base_path.clone()),
            script: ScriptEditorState::default(),
            create_dialog: None,
            texture_dialog: None,
            file_dialog: None,
            build: BuildDialog::new(&base_path),
            play: None,
            pending: None,
            after_save_action: None,
            show_about: false,
            show_shortcuts: false,
            allow_close: false,
            script_canvas_hovered: false,
            frame: 0,
        };

        let example = base_path.join("scenes").join("example.alt_scene");
        if example.exists() {
            app.load_scene_from(example);
        } else {
            app.new_scene_with_player();
        }

        if !app.scene.is_valid(app.selected) {
            app.selected = app
                .scene
                .entity_ids()
                .first()
                .copied()
                .unwrap_or(INVALID_ENTITY);
        }

        let _ = cc;
        app
    }

    // ------------------------------------------------------------------
    // Scene operations
    // ------------------------------------------------------------------

    pub fn new_scene_with_player(&mut self) {
        self.stop_play();
        self.scene = alt_core::serialization::new_scene("New Scene");
        if let Some(player) = self.create_player_entity() {
            self.selected = player;
        } else {
            self.selected = INVALID_ENTITY;
        }
        self.scene_path = None;
        self.modified = false;
        self.camera = Camera::default();
        self.textures.clear();
        self.drag = DragState::None;
        self.hovered = INVALID_ENTITY;
        self.script.reset();
        self.content.refresh();
        self.history.reset(&self.scene, self.selected);
        self.set_status("New scene created");
    }

    fn create_player_entity(&mut self) -> Option<Entity> {
        let player = self.scene.create_entity();
        self.scene.set_entity_name(player, "Player".to_string());
        self.scene
            .velocities
            .insert(player, alt_core::components::Velocity::default());
        self.scene
            .tags
            .insert(player, alt_core::components::Tag("Player".to_string()));

        let hero = self
            .base_path
            .join("assets")
            .join("textures")
            .join("hero.png");
        if hero.exists() {
            self.scene.sprites.insert(
                player,
                alt_core::components::Sprite {
                    texture_path: "assets/textures/hero.png".to_string(),
                    ..Default::default()
                },
            );
        }
        Some(player)
    }

    pub fn load_scene_from(&mut self, path: PathBuf) {
        self.stop_play();
        match serialization::load_scene(&path) {
            Ok(scene) => {
                self.scene = scene;
                self.scene_path = Some(path.clone());
                self.selected = self
                    .scene
                    .entity_ids()
                    .first()
                    .copied()
                    .unwrap_or(INVALID_ENTITY);
                self.hovered = INVALID_ENTITY;
                self.modified = false;
                self.drag = DragState::None;
                self.textures.clear();
                self.script.reset();
                self.content.refresh();
                self.history.reset(&self.scene, self.selected);
                self.frame_view();
                self.set_status(format!(
                    "Loaded \"{}\" from {} ({} entities)",
                    self.scene.name,
                    path.display(),
                    self.scene.entity_count()
                ));
            }
            Err(error) => {
                self.set_status(format!("Failed to load scene: {error}"));
            }
        }
    }

    pub fn save_to(&mut self, path: PathBuf) -> bool {
        if self.play.is_some() {
            self.set_status("Stop play mode before saving the scene");
            return false;
        }
        match serialization::save_scene(&self.scene, &path) {
            Ok(written) => {
                self.scene_path = Some(written.clone());
                self.modified = false;
                self.content.refresh();
                self.set_status(format!("Saved to {}", written.display()));
                true
            }
            Err(error) => {
                self.set_status(format!("Save failed: {error}"));
                false
            }
        }
    }

    pub fn save_current(&mut self) -> bool {
        if self.play.is_some() {
            self.set_status("Stop play mode before saving the scene");
            return false;
        }
        if let Some(path) = self.scene_path.clone() {
            self.save_to(path)
        } else {
            self.open_save_dialog();
            false
        }
    }

    pub fn open_save_dialog(&mut self) {
        let directory = self
            .scene_path
            .as_ref()
            .and_then(|path| path.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| self.base_path.join("scenes"));
        let name = self
            .scene_path
            .as_ref()
            .and_then(|path| path.file_stem())
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| sanitize_file_name(&self.scene.name));
        self.file_dialog = Some(FileDialog::new(
            FileDialogMode::SaveScene,
            directory,
            Some(name),
        ));
    }

    pub fn open_open_dialog(&mut self) {
        let directory = self
            .scene_path
            .as_ref()
            .and_then(|path| path.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| self.base_path.join("scenes"));
        self.file_dialog = Some(FileDialog::new(FileDialogMode::OpenScene, directory, None));
    }

    pub fn request_action(&mut self, action: PendingAction) {
        // Leave play mode before asking about unsaved changes: runtime edits are
        // discarded and the authored scene is what gets saved or replaced.
        self.stop_play();
        if self.modified {
            self.pending = Some(action);
        } else {
            self.perform_action(action);
        }
    }

    pub fn perform_action(&mut self, action: PendingAction) {
        self.stop_play();
        match action {
            PendingAction::NewScene => self.new_scene_with_player(),
            PendingAction::OpenScene(path) => self.load_scene_from(path),
            PendingAction::Exit => {
                self.allow_close = true;
                self.pending = None;
            }
        }
    }

    pub fn mark_modified(&mut self) {
        // Play mode edits are temporary and are discarded when playback stops.
        if self.play.is_some() {
            return;
        }
        self.modified = true;
    }

    /// Records a discrete scene edit after it has been applied.
    pub fn commit_edit(&mut self) {
        if self.is_playing() {
            return;
        }
        if self.history.commit(&self.scene, self.selected) {
            self.mark_modified();
        }
    }

    /// Records a continuous edit gesture after it has been applied.
    pub fn commit_edit_grouped(&mut self, key: EditKey) {
        if self.is_playing() {
            return;
        }
        if self
            .history
            .commit_grouped(key, &self.scene, self.selected, Instant::now())
        {
            self.mark_modified();
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.is_playing() && self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        !self.is_playing() && self.history.can_redo()
    }

    pub fn undo(&mut self) {
        if self.is_playing() {
            return;
        }
        match self.history.undo() {
            Some(snapshot) => {
                self.restore_snapshot(snapshot);
                self.mark_modified();
                self.set_status("Undo");
            }
            None => self.set_status("Nothing to undo"),
        }
    }

    pub fn redo(&mut self) {
        if self.is_playing() {
            return;
        }
        match self.history.redo() {
            Some(snapshot) => {
                self.restore_snapshot(snapshot);
                self.mark_modified();
                self.set_status("Redo");
            }
            None => self.set_status("Nothing to redo"),
        }
    }

    fn restore_snapshot(&mut self, snapshot: Snapshot) {
        self.scene = snapshot.scene;
        self.selected = if self.scene.is_valid(snapshot.selected) {
            snapshot.selected
        } else {
            INVALID_ENTITY
        };
        self.hovered = INVALID_ENTITY;
        self.drag = DragState::None;
        self.hierarchy.renaming = None;
        if self
            .script
            .selected
            .is_some_and(|entity| !self.scene.is_valid(entity))
        {
            self.script.reset();
        }
    }

    pub fn set_status(&mut self, status: impl Into<String>) {
        self.status = status.into();
    }

    fn has_open_modal(&self) -> bool {
        self.create_dialog.is_some()
            || self.texture_dialog.is_some()
            || self.file_dialog.is_some()
            || self.pending.is_some()
    }

    // ------------------------------------------------------------------
    // Selection / editing helpers
    // ------------------------------------------------------------------

    pub fn select(&mut self, entity: Entity) {
        if self.selected != entity {
            self.history.end_group();
        }
        self.selected = entity;
        if entity != INVALID_ENTITY {
            self.inspector.on_selection_changed(entity);
        }
    }

    pub fn focus_selected(&mut self) {
        if self.scene.is_valid(self.selected) {
            self.camera.center = self.scene.world_position(self.selected);
        }
    }
    /// Frames all sprites in the scene.
    pub fn frame_view(&mut self) {
        let mut min = Vec2::new(f32::MAX, f32::MAX);
        let mut max = Vec2::new(f32::MIN, f32::MIN);
        let mut any = false;
        for entity in self.scene.sprites.keys() {
            if let Some(transform) = self.scene.world_transform(*entity) {
                any = true;
                min = min.min(transform.position);
                max = max.max(transform.position);
            }
        }
        if any {
            self.camera.center = (min + max) * 0.5;
        } else {
            self.camera.center = Vec2::ZERO;
        }
    }

    pub fn delete_selected(&mut self) {
        if !self.scene.is_valid(self.selected) {
            return;
        }
        let name = self.scene.get_entity_name(self.selected);
        self.scene.destroy_entity_recursive(self.selected);
        self.selected = INVALID_ENTITY;
        self.hovered = INVALID_ENTITY;
        self.script.reset();
        self.commit_edit();
        self.set_status(format!("Deleted \"{name}\" and its children"));
    }

    pub fn duplicate_selected(&mut self) {
        if let Some(copy) = self.scene.duplicate_entity(self.selected) {
            self.select(copy);
            self.commit_edit();
            self.set_status(format!("Duplicated entity as id {copy}"));
        }
    }

    pub fn select_player(&mut self) {
        let player = alt_core::find_player_entity(&self.scene);
        if self.scene.is_valid(player) {
            self.select(player);
            self.focus_selected();
            self.set_status(format!(
                "Selected player entity \"{}\"",
                self.scene.get_entity_name(player)
            ));
        } else {
            self.set_status("No player entity found (tag or name \"Player\")");
        }
    }

    pub fn create_entity(
        &mut self,
        name: String,
        position: Vec2,
        rotation: f32,
        scale: Vec2,
        texture: Option<String>,
        with_velocity: bool,
    ) -> Entity {
        let entity = self.spawn_entity(name, position, rotation, scale, texture, with_velocity);
        self.commit_edit();
        entity
    }

    /// Creates and selects an entity without recording a history step.
    ///
    /// Callers that add more components or hierarchy links to the new entity
    /// should call [`Self::commit_edit`] once after the whole operation.
    pub(crate) fn spawn_entity(
        &mut self,
        name: String,
        position: Vec2,
        rotation: f32,
        scale: Vec2,
        texture: Option<String>,
        with_velocity: bool,
    ) -> Entity {
        let entity = self.scene.create_entity();
        self.scene.set_entity_name(entity, name);
        self.scene.insert_transform(
            entity,
            Transform {
                position,
                rotation,
                scale,
            },
        );
        if let Some(texture) = texture {
            if !texture.trim().is_empty() {
                self.scene.set_texture(entity, texture);
            }
        }
        if with_velocity {
            self.scene.velocities.insert(entity, Velocity::default());
        }
        self.select(entity);
        entity
    }

    pub fn apply_texture(&mut self, entity: Entity, path: Option<String>) {
        if !self.scene.is_valid(entity) {
            return;
        }
        match path {
            Some(path) if !path.trim().is_empty() => {
                self.textures.invalidate(&path);
                self.scene.set_texture(entity, path);
            }
            _ => {
                self.scene.clear_texture(entity);
            }
        }
        self.commit_edit();
    }

    pub fn open_texture_dialog(&mut self, entity: Entity) {
        if !self.scene.is_valid(entity) {
            return;
        }
        let current = self
            .scene
            .sprites
            .get(&entity)
            .map(|sprite| sprite.texture_path.clone())
            .unwrap_or_default();
        self.texture_dialog = Some(TextureDialog::new(entity, current, self.base_path.clone()));
    }

    pub fn show_tab(&mut self, tab: Tab) {
        if let Some(path) = self.dock.find_tab(&tab) {
            let _ = self.dock.set_active_tab(path);
        } else {
            self.dock.push_to_focused_leaf(tab);
        }
    }

    // ------------------------------------------------------------------
    // UI
    // ------------------------------------------------------------------

    fn menu_bar(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("New Scene        Ctrl+N").clicked() {
                    self.request_action(PendingAction::NewScene);
                    ui.close();
                }
                if ui.button("Open Scene...    Ctrl+O").clicked() {
                    self.open_open_dialog();
                    ui.close();
                }
                if ui.button("Save             Ctrl+S").clicked() {
                    self.save_current();
                    ui.close();
                }
                if ui.button("Save As...   Ctrl+Shift+S").clicked() {
                    self.open_save_dialog();
                    ui.close();
                }
                ui.separator();
                if ui.button("Build Project... Ctrl+B").clicked() {
                    self.build.open = true;
                    ui.close();
                }
                ui.separator();
                if ui.button("Exit").clicked() {
                    self.request_action(PendingAction::Exit);
                    ui.close();
                }
            });

            ui.menu_button("Edit", |ui| {
                if ui
                    .add_enabled(
                        self.can_undo(),
                        egui::Button::new("Undo             Ctrl+Z"),
                    )
                    .clicked()
                {
                    self.undo();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.can_redo(),
                        egui::Button::new("Redo       Ctrl+Shift+Z"),
                    )
                    .clicked()
                {
                    self.redo();
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        self.scene.is_valid(self.selected),
                        egui::Button::new("Duplicate        Ctrl+D"),
                    )
                    .clicked()
                {
                    self.duplicate_selected();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.scene.is_valid(self.selected),
                        egui::Button::new("Delete              Del"),
                    )
                    .clicked()
                {
                    self.delete_selected();
                    ui.close();
                }
                ui.separator();
                if ui.button("Select Player").clicked() {
                    self.select_player();
                    ui.close();
                }
                if ui.button("Deselect").clicked() {
                    self.select(INVALID_ENTITY);
                    ui.close();
                }
            });

            ui.menu_button("GameObject", |ui| {
                if ui.button("Create Entity...").clicked() {
                    self.create_dialog = Some(CreateEntityDialog::new(self.base_path.clone()));
                    ui.close();
                }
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
            });

            ui.menu_button("Play", |ui| {
                let label = if self.is_playing() {
                    "Stop                F5"
                } else {
                    "Play                F5"
                };
                if ui.button(label).clicked() {
                    self.toggle_play();
                    ui.close();
                }
                if ui
                    .add_enabled(self.is_playing(), egui::Button::new("Focus Player"))
                    .clicked()
                {
                    self.focus_player();
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(!self.is_playing(), egui::Button::new("Select Player"))
                    .clicked()
                {
                    self.select_player();
                    ui.close();
                }
            });

            ui.menu_button("View", |ui| {
                for tab in Tab::ALL {
                    let present = self.dock.find_tab(&tab).is_some();
                    let label = if present {
                        RichText::new(tab.title()).color(Color32::from_rgb(130, 200, 255))
                    } else {
                        RichText::new(tab.title())
                    };
                    if ui.button(label).clicked() {
                        self.show_tab(tab);
                        ui.close();
                    }
                }
                ui.separator();
                if ui.button("Focus Selected       F").clicked() {
                    self.focus_selected();
                    ui.close();
                }
                if ui.button("Frame All").clicked() {
                    self.frame_view();
                    ui.close();
                }
                if ui.button("Reset Camera").clicked() {
                    self.camera = Camera::default();
                    ui.close();
                }
                ui.separator();
                if ui.button("Reset Layout").clicked() {
                    self.dock = default_dock();
                    ui.close();
                }
            });

            ui.menu_button("Help", |ui| {
                if ui.button("Keyboard Shortcuts").clicked() {
                    self.show_shortcuts = true;
                    ui.close();
                }
                if ui.button("About").clicked() {
                    self.show_about = true;
                    ui.close();
                }
            });
        });
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let file = self
                .scene_path
                .as_ref()
                .map(|path| {
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned()
                })
                .unwrap_or_else(|| {
                    format!(
                        "{}.alt_scene (unsaved)",
                        sanitize_file_name(&self.scene.name)
                    )
                });
            let modified = if self.modified { " *" } else { "" };
            ui.label(RichText::new(format!("{file}{modified}")).strong());
            ui.separator();
            if self.is_playing() {
                ui.label(RichText::new("PLAY").color(Color32::LIGHT_GREEN).strong());
                ui.separator();
            }
            ui.label(format!("Scene: {}", self.scene.name));
            ui.separator();
            ui.label(format!("Entities: {}", self.scene.entity_count()));
            ui.separator();
            ui.label(format!("Zoom: {:.0}%", self.camera.zoom * 100.0));
            ui.separator();
            ui.label(format!(
                "Mouse: {:.1}, {:.1}",
                self.mouse_world.x, self.mouse_world.y
            ));
            ui.separator();
            ui.label(&self.status);
        });
    }

    fn handle_shortcuts(&mut self, ctx: &Context) {
        let typing = ctx.memory(|memory| memory.focused().is_some());
        let allow_history =
            !ctx.text_edit_focused() && !self.is_playing() && !self.has_open_modal();
        let (save_as, save, open, new, build, duplicate, delete, focus, play, redo, undo) = ctx
            .input_mut(|input| {
                let redo = allow_history
                    && (input.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::Z)
                        || input.consume_key(Modifiers::CTRL, Key::Y));
                let undo = allow_history && input.consume_key(Modifiers::CTRL, Key::Z);
                (
                    input.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::S),
                    input.consume_key(Modifiers::CTRL, Key::S),
                    input.consume_key(Modifiers::CTRL, Key::O),
                    input.consume_key(Modifiers::CTRL, Key::N),
                    input.consume_key(Modifiers::CTRL, Key::B),
                    input.consume_key(Modifiers::CTRL, Key::D),
                    input.consume_key(Modifiers::NONE, Key::Delete),
                    input.consume_key(Modifiers::NONE, Key::F),
                    input.consume_key(Modifiers::NONE, Key::F5),
                    redo,
                    undo,
                )
            });

        if play {
            self.toggle_play();
        }
        if save_as {
            self.open_save_dialog();
        } else if save {
            self.save_current();
        }
        if open {
            self.open_open_dialog();
        }
        if new {
            self.request_action(PendingAction::NewScene);
        }
        if build {
            self.build.open = true;
        }
        if duplicate && !typing && !self.is_playing() {
            self.duplicate_selected();
        }
        if delete && !typing && !self.script_canvas_hovered && !self.is_playing() {
            self.delete_selected();
        }
        if focus && !typing {
            self.focus_selected();
        }
        if undo {
            self.undo();
        }
        if redo {
            self.redo();
        }

        if ctx.input(|input| input.viewport().close_requested())
            && !self.allow_close
            && self.modified
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.stop_play();
            self.pending = Some(PendingAction::Exit);
        }
    }
}

impl eframe::App for EditorApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.frame = self.frame.wrapping_add(1);
        let ctx = ui.ctx().clone();

        self.handle_shortcuts(&ctx);

        egui::Panel::top("alt-menu-bar")
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(26, 27, 31))
                    .inner_margin(egui::Margin::symmetric(6, 3)),
            )
            .show(ui, |ui| self.menu_bar(ui));

        egui::Panel::bottom("alt-status-bar")
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(26, 27, 31))
                    .inner_margin(egui::Margin::symmetric(8, 3)),
            )
            .show(ui, |ui| {
                ui.style_mut().override_text_style = Some(egui::TextStyle::Small);
                self.status_bar(ui);
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let mut dock = std::mem::replace(&mut self.dock, default_dock());
                {
                    let mut viewer = Viewer { app: self };
                    DockArea::new(&mut dock)
                        .style(Style::from_egui(ui.style().as_ref()))
                        .show_close_buttons(true)
                        .show_inside(ui, &mut viewer);
                }
                self.dock = dock;
            });

        self.dialogs_ui(&ctx);
        self.windows_ui(&ctx);

        if self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

struct Viewer<'a> {
    app: &'a mut EditorApp,
}

impl TabViewer for Viewer<'_> {
    type Tab = Tab;

    fn id(&mut self, tab: &mut Self::Tab) -> egui::Id {
        tab.id()
    }

    fn title(&mut self, tab: &mut Self::Tab) -> egui::WidgetText {
        RichText::new(tab.title())
            .font(FontId::proportional(13.0))
            .into()
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut Self::Tab) {
        match tab {
            Tab::Viewport => self.app.viewport_ui(ui),
            Tab::Hierarchy => self.app.hierarchy_ui(ui),
            Tab::Inspector => self.app.inspector_ui(ui),
            Tab::ContentBrowser => self.app.content_browser_ui(ui),
            Tab::Debug => self.app.debug_ui(ui),
            Tab::ScriptEditor => self.app.script_editor_ui(ui),
        }
    }

    fn is_closeable(&self, tab: &Self::Tab) -> bool {
        *tab != Tab::Viewport
    }

    fn scroll_bars(&self, _tab: &Self::Tab) -> [bool; 2] {
        [false, false]
    }
}

fn default_dock() -> DockState<Tab> {
    let mut dock = DockState::new(vec![Tab::Viewport]);
    {
        let tree = dock.main_surface_mut();
        let [main, _] = tree.split_left(NodeIndex::root(), 0.20, vec![Tab::Hierarchy, Tab::Debug]);
        let [main_top, _] = tree.split_below(main, 0.72, vec![Tab::ContentBrowser]);
        let _ = tree.split_right(main_top, 0.75, vec![Tab::Inspector, Tab::ScriptEditor]);
    }
    dock
}

pub fn sanitize_file_name(name: &str) -> String {
    let mut result: String = name
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect();
    while result.starts_with('_') {
        result.remove(0);
    }
    while result.ends_with('_') {
        result.pop();
    }
    if result.is_empty() {
        result = "scene".to_string();
    }
    result
}

pub fn scene_texture_label(base: &Path, path: &str) -> String {
    if path.is_empty() {
        return "(none)".to_string();
    }
    resources::resolve_path(base, path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}
