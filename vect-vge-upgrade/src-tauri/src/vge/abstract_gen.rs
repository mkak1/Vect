use rand::Rng;
use std::f64::consts::{FRAC_PI_2, TAU};

use super::{Complexity, PathElement};

/// Generates abstract vector compositions across 6 distinct open & closed algorithms.
pub fn generate_abstract<R: Rng>(
    rng: &mut R,
    complexity: Complexity,
    palette: &[String],
    variant_override: Option<usize>,
) -> Vec<PathElement> {
    let variant = variant_override.unwrap_or_else(|| rng.gen_range(0..6)) % 6;
    let mut elements = Vec::new();

    match variant {
        // 0: Open-path Flow-Field Cubic Bézier Ribbons
        0 => {
            let strands = match complexity {
                Complexity::Simple => rng.gen_range(3..5),
                Complexity::Balanced => rng.gen_range(5..9),
                Complexity::Intricate => rng.gen_range(9..15),
            };

            let x0: f64 = rng.gen_range(40.0..100.0);
            let y0: f64 = rng.gen_range(70.0..330.0);
            let x3: f64 = rng.gen_range(300.0..360.0);
            let y3: f64 = rng.gen_range(70.0..330.0);

            let c1x: f64 = rng.gen_range(90.0..220.0);
            let c1y: f64 = rng.gen_range(30.0..370.0);
            let c2x: f64 = rng.gen_range(180.0..310.0);
            let c2y: f64 = rng.gen_range(30.0..370.0);

            let dx_step: f64 = rng.gen_range(-10.0..10.0);
            let dy_step: f64 = rng.gen_range(10.0..20.0);
            let half = (strands as f64 - 1.0) / 2.0;

            for i in 0..strands {
                let offset = i as f64 - half;
                let ox = offset * dx_step;
                let oy = offset * dy_step;
                let d = format!(
                    "M {:.2} {:.2} C {:.2} {:.2}, {:.2} {:.2}, {:.2} {:.2}",
                    (x0 + ox).clamp(24.0, 376.0),
                    (y0 + oy).clamp(24.0, 376.0),
                    (c1x + ox * 0.8).clamp(20.0, 380.0),
                    (c1y + oy * 1.1).clamp(20.0, 380.0),
                    (c2x - ox * 0.8).clamp(20.0, 380.0),
                    (c2y - oy * 1.1).clamp(20.0, 380.0),
                    (x3 + ox).clamp(24.0, 376.0),
                    (y3 + oy).clamp(24.0, 376.0),
                );
                elements.push(PathElement {
                    d,
                    closed: false,
                    fill: None,
                });
            }
        }
        // 1: Truchet-style Modular Quarter-Arcs (open paths)
        1 => {
            let grid = match complexity {
                Complexity::Simple => 2,
                Complexity::Balanced => 3,
                Complexity::Intricate => 4,
            };
            let margin = 52.0;
            let cell = (400.0 - margin * 2.0) / grid as f64;
            let r = cell / 2.0;

            for row in 0..grid {
                for col in 0..grid {
                    let x = margin + col as f64 * cell;
                    let y = margin + row as f64 * cell;
                    let flip = rng.gen_bool(0.5);

                    let (d1, d2) = if flip {
                        (
                            format!(
                                "M {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2}",
                                x + r,
                                y,
                                r,
                                r,
                                x,
                                y + r
                            ),
                            format!(
                                "M {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2}",
                                x + r,
                                y + cell,
                                r,
                                r,
                                x + cell,
                                y + r
                            ),
                        )
                    } else {
                        (
                            format!(
                                "M {:.2} {:.2} A {:.2} {:.2} 0 0 0 {:.2} {:.2}",
                                x + r,
                                y,
                                r,
                                r,
                                x + cell,
                                y + r
                            ),
                            format!(
                                "M {:.2} {:.2} A {:.2} {:.2} 0 0 0 {:.2} {:.2}",
                                x,
                                y + r,
                                r,
                                r,
                                x + r,
                                y + cell
                            ),
                        )
                    };

                    elements.push(PathElement {
                        d: d1,
                        closed: false,
                        fill: None,
                    });
                    elements.push(PathElement {
                        d: d2,
                        closed: false,
                        fill: None,
                    });
                }
            }
        }
        // 2: Constructive Brutalist Cluster (closed wedges, capsules & shards)
        2 => {
            let pieces = match complexity {
                Complexity::Simple => 3,
                Complexity::Balanced => 5,
                Complexity::Intricate => 8,
            };

            for i in 0..pieces {
                let kind = rng.gen_range(0..3);
                let cx: f64 = rng.gen_range(115.0..285.0);
                let cy: f64 = rng.gen_range(115.0..285.0);
                let w: f64 = rng.gen_range(44.0..130.0);
                let h: f64 = rng.gen_range(34.0..110.0);

                let d = match kind {
                    0 => {
                        let skew: f64 = rng.gen_range(-28.0..28.0);
                        format!(
                            "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                            cx - w / 2.0,
                            cy - h / 2.0,
                            cx + w / 2.0 + skew,
                            cy - h / 2.0,
                            cx + w / 2.0,
                            cy + h / 2.0,
                            cx - w / 2.0 - skew,
                            cy + h / 2.0
                        )
                    }
                    1 => {
                        let r = w.min(h) * 0.85;
                        let quad = rng.gen_range(0..4) as f64 * FRAC_PI_2;
                        let x1 = cx + r * quad.cos();
                        let y1 = cy + r * quad.sin();
                        let x2 = cx + r * (quad + FRAC_PI_2).cos();
                        let y2 = cy + r * (quad + FRAC_PI_2).sin();
                        format!(
                            "M {:.2} {:.2} L {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2} Z",
                            cx, cy, x1, y1, r, r, x2, y2
                        )
                    }
                    _ => {
                        let r = (h / 2.0).min(w / 2.0);
                        let hw = (w / 2.0).max(r + 4.0);
                        format!(
                            "M {:.2} {:.2} L {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2} L {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2} Z",
                            cx - hw + r,
                            cy - r,
                            cx + hw - r,
                            cy - r,
                            r,
                            r,
                            cx + hw - r,
                            cy + r,
                            cx - hw + r,
                            cy + r,
                            r,
                            r,
                            cx - hw + r,
                            cy - r
                        )
                    }
                };

                elements.push(PathElement {
                    d,
                    closed: true,
                    fill: Some(palette[i % palette.len()].clone()),
                });
            }
        }
        // 3: Kinetic Op-Art Eccentric Rings & Wave Interference (open + closed)
        3 => {
            let rings = match complexity {
                Complexity::Simple => 5,
                Complexity::Balanced => 8,
                Complexity::Intricate => 12,
            };
            let drift_angle = rng.gen_range(0.0..TAU);
            let drift_dist = rng.gen_range(28.0..56.0);
            let start_angle = rng.gen_range(0.0..TAU);
            let arc_span = rng.gen_range(3.2..5.4);

            for i in 0..rings {
                let t = i as f64 / (rings - 1).max(1) as f64;
                let r = 148.0 - t * 124.0;
                let cx = 200.0 + drift_dist * t * drift_angle.cos();
                let cy = 200.0 + drift_dist * t * drift_angle.sin();
                let a0 = start_angle + t * 0.9;
                let a1 = a0 + arc_span;
                let large_arc = if arc_span > std::f64::consts::PI { 1 } else { 0 };
                let x0 = cx + r * a0.cos();
                let y0 = cy + r * a0.sin();
                let x1 = cx + r * a1.cos();
                let y1 = cy + r * a1.sin();

                elements.push(PathElement {
                    d: format!(
                        "M {:.2} {:.2} A {:.2} {:.2} 0 {} 1 {:.2} {:.2}",
                        x0, y0, r, r, large_arc, x1, y1
                    ),
                    closed: false,
                    fill: None,
                });
            }
        }
        // 4: Bauhaus / Suprematist Geometric Balance (closed)
        4 => {
            let count = match complexity {
                Complexity::Simple => 4,
                Complexity::Balanced => 6,
                Complexity::Intricate => 9,
            };
            let grid_pts = [90.0, 145.0, 200.0, 255.0, 310.0];

            for i in 0..count {
                let gx = grid_pts[rng.gen_range(0..grid_pts.len())];
                let gy = grid_pts[rng.gen_range(0..grid_pts.len())];
                let size: f64 = rng.gen_range(40.0..110.0);
                let kind = rng.gen_range(0..3);

                let d = match kind {
                    // Circle (2 half-arcs)
                    0 => {
                        let r = size * 0.45;
                        format!(
                            "M {:.2} {:.2} A {:.2} {:.2} 0 1 0 {:.2} {:.2} A {:.2} {:.2} 0 1 0 {:.2} {:.2} Z",
                            gx - r,
                            gy,
                            r,
                            r,
                            gx + r,
                            gy,
                            r,
                            r,
                            gx - r,
                            gy
                        )
                    }
                    // Half-circle / arch
                    1 => {
                        let r = size * 0.6;
                        let rot = rng.gen_range(0..4) as f64 * FRAC_PI_2;
                        let x0 = gx + r * rot.cos();
                        let y0 = gy + r * rot.sin();
                        let x1 = gx - r * rot.cos();
                        let y1 = gy - r * rot.sin();
                        format!(
                            "M {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2} Z",
                            x0, y0, r, r, x1, y1
                        )
                    }
                    // Right triangle
                    _ => {
                        let s = size * 0.65;
                        let flip_x = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
                        let flip_y = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
                        format!(
                            "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                            gx,
                            gy,
                            gx + s * flip_x,
                            gy,
                            gx,
                            gy + s * flip_y
                        )
                    }
                };

                elements.push(PathElement {
                    d,
                    closed: true,
                    fill: Some(palette[i % palette.len()].clone()),
                });
            }
        }
        // 5: Recursive Mondrian / BSP Architectural Subdivision (closed)
        _ => {
            let splits = match complexity {
                Complexity::Simple => 3,
                Complexity::Balanced => 6,
                Complexity::Intricate => 10,
            };
            let mut rects = vec![(56.0_f64, 56.0_f64, 288.0_f64, 288.0_f64)];

            for _ in 0..splits {
                let idx = rng.gen_range(0..rects.len());
                let (x, y, w, h) = rects[idx];
                if w < 52.0 && h < 52.0 {
                    continue;
                }
                rects.swap_remove(idx);
                let split_vert = if w > h * 1.25 {
                    true
                } else if h > w * 1.25 {
                    false
                } else {
                    rng.gen_bool(0.5)
                };

                let ratio: f64 = rng.gen_range(0.32..0.68);
                if split_vert && w >= 52.0 {
                    let w1 = w * ratio;
                    rects.push((x, y, w1, h));
                    rects.push((x + w1, y, w - w1, h));
                } else if h >= 52.0 {
                    let h1 = h * ratio;
                    rects.push((x, y, w, h1));
                    rects.push((x, y + h1, w, h - h1));
                } else {
                    rects.push((x, y, w, h));
                }
            }

            for (i, (x, y, w, h)) in rects.into_iter().enumerate() {
                // Occasionally split a cell diagonally for dynamic tension
                if rng.gen_bool(0.28) {
                    elements.push(PathElement {
                        d: format!(
                            "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                            x, y, x + w, y, x, y + h
                        ),
                        closed: true,
                        fill: Some(palette[i % palette.len()].clone()),
                    });
                    elements.push(PathElement {
                        d: format!(
                            "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                            x + w, y, x + w, y + h, x, y + h
                        ),
                        closed: true,
                        fill: Some(palette[(i + 1) % palette.len()].clone()),
                    });
                } else {
                    elements.push(PathElement {
                        d: format!(
                            "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                            x, y, x + w, y, x + w, y + h, x, y + h
                        ),
                        closed: true,
                        fill: Some(palette[i % palette.len()].clone()),
                    });
                }
            }
        }
    }

    elements
}
