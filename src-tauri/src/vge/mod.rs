pub mod abstract_gen;
pub mod color;
pub mod dna;
pub mod geom_util;
pub mod geometric;
pub mod noise;
pub mod organic;

use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::SeedableRng;
use serde::{Deserialize, Serialize};

pub use color::ColorTheory;
pub use dna::ShapeDna;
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateParams {
    pub mode: ShapeMode,
    pub complexity: Complexity,
    pub color_theory: ColorTheory,
    #[serde(default)]
    pub mix_mode: MixMode,
    pub stroke_width: f64,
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

fn render_svg(elements: &[PathElement], stroke_width: f64, dna: &ShapeDna) -> String {
    let clamped_stroke = stroke_width.clamp(0.0, 20.0);
    let mut paths_xml = String::new();

    for el in elements {
        let fill_rule = if el.even_odd {
            r#" fill-rule="evenodd""#
        } else {
            ""
        };
        if el.closed {
            let fill = el.fill.as_deref().unwrap_or("#000000");
            if clamped_stroke > 0.0 {
                paths_xml.push_str(&format!(
                    r##"  <path d="{}" fill="{}"{} stroke="#000000" stroke-width="{:.2}" stroke-linejoin="round" stroke-linecap="round"/>"##,
                    el.d, fill, fill_rule, clamped_stroke
                ));
            } else {
                paths_xml.push_str(&format!(
                    r##"  <path d="{}" fill="{}"{} stroke="none"/>"##,
                    el.d, fill, fill_rule
                ));
            }
        } else {
            let open_stroke = clamped_stroke.max(1.5);
            paths_xml.push_str(&format!(
                r##"  <path d="{}" fill="none" stroke="#000000" stroke-width="{:.2}" stroke-linecap="round" stroke-linejoin="round"/>"##,
                el.d, open_stroke
            ));
        }
        paths_xml.push('\n');
    }

    let dna_json = serde_json::to_string(dna).unwrap_or_default();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 400\" width=\"400\" height=\"400\">\n  <metadata id=\"vect-dna\">{}</metadata>\n{}</svg>",
        dna_json, paths_xml
    )
}

pub fn generate_from_dna(dna: &ShapeDna) -> GeneratedShape {
    let mut rng = StdRng::seed_from_u64(dna.sub_seed);
    let palette = color::generate_palette_with_hue(&mut rng, dna.color_theory, dna.base_hue, 6);

    let mut elements = generate_for_mode(&mut rng, dna.mode, dna, &palette);

    match dna.mix_mode {
        MixMode::Pure | MixMode::Auto => {}
        MixMode::Modifier => match dna.modifier_kind % 3 {
            0 => {
                let noise = Noise2D::new(&mut rng);
                let strength = 14.0 + dna.warp_amp * 46.0;
                geom_util::apply_noise_warp(&mut elements, &noise, strength, dna.warp_freq);
            }
            1 => {
                let folds = dna.symmetry.clamp(3, 6);
                elements = geom_util::apply_radial_array(elements, folds);
            }
            _ => {
                geom_util::apply_echo_layer(&mut elements, dna.twist + 0.35, 0.54);
            }
        },
        MixMode::Hybrid => {
            let secondary_mode = match dna.mode {
                ShapeMode::Organic => {
                    if dna.secondary_archetype % 2 == 0 {
                        ShapeMode::Geometric
                    } else {
                        ShapeMode::Abstract
                    }
                }
                ShapeMode::Geometric => {
                    if dna.secondary_archetype % 2 == 0 {
                        ShapeMode::Organic
                    } else {
                        ShapeMode::Abstract
                    }
                }
                ShapeMode::Abstract => {
                    if dna.secondary_archetype % 2 == 0 {
                        ShapeMode::Geometric
                    } else {
                        ShapeMode::Organic
                    }
                }
            };
            let mut secondary_dna = dna.clone();
            secondary_dna.archetype = dna.secondary_archetype;
            let secondary_palette: Vec<String> = palette.iter().rev().cloned().collect();
            let mut overlay =
                generate_for_mode(&mut rng, secondary_mode, &secondary_dna, &secondary_palette);
            geom_util::scale_elements(&mut overlay, 0.54);
            elements.extend(overlay);
        }
    }

    geom_util::normalize_elements(&mut elements, 46.0);

    GeneratedShape {
        id: format!("vect-{:016x}", dna.sub_seed),
        mode: dna.mode,
        seed: dna.sub_seed,
        dna: dna.clone(),
        svg: render_svg(&elements, dna.stroke_width, dna),
    }
}

pub fn generate_batch(params: &GenerateParams) -> Vec<GeneratedShape> {
    let mut master = rand::thread_rng();
    let mut archetypes = vec![0usize, 1, 2, 3, 4, 5];
    archetypes.shuffle(&mut master);

    let mut auto_mixes = vec![
        MixMode::Pure,
        MixMode::Modifier,
        MixMode::Hybrid,
        MixMode::Modifier,
    ];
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
