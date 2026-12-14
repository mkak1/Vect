use rand::Rng;
use std::f64::consts::TAU;

use super::dna::ShapeDna;
use super::geom_util::{catmull_rom_closed_path, filleted_polygon_path, Pt};
use super::{Complexity, PathElement};

fn superformula_r(theta: f64, m: f64, n1: f64, n2: f64, n3: f64) -> f64 {
    let t1 = (m * theta / 4.0).cos().abs().powf(n2);
    let t2 = (m * theta / 4.0).sin().abs().powf(n3);
    let sum = t1 + t2;
    if sum < 1e-9 {
        1.0
    } else {
        sum.powf(-1.0 / n1)
    }
}

fn superformula_bezier_path(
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
        let r = superformula_r(theta, m, n1, n2, n3);
        if r.is_finite() && r > max_r {
            max_r = r;
        }
        raw.push((theta, r));
    }

    let pts: Vec<Pt> = raw
        .into_iter()
        .map(|(theta, r)| {
            let norm_r = (r / max_r) * radius;
            let a = theta + rot;
            Pt {
                x: 200.0 + norm_r * a.cos(),
                y: 200.0 + norm_r * a.sin(),
            }
        })
        .collect();

    catmull_rom_closed_path(&pts, 1.0)
}

fn circle_path(cx: f64, cy: f64, r: f64) -> String {
    format!(
        "M {:.2} {:.2} A {:.2} {:.2} 0 1 0 {:.2} {:.2} A {:.2} {:.2} 0 1 0 {:.2} {:.2} Z",
        cx - r, cy, r, r, cx + r, cy, r, r, cx - r, cy
    )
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


fn subdivide_quadtree<R: Rng>(
    rng: &mut R,
    out: &mut Vec<PathElement>,
    palette: &[String],
    x: f64,
    y: f64,
    size: f64,
    depth: usize,
    max_depth: usize,
) {
    if depth < max_depth && (depth == 0 || rng.gen_bool(0.62)) {
        let half = size / 2.0;
        subdivide_quadtree(rng, out, palette, x, y, half, depth + 1, max_depth);
        subdivide_quadtree(rng, out, palette, x + half, y, half, depth + 1, max_depth);
        subdivide_quadtree(rng, out, palette, x, y + half, half, depth + 1, max_depth);
        subdivide_quadtree(rng, out, palette, x + half, y + half, half, depth + 1, max_depth);
        return;
    }

    if rng.gen_bool(0.14) {
        return;
    }

    let col = palette[rng.gen_range(0..palette.len())].clone();
    let pad = size * 0.05;
    let ix = x + pad;
    let iy = y + pad;
    let s = size - pad * 2.0;

    let d = match rng.gen_range(0..5) {
        0 => circle_path(x + size / 2.0, y + size / 2.0, s * 0.48),
        1 => format!(
            "{} {}",
            circle_path(x + size / 2.0, y + size / 2.0, s * 0.48),
            circle_path(x + size / 2.0, y + size / 2.0, s * 0.22)
        ),
        2 => format!(
            "M {:.2} {:.2} L {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2} Z",
            ix, iy, ix + s, iy, s, s, ix, iy + s
        ),
        3 => format!(
            "M {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
            ix, iy + s * 0.5, s * 0.5, s * 0.5, ix + s, iy + s * 0.5, ix + s, iy + s, ix, iy + s
        ),
        _ => filleted_polygon_path(
            &[
                Pt { x: ix, y: iy },
                Pt { x: ix + s, y: iy },
                Pt { x: ix + s, y: iy + s },
                Pt { x: ix, y: iy + s },
            ],
            0.20,
        ),
    };

    out.push(PathElement {
        d,
        closed: true,
        fill: Some(col),
        even_odd: true,
    });
}

pub fn generate_geometric<R: Rng>(
    rng: &mut R,
    dna: &ShapeDna,
    palette: &[String],
) -> Vec<PathElement> {
    let mut elements = Vec::new();
    let base_rot = rng.gen_range(0.0..TAU);

    match dna.archetype % 10 {
        // 0: Smooth Cubic-Bezier Superformula / Concentric Cutout Ring
        0 => {
            let layers = dna.layers.clamp(2, 4);
            let samples = (dna.m as usize * 4).clamp(28, 48);

            if dna.cutout_mode {
                let outer = superformula_bezier_path(
                    dna.m,
                    dna.n1.clamp(0.8, 3.5),
                    dna.n2.clamp(0.8, 4.0),
                    dna.n3.clamp(0.8, 4.0),
                    150.0,
                    base_rot,
                    samples,
                );
                let inner = superformula_bezier_path(
                    dna.m,
                    dna.n1.clamp(0.8, 3.5),
                    dna.n2.clamp(0.8, 4.0),
                    dna.n3.clamp(0.8, 4.0),
                    72.0,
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
                    let scale = 1.0 - (layer as f64) * (0.68 / layers as f64);
                    let rot_step = if layer % 2 == 1 { TAU / (dna.m * 2.0) } else { 0.0 };
                    let d = superformula_bezier_path(
                        dna.m,
                        dna.n1.clamp(0.8, 3.5),
                        dna.n2.clamp(0.8, 4.0),
                        dna.n3.clamp(0.8, 4.0),
                        150.0 * scale,
                        base_rot + rot_step,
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

        // 1: Sacred Geometry (Seed of Life / Concentric Precision Arcs)
        1 => {
            let folds = match dna.complexity {
                Complexity::Simple => 6,
                Complexity::Balanced => 8,
                Complexity::Intricate => 12,
            };
            let orbit_r = 56.0;
            let ring_r = 66.0;

            if dna.cutout_mode {
                let outer = circle_path(200.0, 200.0, 146.0);
                let inner = circle_path(200.0, 200.0, 118.0);
                elements.push(PathElement {
                    d: format!("{} {}", outer, inner),
                    closed: true,
                    fill: Some(palette[0].clone()),
                    even_odd: true,
                });
            } else {
                elements.push(PathElement {
                    d: circle_path(200.0, 200.0, 140.0),
                    closed: true,
                    fill: Some("none".to_string()),
                    even_odd: false,
                });
            }

            for i in 0..folds {
                let a = base_rot + (i as f64 / folds as f64) * TAU;
                let cx = 200.0 + orbit_r * a.cos();
                let cy = 200.0 + orbit_r * a.sin();
                elements.push(PathElement {
                    d: circle_path(cx, cy, ring_r),
                    closed: true,
                    fill: Some("none".to_string()),
                    even_odd: false,
                });
            }

            elements.push(PathElement {
                d: circle_path(200.0, 200.0, 28.0),
                closed: true,
                fill: Some(palette[1 % palette.len()].clone()),
                even_odd: false,
            });
        }

        // 2: Islamic Star & Precision Polygon Lattice
        2 => {
            let points = dna.symmetry.clamp(6, 12);
            let outer_r = 148.0;
            let inner_r = outer_r * rng.gen_range(0.42..0.62);

            let star_a = filleted_polygon_path(
                &star_pts(200.0, 200.0, points, outer_r, inner_r, base_rot),
                dna.fillet.min(0.18),
            );
            let star_b = filleted_polygon_path(
                &star_pts(
                    200.0,
                    200.0,
                    points,
                    outer_r * 0.78,
                    inner_r * 0.72,
                    base_rot + TAU / (points as f64 * 2.0),
                ),
                dna.fillet.min(0.18),
            );

            if dna.cutout_mode {
                let core = filleted_polygon_path(
                    &polygon_pts(200.0, 200.0, points, inner_r * 0.55, base_rot),
                    0.12,
                );
                elements.push(PathElement {
                    d: format!("{} {}", star_a, core),
                    closed: true,
                    fill: Some(palette[0].clone()),
                    even_odd: true,
                });
                elements.push(PathElement {
                    d: star_b,
                    closed: true,
                    fill: Some(palette[1 % palette.len()].clone()),
                    even_odd: false,
                });
            } else {
                elements.push(PathElement {
                    d: star_a,
                    closed: true,
                    fill: Some(palette[0].clone()),
                    even_odd: false,
                });
                elements.push(PathElement {
                    d: star_b,
                    closed: true,
                    fill: Some(palette[1 % palette.len()].clone()),
                    even_odd: false,
                });
                let core = filleted_polygon_path(
                    &polygon_pts(200.0, 200.0, points, inner_r * 0.52, base_rot),
                    0.18,
                );
                elements.push(PathElement {
                    d: core,
                    closed: true,
                    fill: Some(palette[2 % palette.len()].clone()),
                    even_odd: false,
                });
            }
        }

        // 3: Guilloche / Spirograph Harmonics (Smooth Bezier Linework)
        3 => {
            let lobes = dna.symmetry.clamp(5, 11) as f64;
            let big_r = 95.0;
            let small_r = big_r / lobes;
            let pen_d = small_r * rng.gen_range(1.4..2.4);
            let rings = dna.layers.clamp(2, 4);
            let samples = 96usize;

            for ring in 0..rings {
                let scale = 1.0 - (ring as f64) * 0.16;
                let rot_off = (ring as f64) * 0.18;
                let pts: Vec<Pt> = (0..samples)
                    .map(|i| {
                        let t = (i as f64 / samples as f64) * TAU;
                        let k = (big_r - small_r) / small_r;
                        let x = (big_r - small_r) * (t + rot_off).cos() + pen_d * (k * t).cos();
                        let y = (big_r - small_r) * (t + rot_off).sin() - pen_d * (k * t).sin();
                        Pt {
                            x: 200.0 + x * scale,
                            y: 200.0 + y * scale,
                        }
                    })
                    .collect();

                elements.push(PathElement {
                    d: catmull_rom_closed_path(&pts, 1.0),
                    closed: true,
                    fill: Some("none".to_string()),
                    even_odd: false,
                });
            }
        }

        // 4: Isometric 3-Tone Prism / Folded Facets
        4 => {
            let count = match dna.complexity {
                Complexity::Simple => 1,
                Complexity::Balanced => 3,
                Complexity::Intricate => 4,
            };
            let s = if count == 1 { 112.0 } else { 58.0 };
            let centers: Vec<(f64, f64)> = if count == 1 {
                vec![(200.0, 200.0)]
            } else {
                (0..count)
                    .map(|i| {
                        let a = base_rot + (i as f64 / count as f64) * TAU;
                        (200.0 + a.cos() * 68.0, 200.0 + a.sin() * 68.0)
                    })
                    .collect()
            };

            for (idx, (cx, cy)) in centers.into_iter().enumerate() {
                let dx = s * 0.866;
                let dy = s * 0.5;

                // Top face
                let top = format!(
                    "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                    cx, cy - s,
                    cx + dx, cy - dy,
                    cx, cy,
                    cx - dx, cy - dy
                );
                // Left face
                let left = format!(
                    "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                    cx - dx, cy - dy,
                    cx, cy,
                    cx, cy + s,
                    cx - dx, cy + dy
                );
                // Right face
                let right = format!(
                    "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                    cx, cy,
                    cx + dx, cy - dy,
                    cx + dx, cy + dy,
                    cx, cy + s
                );

                elements.push(PathElement {
                    d: top,
                    closed: true,
                    fill: Some(palette[idx % palette.len()].clone()),
                    even_odd: false,
                });
                elements.push(PathElement {
                    d: left,
                    closed: true,
                    fill: Some(palette[(idx + 1) % palette.len()].clone()),
                    even_odd: false,
                });
                elements.push(PathElement {
                    d: right,
                    closed: true,
                    fill: Some(palette[(idx + 2) % palette.len()].clone()),
                    even_odd: false,
                });
            }
        }

        // 5: Bauhaus / Swiss Modular Grid
        5 => {
            let grid = match dna.complexity {
                Complexity::Simple => 2,
                Complexity::Balanced => 3,
                Complexity::Intricate => 3,
            };
            let total = 260.0;
            let cell = total / grid as f64;
            let start = 200.0 - total / 2.0;

            for r in 0..grid {
                for c in 0..grid {
                    if rng.gen_bool(0.18) {
                        continue;
                    }
                    let x = start + c as f64 * cell;
                    let y = start + r as f64 * cell;
                    let col = palette[(r * grid + c) % palette.len()].clone();
                    let kind = rng.gen_range(0..4);

                    let d = match kind {
                        // Quarter-circle wedge
                        0 => format!(
                            "M {:.2} {:.2} L {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2} Z",
                            x, y, x + cell, y, cell, cell, x, y + cell
                        ),
                        // Opposite quarter-circle
                        1 => format!(
                            "M {:.2} {:.2} L {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2} Z",
                            x + cell, y + cell, x, y + cell, cell, cell, x + cell, y
                        ),
                        // Full circle in cell
                        2 => circle_path(x + cell / 2.0, y + cell / 2.0, cell * 0.46),
                        // Clean square or rounded tile
                        _ => {
                            let pad = cell * 0.04;
                            filleted_polygon_path(
                                &[
                                    Pt { x: x + pad, y: y + pad },
                                    Pt { x: x + cell - pad, y: y + pad },
                                    Pt { x: x + cell - pad, y: y + cell - pad },
                                    Pt { x: x + pad, y: y + cell - pad },
                                ],
                                0.16,
                            )
                        }
                    };

                    elements.push(PathElement {
                        d,
                        closed: true,
                        fill: Some(col),
                        even_odd: false,
                    });
                }
            }
        }

        // 6 & 7: Monument Valley 3D Isometric Architecture (Arches, Stairs, Ramps)
        6 | 7 => {
            return super::isometric_arch::generate_isometric_architecture(rng, dna, palette);
        }

        // 8: Recursive Quadtree Modular Composition
        8 => {
            let max_depth = match dna.complexity {
                Complexity::Simple => 2,
                Complexity::Balanced => 3,
                Complexity::Intricate => 3,
            };
            subdivide_quadtree(rng, &mut elements, palette, 60.0, 60.0, 280.0, 0, max_depth);
        }

        // 9: Kinetic Stacked Totem / Architectural Monolith
        _ => {
            let blocks = match dna.complexity {
                Complexity::Simple => 3,
                Complexity::Balanced => 4,
                Complexity::Intricate => 5,
            };
            let total_h = 260.0;
            let step_h = total_h / blocks as f64;
            let mut cur_y = 70.0;

            for b in 0..blocks {
                let w: f64 = rng.gen_range(84.0..180.0);
                let h: f64 = step_h * rng.gen_range(0.75..0.95);
                let cx: f64 = 200.0 + rng.gen_range(-18.0..18.0);
                let x0 = cx - w / 2.0;
                let col = palette[b % palette.len()].clone();

                let d = match rng.gen_range(0..4) {
                    0 => {
                        // Archway block
                        let r: f64 = w / 2.0;
                        format!(
                            "M {:.2} {:.2} L {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2} L {:.2} {:.2} Z",
                            x0, cur_y + h, x0, cur_y + r.min(h * 0.6), r, r.min(h * 0.6), x0 + w, cur_y + r.min(h * 0.6), x0 + w, cur_y + h
                        )
                    }
                    1 => {
                        // Pill / Capsule
                        filleted_polygon_path(
                            &[
                                Pt { x: x0, y: cur_y },
                                Pt { x: x0 + w, y: cur_y },
                                Pt { x: x0 + w, y: cur_y + h },
                                Pt { x: x0, y: cur_y + h },
                            ],
                            0.44,
                        )
                    }
                    2 => {
                        // Sun / Circle disc with optional cutout
                        let r = (w.min(h) * 0.52).max(20.0);
                        if dna.cutout_mode {
                            format!("{} {}", circle_path(cx, cur_y + h / 2.0, r), circle_path(cx, cur_y + h / 2.0, r * 0.42))
                        } else {
                            circle_path(cx, cur_y + h / 2.0, r)
                        }
                    }
                    _ => {
                        // Trapezoid / Pedestal
                        let inset = w * 0.16;
                        filleted_polygon_path(
                            &[
                                Pt { x: x0 + inset, y: cur_y },
                                Pt { x: x0 + w - inset, y: cur_y },
                                Pt { x: x0 + w, y: cur_y + h },
                                Pt { x: x0, y: cur_y + h },
                            ],
                            0.10,
                        )
                    }
                };

                elements.push(PathElement {
                    d,
                    closed: true,
                    fill: Some(col),
                    even_odd: true,
                });
                cur_y += step_h;
            }
        }
    }

    elements
}
