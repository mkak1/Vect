use rand::Rng;
use std::f64::consts::{FRAC_PI_2, TAU};

use super::dna::ShapeDna;
use super::geom_util::{tapered_ribbon_path, Pt};
use super::noise::Noise2D;
use super::{Complexity, PathElement};

pub fn generate_abstract<R: Rng>(
    rng: &mut R,
    dna: &ShapeDna,
    palette: &[String],
) -> Vec<PathElement> {
    let mut elements = Vec::new();
    let noise = Noise2D::new(rng);

    match dna.archetype % 6 {
        // 0: Curl-Noise Streamlines & Tapered Calligraphic Ribbons
        0 => {
            let strands = match dna.complexity {
                Complexity::Simple => 4,
                Complexity::Balanced => 6,
                Complexity::Intricate => 10,
            };
            let steps = 22;
            let step_len = 11.0;

            for i in 0..strands {
                let mut x = rng.gen_range(95.0..305.0);
                let mut y = rng.gen_range(95.0..305.0);
                let mut pts = Vec::with_capacity(steps);

                for _ in 0..steps {
                    pts.push(Pt { x, y });
                    let (vx, vy) = noise.curl(x * 0.008 * dna.warp_freq, y * 0.008 * dna.warp_freq);
                    let mag = (vx * vx + vy * vy).sqrt().max(1e-6);
                    x += (vx / mag) * step_len;
                    y += (vy / mag) * step_len;
                }

                if dna.cutout_mode {
                    // Closed tapered calligraphic ribbon
                    let half_w = 5.0 + dna.warp_amp * 14.0;
                    elements.push(PathElement {
                        d: tapered_ribbon_path(&pts, half_w),
                        closed: true,
                        fill: Some(palette[i % palette.len()].clone()),
                        even_odd: false,
                    });
                } else {
                    // Smooth open curl streamline
                    let mut d = format!("M {:.2} {:.2}", pts[0].x, pts[0].y);
                    for p in &pts[1..] {
                        d.push_str(&format!(" L {:.2} {:.2}", p.x, p.y));
                    }
                    elements.push(PathElement {
                        d,
                        closed: false,
                        fill: None,
                        even_odd: false,
                    });
                }
            }
        }
        // 1: Truchet-style Modular Quarter-Arcs (open paths)
        1 => {
            let grid = match dna.complexity {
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
                            format!("M {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2}", x + r, y, r, r, x, y + r),
                            format!("M {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2}", x + r, y + cell, r, r, x + cell, y + r),
                        )
                    } else {
                        (
                            format!("M {:.2} {:.2} A {:.2} {:.2} 0 0 0 {:.2} {:.2}", x + r, y, r, r, x + cell, y + r),
                            format!("M {:.2} {:.2} A {:.2} {:.2} 0 0 0 {:.2} {:.2}", x, y + r, r, r, x + r, y + cell),
                        )
                    };

                    elements.push(PathElement { d: d1, closed: false, fill: None, even_odd: false });
                    elements.push(PathElement { d: d2, closed: false, fill: None, even_odd: false });
                }
            }
        }
        // 2: Constructive Brutalist Cluster (closed)
        2 => {
            let pieces = match dna.complexity {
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
                        let skew: f64 = dna.twist * 32.0;
                        format!(
                            "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                            cx - w / 2.0, cy - h / 2.0,
                            cx + w / 2.0 + skew, cy - h / 2.0,
                            cx + w / 2.0, cy + h / 2.0,
                            cx - w / 2.0 - skew, cy + h / 2.0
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
                            cx - hw + r, cy - r, cx + hw - r, cy - r, r, r,
                            cx + hw - r, cy + r, cx - hw + r, cy + r, r, r, cx - hw + r, cy - r
                        )
                    }
                };

                elements.push(PathElement {
                    d,
                    closed: true,
                    fill: Some(palette[i % palette.len()].clone()),
                    even_odd: false,
                });
            }
        }
        // 3: Kinetic Op-Art Eccentric Rings (open)
        3 => {
            let rings = (dna.layers * 2 + 2).clamp(4, 14);
            let drift_angle = rng.gen_range(0.0..TAU);
            let drift_dist = 24.0 + dna.warp_amp * 80.0;
            let start_angle = rng.gen_range(0.0..TAU);
            let arc_span = (3.4 + dna.twist.abs() * 2.2).clamp(2.5, 5.6);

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
                    d: format!("M {:.2} {:.2} A {:.2} {:.2} 0 {} 1 {:.2} {:.2}", x0, y0, r, r, large_arc, x1, y1),
                    closed: false,
                    fill: None,
                    even_odd: false,
                });
            }
        }
        // 4: Bauhaus / Suprematist Composition (closed)
        4 => {
            let count = match dna.complexity {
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
                    0 => {
                        let r = size * 0.45;
                        format!(
                            "M {:.2} {:.2} A {:.2} {:.2} 0 1 0 {:.2} {:.2} A {:.2} {:.2} 0 1 0 {:.2} {:.2} Z",
                            gx - r, gy, r, r, gx + r, gy, r, r, gx - r, gy
                        )
                    }
                    1 => {
                        let r = size * 0.6;
                        let rot = rng.gen_range(0..4) as f64 * FRAC_PI_2;
                        let x0 = gx + r * rot.cos();
                        let y0 = gy + r * rot.sin();
                        let x1 = gx - r * rot.cos();
                        let y1 = gy - r * rot.sin();
                        format!("M {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2} Z", x0, y0, r, r, x1, y1)
                    }
                    _ => {
                        let s = size * 0.65;
                        let flip_x = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
                        let flip_y = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
                        format!(
                            "M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z",
                            gx, gy, gx + s * flip_x, gy, gx, gy + s * flip_y
                        )
                    }
                };

                elements.push(PathElement {
                    d,
                    closed: true,
                    fill: Some(palette[i % palette.len()].clone()),
                    even_odd: false,
                });
            }
        }
        // 5: Recursive Mondrian / BSP Subdivision (closed)
        _ => {
            let splits = match dna.complexity {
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
                if dna.cutout_mode && rng.gen_bool(0.35) {
                    elements.push(PathElement {
                        d: format!("M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z", x, y, x + w, y, x, y + h),
                        closed: true,
                        fill: Some(palette[i % palette.len()].clone()),
                        even_odd: false,
                    });
                    elements.push(PathElement {
                        d: format!("M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z", x + w, y, x + w, y + h, x, y + h),
                        closed: true,
                        fill: Some(palette[(i + 1) % palette.len()].clone()),
                        even_odd: false,
                    });
                } else {
                    elements.push(PathElement {
                        d: format!("M {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} L {:.2} {:.2} Z", x, y, x + w, y, x + w, y + h, x, y + h),
                        closed: true,
                        fill: Some(palette[i % palette.len()].clone()),
                        even_odd: false,
                    });
                }
            }
        }
    }

    elements
}
