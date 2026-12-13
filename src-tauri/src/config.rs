use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub history_limit: usize,
    pub boxes_dir: Option<String>,
    pub theme: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            history_limit: 25,
            boxes_dir: None,
            theme: "dark".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ResolvedPaths {
    pub portable: bool,
    pub config_file: PathBuf,
    pub default_boxes_dir: PathBuf,
    pub active_boxes_dir: PathBuf,
    pub themes_dir: PathBuf,
}

/// Detects Blender/Godot-style portable mode:
/// If `<exe_dir>/data` or `<exe_dir>/portable` exists, all data stays inside `<exe_dir>/data`.
pub fn resolve_paths(app: &AppHandle, config: &AppConfig) -> ResolvedPaths {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    let portable_data = exe_dir.join("data");
    let portable_marker = exe_dir.join("portable");
    let portable = portable_data.is_dir() || portable_marker.exists();

    let base_dir = if portable {
        portable_data
    } else {
        app.path()
            .app_config_dir()
            .unwrap_or_else(|_| exe_dir.join("data"))
    };

    let default_boxes_dir = if portable {
        base_dir.join("Boxes")
    } else {
        app.path()
            .document_dir()
            .map(|d| d.join("Vect").join("Boxes"))
            .unwrap_or_else(|_| base_dir.join("Boxes"))
    };

    let active_boxes_dir = config
        .boxes_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| default_boxes_dir.clone());

    let themes_dir = base_dir.join("themes");
    let config_file = base_dir.join("config.json");

    let _ = fs::create_dir_all(&base_dir);
    let _ = fs::create_dir_all(&active_boxes_dir);
    let _ = fs::create_dir_all(&themes_dir);

    ResolvedPaths {
        portable,
        config_file,
        default_boxes_dir,
        active_boxes_dir,
        themes_dir,
    }
}

pub fn load_config(app: &AppHandle) -> AppConfig {
    let probe = resolve_paths(app, &AppConfig::default());
    if let Ok(raw) = fs::read_to_string(&probe.config_file) {
        if let Ok(mut parsed) = serde_json::from_str::<AppConfig>(&raw) {
            parsed.history_limit = parsed.history_limit.clamp(1, 200);
            return parsed;
        }
    }
    AppConfig::default()
}

pub fn save_config(app: &AppHandle, mut config: AppConfig) -> Result<AppConfig, String> {
    config.history_limit = config.history_limit.clamp(1, 200);
    if let Some(ref dir) = config.boxes_dir {
        if dir.trim().is_empty() {
            config.boxes_dir = None;
        }
    }

    let paths = resolve_paths(app, &config);
    let json = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    fs::write(&paths.config_file, json).map_err(|e| format!("Failed to write config: {e}"))?;
    Ok(config)
}
