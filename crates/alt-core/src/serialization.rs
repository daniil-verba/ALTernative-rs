use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::de::Deserializer;
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use crate::components::{
    Collider, ColliderShape, Color, Health, Script, Sprite, Tag, Transform, Vec2, Velocity,
    Visibility,
};
use crate::entity::Entity;
use crate::scene::Scene;

pub const SCENE_EXTENSION: &str = ".alt_scene";
pub const SCENE_VERSION: u32 = 2;

// ---------------------------------------------------------------------------
// Serialized representation
// ---------------------------------------------------------------------------

/// On-disk representation of a scene.
///
/// Version 1 files written by the C++ engine use camelCase keys and a string
/// `version`; version 2 files add every component. The loader accepts both.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneFile {
    #[serde(default = "default_version", deserialize_with = "deserialize_version")]
    pub version: u32,
    #[serde(default, alias = "scene_name")]
    pub scene_name: String,
    #[serde(default)]
    pub entities: Vec<EntityFile>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityFile {
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub parent: Option<u32>,
    #[serde(default)]
    pub transform: Option<TransformFile>,
    #[serde(default)]
    pub sprite: Option<SpriteFile>,
    #[serde(default)]
    pub velocity: Option<VelocityFile>,
    #[serde(default)]
    pub collider: Option<ColliderFile>,
    #[serde(default)]
    pub health: Option<HealthFile>,
    #[serde(default)]
    pub tag: Option<TagFile>,
    #[serde(default)]
    pub script: Option<ScriptFile>,
    #[serde(default, deserialize_with = "deserialize_visibility")]
    pub visibility: Option<VisibilityFile>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformFile {
    #[serde(default, deserialize_with = "deserialize_vec2")]
    pub position: Vec2,
    #[serde(default)]
    pub rotation: f32,
    #[serde(default = "default_scale", deserialize_with = "deserialize_vec2")]
    pub scale: Vec2,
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

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpriteFile {
    #[serde(default, alias = "texture_path")]
    pub texture_path: Option<String>,
    #[serde(default, deserialize_with = "deserialize_i32_lossy")]
    pub layer: i32,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default, deserialize_with = "deserialize_tint")]
    pub tint: Option<[f32; 4]>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VelocityFile {
    #[serde(default, deserialize_with = "deserialize_vec2")]
    pub velocity: Vec2,
    #[serde(default = "default_max_speed", alias = "max_speed")]
    pub max_speed: f32,
    #[serde(default)]
    pub damping: f32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColliderFile {
    #[serde(default, deserialize_with = "deserialize_shape")]
    pub shape: i32,
    #[serde(
        default = "default_collider_size",
        deserialize_with = "deserialize_vec2"
    )]
    pub size: Vec2,
    #[serde(default, deserialize_with = "deserialize_vec2")]
    pub offset: Vec2,
    #[serde(default = "default_collider_radius")]
    pub radius: f32,
    #[serde(default, alias = "is_trigger")]
    pub is_trigger: bool,
    #[serde(default, alias = "is_static")]
    pub is_static: bool,
}

impl Default for ColliderFile {
    fn default() -> Self {
        Self {
            shape: 0,
            size: default_collider_size(),
            offset: Vec2::ZERO,
            radius: default_collider_radius(),
            is_trigger: false,
            is_static: false,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthFile {
    #[serde(default = "default_health")]
    pub current: f32,
    #[serde(default = "default_health")]
    pub max: f32,
    #[serde(default, alias = "is_invulnerable")]
    pub is_invulnerable: bool,
    #[serde(default, alias = "invulnerability_time")]
    pub invulnerability_time: f32,
}

impl Default for HealthFile {
    fn default() -> Self {
        Self {
            current: default_health(),
            max: default_health(),
            is_invulnerable: false,
            invulnerability_time: 0.0,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagFile {
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptFile {
    #[serde(default = "default_script_name", alias = "graph_name")]
    pub graph_name: String,
    #[serde(default, alias = "graph_data")]
    pub graph_data: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for ScriptFile {
    fn default() -> Self {
        Self {
            graph_name: default_script_name(),
            graph_data: String::new(),
            enabled: true,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisibilityFile {
    #[serde(default = "default_true", alias = "visible_in_editor")]
    pub visible_in_editor: bool,
    #[serde(default = "default_true", alias = "visible_in_game")]
    pub visible_in_game: bool,
    #[serde(default = "default_true", alias = "expanded_in_hierarchy")]
    pub expanded_in_hierarchy: bool,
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

// ---------------------------------------------------------------------------
// Serde helpers
// ---------------------------------------------------------------------------

fn default_version() -> u32 {
    1
}

fn default_true() -> bool {
    true
}

fn default_scale() -> Vec2 {
    Vec2::ONE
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

#[derive(Deserialize)]
#[serde(untagged)]
enum Vec2Value {
    Object { x: f32, y: f32 },
    Array([f32; 2]),
}

fn deserialize_vec2<'de, D>(deserializer: D) -> Result<Vec2, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Vec2Value::deserialize(deserializer)?;
    Ok(match value {
        Vec2Value::Object { x, y } => Vec2::new(x, y),
        Vec2Value::Array([x, y]) => Vec2::new(x, y),
    })
}

#[derive(Deserialize)]
#[serde(untagged)]
enum NumberValue {
    Integer(i64),
    Float(f64),
}

fn deserialize_i32_lossy<'de, D>(deserializer: D) -> Result<i32, D::Error>
where
    D: Deserializer<'de>,
{
    let value = NumberValue::deserialize(deserializer)?;
    Ok(match value {
        NumberValue::Integer(value) => value as i32,
        NumberValue::Float(value) => value.round() as i32,
    })
}

fn deserialize_shape<'de, D>(deserializer: D) -> Result<i32, D::Error>
where
    D: Deserializer<'de>,
{
    let value = deserialize_i32_lossy(deserializer)?;
    Ok(ColliderShape::from_index(value).to_index())
}

#[derive(Deserialize)]
#[serde(untagged)]
enum TintValue {
    Array(Vec<f32>),
    Object(Color),
}

fn deserialize_tint<'de, D>(deserializer: D) -> Result<Option<[f32; 4]>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<TintValue>::deserialize(deserializer)?;
    let Some(value) = value else {
        return Ok(None);
    };

    let mut channels = match value {
        TintValue::Array(values) if values.len() == 4 => {
            [values[0], values[1], values[2], values[3]]
        }
        TintValue::Object(color) => color.to_array(),
        _ => return Ok(None),
    };

    // The C++ engine stored colors as bytes; newer files store floats.
    if channels.iter().any(|channel| *channel > 1.0) {
        for channel in &mut channels {
            *channel = (*channel / 255.0).clamp(0.0, 1.0);
        }
    }
    Ok(Some(channels))
}

#[derive(Deserialize)]
#[serde(untagged)]
enum VisibilityValue {
    Bool(bool),
    Details(VisibilityFile),
}

fn deserialize_visibility<'de, D>(deserializer: D) -> Result<Option<VisibilityFile>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<VisibilityValue>::deserialize(deserializer)?;
    Ok(match value {
        Some(VisibilityValue::Bool(visible)) => Some(VisibilityFile {
            visible_in_editor: visible,
            visible_in_game: visible,
            expanded_in_hierarchy: true,
        }),
        Some(VisibilityValue::Details(details)) => Some(details),
        None => None,
    })
}

#[derive(Deserialize)]
#[serde(untagged)]
enum VersionValue {
    Integer(u32),
    Float(f64),
    Text(String),
}

fn deserialize_version<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    let value = VersionValue::deserialize(deserializer)?;
    Ok(match value {
        VersionValue::Integer(version) => version,
        VersionValue::Float(version) => version as u32,
        VersionValue::Text(version) => version
            .split('.')
            .next()
            .and_then(|major| major.trim().parse().ok())
            .unwrap_or(1),
    })
}

// ---------------------------------------------------------------------------
// Loading
// ---------------------------------------------------------------------------

/// Loads a `.alt_scene` file, accepting both legacy C++ files and version 2.
pub fn load_scene(path: impl AsRef<Path>) -> Result<Scene, String> {
    let path = path.as_ref();
    let content = fs::read_to_string(path)
        .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
    let file: SceneFile = serde_json::from_str(&content)
        .map_err(|error| format!("failed to parse {}: {error}", path.display()))?;

    let scene_name = if file.scene_name.trim().is_empty() {
        "Untitled Scene"
    } else {
        file.scene_name.as_str()
    };
    let mut scene = Scene::new(scene_name);
    let mut old_to_new: HashMap<u32, Entity> = HashMap::new();
    let mut pending_parents: Vec<(Entity, u32)> = Vec::new();

    for entity_file in file.entities {
        let new_entity = scene.create_entity();
        old_to_new.insert(entity_file.id, new_entity);

        if let Some(name) = entity_file.name {
            if !name.trim().is_empty() {
                scene.set_entity_name(new_entity, name);
            }
        }

        if let Some(transform) = entity_file.transform {
            scene.insert_transform(
                new_entity,
                Transform {
                    position: transform.position,
                    rotation: transform.rotation,
                    scale: transform.scale,
                },
            );
        }

        if let Some(sprite) = entity_file.sprite {
            scene.sprites.insert(
                new_entity,
                Sprite {
                    texture_path: normalize_texture_path(sprite.texture_path.as_deref())
                        .unwrap_or_default(),
                    layer: sprite.layer,
                    visible: sprite.visible,
                    tint: sprite.tint.map(Color::from_array).unwrap_or(Color::WHITE),
                },
            );
        }

        if let Some(velocity) = entity_file.velocity {
            scene.velocities.insert(
                new_entity,
                Velocity {
                    velocity: velocity.velocity,
                    damping: velocity.damping,
                    max_speed: velocity.max_speed,
                },
            );
        }

        if let Some(collider) = entity_file.collider {
            scene.colliders.insert(
                new_entity,
                Collider {
                    shape: ColliderShape::from_index(collider.shape),
                    size: collider.size,
                    offset: collider.offset,
                    radius: collider.radius,
                    is_trigger: collider.is_trigger,
                    is_static: collider.is_static,
                },
            );
        }

        if let Some(health) = entity_file.health {
            scene.healths.insert(
                new_entity,
                Health {
                    current_health: health.current,
                    max_health: health.max,
                    is_invulnerable: health.is_invulnerable,
                    invulnerability_time: health.invulnerability_time,
                },
            );
        }

        if let Some(tag) = entity_file.tag {
            scene.tags.insert(new_entity, Tag(tag.name));
        }

        if let Some(script) = entity_file.script {
            scene.scripts.insert(
                new_entity,
                Script {
                    graph_name: script.graph_name,
                    graph_data: script.graph_data,
                    enabled: script.enabled,
                },
            );
        }

        if let Some(visibility) = entity_file.visibility {
            scene.visibilities.insert(
                new_entity,
                Visibility {
                    visible_in_editor: visibility.visible_in_editor,
                    visible_in_game: visibility.visible_in_game,
                    expanded_in_hierarchy: visibility.expanded_in_hierarchy,
                },
            );
        }

        if let Some(parent_id) = entity_file.parent {
            pending_parents.push((new_entity, parent_id));
        }
    }

    for (child, parent_id) in pending_parents {
        if let Some(&new_parent) = old_to_new.get(&parent_id) {
            scene.set_parent(child, new_parent);
        }
    }

    Ok(scene)
}

fn normalize_texture_path(path: Option<&str>) -> Option<String> {
    let trimmed = path?.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("null") {
        return None;
    }
    Some(trimmed.replace('\\', "/"))
}

// ---------------------------------------------------------------------------
// Saving
// ---------------------------------------------------------------------------

/// Saves a scene as pretty JSON, appending `.alt_scene` when needed.
///
/// The file is written atomically: a temporary file in the target directory is
/// flushed and then renamed over the destination.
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
        version: SCENE_VERSION,
        scene_name: scene.name.clone(),
        entities,
    };
    let json = serde_json::to_string_pretty(&file)
        .map_err(|error| format!("failed to serialize scene: {error}"))?;

    let directory = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let mut temp_file = NamedTempFile::new_in(directory)
        .map_err(|error| format!("failed to create temporary file: {error}"))?;
    temp_file
        .write_all(json.as_bytes())
        .map_err(|error| format!("failed to write temporary file: {error}"))?;
    temp_file
        .as_file_mut()
        .sync_all()
        .map_err(|error| format!("failed to flush temporary file: {error}"))?;
    temp_file
        .persist(&path)
        .map_err(|error| format!("failed to replace {}: {}", path.display(), error.error))?;

    Ok(path)
}

fn entity_to_file(scene: &Scene, entity: Entity) -> EntityFile {
    EntityFile {
        id: entity.index,
        name: scene.names.get(&entity).map(|name| name.0.clone()),
        parent: scene.get_parent(entity).map(|parent| parent.index),
        transform: scene
            .transforms
            .get(&entity)
            .copied()
            .map(|transform| TransformFile {
                position: transform.position,
                rotation: transform.rotation,
                scale: transform.scale,
            }),
        sprite: scene.sprites.get(&entity).map(|sprite| SpriteFile {
            texture_path: normalize_texture_path(Some(&sprite.texture_path)),
            layer: sprite.layer,
            visible: sprite.visible,
            tint: Some(sprite.tint.to_array()),
        }),
        velocity: scene.velocities.get(&entity).map(|velocity| VelocityFile {
            velocity: velocity.velocity,
            max_speed: velocity.max_speed,
            damping: velocity.damping,
        }),
        collider: scene.colliders.get(&entity).map(|collider| ColliderFile {
            shape: collider.shape.to_index(),
            size: collider.size,
            offset: collider.offset,
            radius: collider.radius,
            is_trigger: collider.is_trigger,
            is_static: collider.is_static,
        }),
        health: scene.healths.get(&entity).map(|health| HealthFile {
            current: health.current_health,
            max: health.max_health,
            is_invulnerable: health.is_invulnerable,
            invulnerability_time: health.invulnerability_time,
        }),
        tag: scene.tags.get(&entity).map(|tag| TagFile {
            name: tag.0.clone(),
        }),
        script: scene.scripts.get(&entity).map(|script| ScriptFile {
            graph_name: script.graph_name.clone(),
            graph_data: script.graph_data.clone(),
            enabled: script.enabled,
        }),
        visibility: scene
            .visibilities
            .get(&entity)
            .map(|visibility| VisibilityFile {
                visible_in_editor: visibility.visible_in_editor,
                visible_in_game: visibility.visible_in_game,
                expanded_in_hierarchy: visibility.expanded_in_hierarchy,
            }),
    }
}

/// Appends the `.alt_scene` extension unless the path already has it.
#[must_use]
pub fn with_scene_extension(path: impl AsRef<Path>) -> PathBuf {
    let path = path.as_ref();
    if path
        .to_string_lossy()
        .to_lowercase()
        .ends_with(SCENE_EXTENSION)
    {
        path.to_path_buf()
    } else {
        let mut owned = path.as_os_str().to_owned();
        owned.push(SCENE_EXTENSION);
        PathBuf::from(owned)
    }
}

#[must_use]
pub fn new_scene(name: &str) -> Scene {
    Scene::new(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn roundtrip_preserves_entities_and_components() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("scene");

        let mut scene = Scene::new("Roundtrip");
        let parent = scene.create_entity();
        let child = scene.create_entity();
        scene.set_entity_name(parent, "Parent");
        scene.set_position(parent, Vec2::new(10.0, 20.0));
        scene.set_texture(parent, "assets/textures/hero.png");
        scene.sprites.get_mut(&parent).unwrap().layer = 3;
        scene.velocities.insert(parent, Velocity::default());
        scene.tags.insert(parent, Tag("Player".to_string()));
        scene.healths.insert(parent, Health::default());
        scene.colliders.insert(
            parent,
            Collider {
                is_static: true,
                ..Collider::default()
            },
        );
        scene.scripts.insert(
            parent,
            Script {
                graph_name: "Main".to_string(),
                graph_data: "{\"nodes\":[]}".to_string(),
                enabled: true,
            },
        );
        scene.visibilities.insert(
            parent,
            Visibility {
                visible_in_editor: false,
                visible_in_game: true,
                expanded_in_hierarchy: false,
            },
        );
        assert!(scene.set_parent(child, parent));

        let written = save_scene(&scene, &path).unwrap();
        assert_eq!(
            written.extension().and_then(|extension| extension.to_str()),
            Some("alt_scene")
        );
        assert!(written.exists());

        let loaded = load_scene(&written).unwrap();
        assert_eq!(loaded.name, "Roundtrip");
        assert_eq!(loaded.entity_count(), 2);
        assert_eq!(loaded.get_entity_name(parent), "Parent");
        assert_eq!(loaded.get_position(parent), Vec2::new(10.0, 20.0));
        assert_eq!(
            loaded.sprites.get(&parent).unwrap().texture_path,
            "assets/textures/hero.png"
        );
        assert_eq!(loaded.sprites.get(&parent).unwrap().layer, 3);
        assert_eq!(loaded.get_parent(child), Some(parent));
        assert_eq!(loaded.tags.get(&parent).unwrap().0, "Player");
        assert!(loaded.healths.contains_key(&parent));
        assert!(loaded.colliders.get(&parent).unwrap().is_static);
        assert_eq!(
            loaded.scripts.get(&parent).unwrap().graph_name,
            "Main".to_string()
        );
        let visibility = loaded.visibilities.get(&parent).unwrap();
        assert!(!visibility.visible_in_editor);
        assert!(visibility.visible_in_game);
        assert!(!visibility.expanded_in_hierarchy);
    }

    #[test]
    fn loads_legacy_scene_file() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("legacy.alt_scene");
        let json = r#"{
          "version": "1.0",
          "sceneName": "test",
          "entities": [
            {
              "id": 0,
              "name": "Sprite",
              "transform": {"position":{"x":468.000,"y":347.000},"rotation":0.000,"scale":{"x":1.000,"y":1.000}},
              "sprite": {"texturePath":"./assets/textures\\legacy.png","layer":0.000,"visible":true}
            }
          ]
        }"#;
        fs::write(&path, json).unwrap();

        let scene = load_scene(&path).unwrap();
        assert_eq!(scene.name, "test");
        assert_eq!(scene.entity_count(), 1);
        let entity = scene.entity_ids()[0];
        assert_eq!(scene.get_position(entity), Vec2::new(468.0, 347.0));
        assert_eq!(
            scene.sprites.get(&entity).unwrap().texture_path,
            "./assets/textures/legacy.png"
        );
    }

    #[test]
    fn loads_v2_arrays_and_aliases() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("v2.alt_scene");
        let json = r#"{
          "version": 2,
          "scene_name": "v2",
          "entities": [
            {
              "id": 7,
              "name": "Hero",
              "transform": {"position":[1.0, 2.0],"rotation":90.0,"scale":[2.0, 3.0]},
              "sprite": {"texture_path":"hero.png","layer":1,"visible":true,"tint":[255,0,0,255]},
              "velocity": {"velocity":[5.0,6.0],"max_speed":42.0,"damping":0.5},
              "collider": {"shape":1.0,"size":[4.0,5.0],"offset":[1.0,1.0],"radius":2.0,"is_trigger":true,"is_static":true},
              "health": {"current":50.0,"max":75.0,"is_invulnerable":true,"invulnerability_time":0.25},
              "script": {"graph_name":"Main","graph_data":"{}","enabled":false},
              "visibility": {"visible_in_editor":false,"visible_in_game":true,"expanded_in_hierarchy":false}
            }
          ]
        }"#;
        fs::write(&path, json).unwrap();

        let scene = load_scene(&path).unwrap();
        let entity = scene.entity_ids()[0];
        assert_eq!(scene.name, "v2");
        assert_eq!(scene.get_position(entity), Vec2::new(1.0, 2.0));
        assert_eq!(scene.get_scale(entity), Vec2::new(2.0, 3.0));
        assert_eq!(scene.get_rotation(entity), 90.0);
        let sprite = scene.sprites.get(&entity).unwrap();
        assert_eq!(sprite.layer, 1);
        assert_eq!(sprite.tint, Color::new(1.0, 0.0, 0.0, 1.0));
        let velocity = scene.velocities.get(&entity).unwrap();
        assert_eq!(velocity.velocity, Vec2::new(5.0, 6.0));
        assert_eq!(velocity.max_speed, 42.0);
        assert_eq!(velocity.damping, 0.5);
        let collider = scene.colliders.get(&entity).unwrap();
        assert_eq!(collider.shape, ColliderShape::Circle);
        assert!(collider.is_trigger);
        assert!(collider.is_static);
        let health = scene.healths.get(&entity).unwrap();
        assert_eq!(health.current_health, 50.0);
        assert!(health.is_invulnerable);
        let script = scene.scripts.get(&entity).unwrap();
        assert_eq!(script.graph_name, "Main");
        assert!(!script.enabled);
        let visibility = scene.visibilities.get(&entity).unwrap();
        assert!(!visibility.visible_in_editor);
        assert!(visibility.visible_in_game);
    }

    #[test]
    fn loads_legacy_boolean_visibility() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("visibility.alt_scene");
        let json = r#"{
          "version": "1.0",
          "sceneName": "visibility",
          "entities": [{"id": 0, "visibility": false}]
        }"#;
        fs::write(&path, json).unwrap();

        let scene = load_scene(&path).unwrap();
        let visibility = scene.visibilities.get(&scene.entity_ids()[0]).unwrap();
        assert!(!visibility.visible_in_editor);
        assert!(!visibility.visible_in_game);
    }

    #[test]
    fn missing_fields_use_defaults() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("minimal.alt_scene");
        fs::write(&path, r#"{"entities":[{"id":0}]}"#).unwrap();

        let scene = load_scene(&path).unwrap();
        assert_eq!(scene.name, "Untitled Scene");
        let entity = scene.entity_ids()[0];
        assert_eq!(scene.get_transform(entity), Some(&Transform::default()));
        assert_eq!(scene.get_entity_name(entity), "Entity 0");
        assert_eq!(
            scene.visibilities.get(&entity),
            Some(&Visibility::default())
        );
    }

    #[test]
    fn invalid_json_returns_error() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("broken.alt_scene");
        fs::write(&path, "{ not json").unwrap();
        assert!(load_scene(&path).is_err());
    }

    #[test]
    fn unknown_fields_are_ignored() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("future.alt_scene");
        fs::write(
            &path,
            r#"{"version":99,"sceneName":"future","futureField":1,"entities":[{"id":0,"futureField":2}]}"#,
        )
        .unwrap();

        let scene = load_scene(&path).unwrap();
        assert_eq!(scene.name, "future");
        assert_eq!(scene.entity_count(), 1);
    }

    #[test]
    fn save_creates_parent_directories_and_returns_final_path() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("nested").join("level");
        let scene = Scene::new("Nested");

        let written = save_scene(&scene, &path).unwrap();
        assert_eq!(
            written,
            directory.path().join("nested").join("level.alt_scene")
        );
        assert!(written.exists());
    }

    #[test]
    fn with_scene_extension_does_not_duplicate_extension() {
        assert_eq!(
            with_scene_extension("level"),
            PathBuf::from("level.alt_scene")
        );
        assert_eq!(
            with_scene_extension("level.alt_scene"),
            PathBuf::from("level.alt_scene")
        );
        assert_eq!(
            with_scene_extension("LEVEL.ALT_SCENE"),
            PathBuf::from("LEVEL.ALT_SCENE")
        );
    }

    #[test]
    fn saved_scene_is_valid_json() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("scene.alt_scene");
        let mut scene = Scene::new("JSON");
        let entity = scene.create_entity();
        scene.set_texture(entity, "assets/textures\\hero.png");
        save_scene(&scene, &path).unwrap();

        let text = fs::read_to_string(&path).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["version"], SCENE_VERSION);
        assert_eq!(value["sceneName"], "JSON");
        assert_eq!(
            value["entities"][0]["sprite"]["texturePath"],
            "assets/textures/hero.png"
        );
    }

    #[test]
    fn shipped_example_scene_loads_and_has_hierarchy() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("scenes")
            .join("example.alt_scene");
        let scene = load_scene(&path).unwrap();

        assert_eq!(scene.name, "Example");
        assert_eq!(scene.entity_count(), 3);
        let player = crate::systems::find_player_entity(&scene);
        assert!(scene.is_valid(player));
        assert_eq!(scene.get_children(player).len(), 1);

        let companion = scene.get_children(player)[0];
        let world = scene.world_transform(companion).unwrap();
        assert!(world.position.x > 0.0);
        assert!(world.scale.x < 1.0);

        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        for entity in scene.entity_ids() {
            if let Some(sprite) = scene.sprites.get(&entity) {
                let path = root.join(&sprite.texture_path);
                assert!(
                    path.is_file(),
                    "example scene references missing texture {}",
                    sprite.texture_path
                );
            }
        }
    }

    #[test]
    fn saved_entity_ids_are_stable_and_sorted() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("ids.alt_scene");
        let mut scene = Scene::new("Ids");
        let first = scene.create_entity();
        let second = scene.create_entity();
        let third = scene.create_entity();
        scene.destroy_entity(second);
        let reused = scene.create_entity();
        assert!(scene.is_valid(first));
        assert!(scene.is_valid(third));
        assert!(scene.is_valid(reused));
        assert_eq!(reused.index, second.index);

        save_scene(&scene, &path).unwrap();
        let loaded = load_scene(&path).unwrap();
        assert_eq!(loaded.entity_count(), 3);
        let loaded_ids = loaded.entity_ids();
        assert_eq!(
            loaded_ids
                .iter()
                .map(|entity| entity.index)
                .collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
        assert!(loaded_ids.iter().all(|entity| loaded.is_valid(*entity)));
    }
}
