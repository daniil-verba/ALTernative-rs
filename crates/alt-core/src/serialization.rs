use crate::components::*;
use crate::entity::{Entity, INVALID_ENTITY};
use crate::scene::Scene;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const SCENE_EXTENSION: &str = ".alt_scene";

#[derive(Serialize, Deserialize, Default)]
struct SceneFile {
    #[serde(default)]
    version: String,
    #[serde(default, rename = "sceneName")]
    scene_name: String,
    #[serde(default)]
    entities: Vec<EntityFile>,
}

#[derive(Serialize, Deserialize, Default)]
struct EntityFile {
    #[serde(default)]
    id: u32,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    parent: Option<u32>,
    #[serde(default)]
    transform: TransformFile,
    #[serde(default)]
    sprite: Option<SpriteFile>,
    #[serde(default)]
    velocity: Option<VelocityFile>,
    #[serde(default)]
    collider: Option<ColliderFile>,
    #[serde(default)]
    health: Option<HealthFile>,
    #[serde(default)]
    tag: Option<TagFile>,
    #[serde(default)]
    script: Option<ScriptFile>,
    #[serde(default)]
    visibility: Option<VisibilityFile>,
}

#[derive(Serialize, Deserialize)]
struct TransformFile {
    #[serde(default)]
    position: Vec2,
    #[serde(default)]
    rotation: f32,
    #[serde(default = "default_scale")]
    scale: Vec2,
}

fn default_scale() -> Vec2 {
    Vec2::ONE
}

impl Default for TransformFile {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            rotation: 0.0,
            scale: Vec2::ONE,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct SpriteFile {
    #[serde(default, rename = "texturePath")]
    texture_path: Option<String>,
    #[serde(default)]
    layer: f32,
    #[serde(default = "default_true")]
    visible: bool,
    #[serde(default)]
    tint: Option<[u8; 4]>,
}

#[derive(Serialize, Deserialize, Default)]
struct VelocityFile {
    #[serde(default)]
    velocity: Vec2,
    #[serde(default = "default_max_speed", rename = "maxSpeed")]
    max_speed: f32,
    #[serde(default)]
    damping: f32,
}

#[derive(Serialize, Deserialize)]
struct ColliderFile {
    #[serde(default)]
    shape: f32,
    #[serde(default = "default_collider_size")]
    size: Vec2,
    #[serde(default = "default_collider_radius")]
    radius: f32,
    #[serde(default)]
    offset: Vec2,
    #[serde(default, rename = "isTrigger")]
    is_trigger: bool,
    #[serde(default, rename = "isStatic")]
    is_static: bool,
}

impl Default for ColliderFile {
    fn default() -> Self {
        Self {
            shape: 0.0,
            size: default_collider_size(),
            radius: default_collider_radius(),
            offset: Vec2::ZERO,
            is_trigger: false,
            is_static: false,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct HealthFile {
    #[serde(default = "default_health")]
    current: f32,
    #[serde(default = "default_health")]
    max: f32,
}

impl Default for HealthFile {
    fn default() -> Self {
        Self {
            current: 100.0,
            max: 100.0,
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
struct TagFile {
    #[serde(default)]
    name: String,
}

#[derive(Serialize, Deserialize)]
struct ScriptFile {
    #[serde(default = "default_script_name", rename = "graphName")]
    graph_name: String,
    #[serde(default, rename = "graphData")]
    graph_data: String,
    #[serde(default = "default_true")]
    enabled: bool,
}

#[derive(Serialize, Deserialize)]
struct VisibilityFile {
    #[serde(default = "default_true", rename = "visibleInEditor")]
    visible_in_editor: bool,
    #[serde(default = "default_true", rename = "visibleInGame")]
    visible_in_game: bool,
    #[serde(default = "default_true", rename = "expandedInHierarchy")]
    expanded_in_hierarchy: bool,
}

impl Default for VisibilityFile {
    fn default() -> Self {
        Self {
            visible_in_editor: true,
            visible_in_game: true,
            expanded_in_hierarchy: true,
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_max_speed() -> f32 {
    1000.0
}

fn default_collider_size() -> Vec2 {
    Vec2::new(32.0, 32.0)
}

fn default_collider_radius() -> f32 {
    16.0
}

fn default_health() -> f32 {
    100.0
}

fn default_script_name() -> String {
    "New Script".to_string()
}

/// Result of loading a scene, useful for logs and the status bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadSummary {
    pub scene_name: String,
    pub entity_count: usize,
}

/// Clears the scene completely.
pub fn new_scene(scene: &mut Scene) {
    scene.clear();
}

/// Ensures that `path` ends with `.alt_scene`.
pub fn with_scene_extension(path: impl AsRef<Path>) -> PathBuf {
    let path = path.as_ref();
    if path.to_string_lossy().ends_with(SCENE_EXTENSION) {
        path.to_path_buf()
    } else {
        let mut owned = path.as_os_str().to_owned();
        owned.push(SCENE_EXTENSION);
        PathBuf::from(owned)
    }
}

fn normalize_texture_path(path: &str) -> Option<String> {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("null") {
        return None;
    }
    Some(trimmed.replace('\\', "/"))
}

fn entity_to_file(scene: &Scene, entity: Entity) -> EntityFile {
    let transform = scene.transforms.get(&entity).cloned().unwrap_or_default();

    let sprite = scene.sprites.get(&entity).map(|sprite| SpriteFile {
        texture_path: normalize_texture_path(&sprite.texture_path),
        layer: sprite.layer as f32,
        visible: sprite.visible,
        tint: Some(sprite.tint.to_array()),
    });

    let velocity = scene.velocities.get(&entity).map(|velocity| VelocityFile {
        velocity: velocity.velocity,
        max_speed: velocity.max_speed,
        damping: velocity.damping,
    });

    let collider = scene.colliders.get(&entity).map(|collider| ColliderFile {
        shape: collider.shape.as_index(),
        size: collider.size,
        radius: collider.radius,
        offset: collider.offset,
        is_trigger: collider.is_trigger,
        is_static: collider.is_static,
    });

    let health = scene.healths.get(&entity).map(|health| HealthFile {
        current: health.current_health as f32,
        max: health.max_health as f32,
    });

    let tag = scene.tags.get(&entity).map(|tag| TagFile {
        name: tag.tag.clone(),
    });

    let script = scene.scripts.get(&entity).map(|script| ScriptFile {
        graph_name: script.graph_name.clone(),
        graph_data: script.graph_data.clone(),
        enabled: script.enabled,
    });

    let visibility = scene
        .visibility
        .get(&entity)
        .map(|visibility| VisibilityFile {
            visible_in_editor: visibility.visible_in_editor,
            visible_in_game: visibility.visible_in_game,
            expanded_in_hierarchy: visibility.expanded_in_hierarchy,
        });

    let parent = scene.get_parent(entity);
    let parent = (parent != INVALID_ENTITY).then_some(parent);

    EntityFile {
        id: entity,
        name: scene.names.get(&entity).map(|name| name.name.clone()),
        parent,
        transform: TransformFile {
            position: transform.position,
            rotation: transform.rotation,
            scale: transform.scale,
        },
        sprite,
        velocity,
        collider,
        health,
        tag,
        script,
        visibility,
    }
}

/// Saves a scene as pretty JSON, appending `.alt_scene` when needed.
///
/// Returns the final path written to.
pub fn save_scene(scene: &Scene, path: impl AsRef<Path>) -> Result<PathBuf, String> {
    let path = with_scene_extension(path);
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("failed to create {}: {error}", parent.display()))?;
        }
    }

    let mut entities: Vec<EntityFile> = scene
        .entity_ids()
        .into_iter()
        .map(|entity| entity_to_file(scene, entity))
        .collect();
    entities.sort_by_key(|entity| entity.id);

    let file = SceneFile {
        version: "1.0".to_string(),
        scene_name: scene.scene_name.clone(),
        entities,
    };

    let json = serde_json::to_string_pretty(&file)
        .map_err(|error| format!("failed to serialize scene: {error}"))?;
    fs::write(&path, json)
        .map_err(|error| format!("failed to write {}: {error}", path.display()))?;
    Ok(path)
}

fn apply_entity(scene: &mut Scene, new_entity: Entity, file: EntityFile) {
    let TransformFile {
        position,
        rotation,
        scale,
    } = file.transform;
    scene.transforms.insert(
        new_entity,
        TransformComponent {
            position,
            rotation,
            scale,
        },
    );

    if let Some(name) = file.name {
        scene.set_entity_name(new_entity, name);
    }

    if let Some(sprite) = file.sprite {
        let texture_path = sprite
            .texture_path
            .as_deref()
            .and_then(normalize_texture_path)
            .unwrap_or_default();
        scene.sprites.insert(
            new_entity,
            SpriteComponent {
                texture_path,
                layer: sprite.layer.round() as i32,
                visible: sprite.visible,
                tint: sprite.tint.map(Color::from_array).unwrap_or(Color::WHITE),
            },
        );
    }

    if let Some(velocity) = file.velocity {
        scene.velocities.insert(
            new_entity,
            VelocityComponent {
                velocity: velocity.velocity,
                max_speed: velocity.max_speed,
                damping: velocity.damping,
            },
        );
    }

    if let Some(collider) = file.collider {
        scene.colliders.insert(
            new_entity,
            ColliderComponent {
                shape: ColliderShape::from_index(collider.shape),
                size: collider.size,
                radius: collider.radius,
                offset: collider.offset,
                is_trigger: collider.is_trigger,
                is_static: collider.is_static,
            },
        );
    }

    if let Some(health) = file.health {
        scene.healths.insert(
            new_entity,
            HealthComponent {
                current_health: health.current.round() as i32,
                max_health: health.max.round() as i32,
                ..HealthComponent::default()
            },
        );
    }

    if let Some(tag) = file.tag {
        scene
            .tags
            .insert(new_entity, TagComponent { tag: tag.name });
    }

    if let Some(script) = file.script {
        scene.scripts.insert(
            new_entity,
            ScriptComponent {
                graph_name: script.graph_name,
                graph_data: script.graph_data,
                enabled: script.enabled,
            },
        );
    }

    if let Some(visibility) = file.visibility {
        scene.visibility.insert(
            new_entity,
            VisibilityComponent {
                visible_in_editor: visibility.visible_in_editor,
                visible_in_game: visibility.visible_in_game,
                expanded_in_hierarchy: visibility.expanded_in_hierarchy,
            },
        );
    }
}

/// Loads a `.alt_scene` file into the scene, replacing its contents.
pub fn load_scene(scene: &mut Scene, path: impl AsRef<Path>) -> Result<LoadSummary, String> {
    let path = path.as_ref();
    let json = fs::read_to_string(path)
        .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
    let file: SceneFile = serde_json::from_str(&json)
        .map_err(|error| format!("failed to parse {}: {error}", path.display()))?;

    scene.clear();
    if !file.scene_name.trim().is_empty() {
        scene.scene_name = file.scene_name;
    }

    let mut old_to_new: HashMap<Entity, Entity> = HashMap::new();
    let mut pending_parents: Vec<(Entity, Entity)> = Vec::new();

    for entity_file in file.entities {
        let old_id = entity_file.id;
        let new_id = scene.create_entity();
        old_to_new.insert(old_id, new_id);

        if let Some(parent) = entity_file.parent {
            pending_parents.push((new_id, parent));
        }

        apply_entity(scene, new_id, entity_file);
    }

    for (child, old_parent) in pending_parents {
        if let Some(new_parent) = old_to_new.get(&old_parent).copied() {
            if new_parent != child {
                scene.set_parent(child, new_parent);
            }
        }
    }

    Ok(LoadSummary {
        scene_name: scene.scene_name.clone(),
        entity_count: scene.entity_count(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    fn temp_file(name: &str) -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "alt_core_test_{}_{}_{name}",
            std::process::id(),
            id
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn roundtrip_preserves_entities_and_components() {
        let dir = temp_file("roundtrip");
        let path = dir.join("scene");

        let mut scene = Scene::new();
        scene.scene_name = "Roundtrip".to_string();
        let parent = scene.create_entity();
        let child = scene.create_entity();
        scene.set_entity_name(parent, "Parent");
        scene.set_position(parent, Vec2::new(10.0, 20.0));
        scene.set_texture(parent, "assets/textures/hero.png");
        scene.sprites.get_mut(&parent).unwrap().layer = 3;
        scene
            .velocities
            .insert(parent, VelocityComponent::default());
        scene.tags.insert(
            parent,
            TagComponent {
                tag: "Player".to_string(),
            },
        );
        scene.healths.insert(parent, HealthComponent::default());
        scene.colliders.insert(parent, ColliderComponent::default());
        scene.scripts.insert(parent, ScriptComponent::new());
        scene.set_parent(child, parent);

        let written = save_scene(&scene, &path).unwrap();
        assert_eq!(
            written.extension().and_then(|ext| ext.to_str()),
            Some("alt_scene")
        );

        let mut loaded = Scene::new();
        let summary = load_scene(&mut loaded, &written).unwrap();
        assert_eq!(summary.scene_name, "Roundtrip");
        assert_eq!(summary.entity_count, 2);
        assert_eq!(loaded.get_entity_name(parent), "Parent");
        assert_eq!(loaded.get_position(parent), Vec2::new(10.0, 20.0));
        assert_eq!(
            loaded.sprites[&parent].texture_path,
            "assets/textures/hero.png"
        );
        assert_eq!(loaded.get_parent(child), parent);
        assert_eq!(loaded.tags[&parent].tag, "Player");

        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn loads_legacy_scene_file() {
        let dir = temp_file("legacy");
        let path = dir.join("legacy.alt_scene");
        let json = r#"{
          "version": "1.0",
          "sceneName": "test",
          "entities": [
            {
              "id": 0,
              "name": "Sprite",
              "transform": {"position":{"x":468.000,"y":347.000},"rotation":0.000,"scale":{"x":1.000,"y":1.000}},
              "sprite": {"texturePath":"./assets/textures\\Autorecessive_ru.png","layer":0.000,"visible":true}
            }
          ]
        }"#;
        fs::write(&path, json).unwrap();

        let mut scene = Scene::new();
        let summary = load_scene(&mut scene, &path).unwrap();
        assert_eq!(summary.scene_name, "test");
        assert_eq!(summary.entity_count, 1);
        assert_eq!(scene.get_position(0), Vec2::new(468.0, 347.0));
        assert_eq!(
            scene.sprites.get(&0).unwrap().texture_path,
            "./assets/textures/Autorecessive_ru.png"
        );

        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn invalid_json_returns_error() {
        let dir = temp_file("invalid");
        let path = dir.join("broken.alt_scene");
        fs::write(&path, "{ not json").unwrap();

        let mut scene = Scene::new();
        assert!(load_scene(&mut scene, &path).is_err());
        fs::remove_dir_all(dir).ok();
    }
}
