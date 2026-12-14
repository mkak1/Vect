use rand::Rng;
use std::f64::consts::TAU;

use super::dna::ShapeDna;
use super::geom_util::{filleted_polygon_path, Pt};
use super::PathElement;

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

fn polygon_pts(cx: f64, cy: f64, sides: usize, radius: f64, rot: f64) -> Vec<Pt> {
    (0..sides)
        .map(|i| {
            let a = rot + (i as f64 / sides as f64) * TAU;
            Pt {
                x: cx + radius * a.cos(),
                y: cy + radius * a.sin(),
            }
        })
        .collect()
}

fn star_pts(cx: f64, cy: f64, points: usize, outer_r: f64, inner_r: f64, rot: f64) -> Vec<Pt> {
    let total = points * 2;
    (0..total)
        .map(|i| {
            let r = if i % 2 == 0 { outer_r } else { inner_r };
            let a = rot + (i as f64 / total as f64) * TAU;
            Pt {
                x: cx + r * a.cos(),
                y: cy + r * a.sin(),
            }
        })
        .collect()
}

pub fn generate_geometric<R: Rng>(
    rng: &mut R,
    dna: &ShapeDna,
    palette: &[String],
) -> Vec<PathElement> {
    let mut elements = Vec::new();
    let base_rot = rng.gen_range(0.0..TAU);

    match dna.archetype % 6 {
        // 0: Concentric Superformula (or Compound Even-Odd Cutout Ring)
        0 => {
            let layers = dna.layers.clamp(2, 5);
            let samples = (dna.m as usize * 8).clamp(48, 96);

            if dna.cutout_mode && layers >= 2 {
                let outer = superformula_path(dna.m, dna.n1, dna.n2, dna.n3, 152.0, base_rot, samples);
                let inner = superformula_path(
                    dna.m,
                    dna.n1,
                    dna.n2,
                    dna.n3,
                    74.0,
                    base_rot + TAU / (dna.m * 2.0),
                    samples,
                );
                elements.push(PathElement {
                    d: format!("{} {}", outer, inner),
                    closed: true,
                    fill: Some(palette[0].clone()),
                    even_odd: true,
                });
            } else {
                for layer in 0..layers {
                    let scale = 1.0 - (layer as f64) * (0.72 / layers as f64);
                    let rot_step = if layer % 2 == 1 { TAU / (dna.m * 2.0) } else { 0.0 };
                    let d = superformula_path(
                        dna.m,
                        dna.n1,
                        dna.n2,
                        dna.n3,
                        152.0 * scale,
                        base_rot + rot_step + dna.twist * 0.25 * layer as f64,
                        samples,
                    );
                    elements.push(PathElement {
                        d,
                        closed: true,
                        fill: Some(palette[layer % palette.len()].clone()),
                        even_odd: false,
                    });
                }
            }
        }
        // 1: Radial Symmetrical Filleted Rosette
        1 => {
            let symmetry = dna.symmetry.clamp(4, 16);
            let rings = dna.layers.clamp(2, 4);

            let outer_pts = polygon_pts(200.0, 200.0, symmetry, 152.0, base_rot);
            elements.push(PathElement {
                d: filleted_polygon_path(&outer_pts, dna.fillet),
                closed: true,
                fill: Some(palette[0].clone()),
                even_odd: false,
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
                    let pts = vec![
                        Pt { x: 200.0 + r_inner * a.cos(), y: 200.0 + r_inner * a.sin() },
                        Pt { x: 200.0 + r_mid * (a - spread).cos(), y: 200.0 + r_mid * (a - spread).sin() },
                        Pt { x: 200.0 + r_outer * a.cos(), y: 200.0 + r_outer * a.sin() },
                        Pt { x: 200.0 + r_mid * (a + spread).cos(), y: 200.0 + r_mid * (a + spread).sin() },
                    ];
                    let fill = if symmetry % 2 == 0 && i % 2 == 1 {
                        color_b.clone()
                    } else {
                        color_a.clone()
                    };
                    elements.push(PathElement {
                        d: filleted_polygon_path(&pts, dna.fillet * 0.75),
                        closed: true,
                        fill: Some(fill),
                        even_odd: false,
                    });
                }
            }

            let cap_pts = star_pts(200.0, 200.0, symmetry, 34.0, 18.0, base_rot);
            elements.push(PathElement {
                d: filleted_polygon_path(&cap_pts, dna.fillet),
                closed: true,
                fill: Some(palette[palette.len() - 1].clone()),
                even_odd: false,
            });
        }
        // 2: Spirograph / Hypotrochoid Closed Envelope
        2 => {
            let petals = dna.symmetry.clamp(5, 16);
            let layers = dna.layers.clamp(2, 4);
            let samples = 96;

            for layer in 0..layers {
                let scale = 1.0 - layer as f64 * (0.68 / layers as f64);
                let r_big = 100.0 * scale;
                let r_small = r_big / petals as f64;
                let d_offset = r_small * (1.4 + dna.warp_amp * 4.5);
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
                    even_odd: false,
                });
            }
        }
        // 3: Sacred Filleted Star-Polygon & Orbiting Satellites (with optional cutout core)
        3 => {
            let n = dna.symmetry.clamp(5, 14);
            let half_step = TAU / (n as f64 * 2.0);
            let orbit_r = 108.0;
            let sat_r = (36.0 - n as f64 * 0.8).max(20.0);

            for i in 0..n {
                let a = base_rot + (i as f64 / n as f64) * TAU;
                let cx = 200.0 + orbit_r * a.cos();
                let cy = 200.0 + orbit_r * a.sin();
                let sat_pts = polygon_pts(cx, cy, 4, sat_r, a + dna.twist);
                elements.push(PathElement {
                    d: filleted_polygon_path(&sat_pts, dna.fillet),
                    closed: true,
                    fill: Some(palette[i % 2].clone()),
                    even_odd: false,
                });
            }

            let outer_star = filleted_polygon_path(
                &star_pts(200.0, 200.0, n, 118.0, 62.0, base_rot),
                dna.fillet * 0.7,
            );
            if dna.cutout_mode {
                let inner_hole = filleted_polygon_path(
                    &polygon_pts(200.0, 200.0, n, 44.0, base_rot + half_step),
                    dna.fillet,
                );
                elements.push(PathElement {
                    d: format!("{} {}", outer_star, inner_hole),
                    closed: true,
                    fill: Some(palette[2 % palette.len()].clone()),
                    even_odd: true,
                });
            } else {
                elements.push(PathElement {
                    d: outer_star,
                    closed: true,
                    fill: Some(palette[2 % palette.len()].clone()),
                    even_odd: false,
                });
                elements.push(PathElement {
                    d: filleted_polygon_path(
                        &star_pts(200.0, 200.0, n, 88.0, 44.0, base_rot + half_step),
                        dna.fillet * 0.7,
                    ),
                    closed: true,
                    fill: Some(palette[3 % palette.len()].clone()),
                    even_odd: false,
                });
                elements.push(PathElement {
                    d: filleted_polygon_path(&polygon_pts(200.0, 200.0, n, 40.0, base_rot), dna.fillet),
                    closed: true,
                    fill: Some(palette[4 % palette.len()].clone()),
                    even_odd: false,
                });
            }
        }
        // 4: Kaleidoscopic Low-Poly Crystal Mosaic
        4 => {
            let sectors = dna.symmetry.clamp(5, 18);
            let rings = dna.layers.clamp(2, 4);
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

                    elements.push(PathElement {
                        d: format!(
                            "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                            p_in0.0, p_in0.1, p_in1.0, p_in1.1, p_out_m.0, p_out_m.1
                        ),
                        closed: true,
                        fill: Some(if s % 2 == 0 { c_even.clone() } else { c_odd.clone() }),
                        even_odd: false,
                    });

                    if ring + 1 < rings {
                        let a_next_m = a1 + step_a * 0.5;
                        let p_out_next = (200.0 + r_out * a_next_m.cos(), 200.0 + r_out * a_next_m.sin());
                        elements.push(PathElement {
                            d: format!(
                                "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                                p_in1.0, p_in1.1, p_out_m.0, p_out_m.1, p_out_next.0, p_out_next.1
                            ),
                            closed: true,
                            fill: Some(if s % 2 == 0 { c_odd.clone() } else { c_even.clone() }),
                            even_odd: false,
                        });
                    }
                }
            }
            elements.push(PathElement {
                d: filleted_polygon_path(&polygon_pts(200.0, 200.0, sectors, 22.0, base_rot), dna.fillet),
                closed: true,
                fill: Some(palette[palette.len() - 1].clone()),
                even_odd: false,
            });
        }
        // 5: Scalloped Guilloché Wave-Polygons (with optional negative-space ring)
        _ => {
            let lobes = dna.symmetry.clamp(5, 18);
            let layers = dna.layers.clamp(2, 5);
            let samples = lobes * 8;

            let make_wave = |base_r: f64, phase: f64| -> String {
                let amp = base_r * (0.08 + dna.warp_amp * 0.35);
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
                d
            };

            if dna.cutout_mode {
                let outer = make_wave(140.0, 0.0);
                let inner = make_wave(68.0, std::f64::consts::PI);
                elements.push(PathElement {
                    d: format!("{} {}", outer, inner),
                    closed: true,
                    fill: Some(palette[0].clone()),
                    even_odd: true,
                });
            } else {
                for layer in 0..layers {
                    let scale = 1.0 - layer as f64 * (0.72 / layers as f64);
                    let phase = if layer % 2 == 1 { std::f64::consts::PI } else { 0.0 };
                    elements.push(PathElement {
                        d: make_wave(136.0 * scale, phase),
                        closed: true,
                        fill: Some(palette[layer % palette.len()].clone()),
                        even_odd: false,
                    });
                }
            }
        }
    }

    elements
}
