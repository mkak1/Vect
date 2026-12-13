use rand::Rng;
use std::f64::consts::TAU;

use super::{Complexity, PathElement};

#[derive(Clone, Copy)]
struct Pt {
    x: f64,
    y: f64,
}

/// Converts a closed loop of points into smooth Catmull-Rom -> Cubic Bézier SVG path (`Z`).
fn catmull_rom_closed_path(pts: &[Pt], tension: f64) -> String {
    let n = pts.len();
    if n < 3 {
        return String::new();
    }

    let mut d = format!("M {:.2} {:.2}", pts[0].x, pts[0].y);
    let factor = tension / 6.0;

    for i in 0..n {
        let p0 = pts[(i + n - 1) % n];
        let p1 = pts[i];
        let p2 = pts[(i + 1) % n];
        let p3 = pts[(i + 2) % n];

        let c1x = p1.x + (p2.x - p0.x) * factor;
        let c1y = p1.y + (p2.y - p0.y) * factor;
        let c2x = p2.x - (p3.x - p1.x) * factor;
        let c2y = p2.y - (p3.y - p1.y) * factor;

        d.push_str(&format!(
            " C {:.2} {:.2}, {:.2} {:.2}, {:.2} {:.2}",
            c1x, c1y, c2x, c2y, p2.x, p2.y
        ));
    }
    d.push_str(" Z");
    d
}

/// Generates a single smooth radial harmonic blob.
fn generate_harmonic_blob<R: Rng>(
    rng: &mut R,
    cx: f64,
    cy: f64,
    base_radius: f64,
    num_points: usize,
    harmonics: usize,
    roughness: f64,
) -> String {
    let mut freqs = Vec::with_capacity(harmonics);
    let mut amps = Vec::with_capacity(harmonics);
    let mut phases = Vec::with_capacity(harmonics);

    for k in 1..=harmonics {
        freqs.push(k as f64);
        amps.push(rng.gen_range(0.05..roughness) / (k as f64).powf(0.75));
        phases.push(rng.gen_range(0.0..TAU));
    }

    let mut pts = Vec::with_capacity(num_points);
    for i in 0..num_points {
        let theta = (i as f64 / num_points as f64) * TAU;
        let mut r = base_radius;
        for h in 0..harmonics {
            r += base_radius * amps[h] * (freqs[h] * theta + phases[h]).sin();
        }
        r = r.clamp(base_radius * 0.35, base_radius * 1.45);
        pts.push(Pt {
            x: cx + r * theta.cos(),
            y: cy + r * theta.sin(),
        });
    }

    catmull_rom_closed_path(&pts, rng.gen_range(0.85..1.15))
}

/// Generates organic closed vector shapes (blobs, layered cells, or multi-lobe forms).
pub fn generate_organic<R: Rng>(
    rng: &mut R,
    complexity: Complexity,
    palette: &[String],
) -> Vec<PathElement> {
    let variant = rng.gen_range(0..3);
    let mut elements = Vec::new();

    match variant {
        // Variant 0: Classic single smooth harmonic blob
        0 => {
            let (pts, harmonics, rough) = match complexity {
                Complexity::Simple => (rng.gen_range(6..9), 3, 0.28),
                Complexity::Balanced => (rng.gen_range(9..14), 4, 0.36),
                Complexity::Intricate => (rng.gen_range(14..20), 6, 0.44),
            };
            let d = generate_harmonic_blob(rng, 200.0, 200.0, 128.0, pts, harmonics, rough);
            elements.push(PathElement {
                d,
                closed: true,
                fill: Some(palette[0].clone()),
            });
        }
        // Variant 1: Layered organic contour (outer blob + inner harmonic core)
        1 => {
            let layers = match complexity {
                Complexity::Simple => 2,
                Complexity::Balanced => 3,
                Complexity::Intricate => 4,
            };
            for layer in 0..layers {
                let scale = 1.0 - (layer as f64) * (0.62 / layers as f64);
                let radius = 132.0 * scale;
                let pts = match complexity {
                    Complexity::Simple => 7,
                    Complexity::Balanced => 10,
                    Complexity::Intricate => 14,
                };
                let d = generate_harmonic_blob(rng, 200.0, 200.0, radius, pts, 4, 0.30);
                elements.push(PathElement {
                    d,
                    closed: true,
                    fill: Some(palette[layer % palette.len()].clone()),
                });
            }
        }
        // Variant 2: Symmetrical organic petal / lobe cluster
        _ => {
            let lobes = match complexity {
                Complexity::Simple => rng.gen_range(3..5),
                Complexity::Balanced => rng.gen_range(5..8),
                Complexity::Intricate => rng.gen_range(8..12),
            };
            let base_rot = rng.gen_range(0.0..TAU);
            let lobe_dist = rng.gen_range(38.0..68.0);
            let lobe_r = rng.gen_range(52.0..78.0);

            // Generate one canonical organic lobe and rotate it symmetrically
            let freqs = [1.0, 2.0, 3.0];
            let amps = [
                rng.gen_range(0.08..0.20),
                rng.gen_range(0.06..0.16),
                rng.gen_range(0.03..0.10),
            ];
            let phases = [
                rng.gen_range(0.0..TAU),
                rng.gen_range(0.0..TAU),
                rng.gen_range(0.0..TAU),
            ];

            for i in 0..lobes {
                let angle = base_rot + (i as f64 / lobes as f64) * TAU;
                let cx = 200.0 + lobe_dist * angle.cos();
                let cy = 200.0 + lobe_dist * angle.sin();
                let mut pts = Vec::with_capacity(8);
                for j in 0..8 {
                    let t = (j as f64 / 8.0) * TAU;
                    let mut r = lobe_r;
                    for h in 0..3 {
                        r += lobe_r * amps[h] * (freqs[h] * t + phases[h]).sin();
                    }
                    let world_t = t + angle;
                    pts.push(Pt {
                        x: cx + r * world_t.cos(),
                        y: cy + r * world_t.sin(),
                    });
                }
                elements.push(PathElement {
                    d: catmull_rom_closed_path(&pts, 1.0),
                    closed: true,
                    fill: Some(palette[(i % 2) % palette.len()].clone()),
                });
            }

            // Center organic cap
            let cap_d = generate_harmonic_blob(rng, 200.0, 200.0, 42.0, 8, 3, 0.18);
            elements.push(PathElement {
                d: cap_d,
                closed: true,
                fill: Some(palette[2 % palette.len()].clone()),
            });
        }
    }

    elements
}
