use std::fs;
use std::path::{Path, PathBuf};

pub const TEXTURE_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "bmp"];

/// Fixes Windows-style paths (`assets\\textures\\hero.png`) so old scene files
/// keep working on Linux and macOS.
pub fn fix_path(path: &str) -> PathBuf {
    if path.contains('\\') {
        PathBuf::from(path.replace('\\', "/"))
    } else {
        PathBuf::from(path)
    }
}

/// Resolves a texture path using the same fallback rules as the original
/// `ResourceManager`:
/// 1. absolute path or path relative to the process cwd;
/// 2. relative to the project base path;
/// 3. inside `<base>/assets/textures` by file name.
pub fn resolve_path(base: &Path, path: &str) -> PathBuf {
    let fixed = fix_path(path);
    if fixed.is_absolute() && fixed.exists() {
        return fixed;
    }
    if fixed.exists() {
        return fixed;
    }
    if !base.as_os_str().is_empty() {
        let relative = base.join(&fixed);
        if relative.exists() {
            return relative;
        }
        if let Some(file_name) = fixed.file_name() {
            let asset = base.join("assets").join("textures").join(file_name);
            if asset.exists() {
                return asset;
            }
        }
    }
    fixed
}

pub fn is_texture_file(path: impl AsRef<Path>) -> bool {
    path.as_ref()
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            TEXTURE_EXTENSIONS
                .iter()
                .any(|candidate| extension.eq_ignore_ascii_case(candidate))
        })
        .unwrap_or(false)
}

/// Scans a directory for supported image files and returns them sorted.
pub fn scan_textures(directory: impl AsRef<Path>) -> Vec<PathBuf> {
    let directory = directory.as_ref();
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };

    let mut textures: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && is_texture_file(path))
        .collect();

    textures.sort_by(|a, b| {
        a.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
            .cmp(
                &b.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase(),
            )
    });
    textures
}

/// Lists `.alt_scene` files in a directory, sorted by name.
pub fn scan_scenes(directory: impl AsRef<Path>) -> Vec<PathBuf> {
    let directory = directory.as_ref();
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };

    let mut scenes: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .to_string_lossy()
                    .to_lowercase()
                    .ends_with(crate::serialization::SCENE_EXTENSION)
        })
        .collect();
    scenes.sort_by(|a, b| {
        a.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
            .cmp(
                &b.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase(),
            )
    });
    scenes
}

pub fn file_name(path: impl AsRef<Path>) -> String {
    path.as_ref()
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn file_stem(path: impl AsRef<Path>) -> String {
    path.as_ref()
        .file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn format_file_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} {}", UNITS[unit])
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fix_path_converts_backslashes() {
        assert_eq!(
            fix_path("./assets/textures\\hero.png"),
            PathBuf::from("./assets/textures/hero.png")
        );
    }

    #[test]
    fn resolve_falls_back_to_assets_textures() {
        let dir = std::env::temp_dir().join(format!("alt_res_test_{}", std::process::id()));
        let textures = dir.join("assets").join("textures");
        fs::create_dir_all(&textures).unwrap();
        fs::write(textures.join("hero.png"), b"not an image").unwrap();

        let resolved = resolve_path(&dir, "hero.png");
        assert_eq!(resolved, textures.join("hero.png"));

        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn detects_texture_extensions() {
        assert!(is_texture_file("a.PNG"));
        assert!(is_texture_file("a.jpeg"));
        assert!(!is_texture_file("a.txt"));
    }

    #[test]
    fn formats_file_size() {
        assert_eq!(format_file_size(512), "512 B");
        assert_eq!(format_file_size(1536), "1.5 KB");
    }
}
