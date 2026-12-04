//! Gespeicherte Einstellungen und eigene Presets (je eine TOML-Datei).
//! Ablage nach FRAMEWORK.md §2: `<Konfig-Ordner>/tiu-astro-magnification/`.

use std::path::{Path, PathBuf};

use tiu_astro_magnification_core::Setup;

pub fn config_dir() -> Option<PathBuf> {
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    base.map(|b| b.join("tiu-astro-magnification"))
}

pub fn load(path: &Path) -> Option<Setup> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| Setup::from_toml(&t).ok())
}

pub fn save(path: &Path, setup: &Setup) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = setup.to_toml().map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

/// Dateiname eines Presets; `None`, wenn vom Namen nichts Brauchbares bleibt.
pub fn preset_path(dir: &Path, name: &str) -> Option<PathBuf> {
    let clean: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || " -_().+".contains(c) {
                c
            } else {
                '-'
            }
        })
        .collect();
    let clean = clean.trim_matches(['.', ' ']);
    (!clean.is_empty()).then(|| dir.join("presets").join(format!("{clean}.toml")))
}

/// Namen der gespeicherten Presets, sortiert.
pub fn presets(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir.join("presets")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        // macOS legt auf manchen Laufwerken „._“-Begleitdateien an
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .filter(|n| !n.starts_with('.'))
        .collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_names_stay_inside_the_folder() {
        let d = Path::new("/cfg");
        assert_eq!(preset_path(d, "../x"), Some(d.join("presets/-x.toml")));
        assert_eq!(preset_path(d, " .. "), None);
    }

    #[test]
    fn save_and_load() {
        let dir = std::env::temp_dir().join(format!("tiu-astro-test-{}", std::process::id()));
        let p = preset_path(&dir, "Refractor 90/900").unwrap();
        let s = Setup {
            barlow: 2.0,
            ..Setup::default()
        };
        save(&p, &s).unwrap();
        assert_eq!(load(&p), Some(s));
        assert_eq!(presets(&dir), ["Refractor 90-900"]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
