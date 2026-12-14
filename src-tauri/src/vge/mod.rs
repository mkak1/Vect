pub mod abstract_gen;
pub mod color;
pub mod dna;
pub mod geom_util;
pub mod geometric;
pub mod guide;
pub mod isometric_arch;
pub mod noise;
pub mod organic;

use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::SeedableRng;
use serde::{Deserialize, Serialize};

pub use color::ColorTheory;
pub use dna::ShapeDna;
pub use guide::GuideConfig;
use noise::Noise2D;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ShapeMode {
    Organic,
    Geometric,
    Abstract,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Complexity {
    Simple,
    Balanced,
    Intricate,
}

impl Default for Complexity {
    fn default() -> Self {
        Self::Balanced
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MixMode {
    Auto,
    Pure,
    Modifier,
    Hybrid,
}

impl Default for MixMode {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum OutputUnit {
    Px,
    Mm,
    Cm,
    In,
}

impl Default for OutputUnit {
    fn default() -> Self {
        Self::Px
    }
}

impl OutputUnit {
    pub fn suffix(self) -> &'static str {
        match self {
            OutputUnit::Px => "",
            OutputUnit::Mm => "mm",
            OutputUnit::Cm => "cm",
            OutputUnit::In => "in",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LaserMode {
    Standard,
    Cut,
    Engrave,
}

impl Default for LaserMode {
    fn default() -> Self {
        Self::Standard
    }
}

pub fn default_dim() -> f64 {
    400.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateParams {
    pub mode: ShapeMode,
    pub complexity: Complexity,
    pub color_theory: ColorTheory,
    #[serde(default)]
    pub mix_mode: MixMode,
    pub stroke_width: f64,
    #[serde(default = "default_dim")]
    pub output_width: f64,
    #[serde(default = "default_dim")]
    pub output_height: f64,
    #[serde(default)]
    pub output_unit: OutputUnit,
    #[serde(default)]
    pub laser_mode: LaserMode,
    #[serde(default)]
    pub guide: GuideConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedShape {
    pub id: String,
    pub mode: ShapeMode,
    pub seed: u64,
    pub dna: ShapeDna,
    pub svg: String,
}

pub struct PathElement {
    pub d: String,
    pub closed: bool,
    pub fill: Option<String>,
    pub even_odd: bool,
}

fn generate_for_mode<R: rand::Rng>(
    rng: &mut R,
    mode: ShapeMode,
    dna: &ShapeDna,
    palette: &[String],
) -> Vec<PathElement> {
    match mode {
        ShapeMode::Organic => organic::generate_organic(rng, dna, palette),
        ShapeMode::Geometric => geometric::generate_geometric(rng, dna, palette),
        ShapeMode::Abstract => abstract_gen::generate_abstract(rng, dna, palette),
    }
}

fn compute_viewbox(output_width: f64, output_height: f64) -> (f64, f64) {
    let w = output_width.max(1.0);
    let h = output_height.max(1.0);
    let ratio = (h / w).clamp(0.2, 5.0);
    if ratio >= 1.0 {
        (400.0 / ratio, 400.0)
    } else {
        (400.0, 400.0 * ratio)
    }
}

fn render_svg(
    elements: &[PathElement],
    dna: &ShapeDna,
    palette: &[String],
    vb_w: f64,
    vb_h: f64,
    clip_guide_d: Option<&str>,
) -> String {
    let uid = format!("{:08x}", dna.sub_seed & 0xffff_ffff);
    let clamped_stroke = dna.stroke_width.clamp(0.0, 20.0);
    let mut paths_xml = String::new();
    let indent = if clip_guide_d.is_some() { "    " } else { "  " };

    for el in elements {
        let fill_rule = if el.even_odd { r#" fill-rule="evenodd""# } else { "" };

        match dna.laser_mode {
            LaserMode::Cut => {
                // Hairline vector cut path: no fill, crisp black stroke
                let hairline = 0.45_f64;
                paths_xml.push_str(&format!(
                    r##"{}<path d="{}" fill="none"{} stroke="#000000" stroke-width="{:.2}" stroke-linejoin="round" stroke-linecap="round"/>"##,
                    indent, el.d, fill_rule, hairline
                ));
            }
            LaserMode::Engrave => {
                if el.closed {
                    let fill = el.fill.as_deref().unwrap_or("#000000");
                    if fill == "none" {
                        paths_xml.push_str(&format!(
                            r##"{}<path d="{}" fill="none"{} stroke="#000000" stroke-width="0.60" stroke-linejoin="round"/>"##,
                            indent, el.d, fill_rule
                        ));
                    } else {
                        paths_xml.push_str(&format!(
                            r##"{}<path d="{}" fill="{}"{} stroke="none"/>"##,
                            indent, el.d, fill, fill_rule
                        ));
                    }
                } else {
                    let open_stroke = clamped_stroke.max(1.5);
                    paths_xml.push_str(&format!(
                        r##"{}<path d="{}" fill="none" stroke="#000000" stroke-width="{:.2}" stroke-linecap="round" stroke-linejoin="round"/>"##,
                        indent, el.d, open_stroke
                    ));
                }
            }
            LaserMode::Standard => {
                if el.closed {
                    let raw_fill = el.fill.as_deref().unwrap_or("#000000");
                    if raw_fill == "none" {
                        let outline_w = clamped_stroke.max(1.5);
                        paths_xml.push_str(&format!(
                            r##"{}<path d="{}" fill="none"{} stroke="{}" stroke-width="{:.2}" stroke-linejoin="round" stroke-linecap="round"/>"##,
                            indent, el.d, fill_rule, palette.first().map(|s| s.as_str()).unwrap_or("#111827"), outline_w
                        ));
                    } else {
                        let fill_attr = match palette.iter().position(|c| c == raw_fill) {
                            Some(grad_idx) => format!("url(#vg-{}-{})", uid, grad_idx),
                            None => raw_fill.to_string(),
                        };
                        if clamped_stroke > 0.0 {
                            paths_xml.push_str(&format!(
                                r##"{}<path d="{}" fill="{}"{} stroke="#000000" stroke-width="{:.2}" stroke-linejoin="round" stroke-linecap="round"/>"##,
                                indent, el.d, fill_attr, fill_rule, clamped_stroke
                            ));
                        } else {
                            paths_xml.push_str(&format!(
                                r##"{}<path d="{}" fill="{}"{} stroke="none"/>"##,
                                indent, el.d, fill_attr, fill_rule
                            ));
                        }
                    }
                } else {
                    let open_stroke = clamped_stroke.max(1.5);
                    paths_xml.push_str(&format!(
                        r##"{}<path d="{}" fill="none" stroke="#000000" stroke-width="{:.2}" stroke-linecap="round" stroke-linejoin="round"/>"##,
                        indent, el.d, open_stroke
                    ));
                }
            }
        }
        paths_xml.push('\n');
    }

    let mut defs_inner = String::new();
    if dna.laser_mode == LaserMode::Standard && !palette.is_empty() {
        for (idx, c1) in palette.iter().enumerate() {
            let c2 = &palette[(idx + 1) % palette.len()];
            defs_inner.push_str(&format!(
                "    <linearGradient id=\"vg-{}-{}\" x1=\"0%\" y1=\"0%\" x2=\"100%\" y2=\"100%\">\n      <stop offset=\"0%\" stop-color=\"{}\"/>\n      <stop offset=\"100%\" stop-color=\"{}\"/>\n    </linearGradient>\n",
                uid, idx, c1, c2
            ));
        }
    }
    if let Some(clip_d) = clip_guide_d {
        defs_inner.push_str(&format!(
            "    <clipPath id=\"vc-{}\">\n      <path d=\"{}\"/>\n    </clipPath>\n",
            uid, clip_d
        ));
    }

    let mut body_xml = String::new();
    if !defs_inner.is_empty() {
        body_xml.push_str(&format!("  <defs>\n{}  </defs>\n", defs_inner));
    }
    if let Some(clip_d) = clip_guide_d {
        body_xml.push_str(&format!(
            "  <g clip-path=\"url(#vc-{})\">\n{}  </g>\n",
            uid, paths_xml
        ));
        if dna.guide.include_outline {
            let outline_w = if dna.laser_mode == LaserMode::Cut {
                0.45
            } else {
                clamped_stroke.max(1.5)
            };
            body_xml.push_str(&format!(
                r##"  <path d="{}" fill="none" stroke="#000000" stroke-width="{:.2}" stroke-linejoin="round" stroke-linecap="round"/>"##,
                clip_d, outline_w
            ));
            body_xml.push('\n');
        }
    } else {
        body_xml.push_str(&paths_xml);
    }

    let unit_suffix = dna.output_unit.suffix();
    let w_attr = if dna.output_unit == OutputUnit::Px {
        format!("{:.0}", dna.output_width.max(1.0))
    } else {
        format!("{:.2}{}", dna.output_width.max(0.1), unit_suffix)
    };
    let h_attr = if dna.output_unit == OutputUnit::Px {
        format!("{:.0}", dna.output_height.max(1.0))
    } else {
        format!("{:.2}{}", dna.output_height.max(0.1), unit_suffix)
    };

    let dna_json = serde_json::to_string(dna).unwrap_or_default();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {:.2} {:.2}\" width=\"{}\" height=\"{}\">\n  <metadata id=\"vect-dna\">{}</metadata>\n{}</svg>",
        vb_w, vb_h, w_attr, h_attr, dna_json, body_xml
    )
}

pub fn generate_from_dna(dna: &ShapeDna) -> GeneratedShape {
    let mut rng = StdRng::seed_from_u64(dna.sub_seed);
    let palette = color::generate_palette_with_hue(&mut rng, dna.color_theory, dna.base_hue, 6);

    let mut elements = generate_for_mode(&mut rng, dna.mode, dna, &palette);

    match dna.mix_mode {
        MixMode::Pure | MixMode::Auto => {}
        MixMode::Modifier => {
            // Keep Geometric mathematically crisp (no vertex noise wobble)
            let is_iso_arch = dna.mode == ShapeMode::Geometric && (dna.archetype % 10 == 6 || dna.archetype % 10 == 7);
            let kind = if is_iso_arch {
                99
            } else if dna.mode == ShapeMode::Geometric && dna.modifier_kind % 3 == 0 {
                1
            } else {
                dna.modifier_kind % 3
            };
            match kind {
                0 => {
                    let noise = Noise2D::new(&mut rng);
                    let strength = 10.0 + dna.warp_amp * 32.0;
                    geom_util::apply_noise_warp(&mut elements, &noise, strength, dna.warp_freq);
                }
                1 => {
                    let folds = dna.symmetry.clamp(3, 6);
                    elements = geom_util::apply_radial_array(elements, folds);
                }
                2 => {
                    geom_util::apply_echo_layer(&mut elements, dna.twist + 0.35, 0.56);
                }
                _ => {}
            }
        },
        MixMode::Hybrid => {
            let secondary_mode = match dna.mode {
                ShapeMode::Organic => {
                    if dna.secondary_archetype % 2 == 0 { ShapeMode::Geometric } else { ShapeMode::Abstract }
                }
                ShapeMode::Geometric => {
                    if dna.secondary_archetype % 2 == 0 { ShapeMode::Organic } else { ShapeMode::Abstract }
                }
                ShapeMode::Abstract => {
                    if dna.secondary_archetype % 2 == 0 { ShapeMode::Geometric } else { ShapeMode::Organic }
                }
            };
            let mut secondary_dna = dna.clone();
            secondary_dna.archetype = dna.secondary_archetype;
            let secondary_palette: Vec<String> = palette.iter().rev().cloned().collect();
            let mut overlay = generate_for_mode(&mut rng, secondary_mode, &secondary_dna, &secondary_palette);
            geom_util::scale_elements(&mut overlay, 0.54);
            elements.extend(overlay);
        }
    }

    let (vb_w, vb_h) = compute_viewbox(dna.output_width, dna.output_height);
    let margin = (vb_w.min(vb_h) * 0.115).max(16.0);
    let (final_elements, clip_guide_d) = guide::apply_guide(
        &mut rng,
        elements,
        &dna.guide,
        dna,
        &palette,
        vb_w,
        vb_h,
        margin,
    );

    GeneratedShape {
        id: format!("vect-{:016x}", dna.sub_seed),
        mode: dna.mode,
        seed: dna.sub_seed,
        dna: dna.clone(),
        svg: render_svg(&final_elements, dna, &palette, vb_w, vb_h, clip_guide_d.as_deref()),
    }
}

pub fn generate_batch(params: &GenerateParams) -> Vec<GeneratedShape> {
    let mut master = rand::thread_rng();
    let mut archetypes: Vec<usize> = (0..10).collect();
    archetypes.shuffle(&mut master);

    let mut auto_mixes = vec![MixMode::Pure, MixMode::Modifier, MixMode::Hybrid, MixMode::Modifier];
    auto_mixes.shuffle(&mut master);

    archetypes
        .into_iter()
        .take(4)
        .enumerate()
        .map(|(idx, arch)| {
            let eff_mix = if params.mix_mode == MixMode::Auto {
                Some(auto_mixes[idx])
            } else {
                Some(params.mix_mode)
            };
            let dna = ShapeDna::random(&mut master, params, Some(arch), eff_mix);
            generate_from_dna(&dna)
        })
        .collect()
}

pub fn mutate_shape(dna: &ShapeDna) -> Vec<GeneratedShape> {
    let mut master = rand::thread_rng();
    (0..4)
        .map(|_| {
            let mutated = dna.mutate(&mut master);
            generate_from_dna(&mutated)
        })
        .collect()
}
