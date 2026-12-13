use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct BoxInfo {
    pub name: String,
    pub shape_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct SavedShape {
    pub box_name: String,
    pub name: String,
    pub svg: String,
}

fn sanitize_name(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Name cannot be empty.".to_string());
    }
    let invalid = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
    if trimmed.chars().any(|c| invalid.contains(&c) || c.is_control()) {
        return Err("Name contains invalid filename characters.".to_string());
    }
    if trimmed == "." || trimmed == ".." {
        return Err("Invalid name.".to_string());
    }
    Ok(trimmed.to_string())
}

fn ensure_default_box(boxes_dir: &Path) {
    let _ = fs::create_dir_all(boxes_dir);
    let has_any = fs::read_dir(boxes_dir)
        .map(|rd| rd.filter_map(Result::ok).any(|e| e.path().is_dir()))
        .unwrap_or(false);
    if !has_any {
        let _ = fs::create_dir_all(boxes_dir.join("Favorites"));
    }
}

fn count_svgs(dir: &Path) -> usize {
    fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .filter(|e| {
                    e.path()
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .map(|ext| ext.eq_ignore_ascii_case("svg"))
                        .unwrap_or(false)
                })
                .count()
        })
        .unwrap_or(0)
}

pub fn list_boxes(boxes_dir: &Path) -> Result<Vec<BoxInfo>, String> {
    ensure_default_box(boxes_dir);
    let mut boxes = Vec::new();
    let entries = fs::read_dir(boxes_dir).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                boxes.push(BoxInfo {
                    name: name.to_string(),
                    shape_count: count_svgs(&path),
                });
            }
        }
    }
    boxes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(boxes)
}

pub fn create_box(boxes_dir: &Path, name: &str) -> Result<BoxInfo, String> {
    let clean = sanitize_name(name)?;
    let target = boxes_dir.join(&clean);
    if target.exists() {
        return Err(format!("Box \"{clean}\" already exists."));
    }
    fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    Ok(BoxInfo {
        name: clean,
        shape_count: 0,
    })
}

pub fn rename_box(boxes_dir: &Path, old_name: &str, new_name: &str) -> Result<String, String> {
    let old_clean = sanitize_name(old_name)?;
    let new_clean = sanitize_name(new_name)?;
    let src = boxes_dir.join(&old_clean);
    let dst = boxes_dir.join(&new_clean);
    if !src.is_dir() {
        return Err(format!("Box \"{old_clean}\" does not exist."));
    }
    if dst.exists() {
        return Err(format!("Box \"{new_clean}\" already exists."));
    }
    fs::rename(&src, &dst).map_err(|e| e.to_string())?;
    Ok(new_clean)
}

pub fn delete_box(boxes_dir: &Path, name: &str) -> Result<(), String> {
    let clean = sanitize_name(name)?;
    let target = boxes_dir.join(&clean);
    if !target.is_dir() {
        return Err(format!("Box \"{clean}\" does not exist."));
    }
    fs::remove_dir_all(&target).map_err(|e| e.to_string())
}

fn shape_path(boxes_dir: &Path, box_name: &str, shape_name: &str) -> Result<PathBuf, String> {
    let b = sanitize_name(box_name)?;
    let s = sanitize_name(shape_name)?;
    let s_stem = s.strip_suffix(".svg").unwrap_or(&s);
    Ok(boxes_dir.join(b).join(format!("{s_stem}.svg")))
}

pub fn list_shapes(boxes_dir: &Path, box_name: &str) -> Result<Vec<SavedShape>, String> {
    let b = sanitize_name(box_name)?;
    let dir = boxes_dir.join(&b);
    if !dir.is_dir() {
        return Err(format!("Box \"{b}\" not found."));
    }
    let mut shapes = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        let is_svg = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("svg"))
            .unwrap_or(false);
        if is_svg {
            if let (Some(stem), Ok(svg)) = (
                path.file_stem().and_then(|s| s.to_str()),
                fs::read_to_string(&path),
            ) {
                shapes.push(SavedShape {
                    box_name: b.clone(),
                    name: stem.to_string(),
                    svg,
                });
            }
        }
    }
    shapes.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(shapes)
}

pub fn save_shape(
    boxes_dir: &Path,
    box_name: &str,
    shape_name: &str,
    svg: &str,
) -> Result<SavedShape, String> {
    let b = sanitize_name(box_name)?;
    let box_dir = boxes_dir.join(&b);
    fs::create_dir_all(&box_dir).map_err(|e| e.to_string())?;

    let path = shape_path(boxes_dir, &b, shape_name)?;
    let final_name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Shape")
        .to_string();

    fs::write(&path, svg).map_err(|e| e.to_string())?;
    Ok(SavedShape {
        box_name: b,
        name: final_name,
        svg: svg.to_string(),
    })
}

pub fn rename_shape(
    boxes_dir: &Path,
    box_name: &str,
    old_name: &str,
    new_name: &str,
) -> Result<String, String> {
    let src = shape_path(boxes_dir, box_name, old_name)?;
    let dst = shape_path(boxes_dir, box_name, new_name)?;
    if !src.is_file() {
        return Err("Shape file not found.".to_string());
    }
    if dst.exists() {
        return Err("A shape with that name already exists in this Box.".to_string());
    }
    fs::rename(&src, &dst).map_err(|e| e.to_string())?;
    Ok(dst
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(new_name)
        .to_string())
}

pub fn delete_shape(boxes_dir: &Path, box_name: &str, shape_name: &str) -> Result<(), String> {
    let target = shape_path(boxes_dir, box_name, shape_name)?;
    if !target.is_file() {
        return Err("Shape file not found.".to_string());
    }
    fs::remove_file(&target).map_err(|e| e.to_string())
}

pub fn search_shapes(boxes_dir: &Path, query: &str) -> Result<Vec<SavedShape>, String> {
    ensure_default_box(boxes_dir);
    let q = query.trim().to_lowercase();
    let mut results = Vec::new();
    for b in list_boxes(boxes_dir)? {
        for shape in list_shapes(boxes_dir, &b.name)? {
            if q.is_empty() || shape.name.to_lowercase().contains(&q) {
                results.push(shape);
            }
        }
    }
    Ok(results)
}
