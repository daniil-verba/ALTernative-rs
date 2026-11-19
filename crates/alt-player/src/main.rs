//! Runtime player for exported ALTernative projects.
//!
//! Loads `project.alt_config`, opens the start scene and runs a small
//! eframe application that renders the scene with the shared `alt-gfx`
//! painter. Gameplay systems live in `alt-core`.

use alt_core::components::Vec2;
use alt_core::entity::{Entity, INVALID_ENTITY};
use alt_core::serialization::load_scene;
use alt_core::{load_project_config, Scene};
use alt_gfx::{paint_scene, Camera, PaintInput, PaintSettings, TextureCache, VisibilityMode};
use eframe::egui;
use egui::{Key, Sense};
use std::path::PathBuf;

const PLAYER_SPEED: f32 = 300.0;
const MAX_FRAME_TIME: f32 = 0.1;

fn main() {
    if let Err(error) = run() {
        eprintln!("alt-player: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = parse_args(std::env::args().skip(1))?;
    if args.help {
        print_usage();
        return Ok(());
    }

    let project_dir = args.project.clone().unwrap_or_else(|| PathBuf::from("."));

    let scene_name = match args.scene.clone() {
        Some(scene) => scene,
        None => {
            load_project_config(&project_dir)
                .map_err(|error| format!("cannot load project config: {error}"))?
                .start_scene
        }
    };

    let scene_path = project_dir
        .join("scenes")
        .join(format!("{scene_name}.alt_scene"));

    let mut scene = Scene::new();
    let summary = load_scene(&mut scene, &scene_path)
        .map_err(|error| format!("cannot load scene {}: {error}", scene_path.display()))?;

    let player = find_player(&scene);
    let camera = frame_camera(&scene);
    let textures = TextureCache::new(project_dir.clone());
    let title = format!("ALTernative Player — {}", summary.scene_name);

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
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title)
            .with_inner_size([1280.0, 720.0])
            .with_min_inner_size([320.0, 240.0])
            .with_fullscreen(args.fullscreen),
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
}

impl PlayerApp {
    fn control_player(&mut self, ui: &egui::Ui) {
        if !self.scene.is_valid(self.player) {
            return;
        }

        let direction = ui.input(|input| {
            let mut direction = Vec2::ZERO;
            if input.key_down(Key::A) || input.key_down(Key::ArrowLeft) {
                direction.x -= 1.0;
            }
            if input.key_down(Key::D) || input.key_down(Key::ArrowRight) {
                direction.x += 1.0;
            }
            if input.key_down(Key::W) || input.key_down(Key::ArrowUp) {
                direction.y -= 1.0;
            }
            if input.key_down(Key::S) || input.key_down(Key::ArrowDown) {
                direction.y += 1.0;
            }
            direction
        });

        let target = if direction.length_squared() > 0.0 {
            direction.normalized() * PLAYER_SPEED
        } else {
            Vec2::ZERO
        };

        self.scene
            .velocities
            .entry(self.player)
            .or_default()
            .velocity = target;
    }
}

impl eframe::App for PlayerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if ui.input(|input| input.key_pressed(Key::Escape)) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }

        let delta_time = ui.input(|input| input.stable_dt).clamp(0.0, MAX_FRAME_TIME);

        self.control_player(ui);
        alt_core::movement_update(&mut self.scene, delta_time);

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
    fullscreen: bool,
    help: bool,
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
            "--fullscreen" => parsed.fullscreen = true,
            "--help" | "-h" => parsed.help = true,
            value if value.starts_with("--project=") => {
                parsed.project = Some(PathBuf::from(&value["--project=".len()..]));
            }
            value if value.starts_with("--scene=") => {
                parsed.scene = Some(value["--scene=".len()..].to_string());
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

    Ok(parsed)
}

fn find_player(scene: &Scene) -> Entity {
    for entity in scene.entity_ids() {
        if scene
            .tags
            .get(&entity)
            .is_some_and(|tag| tag.tag.eq_ignore_ascii_case("player"))
        {
            return entity;
        }
    }

    for entity in scene.entity_ids() {
        if scene.get_entity_name(entity).eq_ignore_ascii_case("player") {
            return entity;
        }
    }

    INVALID_ENTITY
}

fn frame_camera(scene: &Scene) -> Camera {
    let mut min = Vec2::splat(f32::MAX);
    let mut max = Vec2::splat(f32::MIN);
    let mut any = false;

    for position in scene
        .transforms
        .values()
        .map(|transform| transform.position)
    {
        any = true;
        min = min.min(position);
        max = max.max(position);
    }

    if any {
        Camera::new((min + max) * 0.5, 1.0)
    } else {
        Camera::default()
    }
}

fn print_usage() {
    println!(
        "ALTernative Player\n\
         \n\
         Usage: alt-player [OPTIONS] [PROJECT]\n\
         \n\
         Options:\n\
           -p, --project <DIR>   Project directory (default: current directory)\n\
           -s, --scene <NAME>    Scene name without extension\n\
               --fullscreen      Start in fullscreen mode\n\
           -h, --help            Print this help\n"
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
    }

    #[test]
    fn finds_player_by_tag_or_name() {
        let mut scene = Scene::new();
        let tagged = scene.create_entity();
        let named = scene.create_entity();
        scene.set_entity_name(named, "Player");
        scene.tags.insert(
            tagged,
            alt_core::components::TagComponent {
                tag: "Player".to_string(),
            },
        );

        assert_eq!(find_player(&scene), tagged);
    }

    #[test]
    fn frames_scene_around_sprites() {
        let mut scene = Scene::new();
        let a = scene.create_entity();
        let b = scene.create_entity();
        scene.set_position(a, Vec2::new(-100.0, 0.0));
        scene.set_position(b, Vec2::new(100.0, 50.0));

        let camera = frame_camera(&scene);
        assert_eq!(camera.center, Vec2::new(0.0, 25.0));
    }
}
