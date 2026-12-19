//! Runtime player for exported ALTernative projects.
//!
//! Loads `project.alt_config`, opens the start scene and runs a small eframe
//! application that renders the scene with the shared `alt-gfx` painter.
//! Gameplay systems live in `alt-core`.

use alt_core::components::Vec2;
use alt_core::entity::{Entity, INVALID_ENTITY};
use alt_core::systems::{drive_entity, find_player_entity, MovementInput};
use alt_core::{load_project_config, Scene};
use alt_gfx::{paint_scene, Camera, PaintInput, PaintSettings, TextureCache, VisibilityMode};
use eframe::egui;
use egui::{Key, Sense};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

const PLAYER_SPEED: f32 = 300.0;
const MAX_FRAME_TIME: f32 = 0.1;
const FIXED_STEP: f32 = 1.0 / 60.0;
const MAX_STEPS_PER_FRAME: u32 = 5;

fn main() {
    if let Err(error) = run() {
        eprintln!("alt-player: {error}");
        std::process::exit(1);
    }
}

/// Picks the rendering backend.
///
/// OpenGL (glow) is the default because wgpu may fail to configure a surface on
/// hybrid-GPU Wayland systems. Set `ALT_RENDERER=wgpu` to opt back in.
fn renderer() -> eframe::Renderer {
    match std::env::var("ALT_RENDERER") {
        Ok(value) if value.eq_ignore_ascii_case("wgpu") => eframe::Renderer::Wgpu,
        _ => eframe::Renderer::Glow,
    }
}

fn run() -> Result<(), String> {
    let args = parse_args(std::env::args().skip(1))?;
    if args.help {
        print_usage();
        return Ok(());
    }

    let log = Log::new(args.log.clone());
    log.write("alt-player starting");
    let result = run_with_args(args, &log);
    if let Err(error) = &result {
        log.write(&format!("error: {error}"));
    }
    result
}

fn run_with_args(args: PlayerArgs, log: &Log) -> Result<(), String> {
    let project_dir = args.project.clone().unwrap_or_else(|| PathBuf::from("."));
    let scene_name = match args.scene.clone() {
        Some(scene) => scene,
        None => {
            load_project_config(&project_dir)
                .map_err(|error| format!("cannot load project config: {error}"))?
                .start_scene
        }
    };
    log.write(&format!(
        "project: {}, scene: {}",
        project_dir.display(),
        scene_name
    ));

    let scene_path = project_dir
        .join("scenes")
        .join(format!("{scene_name}.alt_scene"));
    let scene = match alt_core::load_scene(&scene_path) {
        Ok(scene) => scene,
        Err(error) => {
            let message = format!(
                "failed to load {}: {error}. Starting with an empty scene.",
                scene_path.display()
            );
            eprintln!("alt-player: {message}");
            log.write(&message);
            Scene::new("Empty Scene")
        }
    };

    let player = find_player_entity(&scene);
    log.write(&format!(
        "loaded {} ({} entities), player: {}",
        scene.name,
        scene.entity_count(),
        if scene.is_valid(player) {
            format!("\"{}\" (id {})", scene.get_entity_name(player), player)
        } else {
            "none".to_string()
        }
    ));

    let camera = frame_camera(&scene);
    let textures = TextureCache::new(project_dir.clone());
    let title = format!("ALTernative Player — {}", scene.name);

    let app = PlayerApp {
        scene,
        camera,
        textures,
        paint: PaintSettings {
            show_grid: false,
            show_bounds: false,
            show_colliders: false,
            visibility: VisibilityMode::Game,
            background: egui::Color32::from_rgb(24, 25, 30),
            ..PaintSettings::default()
        },
        player,
        accumulator: 0.0,
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title)
            .with_inner_size([1280.0, 720.0])
            .with_min_inner_size([320.0, 240.0])
            .with_fullscreen(args.fullscreen),
        renderer: renderer(),
        ..Default::default()
    };

    eframe::run_native(
        "ALTernative Player",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(app))
        }),
    )
    .map_err(|error| error.to_string())
}

struct PlayerApp {
    scene: Scene,
    camera: Camera,
    textures: TextureCache,
    paint: PaintSettings,
    player: Entity,
    accumulator: f32,
}

impl PlayerApp {
    fn control_player(&mut self, ui: &egui::Ui) {
        let input = movement_input(ui);
        drive_entity(&mut self.scene, self.player, input, PLAYER_SPEED);
    }

    fn simulate(&mut self, frame_time: f32) {
        self.accumulator = (self.accumulator + frame_time).min(MAX_FRAME_TIME);
        let mut steps = 0;
        while self.accumulator >= FIXED_STEP && steps < MAX_STEPS_PER_FRAME {
            alt_core::movement_update(&mut self.scene, FIXED_STEP);
            self.accumulator -= FIXED_STEP;
            steps += 1;
        }
        if steps == MAX_STEPS_PER_FRAME {
            self.accumulator = 0.0;
        }
    }
}

fn movement_input(ui: &egui::Ui) -> MovementInput {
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

impl eframe::App for PlayerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if ui.input(|input| input.key_pressed(Key::Escape)) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }

        let frame_time = ui.input(|input| input.stable_dt).clamp(0.0, MAX_FRAME_TIME);
        self.control_player(ui);
        self.simulate(frame_time);

        // Keep the player centered; scenes with no player keep the framed camera.
        if self.scene.is_valid(self.player) {
            self.camera.center = self.scene.world_position(self.player);
        }

        let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::hover());
        let viewport = response.rect;
        let input = PaintInput {
            scene: &self.scene,
            camera: &self.camera,
            settings: &self.paint,
            selected: INVALID_ENTITY,
            hovered: INVALID_ENTITY,
            mouse_world: None,
            draw_mouse: false,
        };
        paint_scene(&painter, viewport, ui.ctx(), &mut self.textures, &input);

        ui.ctx().request_repaint();
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct PlayerArgs {
    project: Option<PathBuf>,
    scene: Option<String>,
    log: Option<PathBuf>,
    fullscreen: bool,
    help: bool,
}

/// Minimal append-only logger; logging failures never stop the game.
struct Log {
    path: Option<PathBuf>,
}

impl Log {
    fn new(path: Option<PathBuf>) -> Self {
        Self { path }
    }

    fn write(&self, message: &str) {
        let Some(path) = &self.path else {
            return;
        };
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{message}");
        }
    }
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<PlayerArgs, String> {
    let mut parsed = PlayerArgs::default();
    let mut args = args.into_iter();

    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--project" | "-p" => {
                parsed.project =
                    Some(PathBuf::from(args.next().ok_or_else(|| {
                        "--project requires a directory".to_string()
                    })?));
            }
            "--scene" | "-s" => {
                parsed.scene = Some(
                    args.next()
                        .ok_or_else(|| "--scene requires a name".to_string())?,
                );
            }
            "--log" | "-l" => {
                parsed.log = Some(PathBuf::from(
                    args.next()
                        .ok_or_else(|| "--log requires a file path".to_string())?,
                ));
            }
            "--fullscreen" => parsed.fullscreen = true,
            "--help" | "-h" => parsed.help = true,
            value if value.starts_with("--project=") => {
                parsed.project = Some(PathBuf::from(&value["--project=".len()..]));
            }
            value if value.starts_with("--scene=") => {
                parsed.scene = Some(value["--scene=".len()..].to_string());
            }
            value if value.starts_with("--log=") => {
                parsed.log = Some(PathBuf::from(&value["--log=".len()..]));
            }
            value if !value.starts_with('-') && parsed.project.is_none() => {
                parsed.project = Some(PathBuf::from(value));
            }
            value => return Err(format!("unknown argument: {value}")),
        }
    }

    if parsed
        .project
        .as_ref()
        .is_some_and(|path| path.as_os_str().is_empty())
    {
        return Err("--project directory is empty".to_string());
    }
    if parsed
        .scene
        .as_ref()
        .is_some_and(|scene| scene.trim().is_empty())
    {
        return Err("--scene name is empty".to_string());
    }
    if parsed
        .log
        .as_ref()
        .is_some_and(|path| path.as_os_str().is_empty())
    {
        return Err("--log path is empty".to_string());
    }

    Ok(parsed)
}

fn frame_camera(scene: &Scene) -> Camera {
    let mut min = Vec2::new(f32::MAX, f32::MAX);
    let mut max = Vec2::new(f32::MIN, f32::MIN);
    let mut any = false;

    for entity in scene.entity_ids() {
        if let Some(transform) = scene.world_transform(entity) {
            any = true;
            min = min.min(transform.position);
            max = max.max(transform.position);
        }
    }

    if any {
        Camera::new((min + max) * 0.5, 1.0)
    } else {
        Camera::default()
    }
}

fn print_usage() {
    println!(
        r#"ALTernative Player

Usage: alt-player [OPTIONS] [PROJECT]

Options:
  -p, --project <DIR>   Project directory (default: current directory)
  -s, --scene <NAME>    Scene name without extension
  -l, --log <FILE>      Append startup and error messages to a log file
      --fullscreen      Start in fullscreen mode
  -h, --help            Print this help"#
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn defaults() {
        let parsed = parse_args(args(&[])).unwrap();
        assert_eq!(parsed, PlayerArgs::default());
    }

    #[test]
    fn parses_project_and_scene() {
        let parsed = parse_args(args(&["--project", "builds/demo", "--scene", "level_1"])).unwrap();
        assert_eq!(parsed.project, Some(PathBuf::from("builds/demo")));
        assert_eq!(parsed.scene.as_deref(), Some("level_1"));
    }

    #[test]
    fn parses_equals_form() {
        let parsed = parse_args(args(&["--project=demo", "--scene=main"])).unwrap();
        assert_eq!(parsed.project, Some(PathBuf::from("demo")));
        assert_eq!(parsed.scene.as_deref(), Some("main"));
    }

    #[test]
    fn parses_positional_project() {
        let parsed = parse_args(args(&["demo", "--fullscreen"])).unwrap();
        assert_eq!(parsed.project, Some(PathBuf::from("demo")));
        assert!(parsed.fullscreen);
    }

    #[test]
    fn rejects_unknown_argument() {
        assert!(parse_args(args(&["--wat"])).is_err());
    }

    #[test]
    fn rejects_missing_value() {
        assert!(parse_args(args(&["--project"])).is_err());
        assert!(parse_args(args(&["--log"])).is_err());
    }

    #[test]
    fn parses_log_path() {
        let parsed = parse_args(args(&["--log", "logs/player.log"])).unwrap();
        assert_eq!(parsed.log, Some(PathBuf::from("logs/player.log")));

        let parsed = parse_args(args(&["--log=player.log"])).unwrap();
        assert_eq!(parsed.log, Some(PathBuf::from("player.log")));
    }

    #[test]
    fn log_appends_messages_and_creates_directories() {
        let thread = std::thread::current()
            .name()
            .unwrap_or("test")
            .chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() || character == '_' {
                    character
                } else {
                    '_'
                }
            })
            .collect::<String>();
        let directory = std::env::temp_dir().join(format!(
            "alt_player_log_test_{}_{}",
            std::process::id(),
            thread
        ));
        let path = directory.join("nested").join("player.log");
        let log = Log::new(Some(path.clone()));
        log.write("first line");
        log.write("second line");

        let contents = std::fs::read_to_string(&path).unwrap();
        assert!(contents.contains("first line"));
        assert!(contents.contains("second line"));
        std::fs::remove_dir_all(directory).ok();
    }

    #[test]
    fn frames_scene_around_transforms() {
        let mut scene = Scene::new("Default Scene");
        let a = scene.create_entity();
        let b = scene.create_entity();
        scene.set_position(a, Vec2::new(-100.0, 0.0));
        scene.set_position(b, Vec2::new(100.0, 50.0));

        let camera = frame_camera(&scene);
        assert_eq!(camera.center, Vec2::new(0.0, 25.0));
    }
}
