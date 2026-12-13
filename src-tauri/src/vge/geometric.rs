use rand::Rng;
use std::f64::consts::TAU;

use super::{Complexity, PathElement};

/// Evaluates Gielis Superformula radius at angle `theta`.
fn superformula_r(theta: f64, m: f64, n1: f64, n2: f64, n3: f64, a: f64, b: f64) -> f64 {
    let t1 = ((m * theta / 4.0).cos() / a).abs().powf(n2);
    let t2 = ((m * theta / 4.0).sin() / b).abs().powf(n3);
    let sum = t1 + t2;
    if sum < 1e-9 {
        1.0
    } else {
        sum.powf(-1.0 / n1)
    }
}

fn superformula_path(
    m: f64,
    n1: f64,
    n2: f64,
    n3: f64,
    radius: f64,
    rot: f64,
    samples: usize,
) -> String {
    let mut raw: Vec<(f64, f64)> = Vec::with_capacity(samples);
    let mut max_r = 0.001_f64;

    for i in 0..samples {
        let theta = (i as f64 / samples as f64) * TAU;
        let r = superformula_r(theta, m, n1, n2, n3, 1.0, 1.0);
        if r.is_finite() && r > max_r {
            max_r = r;
        }
        raw.push((theta, r));
    }

    let mut d = String::new();
    for (idx, (theta, r)) in raw.iter().enumerate() {
        let norm_r = (r / max_r) * radius;
        let a = theta + rot;
        let x = 200.0 + norm_r * a.cos();
        let y = 200.0 + norm_r * a.sin();
        if idx == 0 {
            d.push_str(&format!("M {:.2} {:.2}", x, y));
        } else {
            d.push_str(&format!(" L {:.2} {:.2}", x, y));
        }
    }
    d.push_str(" Z");
    d
}

fn polygon_path(cx: f64, cy: f64, sides: usize, radius: f64, rot: f64) -> String {
    let mut d = String::new();
    for i in 0..sides {
        let a = rot + (i as f64 / sides as f64) * TAU;
        let x = cx + radius * a.cos();
        let y = cy + radius * a.sin();
        if i == 0 {
            d.push_str(&format!("M {:.2} {:.2}", x, y));
        } else {
            d.push_str(&format!(" L {:.2} {:.2}", x, y));
        }
    }
    d.push_str(" Z");
    d
}

fn star_path(cx: f64, cy: f64, points: usize, outer_r: f64, inner_r: f64, rot: f64) -> String {
    let total = points * 2;
    let mut d = String::new();
    for i in 0..total {
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        let a = rot + (i as f64 / total as f64) * TAU;
        let x = cx + r * a.cos();
        let y = cy + r * a.sin();
        if i == 0 {
            d.push_str(&format!("M {:.2} {:.2}", x, y));
        } else {
            d.push_str(&format!(" L {:.2} {:.2}", x, y));
        }
    }
    d.push_str(" Z");
    d
}

/// Generates closed geometric & symmetrical multi-path shapes.
/// Symmetrical orbits share colors from `palette` so complex shapes look balanced.
pub fn generate_geometric<R: Rng>(
    rng: &mut R,
    complexity: Complexity,
    palette: &[String],
) -> Vec<PathElement> {
    let variant = rng.gen_range(0..3);
    let mut elements = Vec::new();

    match variant {
        // Variant 0: Concentric Superformula Layers
        0 => {
            let layers = match complexity {
                Complexity::Simple => 2,
                Complexity::Balanced => 3,
                Complexity::Intricate => 5,
            };
            let m = rng.gen_range(3..11) as f64;
            let n1 = rng.gen_range(0.4..4.5);
            let n2 = rng.gen_range(0.5..5.0);
            let n3 = rng.gen_range(0.5..5.0);
            let base_rot = rng.gen_range(0.0..TAU);
            let samples = (m as usize * 8).clamp(48, 96);

            for layer in 0..layers {
                let scale = 1.0 - (layer as f64) * (0.72 / layers as f64);
                let rot_step = if layer % 2 == 1 { TAU / (m * 2.0) } else { 0.0 };
                let d = superformula_path(
                    m,
                    n1,
                    n2,
                    n3,
                    152.0 * scale,
                    base_rot + rot_step,
                    samples,
                );
                elements.push(PathElement {
                    d,
                    closed: true,
                    fill: Some(palette[layer % palette.len()].clone()),
                });
            }
        }
        // Variant 1: Radial Symmetrical Faceted Rosette (diamond/kite petals in orbits)
        1 => {
            let symmetry = match complexity {
                Complexity::Simple => rng.gen_range(4..7),
                Complexity::Balanced => rng.gen_range(6..10),
                Complexity::Intricate => rng.gen_range(10..16),
            };
            let rings = match complexity {
                Complexity::Simple => 2,
                Complexity::Balanced => 3,
                Complexity::Intricate => 4,
            };
            let base_rot = rng.gen_range(0.0..TAU);

            // Outer backing polygon
            let outer_d = polygon_path(200.0, 200.0, symmetry, 152.0, base_rot);
            elements.push(PathElement {
                d: outer_d,
                closed: true,
                fill: Some(palette[0].clone()),
            });

            for ring in 0..rings {
                let r_outer = 144.0 - (ring as f64) * (96.0 / rings as f64);
                let r_mid = r_outer * 0.68;
                let r_inner = r_outer * 0.32;
                let spread = (TAU / symmetry as f64) * 0.38;
                let ring_rot = base_rot + (ring as f64) * (TAU / (symmetry as f64 * 2.0));

                // All petals in the same ring share the same color (or alternate cleanly)
                let color_a = palette[(ring + 1) % palette.len()].clone();
                let color_b = palette[(ring + 2) % palette.len()].clone();

                for i in 0..symmetry {
                    let a = ring_rot + (i as f64 / symmetry as f64) * TAU;
                    let p0 = (200.0 + r_inner * a.cos(), 200.0 + r_inner * a.sin());
                    let p1 = (
                        200.0 + r_mid * (a - spread).cos(),
                        200.0 + r_mid * (a - spread).sin(),
                    );
                    let p2 = (200.0 + r_outer * a.cos(), 200.0 + r_outer * a.sin());
                    let p3 = (
                        200.0 + r_mid * (a + spread).cos(),
                        200.0 + r_mid * (a + spread).sin(),
                    );
                    let d = format!(
                        "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                        p0.0, p0.1, p1.0, p1.1, p2.0, p2.1, p3.0, p3.1
                    );
                    let fill = if symmetry % 2 == 0 && i % 2 == 1 {
                        color_b.clone()
                    } else {
                        color_a.clone()
                    };
                    elements.push(PathElement {
                        d,
                        closed: true,
                        fill: Some(fill),
                    });
                }
            }

            // Center star cap
            let cap = star_path(200.0, 200.0, symmetry, 34.0, 18.0, base_rot);
            elements.push(PathElement {
                d: cap,
                closed: true,
                fill: Some(palette[palette.len() - 1].clone()),
            });
        }
        // Variant 2: Nested Alternating Polygons & Stars
        _ => {
            let sides = match complexity {
                Complexity::Simple => rng.gen_range(3..7),
                Complexity::Balanced => rng.gen_range(5..9),
                Complexity::Intricate => rng.gen_range(6..13),
            };
            let layers = match complexity {
                Complexity::Simple => 3,
                Complexity::Balanced => 4,
                Complexity::Intricate => 6,
            };
            let mut rot = rng.gen_range(0.0..TAU);
            let twist = TAU / (sides as f64 * 2.0);

            for layer in 0..layers {
                let r = 152.0 * (1.0 - layer as f64 * (0.76 / layers as f64));
                let d = if layer % 2 == 0 {
                    polygon_path(200.0, 200.0, sides, r, rot)
                } else {
                    star_path(200.0, 200.0, sides, r, r * 0.56, rot)
                };
                elements.push(PathElement {
                    d,
                    closed: true,
                    fill: Some(palette[layer % palette.len()].clone()),
                });
                rot += twist;
            }
        }
    }

    elements
}
