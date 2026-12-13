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

/// Generates closed geometric & symmetrical multi-path shapes across 6 algorithms.
pub fn generate_geometric<R: Rng>(
    rng: &mut R,
    complexity: Complexity,
    palette: &[String],
    variant_override: Option<usize>,
) -> Vec<PathElement> {
    let variant = variant_override.unwrap_or_else(|| rng.gen_range(0..6)) % 6;
    let mut elements = Vec::new();

    match variant {
        // 0: Concentric Superformula Layers
        0 => {
            let layers = match complexity {
                Complexity::Simple => 2,
                Complexity::Balanced => 3,
                Complexity::Intricate => 5,
            };
            let m = rng.gen_range(3..12) as f64;
            let n1 = rng.gen_range(0.35..4.5);
            let n2 = rng.gen_range(0.45..5.0);
            let n3 = rng.gen_range(0.45..5.0);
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
        // 1: Radial Symmetrical Faceted Rosette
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

            elements.push(PathElement {
                d: polygon_path(200.0, 200.0, symmetry, 152.0, base_rot),
                closed: true,
                fill: Some(palette[0].clone()),
            });

            for ring in 0..rings {
                let r_outer = 144.0 - (ring as f64) * (96.0 / rings as f64);
                let r_mid = r_outer * 0.68;
                let r_inner = r_outer * 0.32;
                let spread = (TAU / symmetry as f64) * 0.38;
                let ring_rot = base_rot + (ring as f64) * (TAU / (symmetry as f64 * 2.0));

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

            elements.push(PathElement {
                d: star_path(200.0, 200.0, symmetry, 34.0, 18.0, base_rot),
                closed: true,
                fill: Some(palette[palette.len() - 1].clone()),
            });
        }
        // 2: Spirograph / Hypotrochoid Closed Envelope
        2 => {
            let petals = match complexity {
                Complexity::Simple => rng.gen_range(5..8),
                Complexity::Balanced => rng.gen_range(7..12),
                Complexity::Intricate => rng.gen_range(10..17),
            };
            let layers = match complexity {
                Complexity::Simple => 2,
                Complexity::Balanced => 3,
                Complexity::Intricate => 4,
            };
            let samples = 96;
            let base_rot = rng.gen_range(0.0..TAU);

            for layer in 0..layers {
                let scale = 1.0 - layer as f64 * (0.68 / layers as f64);
                let r_big = 100.0 * scale;
                let r_small = r_big / petals as f64;
                let d_offset = r_small * rng.gen_range(1.4..3.2);
                let max_extent = (r_big - r_small + d_offset).max(1.0);
                let norm = (150.0 * scale) / max_extent;

                let mut d = String::new();
                for i in 0..samples {
                    let t = (i as f64 / samples as f64) * TAU;
                    let x_raw = (r_big - r_small) * t.cos() + d_offset * ((petals as f64 - 1.0) * t).cos();
                    let y_raw = (r_big - r_small) * t.sin() - d_offset * ((petals as f64 - 1.0) * t).sin();
                    let rx = x_raw * base_rot.cos() - y_raw * base_rot.sin();
                    let ry = x_raw * base_rot.sin() + y_raw * base_rot.cos();
                    let px = 200.0 + rx * norm;
                    let py = 200.0 + ry * norm;
                    if i == 0 {
                        d.push_str(&format!("M {:.2} {:.2}", px, py));
                    } else {
                        d.push_str(&format!(" L {:.2} {:.2}", px, py));
                    }
                }
                d.push_str(" Z");
                elements.push(PathElement {
                    d,
                    closed: true,
                    fill: Some(palette[layer % palette.len()].clone()),
                });
            }
        }
        // 3: Sacred Star-Polygon & Orbiting Satellites (Girih-inspired)
        3 => {
            let n = match complexity {
                Complexity::Simple => 6,
                Complexity::Balanced => rng.gen_range(6..10),
                Complexity::Intricate => rng.gen_range(8..14),
            };
            let base_rot = rng.gen_range(0.0..TAU);
            let half_step = TAU / (n as f64 * 2.0);

            // Outer ring of rotated squares/diamonds
            let orbit_r = 108.0;
            let sat_r = match complexity {
                Complexity::Simple => 36.0,
                Complexity::Balanced => 32.0,
                Complexity::Intricate => 28.0,
            };
            for i in 0..n {
                let a = base_rot + (i as f64 / n as f64) * TAU;
                let cx = 200.0 + orbit_r * a.cos();
                let cy = 200.0 + orbit_r * a.sin();
                elements.push(PathElement {
                    d: polygon_path(cx, cy, 4, sat_r, a),
                    closed: true,
                    fill: Some(palette[i % 2].clone()),
                });
            }

            // Mid interlocking stars
            elements.push(PathElement {
                d: star_path(200.0, 200.0, n, 118.0, 62.0, base_rot),
                closed: true,
                fill: Some(palette[2 % palette.len()].clone()),
            });
            elements.push(PathElement {
                d: star_path(200.0, 200.0, n, 88.0, 44.0, base_rot + half_step),
                closed: true,
                fill: Some(palette[3 % palette.len()].clone()),
            });
            elements.push(PathElement {
                d: polygon_path(200.0, 200.0, n, 40.0, base_rot),
                closed: true,
                fill: Some(palette[4 % palette.len()].clone()),
            });
        }
        // 4: Kaleidoscopic Low-Poly Crystal Mosaic
        4 => {
            let sectors = match complexity {
                Complexity::Simple => 6,
                Complexity::Balanced => rng.gen_range(8..12),
                Complexity::Intricate => rng.gen_range(12..18),
            };
            let rings = match complexity {
                Complexity::Simple => 2,
                Complexity::Balanced => 3,
                Complexity::Intricate => 4,
            };
            let base_rot = rng.gen_range(0.0..TAU);
            let step_a = TAU / sectors as f64;

            for ring in 0..rings {
                let r_in = 22.0 + ring as f64 * (132.0 / rings as f64);
                let r_out = 22.0 + (ring + 1) as f64 * (132.0 / rings as f64);
                let twist = if ring % 2 == 1 { step_a * 0.5 } else { 0.0 };
                let c_even = palette[(ring * 2) % palette.len()].clone();
                let c_odd = palette[(ring * 2 + 1) % palette.len()].clone();

                for s in 0..sectors {
                    let a0 = base_rot + twist + s as f64 * step_a;
                    let a1 = a0 + step_a;
                    let am = a0 + step_a * 0.5;

                    let p_in0 = (200.0 + r_in * a0.cos(), 200.0 + r_in * a0.sin());
                    let p_in1 = (200.0 + r_in * a1.cos(), 200.0 + r_in * a1.sin());
                    let p_out_m = (200.0 + r_out * am.cos(), 200.0 + r_out * am.sin());

                    // Inner-facing triangle
                    elements.push(PathElement {
                        d: format!(
                            "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                            p_in0.0, p_in0.1, p_in1.0, p_in1.1, p_out_m.0, p_out_m.1
                        ),
                        closed: true,
                        fill: Some(if s % 2 == 0 { c_even.clone() } else { c_odd.clone() }),
                    });

                    // Outer-facing bridging triangle
                    if ring + 1 < rings {
                        let a_next_m = a1 + step_a * 0.5;
                        let p_out_next = (
                            200.0 + r_out * a_next_m.cos(),
                            200.0 + r_out * a_next_m.sin(),
                        );
                        elements.push(PathElement {
                            d: format!(
                                "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                                p_in1.0, p_in1.1, p_out_m.0, p_out_m.1, p_out_next.0, p_out_next.1
                            ),
                            closed: true,
                            fill: Some(if s % 2 == 0 { c_odd.clone() } else { c_even.clone() }),
                        });
                    }
                }
            }
            elements.push(PathElement {
                d: polygon_path(200.0, 200.0, sectors, 22.0, base_rot),
                closed: true,
                fill: Some(palette[palette.len() - 1].clone()),
            });
        }
        // 5: Scalloped Guilloché Wave-Polygons
        _ => {
            let lobes = match complexity {
                Complexity::Simple => rng.gen_range(5..8),
                Complexity::Balanced => rng.gen_range(8..13),
                Complexity::Intricate => rng.gen_range(12..20),
            };
            let layers = match complexity {
                Complexity::Simple => 2,
                Complexity::Balanced => 3,
                Complexity::Intricate => 5,
            };
            let base_rot = rng.gen_range(0.0..TAU);
            let samples = lobes * 8;

            for layer in 0..layers {
                let scale = 1.0 - layer as f64 * (0.72 / layers as f64);
                let base_r = 136.0 * scale;
                let amp = base_r * rng.gen_range(0.10..0.22);
                let phase = if layer % 2 == 1 { std::f64::consts::PI } else { 0.0 };

                let mut d = String::new();
                for i in 0..samples {
                    let theta = (i as f64 / samples as f64) * TAU;
                    let r = base_r + amp * (lobes as f64 * theta + phase).cos();
                    let a = theta + base_rot;
                    let x = 200.0 + r * a.cos();
                    let y = 200.0 + r * a.sin();
                    if i == 0 {
                        d.push_str(&format!("M {:.2} {:.2}", x, y));
                    } else {
                        d.push_str(&format!(" L {:.2} {:.2}", x, y));
                    }
                }
                d.push_str(" Z");
                elements.push(PathElement {
                    d,
                    closed: true,
                    fill: Some(palette[layer % palette.len()].clone()),
                });
            }
        }
    }

    elements
}
