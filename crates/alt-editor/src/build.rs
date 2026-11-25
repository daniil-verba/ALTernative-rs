use crate::app::{sanitize_file_name, EditorApp};
use alt_core::resources;
use alt_core::write_project_config;
use egui::{Context, RichText};
use std::fs;
use std::path::{Path, PathBuf};

pub struct BuildDialog {
    pub open: bool,
    pub project_name: String,
    pub output_path: String,
    pub log: String,
    pub error: Option<String>,
    pub last_output: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub struct BuildRequest {
    pub output_path: String,
    pub project_name: String,
}

impl BuildDialog {
    pub fn new(base: &Path) -> Self {
        let default_name = base
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !name.is_empty() && name != "ALTernative-rs")
            .unwrap_or_else(|| "MyProject".to_string());
        Self {
            open: false,
            project_name: sanitize_file_name(&default_name),
            output_path: format!("builds/{}", sanitize_file_name(&default_name)),
            log: String::new(),
            error: None,
            last_output: None,
        }
    }

    pub fn show(&mut self, ctx: &Context, base: &Path) -> Option<BuildRequest> {
        if !self.open {
            return None;
        }

        let mut request = None;
        let resolved = if Path::new(&self.output_path).is_absolute() {
            PathBuf::from(&self.output_path)
        } else {
            base.join(&self.output_path)
        };

        let modal = egui::Modal::new(egui::Id::new("alt-build-modal")).show(ctx, |ui| {
            ui.set_width(600.0);
            ui.heading("Build Project");
            ui.separator();

            egui::Grid::new("alt-build-grid")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Project name");
                    ui.text_edit_singleline(&mut self.project_name);
                    ui.end_row();

                    ui.label("Output folder");
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.output_path)
                                .desired_width(360.0),
                        );
                        if ui.button("Default").clicked() {
                            self.output_path = format!(
                                "builds/{}",
                                sanitize_file_name(&self.project_name)
                            );
                        }
                    });
                    ui.end_row();

                    ui.label("");
                    ui.label(
                        RichText::new(format!("Resolved: {}", resolved.display()))
                            .small()
                            .weak(),
                    );
                    ui.end_row();
                });

            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "The player binary is copied from target/release, target/debug or next to the editor.",
                )
                .small()
                .weak(),
            );

            ui.horizontal(|ui| {
                if ui
                    .add(egui::Button::new("Build").min_size(egui::vec2(100.0, 28.0)))
                    .clicked()
                {
                    request = Some(BuildRequest {
                        output_path: self.output_path.clone(),
                        project_name: self.project_name.clone(),
                    });
                }
                if ui
                    .add(egui::Button::new("Close").min_size(egui::vec2(100.0, 28.0)))
                    .clicked()
                {
                    self.open = false;
                }
            });

            ui.separator();

            if let Some(error) = &self.error {
                ui.label(RichText::new("Build failed").color(egui::Color32::LIGHT_RED).strong());
                ui.label(RichText::new(error).color(egui::Color32::LIGHT_RED));
                ui.separator();
            } else if let Some(output) = &self.last_output {
                ui.label(
                    RichText::new(format!("Build output: {}", output.display()))
                        .color(egui::Color32::LIGHT_GREEN)
                        .strong(),
                );
                ui.separator();
            }

            ui.label("Build log");
            egui::ScrollArea::vertical()
                .id_salt("alt-build-log")
                .max_height(260.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.log.as_str())
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace),
                    );
                });
        });

        if modal.backdrop_response.clicked() {
            self.open = false;
        }

        request
    }
}

pub struct BuildResult {
    pub log: String,
    pub error: Option<String>,
    pub output: Option<PathBuf>,
}

impl EditorApp {
    pub fn run_build(&mut self, request: &BuildRequest) {
        // Build from the authored scene, never from a temporary play session.
        self.stop_play();
        self.build.error = None;
        self.build.last_output = None;

        if let Err(error) = self.save_before_build() {
            self.build.log = format!("Build aborted: {error}\n");
            self.build.error = Some(error.clone());
            self.set_status(format!("Build failed: {error}"));
            return;
        }

        let scene_path = match self.scene_path.clone() {
            Some(path) => path,
            None => {
                let error = "The current scene could not be saved".to_string();
                self.build.log = format!("Build aborted: {error}\n");
                self.build.error = Some(error);
                return;
            }
        };
        let start_scene = scene_path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| "main".to_string());

        let result = build_project(
            &self.base_path,
            &request.output_path,
            &request.project_name,
            &start_scene,
        );

        self.build.log = result.log;
        self.build.error = result.error;
        self.build.last_output = result.output.clone();

        match &self.build.error {
            Some(error) => self.set_status(format!("Build failed: {error}")),
            None => {
                let output = self
                    .build
                    .last_output
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_default();
                self.set_status(format!("Build complete: {output}"));
            }
        }
    }

    fn save_before_build(&mut self) -> Result<(), String> {
        let scenes = self.base_path.join("scenes");
        let target = match self.scene_path.as_ref() {
            Some(path) if path.parent() == Some(scenes.as_path()) => path.clone(),
            Some(path) => {
                let stem = path
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_else(|| sanitize_file_name(&self.scene.name));
                scenes.join(format!("{stem}.alt_scene"))
            }
            None => scenes.join(format!(
                "{}.alt_scene",
                sanitize_file_name(&self.scene.name)
            )),
        };

        let written = alt_core::save_scene(&self.scene, &target)?;
        self.scene_path = Some(written);
        self.modified = false;
        Ok(())
    }
}

pub fn build_project(
    base: &Path,
    output_path: &str,
    project_name: &str,
    start_scene: &str,
) -> BuildResult {
    let mut log = String::new();
    let finish = |mut log: String, error: Option<String>, output: Option<PathBuf>| {
        if error.is_some() {
            log.push_str("\nBuild failed.\n");
        } else {
            log.push_str("\nBuild completed successfully.\n");
        }
        BuildResult { log, error, output }
    };

    log.push_str("=== ALTernative Engine Build ===\n");
    log.push_str(&format!("Project: {project_name}\n"));
    log.push_str(&format!("Start scene: {start_scene}\n"));

    let safe_name = sanitize_file_name(project_name);
    if safe_name.is_empty() {
        return finish(log, Some("Project name is empty".to_string()), None);
    }

    let output = if Path::new(output_path).is_absolute() {
        PathBuf::from(output_path)
    } else {
        base.join(output_path)
    };
    log.push_str(&format!("Output: {}\n\n", output.display()));

    if let Err(error) = fs::create_dir_all(&output) {
        return finish(
            log,
            Some(format!("Failed to create {}: {error}", output.display())),
            None,
        );
    }

    let scenes_source = base.join("scenes");
    let scenes_target = output.join("scenes");
    if let Err(error) = fs::create_dir_all(&scenes_target) {
        return finish(
            log,
            Some(format!(
                "Failed to create {}: {error}",
                scenes_target.display()
            )),
            None,
        );
    }

    log.push_str("Copying scenes...\n");
    let scenes = resources::scan_scenes(&scenes_source);
    if scenes.is_empty() {
        return finish(
            log,
            Some(format!(
                "No .alt_scene files found in {}",
                scenes_source.display()
            )),
            None,
        );
    }
    let mut found_start = false;
    for scene in &scenes {
        if scene
            .file_stem()
            .map(|stem| stem.to_string_lossy() == start_scene)
            .unwrap_or(false)
        {
            found_start = true;
        }
        let file_name = scene.file_name().unwrap_or_default();
        if let Err(error) = fs::copy(scene, scenes_target.join(file_name)) {
            return finish(
                log,
                Some(format!("Failed to copy {}: {error}", scene.display())),
                None,
            );
        }
        log.push_str(&format!("  {}\n", file_name.to_string_lossy()));
    }
    if !found_start {
        return finish(
            log,
            Some(format!(
                "Start scene \"{start_scene}\" was not found in {}",
                scenes_source.display()
            )),
            None,
        );
    }

    log.push_str("Copying assets...\n");
    let assets_source = base.join("assets");
    let assets_target = output.join("assets");
    if assets_source.exists() {
        let mut copied = 0usize;
        if let Err(error) = copy_dir_all(&assets_source, &assets_target, &mut copied) {
            return finish(log, Some(error), None);
        }
        log.push_str(&format!("  {copied} file(s) copied.\n"));
    } else {
        log.push_str("  assets directory not found (skipped).\n");
    }

    if let Err(error) = write_project_config(&output, start_scene) {
        return finish(log, Some(error), None);
    }
    log.push_str("Generated project.alt_config\n");

    log.push_str("Copying player executable...\n");
    let player = match find_player_binary(base) {
        Some(path) => path,
        None => {
            return finish(
                log,
                Some(
                    "Player executable not found. Build it first with:\n  cargo build -p alt-player --release\nSearched target/release, target/debug and the editor directory.".to_string(),
                ),
                None,
            );
        }
    };
    let exe_suffix = if cfg!(windows) { ".exe" } else { "" };
    let target_exe = output.join(format!("{safe_name}{exe_suffix}"));
    if let Err(error) = fs::copy(&player, &target_exe) {
        return finish(
            log,
            Some(format!(
                "Failed to copy {} to {}: {error}",
                player.display(),
                target_exe.display()
            )),
            None,
        );
    }
    log.push_str(&format!(
        "  {} -> {}\n",
        player.display(),
        target_exe.display()
    ));

    finish(log, None, Some(output))
}

fn copy_dir_all(source: &Path, target: &Path, copied: &mut usize) -> Result<(), String> {
    fs::create_dir_all(target)
        .map_err(|error| format!("Failed to create {}: {error}", target.display()))?;

    let entries = fs::read_dir(source)
        .map_err(|error| format!("Failed to read {}: {error}", source.display()))?;

    for entry in entries.flatten() {
        let path = entry.path();
        let destination = target.join(entry.file_name());
        if path.is_dir() {
            copy_dir_all(&path, &destination, copied)?;
        } else if path.is_file() {
            fs::copy(&path, &destination).map_err(|error| {
                format!(
                    "Failed to copy {} to {}: {error}",
                    path.display(),
                    destination.display()
                )
            })?;
            *copied += 1;
        }
    }
    Ok(())
}

fn find_player_binary(base: &Path) -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        "alt-player.exe"
    } else {
        "alt-player"
    };

    if let Ok(path) = std::env::var("ALT_PLAYER_PATH") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }

    let mut candidates = Vec::new();
    if let Ok(current) = std::env::current_exe() {
        if let Some(dir) = current.parent() {
            candidates.push(dir.join(exe_name));
        }
    }
    candidates.push(base.join("target").join("release").join(exe_name));
    candidates.push(base.join("target").join("debug").join(exe_name));

    candidates.into_iter().find(|path| path.is_file())
}
