use rand::Rng;
use std::f64::consts::FRAC_PI_2;

use super::{Complexity, PathElement};

/// Generates abstract vector compositions (mix of open-path strokes & closed brutalist/modular shapes).
pub fn generate_abstract<R: Rng>(
    rng: &mut R,
    complexity: Complexity,
    palette: &[String],
) -> Vec<PathElement> {
    let variant = rng.gen_range(0..3);
    let mut elements = Vec::new();

    match variant {
        // Variant 0: Open-path Flow-Field / Parallel Cubic Bézier Ribbons
        0 => {
            let strands = match complexity {
                Complexity::Simple => rng.gen_range(3..5),
                Complexity::Balanced => rng.gen_range(5..9),
                Complexity::Intricate => rng.gen_range(9..14),
            };

            let x0 = rng.gen_range(40.0..100.0);
            let y0 = rng.gen_range(70.0..330.0);
            let x3 = rng.gen_range(300.0..360.0);
            let y3 = rng.gen_range(70.0..330.0);

            let c1x = rng.gen_range(90.0..220.0);
            let c1y = rng.gen_range(30.0..370.0);
            let c2x = rng.gen_range(180.0..310.0);
            let c2y = rng.gen_range(30.0..370.0);

            let dx_step = rng.gen_range(-10.0..10.0);
            let dy_step = rng.gen_range(10.0..20.0);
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
        // Variant 1: Truchet-style Modular Quarter-Arcs (open paths + optional closed accent)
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
        // Variant 2: Constructive Brutalist Cluster (closed wedges, capsules & blocks)
        _ => {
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
                    // Angled quadrilateral / brutalist shard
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
                    // Quarter-circle wedge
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
                    // Rounded capsule / pill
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
    }

    elements
}
