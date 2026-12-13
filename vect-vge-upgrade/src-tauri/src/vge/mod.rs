pub mod abstract_gen;
pub mod color;
pub mod geometric;
pub mod organic;

use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};

pub use color::ColorTheory;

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateParams {
    pub mode: ShapeMode,
    pub complexity: Complexity,
    pub color_theory: ColorTheory,
    pub stroke_width: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedShape {
    pub id: String,
    pub mode: ShapeMode,
    pub seed: u64,
    pub svg: String,
}

pub struct PathElement {
    pub d: String,
    pub closed: bool,
    pub fill: Option<String>,
}

fn render_svg(elements: &[PathElement], stroke_width: f64) -> String {
    let clamped_stroke = stroke_width.clamp(0.0, 20.0);
    let mut paths_xml = String::new();

    for el in elements {
        if el.closed {
            let fill = el.fill.as_deref().unwrap_or("#000000");
            if clamped_stroke > 0.0 {
                paths_xml.push_str(&format!(
                    r##"  <path d="{}" fill="{}" stroke="#000000" stroke-width="{:.2}" stroke-linejoin="round" stroke-linecap="round"/>"##,
                    el.d, fill, clamped_stroke
                ));
            } else {
                paths_xml.push_str(&format!(
                    r##"  <path d="{}" fill="{}" stroke="none"/>"##,
                    el.d, fill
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

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 400\" width=\"400\" height=\"400\">\n{}</svg>",
        paths_xml
    )
}

pub fn generate_one(params: &GenerateParams, seed: u64, variant: Option<usize>) -> GeneratedShape {
    let mut rng = StdRng::seed_from_u64(seed);
    let palette = color::generate_palette(&mut rng, params.color_theory, 6);

    let elements = match params.mode {
        ShapeMode::Organic => organic::generate_organic(&mut rng, params.complexity, &palette, variant),
        ShapeMode::Geometric => geometric::generate_geometric(&mut rng, params.complexity, &palette, variant),
        ShapeMode::Abstract => abstract_gen::generate_abstract(&mut rng, params.complexity, &palette, variant),
    };

    GeneratedShape {
        id: format!("vect-{:016x}", seed),
        mode: params.mode,
        seed,
        svg: render_svg(&elements, params.stroke_width),
    }
}

/// Generates 4 shapes using 4 distinct shuffled sub-algorithms so every 2x2 batch
/// shows genuine structural variety.
pub fn generate_batch(params: &GenerateParams) -> Vec<GeneratedShape> {
    let mut master = rand::thread_rng();
    let mut variants = vec![0usize, 1, 2, 3, 4, 5];
    variants.shuffle(&mut master);

    variants
        .into_iter()
        .take(4)
        .map(|variant| {
            let seed: u64 = master.gen();
            generate_one(params, seed, Some(variant))
        })
        .collect()
}
