use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const PROJECT_CONFIG_FILE: &str = "project.alt_config";

/// Configuration written into an exported game folder.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectConfig {
    #[serde(default)]
    pub start_scene: String,
    #[serde(default)]
    pub engine_version: String,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            start_scene: "main".to_string(),
            engine_version: "1.0".to_string(),
        }
    }
}

/// Loads `project.alt_config` from a project directory.
pub fn load_project_config(project_dir: impl AsRef<Path>) -> Result<ProjectConfig, String> {
    let path = project_dir.as_ref().join(PROJECT_CONFIG_FILE);
    let contents = fs::read_to_string(&path)
        .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
    let config: ProjectConfig = serde_json::from_str(&contents)
        .map_err(|error| format!("failed to parse {}: {error}", path.display()))?;
    if config.start_scene.trim().is_empty() {
        return Err(format!("{} has an empty start_scene", path.display()));
    }
    Ok(config)
}

/// Writes a `project.alt_config` file into `project_dir`.
pub fn write_project_config(
    project_dir: impl AsRef<Path>,
    start_scene: &str,
) -> Result<(), String> {
    let path = project_dir.as_ref().join(PROJECT_CONFIG_FILE);
    let config = ProjectConfig {
        start_scene: start_scene.to_string(),
        engine_version: "1.0".to_string(),
    };
    let json = serde_json::to_string_pretty(&config)
        .map_err(|error| format!("failed to serialize project config: {error}"))?;
    fs::write(&path, json)
        .map_err(|error| format!("failed to write {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    fn temp_dir() -> std::path::PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "alt_config_test_{}_{}",
            std::process::id(),
            id
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn writes_and_loads_config() {
        let dir = temp_dir();
        write_project_config(&dir, "level_1").unwrap();
        let config = load_project_config(&dir).unwrap();
        assert_eq!(config.start_scene, "level_1");
        assert_eq!(config.engine_version, "1.0");
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn loads_legacy_config() {
        let dir = temp_dir();
        fs::write(
            dir.join(PROJECT_CONFIG_FILE),
            r#"{ "start_scene": "test", "engine_version": "1.0" }"#,
        )
        .unwrap();
        assert_eq!(load_project_config(&dir).unwrap().start_scene, "test");
        fs::remove_dir_all(dir).ok();
    }
}
