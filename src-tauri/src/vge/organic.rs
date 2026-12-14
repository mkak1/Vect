use rand::Rng;
use std::f64::consts::TAU;

use super::dna::ShapeDna;
use super::geom_util::Pt;
use super::noise::Noise2D;
use super::{Complexity, PathElement};

fn perp_dist(p: Pt, a: Pt, b: Pt) -> f64 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len2 = dx * dx + dy * dy;
    if len2 < 1e-9 {
        return ((p.x - a.x).powi(2) + (p.y - a.y).powi(2)).sqrt();
    }
    ((dy * p.x - dx * p.y + b.x * a.y - b.y * a.x).abs()) / len2.sqrt()
}

fn rdp_simplify(pts: &[Pt], epsilon: f64) -> Vec<Pt> {
    if pts.len() <= 3 {
        return pts.to_vec();
    }
    let mut max_d = 0.0;
    let mut index = 0;
    let end = pts.len() - 1;
    for i in 1..end {
        let d = perp_dist(pts[i], pts[0], pts[end]);
        if d > max_d {
            max_d = d;
            index = i;
        }
    }
    if max_d > epsilon {
        let mut left = rdp_simplify(&pts[..=index], epsilon);
        let right = rdp_simplify(&pts[index..], epsilon);
        left.pop();
        left.extend(right);
        left
    } else {
        vec![pts[0], pts[end]]
    }
}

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

/// 2D FBM Simplex/Perlin-warped organic contour.
fn generate_noise_blob(
    noise: &Noise2D,
    cx: f64,
    cy: f64,
    base_radius: f64,
    num_points: usize,
    warp_freq: f64,
    roughness: f64,
    seed_offset: f64,
) -> String {
    let mut pts = Vec::with_capacity(num_points);
    for i in 0..num_points {
        let theta = (i as f64 / num_points as f64) * TAU;
        let nx = theta.cos() * warp_freq * 0.55 + seed_offset;
        let ny = theta.sin() * warp_freq * 0.55 + seed_offset * 0.7;
        let n_val = noise.fbm(nx, ny, 3);
        let r = (base_radius * (1.0 + n_val * roughness * 1.45))
            .clamp(base_radius * 0.38, base_radius * 1.5);
        pts.push(Pt {
            x: cx + r * theta.cos(),
            y: cy + r * theta.sin(),
        });
    }
    catmull_rom_closed_path(&pts, 1.0)
}

fn generate_metaballs<R: Rng>(
    rng: &mut R,
    dna: &ShapeDna,
    palette: &[String],
) -> Vec<PathElement> {
    let ball_count = match dna.complexity {
        Complexity::Simple => 3,
        Complexity::Balanced => 5,
        Complexity::Intricate => 8,
    };

    let mut balls: Vec<(f64, f64, f64)> = Vec::with_capacity(ball_count);
    for _ in 0..ball_count {
        let angle = rng.gen_range(0.0..TAU);
        let dist = rng.gen_range(14.0..76.0);
        let r = rng.gen_range(30.0..58.0);
        balls.push((200.0 + dist * angle.cos(), 200.0 + dist * angle.sin(), r));
    }

    let grid_n = 54usize;
    let min_c = 28.0;
    let max_c = 372.0;
    let step = (max_c - min_c) / grid_n as f64;

    let mut field = vec![vec![0.0_f64; grid_n + 1]; grid_n + 1];
    for gy in 0..=grid_n {
        let y = min_c + gy as f64 * step;
        for gx in 0..=grid_n {
            let x = min_c + gx as f64 * step;
            let mut sum = 0.0;
            for &(bx, by, br) in &balls {
                let dx = x - bx;
                let dy = y - by;
                sum += (br * br) / (dx * dx + dy * dy + 1.0);
            }
            field[gy][gx] = sum;
        }
    }

    let threshold = 1.0;
    let mut segments: Vec<(Pt, Pt)> = Vec::new();
    let interp = |v1: f64, v2: f64| -> f64 {
        let denom = v2 - v1;
        if denom.abs() < 1e-6 {
            0.5
        } else {
            ((threshold - v1) / denom).clamp(0.0, 1.0)
        }
    };

    for gy in 0..grid_n {
        let y0 = min_c + gy as f64 * step;
        let y1 = y0 + step;
        for gx in 0..grid_n {
            let x0 = min_c + gx as f64 * step;
            let x1 = x0 + step;

            let v0 = field[gy][gx];
            let v1 = field[gy][gx + 1];
            let v2 = field[gy + 1][gx + 1];
            let v3 = field[gy + 1][gx];

            let idx = ((v0 >= threshold) as u8)
                | (((v1 >= threshold) as u8) << 1)
                | (((v2 >= threshold) as u8) << 2)
                | (((v3 >= threshold) as u8) << 3);

            if idx == 0 || idx == 15 {
                continue;
            }

            let top = Pt { x: x0 + interp(v0, v1) * step, y: y0 };
            let right = Pt { x: x1, y: y0 + interp(v1, v2) * step };
            let bottom = Pt { x: x0 + interp(v3, v2) * step, y: y1 };
            let left = Pt { x: x0, y: y0 + interp(v0, v3) * step };

            match idx {
                1 | 14 => segments.push((left, top)),
                2 | 13 => segments.push((top, right)),
                3 | 12 => segments.push((left, right)),
                4 | 11 => segments.push((right, bottom)),
                5 => {
                    segments.push((left, top));
                    segments.push((right, bottom));
                }
                6 | 9 => segments.push((top, bottom)),
                7 | 8 => segments.push((left, bottom)),
                10 => {
                    segments.push((top, right));
                    segments.push((left, bottom));
                }
                _ => {}
            }
        }
    }

    let mut used = vec![false; segments.len()];
    let mut loops: Vec<Vec<Pt>> = Vec::new();
    let dist2 = |a: Pt, b: Pt| (a.x - b.x) * (a.x - b.x) + (a.y - b.y) * (a.y - b.y);

    for i in 0..segments.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        let mut chain = vec![segments[i].0, segments[i].1];

        loop {
            let tail = *chain.last().unwrap();
            let mut best_idx = None;
            let mut best_rev = false;
            let mut best_d = 4.0_f64;

            for j in 0..segments.len() {
                if used[j] {
                    continue;
                }
                let d0 = dist2(tail, segments[j].0);
                if d0 < best_d {
                    best_d = d0;
                    best_idx = Some(j);
                    best_rev = false;
                }
                let d1 = dist2(tail, segments[j].1);
                if d1 < best_d {
                    best_d = d1;
                    best_idx = Some(j);
                    best_rev = true;
                }
            }

            if let Some(j) = best_idx {
                used[j] = true;
                let next_pt = if best_rev { segments[j].0 } else { segments[j].1 };
                if dist2(next_pt, chain[0]) < 2.0 && chain.len() > 4 {
                    break;
                }
                chain.push(next_pt);
            } else {
                break;
            }
        }

        if chain.len() >= 8 {
            let simplified = rdp_simplify(&chain, 3.2);
            if simplified.len() >= 4 {
                loops.push(simplified);
            }
        }
    }

    if loops.is_empty() {
        let noise = Noise2D::new(rng);
        return vec![PathElement {
            d: generate_noise_blob(&noise, 200.0, 200.0, 118.0, 12, dna.warp_freq, dna.roughness, 1.7),
            closed: true,
            fill: Some(palette[0].clone()),
            even_odd: false,
        }];
    }

    loops
        .into_iter()
        .enumerate()
        .map(|(i, pts)| PathElement {
            d: catmull_rom_closed_path(&pts, 0.95),
            closed: true,
            fill: Some(palette[i % palette.len()].clone()),
            even_odd: false,
        })
        .collect()
}

pub fn generate_organic<R: Rng>(
    rng: &mut R,
    dna: &ShapeDna,
    palette: &[String],
) -> Vec<PathElement> {
    let mut elements = Vec::new();
    let noise = Noise2D::new(rng);

    match dna.archetype % 6 {
        // 0: 2D FBM Noise-Warped Blob (with optional evenodd negative-space cutout)
        0 => {
            let pts = match dna.complexity {
                Complexity::Simple => 8,
                Complexity::Balanced => 12,
                Complexity::Intricate => 16,
            };
            let outer = generate_noise_blob(&noise, 200.0, 200.0, 128.0, pts, dna.warp_freq, dna.roughness, 2.3);
            if dna.cutout_mode {
                let inner = generate_noise_blob(&noise, 200.0, 200.0, 58.0, pts, dna.warp_freq * 1.1, dna.roughness * 0.85, 5.1);
                elements.push(PathElement {
                    d: format!("{} {}", outer, inner),
                    closed: true,
                    fill: Some(palette[0].clone()),
                    even_odd: true,
                });
            } else {
                elements.push(PathElement {
                    d: outer,
                    closed: true,
                    fill: Some(palette[0].clone()),
                    even_odd: false,
                });
            }
        }
        // 1: Marching-Squares Metaball Fusion
        1 => return generate_metaballs(rng, dna, palette),
        // 2: Symmetrical Organic Petal Cluster
        2 => {
            let lobes = dna.symmetry.clamp(3, 12);
            let base_rot = rng.gen_range(0.0..TAU);
            let lobe_dist = 56.0;
            let lobe_r = 62.0;

            let freqs = [1.0, 2.0, 3.0];
            let amps = [dna.roughness * 0.45, dna.roughness * 0.35, dna.roughness * 0.2];
            let phases = [rng.gen_range(0.0..TAU), rng.gen_range(0.0..TAU), rng.gen_range(0.0..TAU)];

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
                    even_odd: false,
                });
            }

            elements.push(PathElement {
                d: generate_noise_blob(&noise, 200.0, 200.0, 42.0, 8, 2.0, 0.22, 3.7),
                closed: true,
                fill: Some(palette[2 % palette.len()].clone()),
                even_odd: false,
            });
        }
        // 3: Twisted Polar Lissajous Amoeba
        3 => {
            let n = match dna.complexity {
                Complexity::Simple => 10,
                Complexity::Balanced => 14,
                Complexity::Intricate => 18,
            };
            let kx = dna.warp_freq.round().clamp(1.0, 4.0);
            let ky = (dna.warp_freq + 1.0).round().clamp(2.0, 5.0);
            let phase = rng.gen_range(0.4..2.4);
            let mut pts = Vec::with_capacity(n);

            for i in 0..n {
                let t = (i as f64 / n as f64) * TAU;
                let x = 200.0 + 115.0 * (t + dna.twist * (kx * t).sin()).cos() + 28.0 * (ky * t + phase).cos();
                let y = 200.0 + 115.0 * (t + dna.twist * (kx * t).cos()).sin() + 28.0 * (kx * t).sin();
                pts.push(Pt { x, y });
            }
            elements.push(PathElement {
                d: catmull_rom_closed_path(&pts, 1.0),
                closed: true,
                fill: Some(palette[0].clone()),
                even_odd: false,
            });
        }
        // 4: Concentric Topographic Contour Stack
        4 => {
            let layers = dna.layers.clamp(2, 6);
            let pts_n = 12;
            let p1 = rng.gen_range(0.0..TAU);
            let p2 = rng.gen_range(0.0..TAU);
            let a1 = dna.warp_amp * 0.7;
            let a2 = dna.roughness * 0.45;
            let drift_x = dna.twist * 22.0;
            let drift_y = -dna.twist * 18.0;

            for layer in 0..layers {
                let scale = 1.0 - (layer as f64) * (0.76 / layers as f64);
                let base_r = 144.0 * scale;
                let cx = 200.0 + drift_x * (layer as f64 / layers as f64);
                let cy = 200.0 + drift_y * (layer as f64 / layers as f64);
                let mut pts = Vec::with_capacity(pts_n);
                for i in 0..pts_n {
                    let theta = (i as f64 / pts_n as f64) * TAU;
                    let r = base_r * (1.0 + a1 * (2.0 * theta + p1).sin() + a2 * (3.0 * theta + p2).cos());
                    pts.push(Pt {
                        x: cx + r * theta.cos(),
                        y: cy + r * theta.sin(),
                    });
                }
                elements.push(PathElement {
                    d: catmull_rom_closed_path(&pts, 1.0),
                    closed: true,
                    fill: Some(palette[layer % palette.len()].clone()),
                    even_odd: false,
                });
            }
        }
        // 5: Overlapping Organic Reef
        _ => {
            let count = dna.symmetry.clamp(3, 9);
            let base_rot = rng.gen_range(0.0..TAU);
            for i in 0..count {
                let a = base_rot + (i as f64 / count as f64) * TAU;
                let dist = 54.0 + dna.warp_amp * 40.0;
                let r = 56.0;
                let cx = 200.0 + dist * a.cos();
                let cy = 200.0 + dist * a.sin();
                let d = generate_noise_blob(&noise, cx, cy, r, 8, 2.2, dna.roughness, i as f64 * 1.9);
                elements.push(PathElement {
                    d,
                    closed: true,
                    fill: Some(palette[i % palette.len()].clone()),
                    even_odd: false,
                });
            }
        }
    }

    elements
}
