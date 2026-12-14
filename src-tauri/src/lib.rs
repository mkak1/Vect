mod boxes;
mod clipboard;
mod config;
mod vge;

use boxes::{BoxInfo, SavedShape};
use config::{load_config, resolve_paths, save_config, AppConfig};
use serde::Serialize;
use std::fs;
use tauri::AppHandle;
use vge::{generate_batch, mutate_shape, GenerateParams, GeneratedShape, ShapeDna};

#[derive(Serialize)]
struct PrefsPayload {
    config: AppConfig,
    portable: bool,
    active_boxes_dir: String,
    custom_theme_css: Option<String>,
}

#[tauri::command]
fn cmd_generate_batch(params: GenerateParams) -> Vec<GeneratedShape> {
    generate_batch(&params)
}

#[tauri::command]
fn cmd_mutate_shape(dna: ShapeDna) -> Vec<GeneratedShape> {
    mutate_shape(&dna)
}

#[tauri::command]
fn cmd_copy_svg(svg: String) -> Result<(), String> {
    clipboard::copy_svg_to_clipboard(&svg)
}

#[tauri::command]
fn cmd_get_preferences(app: AppHandle) -> PrefsPayload {
    let config = load_config(&app);
    let paths = resolve_paths(&app, &config);
    let custom_theme_css = fs::read_to_string(paths.themes_dir.join("custom.css")).ok();

    PrefsPayload {
        config,
        portable: paths.portable,
        active_boxes_dir: paths.active_boxes_dir.to_string_lossy().to_string(),
        custom_theme_css,
    }
}

#[tauri::command]
fn cmd_save_preferences(app: AppHandle, config: AppConfig) -> Result<PrefsPayload, String> {
    let saved = save_config(&app, config)?;
    let paths = resolve_paths(&app, &saved);
    let custom_theme_css = fs::read_to_string(paths.themes_dir.join("custom.css")).ok();

    Ok(PrefsPayload {
        config: saved,
        portable: paths.portable,
        active_boxes_dir: paths.active_boxes_dir.to_string_lossy().to_string(),
        custom_theme_css,
    })
}

#[tauri::command]
fn cmd_list_boxes(app: AppHandle) -> Result<Vec<BoxInfo>, String> {
    let config = load_config(&app);
    let paths = resolve_paths(&app, &config);
    boxes::list_boxes(&paths.active_boxes_dir)
}

#[tauri::command]
fn cmd_create_box(app: AppHandle, name: String) -> Result<BoxInfo, String> {
    let config = load_config(&app);
    let paths = resolve_paths(&app, &config);
    boxes::create_box(&paths.active_boxes_dir, &name)
}

#[tauri::command]
fn cmd_rename_box(app: AppHandle, old_name: String, new_name: String) -> Result<String, String> {
    let config = load_config(&app);
    let paths = resolve_paths(&app, &config);
    boxes::rename_box(&paths.active_boxes_dir, &old_name, &new_name)
}

#[tauri::command]
fn cmd_delete_box(app: AppHandle, name: String) -> Result<(), String> {
    let config = load_config(&app);
    let paths = resolve_paths(&app, &config);
    boxes::delete_box(&paths.active_boxes_dir, &name)
}

#[tauri::command]
fn cmd_list_shapes(app: AppHandle, box_name: String) -> Result<Vec<SavedShape>, String> {
    let config = load_config(&app);
    let paths = resolve_paths(&app, &config);
    boxes::list_shapes(&paths.active_boxes_dir, &box_name)
}

#[tauri::command]
fn cmd_save_shape(
    app: AppHandle,
    box_name: String,
    shape_name: String,
    svg: String,
) -> Result<SavedShape, String> {
    let config = load_config(&app);
    let paths = resolve_paths(&app, &config);
    boxes::save_shape(&paths.active_boxes_dir, &box_name, &shape_name, &svg)
}

#[tauri::command]
fn cmd_rename_shape(
    app: AppHandle,
    box_name: String,
    old_name: String,
    new_name: String,
) -> Result<String, String> {
    let config = load_config(&app);
    let paths = resolve_paths(&app, &config);
    boxes::rename_shape(&paths.active_boxes_dir, &box_name, &old_name, &new_name)
}

#[tauri::command]
fn cmd_delete_shape(app: AppHandle, box_name: String, shape_name: String) -> Result<(), String> {
    let config = load_config(&app);
    let paths = resolve_paths(&app, &config);
    boxes::delete_shape(&paths.active_boxes_dir, &box_name, &shape_name)
}

#[tauri::command]
fn cmd_search_shapes(app: AppHandle, query: String) -> Result<Vec<SavedShape>, String> {
    let config = load_config(&app);
    let paths = resolve_paths(&app, &config);
    boxes::search_shapes(&paths.active_boxes_dir, &query)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            cmd_generate_batch,
            cmd_mutate_shape,
            cmd_copy_svg,
            cmd_get_preferences,
            cmd_save_preferences,
            cmd_list_boxes,
            cmd_create_box,
            cmd_rename_box,
            cmd_delete_box,
            cmd_list_shapes,
            cmd_save_shape,
            cmd_rename_shape,
            cmd_delete_shape,
            cmd_search_shapes,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Vect");
}
