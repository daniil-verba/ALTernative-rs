//! Shared rendering helpers for the editor and the game player.
//!
//! The original engine rendered sprites with SFML into a `RenderTexture`.
//! This port draws the same 2D scene directly with egui's painter, which keeps
//! the editor and the exported player on a single cross-platform stack.

use alt_core::components::{Color, Transform, Vec2};
use alt_core::entity::{Entity, INVALID_ENTITY};
use alt_core::resources;
use alt_core::systems::get_render_order;
use alt_core::Scene;
use egui::{
    epaint::{Mesh, Vertex},
    Color32, Context, Painter, Pos2, Rect, Stroke, TextureHandle, TextureOptions,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

// ---------------------------------------------------------------------------
// Textures
// ---------------------------------------------------------------------------

pub struct TextureEntry {
    pub handle: TextureHandle,
    pub size: Vec2,
}

/// Decodes images once and keeps their egui texture handles alive.
pub struct TextureCache {
    base_path: PathBuf,
    entries: HashMap<String, Option<Arc<TextureEntry>>>,
}

impl Default for TextureCache {
    fn default() -> Self {
        Self::new(PathBuf::new())
    }
}

impl TextureCache {
    pub fn new(base_path: impl Into<PathBuf>) -> Self {
        Self {
            base_path: base_path.into(),
            entries: HashMap::new(),
        }
    }

    pub fn base_path(&self) -> &Path {
        &self.base_path
    }

    pub fn set_base_path(&mut self, base_path: impl Into<PathBuf>) {
        self.base_path = base_path.into();
        self.entries.clear();
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn invalidate(&mut self, path: &str) {
        let resolved = resources::resolve_path(&self.base_path, path);
        self.entries
            .remove(&resolved.to_string_lossy().into_owned());
    }

    pub fn get(&mut self, ctx: &Context, path: &str) -> Option<Arc<TextureEntry>> {
        if path.trim().is_empty() {
            return None;
        }

        let resolved = resources::resolve_path(&self.base_path, path);
        let key = resolved.to_string_lossy().into_owned();
        if let Some(entry) = self.entries.get(&key) {
            return entry.clone();
        }

        let entry = load_image(&resolved).map(|(width, height, pixels)| {
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [width as usize, height as usize],
                &pixels,
            );
            let handle =
                ctx.load_texture(format!("alt-texture:{key}"), image, TextureOptions::LINEAR);
            Arc::new(TextureEntry {
                handle,
                size: Vec2::new(width as f32, height as f32),
            })
        });

        self.entries.insert(key, entry.clone());
        entry
    }
}

fn load_image(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let image = image::open(path).ok()?;
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    Some((width, height, rgba.into_raw()))
}

// ---------------------------------------------------------------------------
// Camera
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Camera {
    pub center: Vec2,
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            center: Vec2::ZERO,
            zoom: 1.0,
        }
    }
}

impl Camera {
    pub const MIN_ZOOM: f32 = 0.1;
    pub const MAX_ZOOM: f32 = 5.0;

    pub fn new(center: Vec2, zoom: f32) -> Self {
        Self {
            center,
            zoom: zoom.clamp(Self::MIN_ZOOM, Self::MAX_ZOOM),
        }
    }

    pub fn world_to_screen(&self, viewport: Rect, world: Vec2) -> Pos2 {
        let offset = (world - self.center) * self.zoom;
        Pos2::new(
            viewport.center().x + offset.x,
            viewport.center().y + offset.y,
        )
    }

    pub fn screen_to_world(&self, viewport: Rect, screen: Pos2) -> Vec2 {
        Vec2::new(
            self.center.x + (screen.x - viewport.center().x) / self.zoom,
            self.center.y + (screen.y - viewport.center().y) / self.zoom,
        )
    }

    /// Pans by a screen-space delta.
    pub fn pan(&mut self, delta: egui::Vec2) {
        self.center -= Vec2::new(delta.x, delta.y) / self.zoom;
    }

    /// Zooms around a fixed screen position.
    pub fn zoom_at(&mut self, viewport: Rect, pointer: Pos2, factor: f32) {
        let before = self.screen_to_world(viewport, pointer);
        self.zoom = (self.zoom * factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        let after = self.screen_to_world(viewport, pointer);
        self.center += before - after;
    }

    pub fn set_zoom_at(&mut self, viewport: Rect, pointer: Pos2, zoom: f32) {
        let target = zoom.clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        let factor = target / self.zoom;
        self.zoom_at(viewport, pointer, factor);
    }

    pub fn visible_world_rect(&self, viewport: Rect) -> (Vec2, Vec2) {
        let min = self.screen_to_world(viewport, viewport.min);
        let max = self.screen_to_world(viewport, viewport.max);
        (min, max)
    }
}

// ---------------------------------------------------------------------------
// Painting
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisibilityMode {
    Editor,
    Game,
    Ignore,
}

#[derive(Clone, Debug)]
pub struct PaintSettings {
    pub show_grid: bool,
    pub show_bounds: bool,
    pub show_colliders: bool,
    pub grid_size: f32,
    pub visibility: VisibilityMode,
    pub background: Color32,
    pub grid_color: Color32,
    pub axis_color: Color32,
}

impl Default for PaintSettings {
    fn default() -> Self {
        Self {
            show_grid: true,
            show_bounds: true,
            show_colliders: false,
            grid_size: 100.0,
            visibility: VisibilityMode::Editor,
            background: Color32::from_gray(100),
            grid_color: Color32::from_rgba_unmultiplied(60, 60, 60, 100),
            axis_color: Color32::from_rgba_unmultiplied(80, 80, 80, 150),
        }
    }
}

pub struct PaintInput<'a> {
    pub scene: &'a Scene,
    pub camera: &'a Camera,
    pub settings: &'a PaintSettings,
    pub selected: Entity,
    pub hovered: Entity,
    pub mouse_world: Option<Vec2>,
    pub draw_mouse: bool,
}

/// Paints the background, grid, sprites, debug overlays and selection.
pub fn paint_scene(
    painter: &Painter,
    viewport: Rect,
    ctx: &Context,
    textures: &mut TextureCache,
    input: &PaintInput<'_>,
) {
    let settings = input.settings;
    painter.rect_filled(viewport, 0.0, settings.background);

    if settings.show_grid {
        paint_grid(painter, viewport, input.camera, settings);
    }

    for entity in get_render_order(input.scene) {
        let Some(transform) = input.scene.world_transform(entity) else {
            continue;
        };
        let Some(sprite) = input.scene.sprites.get(&entity) else {
            continue;
        };
        if !is_entity_visible(input.scene, entity, settings.visibility) {
            continue;
        }
        let Some(texture) = textures.get(ctx, &sprite.texture_path) else {
            continue;
        };
        if sprite.tint.a == 0.0 {
            continue;
        }
        paint_sprite(
            painter,
            viewport,
            input.camera,
            &transform,
            texture.size,
            &texture.handle,
            sprite.tint,
        );
    }

    if settings.show_bounds {
        for entity in input.scene.sprites.keys().copied() {
            if !is_entity_visible(input.scene, entity, settings.visibility) {
                continue;
            }
            let Some(aabb) = entity_aabb(input.scene, entity, textures, ctx) else {
                continue;
            };
            let rect = world_aabb_to_screen(viewport, input.camera, aabb);
            let hovered = entity == input.hovered;
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(
                    if hovered { 2.0 } else { 1.0 },
                    if hovered {
                        Color32::YELLOW
                    } else {
                        Color32::GREEN
                    },
                ),
                egui::StrokeKind::Outside,
            );
        }
    }

    if settings.show_colliders {
        for (entity, collider) in &input.scene.colliders {
            let Some(transform) = input.scene.world_transform(*entity) else {
                continue;
            };
            let center = transform.transform_point(collider.offset);
            match collider.shape {
                alt_core::components::ColliderShape::Rectangle => {
                    let min = center - collider.size * 0.5;
                    let max = center + collider.size * 0.5;
                    let rect = world_aabb_to_screen(viewport, input.camera, (min, max));
                    painter.rect_filled(
                        rect,
                        0.0,
                        Color32::from_rgba_unmultiplied(0, 100, 255, 30),
                    );
                    painter.rect_stroke(
                        rect,
                        0.0,
                        Stroke::new(1.0, Color32::BLUE),
                        egui::StrokeKind::Outside,
                    );
                }
                alt_core::components::ColliderShape::Circle => {
                    let center_screen = input.camera.world_to_screen(viewport, center);
                    let radius = collider.radius * input.camera.zoom;
                    painter.circle_filled(
                        center_screen,
                        radius,
                        Color32::from_rgba_unmultiplied(0, 100, 255, 30),
                    );
                    painter.circle_stroke(center_screen, radius, Stroke::new(1.0, Color32::BLUE));
                }
            }
        }
    }

    if input.selected != INVALID_ENTITY {
        paint_selection(painter, viewport, ctx, textures, input);
    }

    if input.draw_mouse {
        if let Some(world) = input.mouse_world {
            paint_mouse(painter, viewport, input.camera, world);
        }
    }
}

fn paint_grid(painter: &Painter, viewport: Rect, camera: &Camera, settings: &PaintSettings) {
    let mut grid = settings.grid_size.max(1.0);
    let mut step_pixels = grid * camera.zoom;
    while step_pixels < 4.0 {
        grid *= 2.0;
        step_pixels = grid * camera.zoom;
        if grid > 1_000_000.0 {
            return;
        }
    }

    let (min, max) = camera.visible_world_rect(viewport);

    let start_x = (min.x / grid).floor() * grid;
    let mut x = start_x;
    let mut lines = 0;
    while x <= max.x && lines < 2000 {
        let screen_x = camera.world_to_screen(viewport, Vec2::new(x, 0.0)).x;
        painter.line_segment(
            [
                Pos2::new(screen_x, viewport.top()),
                Pos2::new(screen_x, viewport.bottom()),
            ],
            Stroke::new(1.0, settings.grid_color),
        );
        x += grid;
        lines += 1;
    }

    let start_y = (min.y / grid).floor() * grid;
    let mut y = start_y;
    let mut lines = 0;
    while y <= max.y && lines < 2000 {
        let screen_y = camera.world_to_screen(viewport, Vec2::new(0.0, y)).y;
        painter.line_segment(
            [
                Pos2::new(viewport.left(), screen_y),
                Pos2::new(viewport.right(), screen_y),
            ],
            Stroke::new(1.0, settings.grid_color),
        );
        y += grid;
        lines += 1;
    }

    let origin = camera.world_to_screen(viewport, Vec2::ZERO);
    if viewport.x_range().contains(origin.x) {
        painter.line_segment(
            [
                Pos2::new(origin.x, viewport.top()),
                Pos2::new(origin.x, viewport.bottom()),
            ],
            Stroke::new(1.0, settings.axis_color),
        );
    }
    if viewport.y_range().contains(origin.y) {
        painter.line_segment(
            [
                Pos2::new(viewport.left(), origin.y),
                Pos2::new(viewport.right(), origin.y),
            ],
            Stroke::new(1.0, settings.axis_color),
        );
    }
}

fn paint_sprite(
    painter: &Painter,
    viewport: Rect,
    camera: &Camera,
    transform: &Transform,
    texture_size: Vec2,
    texture: &TextureHandle,
    tint: Color,
) {
    let center = camera.world_to_screen(viewport, transform.position);
    let half = Vec2::new(
        texture_size.x * transform.scale.x.abs() * 0.5,
        texture_size.y * transform.scale.y.abs() * 0.5,
    ) * camera.zoom;

    let radians = transform.rotation.to_radians();
    let (sin, cos) = radians.sin_cos();
    let rotate = |local: Vec2| -> Pos2 {
        Pos2::new(
            center.x + (local.x * cos - local.y * sin),
            center.y + (local.x * sin + local.y * cos),
        )
    };

    let corners = [
        rotate(Vec2::new(-half.x, -half.y)),
        rotate(Vec2::new(half.x, -half.y)),
        rotate(Vec2::new(half.x, half.y)),
        rotate(Vec2::new(-half.x, half.y)),
    ];
    let uvs = [
        Pos2::new(0.0, 0.0),
        Pos2::new(1.0, 0.0),
        Pos2::new(1.0, 1.0),
        Pos2::new(0.0, 1.0),
    ];

    let (r, g, b, a) = tint.to_rgba_u8();
    let color = egui::Color32::from_rgba_unmultiplied(r, g, b, a);
    let mut mesh = Mesh::with_texture(texture.id());
    for (position, uv) in corners.into_iter().zip(uvs) {
        mesh.vertices.push(Vertex {
            pos: position,
            uv,
            color,
        });
    }
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(mesh);
}

fn paint_selection(
    painter: &Painter,
    viewport: Rect,
    ctx: &Context,
    textures: &mut TextureCache,
    input: &PaintInput<'_>,
) {
    let entity = input.selected;
    let Some(transform) = input.scene.world_transform(entity) else {
        return;
    };

    let position = input.camera.world_to_screen(viewport, transform.position);
    painter.circle_filled(position, 5.0, Color32::BLUE);

    if let Some(aabb) = entity_aabb(input.scene, entity, textures, ctx) {
        let rect = world_aabb_to_screen(viewport, input.camera, aabb);
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(2.0, Color32::WHITE),
            egui::StrokeKind::Outside,
        );

        let marker = 8.0;
        for corner in [
            rect.left_top(),
            rect.right_top(),
            rect.left_bottom(),
            rect.right_bottom(),
        ] {
            painter.rect_filled(
                Rect::from_center_size(corner, egui::Vec2::splat(marker)),
                0.0,
                Color32::WHITE,
            );
        }
    }
}

fn paint_mouse(painter: &Painter, viewport: Rect, camera: &Camera, world: Vec2) {
    let point = camera.world_to_screen(viewport, world);
    if !viewport.contains(point) {
        return;
    }
    painter.circle_filled(point, 3.0, Color32::MAGENTA);
    let color = Color32::from_rgba_unmultiplied(255, 0, 255, 150);
    painter.line_segment(
        [
            Pos2::new(point.x - 15.0, point.y),
            Pos2::new(point.x + 15.0, point.y),
        ],
        Stroke::new(1.0, color),
    );
    painter.line_segment(
        [
            Pos2::new(point.x, point.y - 15.0),
            Pos2::new(point.x, point.y + 15.0),
        ],
        Stroke::new(1.0, color),
    );
}

// ---------------------------------------------------------------------------
// Geometry helpers
// ---------------------------------------------------------------------------

/// Axis-aligned world bounds of a (possibly rotated and scaled) sprite.
pub fn sprite_aabb(transform: &Transform, texture_size: Vec2) -> (Vec2, Vec2) {
    let half = Vec2::new(
        texture_size.x * transform.scale.x.abs() * 0.5,
        texture_size.y * transform.scale.y.abs() * 0.5,
    );
    let (sin, cos) = transform.rotation.to_radians().sin_cos();
    let extent = Vec2::new(
        (half.x * cos).abs() + (half.y * sin).abs(),
        (half.x * sin).abs() + (half.y * cos).abs(),
    );
    (transform.position - extent, transform.position + extent)
}

pub fn is_entity_visible(scene: &Scene, entity: Entity, mode: VisibilityMode) -> bool {
    if mode == VisibilityMode::Ignore {
        return true;
    }
    if !scene.is_valid(entity) {
        return false;
    }

    // A hidden parent hides its whole subtree, both in the editor and in game.
    let mut current = entity;
    let mut steps = 0usize;
    loop {
        if scene
            .sprites
            .get(&current)
            .is_some_and(|sprite| !sprite.visible)
        {
            return false;
        }

        let visible = scene
            .visibilities
            .get(&current)
            .is_none_or(|visibility| match mode {
                VisibilityMode::Editor => visibility.visible_in_editor,
                VisibilityMode::Game => visibility.visible_in_game,
                VisibilityMode::Ignore => true,
            });
        if !visible {
            return false;
        }

        let Some(parent) = scene.get_parent(current) else {
            return true;
        };
        if !scene.is_valid(parent) {
            return true;
        }
        current = parent;
        steps += 1;
        if steps > scene.entity_count() {
            return false;
        }
    }
}

pub fn entity_aabb(
    scene: &Scene,
    entity: Entity,
    textures: &mut TextureCache,
    ctx: &Context,
) -> Option<(Vec2, Vec2)> {
    let transform = scene.world_transform(entity)?;
    let sprite = scene.sprites.get(&entity)?;
    if !sprite.has_texture() {
        return None;
    }
    let texture = textures.get(ctx, &sprite.texture_path)?;
    Some(sprite_aabb(&transform, texture.size))
}

fn world_aabb_to_screen(viewport: Rect, camera: &Camera, aabb: (Vec2, Vec2)) -> Rect {
    let min = camera.world_to_screen(viewport, aabb.0);
    let max = camera.world_to_screen(viewport, aabb.1);
    Rect::from_min_max(min, max)
}

/// Finds the topmost sprite under the screen position.
pub fn pick_entity(
    scene: &Scene,
    viewport: Rect,
    camera: &Camera,
    screen_position: Pos2,
    textures: &mut TextureCache,
    ctx: &Context,
    visibility: VisibilityMode,
) -> Entity {
    let world = camera.screen_to_world(viewport, screen_position);

    let mut entities: Vec<Entity> = scene.sprites.keys().copied().collect();
    entities.sort_by(|a, b| {
        let layer_a = scene.sprites.get(a).map(|sprite| sprite.layer).unwrap_or(0);
        let layer_b = scene.sprites.get(b).map(|sprite| sprite.layer).unwrap_or(0);
        layer_b.cmp(&layer_a).then_with(|| b.index.cmp(&a.index))
    });

    for entity in entities {
        if !is_entity_visible(scene, entity, visibility) {
            continue;
        }
        if let Some((min, max)) = entity_aabb(scene, entity, textures, ctx) {
            if world.x >= min.x && world.x <= max.x && world.y >= min.y && world.y <= max.y {
                return entity;
            }
        }
    }
    INVALID_ENTITY
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_roundtrip() {
        let camera = Camera::new(Vec2::new(100.0, 50.0), 2.0);
        let viewport = Rect::from_min_size(Pos2::new(10.0, 20.0), egui::Vec2::new(800.0, 600.0));
        let world = Vec2::new(123.0, 45.0);
        let screen = camera.world_to_screen(viewport, world);
        let back = camera.screen_to_world(viewport, screen);
        assert!((back.x - world.x).abs() < 0.001);
        assert!((back.y - world.y).abs() < 0.001);
    }

    #[test]
    fn zoom_keeps_pointer_anchor() {
        let mut camera = Camera::new(Vec2::ZERO, 1.0);
        let viewport = Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(800.0, 600.0));
        let pointer = Pos2::new(600.0, 200.0);
        let before = camera.screen_to_world(viewport, pointer);
        camera.zoom_at(viewport, pointer, 2.0);
        let after = camera.screen_to_world(viewport, pointer);
        assert!((before.x - after.x).abs() < 0.001);
        assert!((before.y - after.y).abs() < 0.001);
    }

    #[test]
    fn rotated_sprite_aabb_is_larger() {
        let transform = Transform {
            position: Vec2::ZERO,
            rotation: 45.0,
            scale: Vec2::ONE,
        };
        let (min, max) = sprite_aabb(&transform, Vec2::new(100.0, 100.0));
        assert!(max.x > 50.0);
        assert!(max.y > 50.0);
        assert!((min.x + max.x).abs() < 0.001);
    }

    #[test]
    fn hidden_parent_hides_children() {
        let mut scene = Scene::new("Test");
        let parent = scene.create_entity();
        let child = scene.create_entity();
        assert!(scene.set_parent(child, parent));
        assert!(is_entity_visible(&scene, child, VisibilityMode::Editor));

        scene.visibilities.insert(
            parent,
            alt_core::components::Visibility {
                visible_in_editor: false,
                ..Default::default()
            },
        );
        assert!(!is_entity_visible(&scene, child, VisibilityMode::Editor));
        assert!(is_entity_visible(&scene, child, VisibilityMode::Game));
    }

    #[test]
    fn world_transform_moves_child_aabb() {
        let mut scene = Scene::new("Test");
        let parent = scene.create_entity();
        let child = scene.create_entity();
        scene.set_position(parent, Vec2::new(100.0, 0.0));
        scene.set_position(child, Vec2::new(10.0, 0.0));
        assert!(scene.set_parent(child, parent));

        let transform = scene.world_transform(child).unwrap();
        let (min, max) = sprite_aabb(&transform, Vec2::new(20.0, 20.0));
        assert_eq!(min, Vec2::new(100.0, -10.0));
        assert_eq!(max, Vec2::new(120.0, 10.0));
    }
}
