use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ColorTheory {
    Analogous,
    Complementary,
    Triadic,
    Monochromatic,
    Pastel,
    Vibrant,
    Random,
}

impl Default for ColorTheory {
    fn default() -> Self {
        Self::Analogous
    }
}

/// Converts HSL (h: 0..360, s: 0..100, l: 0..100) to `#RRGGBB`.
pub fn hsl_to_hex(h: f64, s: f64, l: f64) -> String {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let s = (s / 100.0).clamp(0.0, 1.0);
    let l = (l / 100.0).clamp(0.0, 1.0);

    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;

    let (r1, g1, b1) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    let r = ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    let g = ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    let b = ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8;

    format!("#{:02X}{:02X}{:02X}", r, g, b)
}

/// Generates a cohesive palette of `count` hex colors according to `theory`.
/// Useful for symmetrical multi-path coloring: elements in the same symmetry orbit
/// index into the same slot in this palette.
pub fn generate_palette<R: Rng>(rng: &mut R, theory: ColorTheory, count: usize) -> Vec<String> {
    let count = count.max(1);
    let base_hue = rng.gen_range(0.0..360.0);
    let mut colors = Vec::with_capacity(count);

    for i in 0..count {
        let t = i as f64;
        let (h, s, l) = match theory {
            ColorTheory::Analogous => {
                let offset = (t - (count as f64 - 1.0) / 2.0) * 26.0;
                (
                    base_hue + offset,
                    rng.gen_range(62.0..85.0),
                    rng.gen_range(48.0..68.0),
                )
            }
            ColorTheory::Complementary => {
                let hue = if i % 2 == 0 {
                    base_hue
                } else {
                    base_hue + 180.0
                };
                let l_shift = ((i / 2) as f64 * 11.0) % 24.0;
                (
                    hue + rng.gen_range(-8.0..8.0),
                    rng.gen_range(65.0..88.0),
                    (46.0 + l_shift).clamp(38.0, 74.0),
                )
            }
            ColorTheory::Triadic => {
                let hue = base_hue + (i % 3) as f64 * 120.0;
                (
                    hue + rng.gen_range(-6.0..6.0),
                    rng.gen_range(65.0..86.0),
                    rng.gen_range(48.0..68.0),
                )
            }
            ColorTheory::Monochromatic => {
                let step = 42.0 / count.max(2) as f64;
                (
                    base_hue,
                    rng.gen_range(50.0..85.0),
                    (32.0 + t * step).clamp(28.0, 82.0),
                )
            }
            ColorTheory::Pastel => (
                base_hue + t * 42.0,
                rng.gen_range(55.0..78.0),
                rng.gen_range(74.0..88.0),
            ),
            ColorTheory::Vibrant => (
                base_hue + t * (360.0 / count.max(2) as f64),
                rng.gen_range(85.0..98.0),
                rng.gen_range(48.0..60.0),
            ),
            ColorTheory::Random => (
                rng.gen_range(0.0..360.0),
                rng.gen_range(45.0..95.0),
                rng.gen_range(38.0..78.0),
            ),
        };
        colors.push(hsl_to_hex(h, s, l));
    }

    colors
}
