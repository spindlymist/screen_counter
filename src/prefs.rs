use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Preferences {
    #[serde(default = "default_show_tooltips")]
    pub show_tooltips: bool,
}

const fn default_show_tooltips() -> bool { true }

impl Default for Preferences {
    fn default() -> Self {
        Self {
            show_tooltips: default_show_tooltips()
        }
    }
}

pub fn get_default_prefs_path() -> anyhow::Result<PathBuf> {
    let exe_path = std::env::current_exe()?;
    let app_dir = exe_path.parent().unwrap();
    Ok(app_dir.join("screen_counter.toml"))
}

pub fn load_preferences_from_path(path: impl AsRef<Path>) -> anyhow::Result<Preferences> {
    let contents = fs::read_to_string(path)?;
    let prefs: Preferences = toml::from_str(&contents)?;
    Ok(prefs)
}

pub fn load_preferences() -> anyhow::Result<Preferences> {
    let path = get_default_prefs_path()?;
    load_preferences_from_path(path)
}

pub fn save_preferences_to_path(path: impl AsRef<Path>, prefs: &Preferences) -> anyhow::Result<()> {
    let contents = toml::to_string_pretty(prefs)?;
    fs::write(path, contents)?;
    Ok(())
}

pub fn save_preferences(prefs: &Preferences) -> anyhow::Result<()> {
    let path = get_default_prefs_path()?;
    save_preferences_to_path(path, prefs)
}
