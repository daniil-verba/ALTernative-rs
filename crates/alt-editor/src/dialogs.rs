use crate::app::{EditorApp, PendingAction};
use alt_core::components::Vec2;
use alt_core::entity::Entity;
use alt_core::resources;
use alt_core::serialization;
use egui::{Color32, Context, Key, RichText};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileDialogMode {
    OpenScene,
    SaveScene,
    ImportTexture,
}

impl FileDialogMode {
    fn title(self) -> &'static str {
        match self {
            Self::OpenScene => "Open Scene",
            Self::SaveScene => "Save Scene As",
            Self::ImportTexture => "Import Texture",
        }
    }
}

pub struct FileDialog {
    pub mode: FileDialogMode,
    pub directory: PathBuf,
    pub file_name: String,
    pub selected: Option<PathBuf>,
    pub message: Option<String>,
}

enum FileAction {
    Open(PathBuf),
    Save(PathBuf),
    Import(PathBuf),
}

impl FileDialog {
    pub fn new(mode: FileDialogMode, directory: PathBuf, suggested_name: Option<String>) -> Self {
        Self {
            mode,
            directory,
            file_name: suggested_name.unwrap_or_default(),
            selected: None,
            message: None,
        }
    }

    fn show(&mut self, ctx: &Context, base: &Path) -> Option<FileAction> {
        let mut action = None;
        let mut cancel = false;

        let modal = egui::Modal::new(egui::Id::new("alt-file-dialog")).show(ctx, |ui| {
            ui.set_width(720.0);
            ui.heading(self.mode.title());
            ui.separator();

            ui.horizontal(|ui| {
                if ui.button("Up").clicked() {
                    if let Some(parent) = self.directory.parent() {
                        self.directory = parent.to_path_buf();
                        self.selected = None;
                    }
                }
                if ui.button("Scenes").clicked() {
                    self.directory = base.join("scenes");
                    self.selected = None;
                }
                if ui.button("Textures").clicked() {
                    self.directory = base.join("assets").join("textures");
                    self.selected = None;
                }
                if ui.button("Project Root").clicked() {
                    self.directory = base.to_path_buf();
                    self.selected = None;
                }
                ui.separator();
                ui.label(
                    RichText::new(self.directory.display().to_string())
                        .small()
                        .weak(),
                );
            });

            ui.separator();

            let mut directories = Vec::new();
            let mut files = Vec::new();
            if let Ok(entries) = fs::read_dir(&self.directory) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        directories.push(path);
                    } else if path.is_file() && self.matches_filter(&path) {
                        files.push(path);
                    }
                }
            }
            directories.sort_by_key(|path| path.file_name().map(|name| name.to_owned()));
            files.sort_by_key(|path| path.file_name().map(|name| name.to_owned()));

            egui::ScrollArea::vertical()
                .id_salt("alt-file-list")
                .max_height(360.0)
                .show(ui, |ui| {
                    for directory in &directories {
                        let name = resources::file_name(directory);
                        let response = ui.selectable_label(false, format!("[DIR]  {name}"));
                        if response.clicked() || response.double_clicked() {
                            self.directory = directory.clone();
                            self.selected = None;
                        }
                    }

                    for file in &files {
                        let name = resources::file_name(file);
                        let selected = self
                            .selected
                            .as_ref()
                            .map(|path| path == file)
                            .unwrap_or(false);
                        let response = ui.selectable_label(selected, name);
                        if response.clicked() {
                            self.selected = Some(file.clone());
                            if self.mode == FileDialogMode::SaveScene {
                                self.file_name = resources::file_stem(file);
                            }
                        }
                        if response.double_clicked() {
                            match self.mode {
                                FileDialogMode::OpenScene => {
                                    action = Some(FileAction::Open(file.clone()));
                                }
                                FileDialogMode::ImportTexture => {
                                    action = Some(FileAction::Import(file.clone()));
                                }
                                FileDialogMode::SaveScene => {
                                    action = Some(FileAction::Save(
                                        alt_core::serialization::with_scene_extension(file),
                                    ));
                                }
                            }
                        }
                    }

                    if directories.is_empty() && files.is_empty() {
                        ui.label(RichText::new("Directory is empty").weak());
                    }
                });

            if let Some(message) = &self.message {
                ui.label(RichText::new(message).color(Color32::LIGHT_RED));
            }

            ui.separator();
            ui.horizontal(|ui| {
                match self.mode {
                    FileDialogMode::OpenScene | FileDialogMode::ImportTexture => {
                        let enabled = self.selected.is_some();
                        if ui
                            .add_enabled(
                                enabled,
                                egui::Button::new(if self.mode == FileDialogMode::OpenScene {
                                    "Open"
                                } else {
                                    "Import"
                                }),
                            )
                            .clicked()
                        {
                            if let Some(selected) = self.selected.clone() {
                                action = Some(match self.mode {
                                    FileDialogMode::OpenScene => FileAction::Open(selected),
                                    FileDialogMode::ImportTexture => FileAction::Import(selected),
                                    FileDialogMode::SaveScene => unreachable!(),
                                });
                            }
                        }
                    }
                    FileDialogMode::SaveScene => {
                        ui.label("File name");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.file_name).desired_width(300.0),
                        );
                        if ui.button("Save").clicked() {
                            let trimmed = self.file_name.trim();
                            if trimmed.is_empty() {
                                self.message = Some("Enter a file name".to_string());
                            } else {
                                let path = self.directory.join(trimmed);
                                action = Some(FileAction::Save(
                                    alt_core::serialization::with_scene_extension(path),
                                ));
                            }
                        }
                    }
                }

                if ui.button("Cancel").clicked() {
                    cancel = true;
                }
            });
        });

        if cancel
            || modal.backdrop_response.clicked()
            || ctx.input(|input| input.key_pressed(Key::Escape))
        {
            return None;
        }

        action
    }

    fn matches_filter(&self, path: &Path) -> bool {
        match self.mode {
            FileDialogMode::OpenScene | FileDialogMode::SaveScene => path
                .to_string_lossy()
                .to_lowercase()
                .ends_with(serialization::SCENE_EXTENSION),
            FileDialogMode::ImportTexture => resources::is_texture_file(path),
        }
    }
}

pub struct CreateEntityDialog {
    pub name: String,
    pub position: Vec2,
    pub rotation: f32,
    pub scale: Vec2,
    pub texture: String,
    pub with_velocity: bool,
    pub base_path: PathBuf,
}

pub struct CreateRequest {
    pub name: String,
    pub position: Vec2,
    pub rotation: f32,
    pub scale: Vec2,
    pub texture: Option<String>,
    pub with_velocity: bool,
}

impl CreateEntityDialog {
    pub fn new(base_path: PathBuf) -> Self {
        Self {
            name: "New Entity".to_string(),
            position: Vec2::ZERO,
            rotation: 0.0,
            scale: Vec2::ONE,
            texture: String::new(),
            with_velocity: false,
            base_path,
        }
    }

    fn show(&mut self, ctx: &Context) -> Option<CreateRequest> {
        let mut request = None;
        let mut cancel = false;

        let modal = egui::Modal::new(egui::Id::new("alt-create-entity")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.heading("Create Entity");
            ui.separator();

            egui::Grid::new("alt-create-grid")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Name");
                    ui.text_edit_singleline(&mut self.name);
                    ui.end_row();

                    ui.label("Position");
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut self.position.x).speed(1.0));
                        ui.add(egui::DragValue::new(&mut self.position.y).speed(1.0));
                    });
                    ui.end_row();

                    ui.label("Rotation");
                    ui.add(
                        egui::DragValue::new(&mut self.rotation)
                            .speed(1.0)
                            .suffix(" deg"),
                    );
                    ui.end_row();

                    ui.label("Scale");
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut self.scale.x).speed(0.01));
                        ui.add(egui::DragValue::new(&mut self.scale.y).speed(0.01));
                    });
                    ui.end_row();

                    ui.label("Texture");
                    ui.vertical(|ui| {
                        let mut selected_label = if self.texture.is_empty() {
                            "(none)".to_string()
                        } else {
                            resources::file_name(&self.texture)
                        };
                        egui::ComboBox::from_id_salt("alt-create-texture")
                            .selected_text(selected_label.clone())
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_label(self.texture.is_empty(), "(none)")
                                    .clicked()
                                {
                                    self.texture.clear();
                                }
                                let directory = self.base_path.join("assets").join("textures");
                                for texture in resources::scan_textures(&directory) {
                                    let name = resources::file_name(&texture);
                                    let path = format!("assets/textures/{name}");
                                    if ui.selectable_label(self.texture == path, &name).clicked() {
                                        self.texture = path.clone();
                                        selected_label = name;
                                    }
                                }
                            });
                        ui.add(
                            egui::TextEdit::singleline(&mut self.texture)
                                .hint_text("assets/textures/hero.png")
                                .desired_width(f32::INFINITY),
                        );
                    });
                    ui.end_row();
                });

            ui.checkbox(&mut self.with_velocity, "Add velocity component");
            ui.separator();

            ui.horizontal(|ui| {
                if ui.button("Create").clicked() {
                    request = Some(CreateRequest {
                        name: self.name.trim().to_string(),
                        position: self.position,
                        rotation: self.rotation,
                        scale: self.scale,
                        texture: if self.texture.trim().is_empty() {
                            None
                        } else {
                            Some(self.texture.trim().to_string())
                        },
                        with_velocity: self.with_velocity,
                    });
                }
                if ui.button("Cancel").clicked() {
                    cancel = true;
                }
            });
        });

        if cancel
            || modal.backdrop_response.clicked()
            || ctx.input(|input| input.key_pressed(Key::Escape))
        {
            return None;
        }
        request
    }
}

pub struct TextureDialog {
    pub entity: Entity,
    pub path: String,
    pub base_path: PathBuf,
    pub apply: bool,
    pub clear: bool,
}

impl TextureDialog {
    pub fn new(entity: Entity, path: String, base_path: PathBuf) -> Self {
        Self {
            entity,
            path,
            base_path,
            apply: false,
            clear: false,
        }
    }

    fn show(&mut self, ctx: &Context, textures: &mut alt_gfx::TextureCache) {
        let directory = self.base_path.join("assets").join("textures");
        let available = resources::scan_textures(&directory);
        let mut cancel = false;

        let modal = egui::Modal::new(egui::Id::new("alt-texture-dialog")).show(ctx, |ui| {
            ui.set_width(620.0);
            ui.heading("Select Texture");
            ui.separator();

            ui.label("Path");
            ui.add(
                egui::TextEdit::singleline(&mut self.path)
                    .hint_text("assets/textures/hero.png")
                    .desired_width(f32::INFINITY),
            );

            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt("alt-texture-grid")
                .max_height(360.0)
                .show(ui, |ui| {
                    let thumb = 88.0;
                    ui.horizontal_wrapped(|ui| {
                        for texture_path in &available {
                            let name = resources::file_name(texture_path);
                            let relative = format!("assets/textures/{name}");
                            let selected = self.path == relative;
                            ui.allocate_ui(egui::vec2(thumb + 28.0, thumb + 42.0), |ui| {
                                ui.vertical(|ui| {
                                    let image = textures.get(ctx, &relative).map(|entry| {
                                        let scale = (thumb / entry.size.x)
                                            .min(thumb / entry.size.y)
                                            .min(1.0);
                                        let size =
                                            egui::vec2(entry.size.x * scale, entry.size.y * scale);
                                        egui::Image::new(egui::load::SizedTexture::new(
                                            entry.handle.id(),
                                            size,
                                        ))
                                        .sense(egui::Sense::click())
                                    });

                                    let response = if let Some(image) = image {
                                        ui.add(image)
                                    } else {
                                        ui.add_sized(
                                            [thumb, thumb],
                                            egui::Button::new("No preview"),
                                        )
                                    };
                                    if response.clicked() {
                                        self.path = relative.clone();
                                    }
                                    if ui
                                        .selectable_label(selected, RichText::new(&name).small())
                                        .clicked()
                                    {
                                        self.path = relative.clone();
                                    }
                                });
                            });
                        }
                    });
                });

            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Apply").clicked() {
                    self.apply = true;
                }
                if ui.button("Clear").clicked() {
                    self.clear = true;
                }
                if ui.button("Cancel").clicked() {
                    cancel = true;
                }
            });
        });

        if cancel || modal.backdrop_response.clicked() {
            self.apply = false;
            self.clear = false;
            // Signal the caller to drop the dialog by clearing the path sentinel.
            self.entity = alt_core::entity::INVALID_ENTITY;
        }
    }
}

impl EditorApp {
    pub fn dialogs_ui(&mut self, ctx: &Context) {
        self.create_dialog_ui(ctx);
        self.texture_dialog_ui(ctx);
        self.file_dialog_ui(ctx);
        self.build_dialog_ui(ctx);
        self.pending_action_ui(ctx);
    }

    fn create_dialog_ui(&mut self, ctx: &Context) {
        let Some(mut dialog) = self.create_dialog.take() else {
            return;
        };
        let request = dialog.show(ctx);
        if let Some(request) = request {
            let name = if request.name.is_empty() {
                "New Entity".to_string()
            } else {
                request.name
            };
            let entity = self.create_entity(
                name,
                request.position,
                request.rotation,
                request.scale,
                request.texture,
                request.with_velocity,
            );
            self.set_status(format!("Created entity {entity}"));
        } else {
            self.create_dialog = Some(dialog);
        }
    }

    fn texture_dialog_ui(&mut self, ctx: &Context) {
        let Some(mut dialog) = self.texture_dialog.take() else {
            return;
        };
        dialog.show(ctx, &mut self.textures);
        if dialog.apply {
            let path = dialog.path.trim().to_string();
            self.apply_texture(dialog.entity, Some(path));
            self.set_status("Texture updated");
        } else if dialog.clear {
            self.apply_texture(dialog.entity, None);
            self.set_status("Texture cleared");
        } else if dialog.entity != alt_core::entity::INVALID_ENTITY {
            self.texture_dialog = Some(dialog);
        }
    }

    fn file_dialog_ui(&mut self, ctx: &Context) {
        let Some(mut dialog) = self.file_dialog.take() else {
            return;
        };
        let action = dialog.show(ctx, &self.base_path);
        match action {
            Some(FileAction::Open(path)) => {
                self.request_action(PendingAction::OpenScene(path));
            }
            Some(FileAction::Save(path)) => {
                if self.save_to(path) {
                    self.content.refresh();
                    if let Some(action) = self.after_save_action.take() {
                        self.perform_action(action);
                    }
                } else {
                    self.file_dialog = Some(dialog);
                }
            }
            Some(FileAction::Import(path)) => {
                self.import_texture(&path);
                self.file_dialog = Some(dialog);
            }
            None => {}
        }
    }

    fn import_texture(&mut self, source: &Path) {
        let directory = self.base_path.join("assets").join("textures");
        if let Err(error) = fs::create_dir_all(&directory) {
            self.set_status(format!("Failed to create texture directory: {error}"));
            return;
        }

        let file_name = source
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "texture.png".to_string());
        let stem = Path::new(&file_name)
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| "texture".to_string());
        let extension = Path::new(&file_name)
            .extension()
            .map(|extension| extension.to_string_lossy().into_owned())
            .unwrap_or_else(|| "png".to_string());

        let mut target = directory.join(&file_name);
        let mut counter = 1;
        while target.exists() {
            target = directory.join(format!("{stem}_{counter}.{extension}"));
            counter += 1;
        }

        match fs::copy(source, &target) {
            Ok(_) => {
                self.textures
                    .invalidate(&format!("assets/textures/{}", file_name));
                self.content.refresh();
                self.set_status(format!(
                    "Imported texture {}",
                    target.file_name().unwrap_or_default().to_string_lossy()
                ));
            }
            Err(error) => {
                self.set_status(format!("Import failed: {error}"));
            }
        }
    }

    fn build_dialog_ui(&mut self, ctx: &Context) {
        let request = self.build.show(ctx, &self.base_path);
        if let Some(request) = request {
            self.run_build(&request);
        }
    }

    fn pending_action_ui(&mut self, ctx: &Context) {
        let Some(action) = self.pending.clone() else {
            return;
        };

        enum Decision {
            Save,
            Discard,
            Cancel,
        }
        let mut decision = None;

        let modal = egui::Modal::new(egui::Id::new("alt-unsaved-dialog")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.heading("Unsaved Changes");
            ui.label(format!(
                "The scene \"{}\" has unsaved changes.",
                self.scene.name
            ));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Save and continue").clicked() {
                    decision = Some(Decision::Save);
                }
                if ui.button("Discard changes").clicked() {
                    decision = Some(Decision::Discard);
                }
                if ui.button("Cancel").clicked() {
                    decision = Some(Decision::Cancel);
                }
            });
        });

        if modal.backdrop_response.clicked() || ctx.input(|input| input.key_pressed(Key::Escape)) {
            decision = Some(Decision::Cancel);
        }

        match decision {
            Some(Decision::Save) => {
                if let Some(path) = self.scene_path.clone() {
                    if self.save_to(path) {
                        self.pending = None;
                        self.perform_action(action);
                    }
                } else {
                    self.pending = None;
                    self.after_save_action = Some(action);
                    self.open_save_dialog();
                }
            }
            Some(Decision::Discard) => {
                self.pending = None;
                self.modified = false;
                self.perform_action(action);
            }
            Some(Decision::Cancel) => {
                self.pending = None;
            }
            None => {}
        }
    }

    pub fn windows_ui(&mut self, ctx: &Context) {
        if self.show_about {
            egui::Window::new("About ALTernative Engine")
                .open(&mut self.show_about)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.heading("ALTernative Engine");
                    ui.label("A Rust rewrite of the ALTernative 2D game engine.");
                    ui.label("Rendering: egui / eframe");
                    ui.label("Scene format: .alt_scene (JSON)");
                    ui.separator();
                    ui.label("Controls: middle mouse pans, mouse wheel zooms, left click selects.");
                });
        }

        if self.show_shortcuts {
            egui::Window::new("Keyboard Shortcuts")
                .open(&mut self.show_shortcuts)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    let shortcuts = [
                        ("Ctrl+N", "New scene"),
                        ("Ctrl+O", "Open scene"),
                        ("Ctrl+S", "Save scene"),
                        ("Ctrl+Shift+S", "Save scene as"),
                        ("Ctrl+B", "Build project"),
                        ("Ctrl+Z", "Undo"),
                        ("Ctrl+Shift+Z / Ctrl+Y", "Redo"),
                        ("F5", "Play / stop play mode"),
                        ("Ctrl+D", "Duplicate selected entity"),
                        ("Delete", "Delete selected entity"),
                        ("F", "Focus selected entity"),
                        ("Middle mouse drag", "Pan viewport"),
                        ("Mouse wheel", "Zoom viewport"),
                    ];
                    egui::Grid::new("alt-shortcuts-grid")
                        .num_columns(2)
                        .spacing([20.0, 4.0])
                        .show(ui, |ui| {
                            for (keys, description) in shortcuts {
                                ui.label(RichText::new(keys).strong());
                                ui.label(description);
                                ui.end_row();
                            }
                        });
                });
        }
    }
}
