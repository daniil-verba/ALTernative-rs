use crate::app::{EditorApp, PendingAction};
use crate::dialogs::{FileDialog, FileDialogMode};
use alt_core::components::Vec2;
use alt_core::resources;
use egui::{RichText, Sense, Ui};
use std::path::{Path, PathBuf};

/// Persistent UI state of the content browser.
pub struct ContentBrowserState {
    pub base_path: PathBuf,
    pub search: String,
    pub selected_texture: Option<PathBuf>,
    pub selected_scene: Option<PathBuf>,
    textures: Vec<PathBuf>,
    scenes: Vec<PathBuf>,
}

impl ContentBrowserState {
    pub fn new(base_path: impl Into<PathBuf>) -> Self {
        let base_path = base_path.into();
        let mut state = Self {
            base_path,
            search: String::new(),
            selected_texture: None,
            selected_scene: None,
            textures: Vec::new(),
            scenes: Vec::new(),
        };
        state.refresh();
        state
    }

    pub fn refresh(&mut self) {
        self.textures = resources::scan_textures(self.base_path.join("assets").join("textures"));
        self.scenes = resources::scan_scenes(self.base_path.join("scenes"));

        if let Some(path) = &self.selected_texture {
            if !self.textures.contains(path) {
                self.selected_texture = None;
            }
        }
        if let Some(path) = &self.selected_scene {
            if !self.scenes.contains(path) {
                self.selected_scene = None;
            }
        }
    }
}

impl EditorApp {
    pub fn content_browser_ui(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button("Refresh").clicked() {
                self.content.refresh();
                self.set_status("Content browser refreshed");
            }
            if ui.button("Import Texture...").clicked() {
                self.file_dialog = Some(FileDialog::new(
                    FileDialogMode::ImportTexture,
                    self.base_path.join("assets").join("textures"),
                    None,
                ));
            }
            ui.separator();
            ui.label(
                RichText::new(format!(
                    "{} textures, {} scenes",
                    self.content.textures.len(),
                    self.content.scenes.len()
                ))
                .weak(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.content.search)
                        .hint_text("Search")
                        .desired_width(140.0),
                );
            });
        });
        ui.separator();

        let search = self.content.search.trim().to_lowercase();
        let textures: Vec<PathBuf> = self
            .content
            .textures
            .iter()
            .filter(|path| matches_search(path, &search))
            .cloned()
            .collect();
        let scenes: Vec<PathBuf> = self
            .content
            .scenes
            .iter()
            .filter(|path| matches_search(path, &search))
            .cloned()
            .collect();

        let mut create_from_texture = None;
        let mut open_scene = None;

        egui::ScrollArea::vertical()
            .id_salt("alt-content-browser")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.label(RichText::new("Textures").strong());
                if textures.is_empty() {
                    ui.label(RichText::new("No textures found").weak());
                } else {
                    ui.horizontal_wrapped(|ui| {
                        for path in &textures {
                            let selected = self.content.selected_texture.as_ref() == Some(path);
                            let name = resources::file_name(path);
                            let display_path = path.to_string_lossy().into_owned();

                            ui.allocate_ui_with_layout(
                                egui::vec2(104.0, 104.0),
                                egui::Layout::top_down(egui::Align::Center),
                                |ui| {
                                    let image = self.textures.get(ui.ctx(), &display_path);
                                    let response = if let Some(texture) = image {
                                        let size = texture.size;
                                        let scale = (72.0 / size.x.max(size.y).max(1.0)).min(1.0);
                                        let display_size = size * scale;
                                        ui.add(
                                            egui::Image::new((
                                                texture.handle.id(),
                                                egui::vec2(display_size.x, display_size.y),
                                            ))
                                            .sense(Sense::click()),
                                        )
                                    } else {
                                        ui.add_sized([72.0, 72.0], egui::Button::new("?"))
                                    };

                                    ui.add(
                                        egui::Label::new(RichText::new(&name).small().color(
                                            if selected {
                                                egui::Color32::from_rgb(130, 200, 255)
                                            } else {
                                                ui.visuals().text_color()
                                            },
                                        ))
                                        .truncate(),
                                    )
                                    .on_hover_text(path.display().to_string());

                                    if response.double_clicked() {
                                        create_from_texture = Some(path.clone());
                                    } else if response.clicked() {
                                        self.content.selected_texture = Some(path.clone());
                                    }
                                },
                            );
                        }
                    });
                }

                ui.add_space(8.0);
                ui.label(RichText::new("Scenes").strong());
                if scenes.is_empty() {
                    ui.label(RichText::new("No scenes found").weak());
                } else {
                    ui.horizontal_wrapped(|ui| {
                        for path in &scenes {
                            let name = resources::file_stem(path);
                            let selected = self.content.selected_scene.as_ref() == Some(path);
                            let button = ui.selectable_label(selected, format!("{name}.alt_scene"));
                            if button.double_clicked() {
                                open_scene = Some(path.clone());
                            } else if button.clicked() {
                                self.content.selected_scene = Some(path.clone());
                            }
                        }
                    });
                }
            });

        if let Some(path) = create_from_texture {
            self.create_sprite_from_texture(&path);
        }
        if let Some(path) = open_scene {
            self.request_action(PendingAction::OpenScene(path));
        }
    }

    fn create_sprite_from_texture(&mut self, path: &Path) {
        let name = resources::file_stem(path);
        let relative = path
            .strip_prefix(&self.base_path)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let entity = self.create_entity(
            name,
            self.camera.center,
            0.0,
            Vec2::ONE,
            Some(relative),
            false,
        );
        self.content.selected_texture = Some(path.to_path_buf());
        self.set_status(format!("Created sprite entity {entity}"));
    }
}

fn matches_search(path: &Path, search: &str) -> bool {
    search.is_empty()
        || path
            .file_name()
            .map(|name| name.to_string_lossy().to_lowercase().contains(search))
            .unwrap_or(false)
}
