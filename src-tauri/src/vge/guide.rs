use rand::Rng;
use serde::{Deserialize, Serialize};

use super::geom_util::{
    apply_echo_layer, filleted_polygon_path, normalize_elements_to_box, normalize_single_path,
    sample_path_polygon, Pt,
};
use super::noise::Noise2D;
use super::{PathElement, ShapeDna};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GuideKind {
    None,
    Circle,
    Square,
    RoundedSquare,
    Triangle,
    Hexagon,
    Star,
    Custom,
}

impl Default for GuideKind {
    fn default() -> Self {
        Self::None
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum GuideAction {
    Clip,
    Frame,
    Morph,
}

impl Default for GuideAction {
    fn default() -> Self {
        Self::Clip
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuideConfig {
    #[serde(default)]
    pub kind: GuideKind,
    #[serde(default)]
    pub action: GuideAction,
    #[serde(default)]
    pub custom_path: Option<String>,
    #[serde(default = "default_true")]
    pub include_outline: bool,
}

fn default_true() -> bool {
    true
}

impl Default for GuideConfig {
    fn default() -> Self {
        Self {
            kind: GuideKind::None,
            action: GuideAction::Clip,
            custom_path: None,
            include_outline: true,
        }
    }
}

/// Extracts an SVG path `d` string if the user pasted a full `<svg>...</svg>` or `<path d="..."/>`.
pub fn extract_svg_path_data(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    // If it contains `<path` or `d="`, extract all `d="..."` / `d='...'` attributes and join them
    if trimmed.contains('<') {
        let mut combined = String::new();
        let mut rest = trimmed;
        while let Some(idx) = rest.find("d=") {
            let after = &rest[idx + 2..].trim_start();
            let quote = after.chars().next();
            if quote == Some('"') || quote == Some('\'') {
                let q = quote.unwrap();
                let inner = &after[1..];
                if let Some(end) = inner.find(q) {
                    let seg = inner[..end].trim();
                    if !seg.is_empty() {
                        if !combined.is_empty() {
                            combined.push(' ');
                        }
                        combined.push_str(seg);
                    }
                    rest = &inner[end + 1..];
                    continue;
                }
            }
            rest = &rest[idx + 2..];
        }
        if !combined.is_empty() {
            return Some(combined);
        }
        return None;
    }

    // Otherwise treat as raw path `d` string if it starts with M/m
    if trimmed.starts_with('M') || trimmed.starts_with('m') {
        Some(trimmed.to_string())
    } else {
        None
    }
}

pub fn build_guide_path(guide: &GuideConfig, vb_w: f64, vb_h: f64, margin: f64) -> Option<String> {
    if guide.kind == GuideKind::None {
        return None;
    }

    let cx = vb_w / 2.0;
    let cy = vb_h / 2.0;
    let w = (vb_w - margin * 2.0).max(40.0);
    let h = (vb_h - margin * 2.0).max(40.0);
    let r = w.min(h) / 2.0;

    match guide.kind {
        GuideKind::None => None,
        GuideKind::Circle => {
            // Approximated with 64-point smooth polygon or 2-arc SVG path
            Some(format!(
                "M {:.2} {:.2} A {:.2} {:.2} 0 1 0 {:.2} {:.2} A {:.2} {:.2} 0 1 0 {:.2} {:.2} Z",
                cx - r, cy, r, r, cx + r, cy, r, r, cx - r, cy
            ))
        }
        GuideKind::Square => {
            let x0 = cx - w / 2.0;
            let y0 = cy - h / 2.0;
            Some(format!(
                "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                x0, y0, x0 + w, y0, x0 + w, y0 + h, x0, y0 + h
            ))
        }
        GuideKind::RoundedSquare => {
            let x0 = cx - w / 2.0;
            let y0 = cy - h / 2.0;
            let pts = [
                Pt { x: x0, y: y0 },
                Pt { x: x0 + w, y: y0 },
                Pt { x: x0 + w, y: y0 + h },
                Pt { x: x0, y: y0 + h },
            ];
            Some(filleted_polygon_path(&pts, 0.22))
        }
        GuideKind::Triangle => {
            let pts: Vec<Pt> = (0..3)
                .map(|i| {
                    let a = -std::f64::consts::FRAC_PI_2 + (i as f64 / 3.0) * std::f64::consts::TAU;
                    Pt {
                        x: cx + a.cos() * r,
                        y: cy + a.sin() * r,
                    }
                })
                .collect();
            Some(filleted_polygon_path(&pts, 0.06))
        }
        GuideKind::Hexagon => {
            let pts: Vec<Pt> = (0..6)
                .map(|i| {
                    let a = -std::f64::consts::FRAC_PI_2 + (i as f64 / 6.0) * std::f64::consts::TAU;
                    Pt {
                        x: cx + a.cos() * r,
                        y: cy + a.sin() * r,
                    }
                })
                .collect();
            Some(filleted_polygon_path(&pts, 0.05))
        }
        GuideKind::Star => {
            let inner_r = r * 0.44;
            let pts: Vec<Pt> = (0..10)
                .map(|i| {
                    let a = -std::f64::consts::FRAC_PI_2 + (i as f64 / 10.0) * std::f64::consts::TAU;
                    let rad = if i % 2 == 0 { r } else { inner_r };
                    Pt {
                        x: cx + a.cos() * rad,
                        y: cy + a.sin() * rad,
                    }
                })
                .collect();
            Some(filleted_polygon_path(&pts, 0.04))
        }
        GuideKind::Custom => {
            let raw = guide.custom_path.as_deref()?;
            let d = extract_svg_path_data(raw)?;
            let norm = normalize_single_path(&d, vb_w, vb_h, margin);
            if norm.is_empty() {
                None
            } else {
                Some(norm)
            }
        }
    }
}

/// Applies the active guide constraint (`Clip`, `Frame`, or `Morph`) to generated elements.
/// Returns `(elements, optional_clip_path_d)`.
pub fn apply_guide<R: Rng>(
    rng: &mut R,
    mut elements: Vec<PathElement>,
    guide: &GuideConfig,
    dna: &ShapeDna,
    palette: &[String],
    vb_w: f64,
    vb_h: f64,
    margin: f64,
) -> (Vec<PathElement>, Option<String>) {
    let Some(guide_d) = build_guide_path(guide, vb_w, vb_h, margin) else {
        normalize_elements_to_box(&mut elements, vb_w, vb_h, margin);
        return (elements, None);
    };

    match guide.action {
        GuideAction::Clip => {
            // Normalize pattern to slightly overflow/fill the guide so clipping looks rich
            normalize_elements_to_box(&mut elements, vb_w, vb_h, margin * 0.65);
            (elements, Some(guide_d))
        }
        GuideAction::Frame => {
            // Fit generated pattern cleanly inside the guide container (pure paths, no clipPath)
            let inner_margin = margin + (vb_w.min(vb_h) - margin * 2.0) * 0.14;
            normalize_elements_to_box(&mut elements, vb_w, vb_h, inner_margin);

            let mut framed = Vec::with_capacity(elements.len() + 1);
            framed.push(PathElement {
                d: guide_d,
                closed: true,
                fill: Some("none".to_string()),
                even_odd: false,
            });
            framed.extend(elements);
            (framed, None)
        }
        GuideAction::Morph => {
            let mut base_pts = sample_path_polygon(&guide_d, 14);
            if base_pts.len() < 8 {
                normalize_elements_to_box(&mut elements, vb_w, vb_h, margin);
                return (elements, None);
            }

            let noise = Noise2D::new(rng);
            let cx = vb_w / 2.0;
            let cy = vb_h / 2.0;
            let warp_strength = 10.0 + dna.warp_amp * 52.0;
            let freq = dna.warp_freq * 0.015;
            let harm = dna.harmonics.max(2) as f64;

            let total_pts = base_pts.len() as f64;
            for (idx, pt) in base_pts.iter_mut().enumerate() {
                let t = idx as f64 / total_pts;
                let angle = t * std::f64::consts::TAU;
                let wave = (angle * harm + dna.twist * 3.0).sin() * (dna.roughness * 18.0);
                let dx = pt.x - cx;
                let dy = pt.y - cy;
                let dist = (dx * dx + dy * dy).sqrt().max(1.0);
                let nx = noise.fbm(pt.x * freq, pt.y * freq, 2) * warp_strength;
                let ny = noise.fbm(pt.x * freq + 11.7, pt.y * freq + 5.3, 2) * warp_strength;

                pt.x += (dx / dist) * wave + nx;
                pt.y += (dy / dist) * wave + ny;
            }

            let morphed_d = filleted_polygon_path(&base_pts, dna.fillet.max(0.18));
            let fill = palette
                .first()
                .cloned()
                .unwrap_or_else(|| "#6366f1".to_string());

            let mut out = vec![PathElement {
                d: morphed_d,
                closed: true,
                fill: Some(fill),
                even_odd: dna.cutout_mode,
            }];

            if dna.layers > 1 {
                apply_echo_layer(&mut out, dna.twist * 0.4, 0.58);
            }
            if dna.layers > 2 {
                // Blend a subtle inner accent from the VGE pattern
                normalize_elements_to_box(&mut elements, vb_w, vb_h, margin * 2.2);
                if let Some(first_el) = elements.into_iter().next() {
                    out.push(first_el);
                }
            }

            normalize_elements_to_box(&mut out, vb_w, vb_h, margin);
            (out, None)
        }
    }
}
