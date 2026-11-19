//! Core of the ALTernative engine: entities, components, scenes, systems,
//! scene serialization, project configuration and filesystem helpers.

pub mod components;
pub mod config;
pub mod entity;
pub mod resources;
pub mod scene;
pub mod serialization;
pub mod systems;

pub use components::*;
pub use config::{load_project_config, write_project_config, ProjectConfig};
pub use entity::{Entity, INVALID_ENTITY};
pub use scene::Scene;
pub use serialization::{load_scene, new_scene, save_scene};
pub use systems::movement_update;
