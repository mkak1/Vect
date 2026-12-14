use rand::Rng;
use std::f64::consts::PI;

use super::dna::ShapeDna;
use super::{Complexity, PathElement};

#[derive(Clone, Copy)]
struct IsoPt {
    x: f64,
    y: f64,
}

fn project(x: f64, y: f64, z: f64) -> IsoPt {
    IsoPt {
        x: 200.0 + (x - z) * 0.8660254,
        y: 245.0 + (x + z) * 0.5 - y,
    }
}

fn shade_hex(hex: &str, mul: f64) -> String {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 {
        return hex.to_string();
    }
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(128) as f64;
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(128) as f64;
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(128) as f64;

    let nr = (r * mul).clamp(14.0, 252.0).round() as u8;
    let ng = (g * mul).clamp(14.0, 252.0).round() as u8;
    let nb = (b * mul).clamp(14.0, 252.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", nr, ng, nb)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir4 {
    PosX,
    NegX,
    PosZ,
    NegZ,
}

#[derive(Clone, Copy)]
enum ArchTop {
    None,
    Archway { along_x: bool, tall: bool },
    Dome,
    SteppedCap,
}

fn push_poly(out: &mut Vec<PathElement>, pts: &[IsoPt], fill: &str) {
    if pts.len() < 3 {
        return;
    }
    let mut d = format!("M {:.2} {:.2}", pts[0].x, pts[0].y);
    for p in &pts[1..] {
        d.push_str(&format!(" L {:.2} {:.2}", p.x, p.y));
    }
    d.push_str(" Z");
    out.push(PathElement {
        d,
        closed: true,
        fill: Some(fill.to_string()),
        even_odd: false,
    });
}

fn draw_box(
    out: &mut Vec<PathElement>,
    x0: f64,
    y0: f64,
    z0: f64,
    sx: f64,
    sy: f64,
    sz: f64,
    top_c: &str,
    left_c: &str,
    right_c: &str,
) {
    push_poly(
        out,
        &[
            project(x0, y0 + sy, z0),
            project(x0 + sx, y0 + sy, z0),
            project(x0 + sx, y0 + sy, z0 + sz),
            project(x0, y0 + sy, z0 + sz),
        ],
        top_c,
    );
    push_poly(
        out,
        &[
            project(x0, y0, z0 + sz),
            project(x0 + sx, y0, z0 + sz),
            project(x0 + sx, y0 + sy, z0 + sz),
            project(x0, y0 + sy, z0 + sz),
        ],
        left_c,
    );
    push_poly(
        out,
        &[
            project(x0 + sx, y0, z0),
            project(x0 + sx, y0, z0 + sz),
            project(x0 + sx, y0 + sy, z0 + sz),
            project(x0 + sx, y0 + sy, z0),
        ],
        right_c,
    );
}

fn draw_door_block(
    out: &mut Vec<PathElement>,
    x0: f64,
    y0: f64,
    z0: f64,
    unit: f64,
    sy: f64,
    door_on_left: bool,
    top_c: &str,
    left_c: &str,
    right_c: &str,
    inner_c: &str,
) {
    draw_box(out, x0, y0, z0, unit, sy, unit, top_c, left_c, right_c);
    let samples = 10usize;
    let mut door = Vec::with_capacity(samples + 2);
    if door_on_left {
        let zf = z0 + unit;
        door.push(project(x0 + unit * 0.30, y0, zf));
        for i in 0..=samples {
            let t = i as f64 / samples as f64;
            let x = x0 + unit * 0.30 + t * unit * 0.40;
            let y = y0 + sy * 0.42 + (PI * t).sin() * (sy * 0.26);
            door.push(project(x, y, zf));
        }
        door.push(project(x0 + unit * 0.70, y0, zf));
    } else {
        let xf = x0 + unit;
        door.push(project(xf, y0, z0 + unit * 0.30));
        for i in 0..=samples {
            let t = i as f64 / samples as f64;
            let z = z0 + unit * 0.30 + t * unit * 0.40;
            let y = y0 + sy * 0.42 + (PI * t).sin() * (sy * 0.26);
            door.push(project(xf, y, z));
        }
        door.push(project(xf, y0, z0 + unit * 0.70));
    }
    push_poly(out, &door, inner_c);
}

fn draw_stairs_4way(
    out: &mut Vec<PathElement>,
    x0: f64,
    y0: f64,
    z0: f64,
    unit: f64,
    rise: f64,
    steps: usize,
    dir: Dir4,
    narrow: bool,
    top_c: &str,
    left_c: &str,
    right_c: &str,
) {
    let step_h = rise / steps as f64;
    let step_d = unit / steps as f64;
    let width = if narrow { unit * 0.68 } else { unit };
    let pad = (unit - width) * 0.5;

    // Draw back-to-front depending on climb direction
    for idx in 0..steps {
        let (i, h) = match dir {
            Dir4::PosX | Dir4::PosZ => (idx, step_h * (idx + 1) as f64),
            Dir4::NegX | Dir4::NegZ => (steps - 1 - idx, step_h * (steps - idx) as f64),
        };
        match dir {
            Dir4::PosX | Dir4::NegX => {
                let sx0 = x0 + step_d * i as f64;
                draw_box(out, sx0, y0, z0 + pad, step_d, h, width, top_c, left_c, right_c);
            }
            Dir4::PosZ | Dir4::NegZ => {
                let sz0 = z0 + step_d * i as f64;
                draw_box(out, x0 + pad, y0, sz0, width, h, step_d, top_c, left_c, right_c);
            }
        }
    }
}

fn draw_ramp_4way(
    out: &mut Vec<PathElement>,
    x0: f64,
    y0: f64,
    z0: f64,
    unit: f64,
    rise: f64,
    dir: Dir4,
    narrow: bool,
    top_c: &str,
    left_c: &str,
    right_c: &str,
) {
    let samples = 14usize;
    let width = if narrow { unit * 0.68 } else { unit };
    let pad = (unit - width) * 0.5;

    let height_at = |t: f64| -> f64 {
        let ease = (1.0 - (t * PI).cos()) * 0.5;
        match dir {
            Dir4::PosX | Dir4::PosZ => y0 + ease * rise,
            Dir4::NegX | Dir4::NegZ => y0 + (1.0 - ease) * rise,
        }
    };

    match dir {
        Dir4::PosX | Dir4::NegX => {
            let z_near = z0 + pad + width;
            let z_far = z0 + pad;

            // Optional end-cap wall at high side if facing camera
            if dir == Dir4::NegX {
                push_poly(
                    out,
                    &[
                        project(x0, y0, z_far),
                        project(x0, y0, z_near),
                        project(x0, y0 + rise, z_near),
                        project(x0, y0 + rise, z_far),
                    ],
                    left_c,
                );
            } else {
                push_poly(
                    out,
                    &[
                        project(x0 + unit, y0, z_far),
                        project(x0 + unit, y0, z_near),
                        project(x0 + unit, y0 + rise, z_near),
                        project(x0 + unit, y0 + rise, z_far),
                    ],
                    right_c,
                );
            }

            // Front side wall (z = z_near)
            let mut side_pts = Vec::with_capacity(samples + 3);
            for i in 0..=samples {
                let t = i as f64 / samples as f64;
                side_pts.push(project(x0 + t * unit, height_at(t), z_near));
            }
            side_pts.push(project(x0 + unit, y0, z_near));
            side_pts.push(project(x0, y0, z_near));
            push_poly(out, &side_pts, left_c);

            // Top swept ribbon
            let mut top_pts = Vec::with_capacity((samples + 1) * 2);
            for i in 0..=samples {
                let t = i as f64 / samples as f64;
                top_pts.push(project(x0 + t * unit, height_at(t), z_far));
            }
            for i in (0..=samples).rev() {
                let t = i as f64 / samples as f64;
                top_pts.push(project(x0 + t * unit, height_at(t), z_near));
            }
            push_poly(out, &top_pts, top_c);
        }
        Dir4::PosZ | Dir4::NegZ => {
            let x_near = x0 + pad + width;
            let x_far = x0 + pad;

            if dir == Dir4::PosZ {
                push_poly(
                    out,
                    &[
                        project(x_far, y0, z0 + unit),
                        project(x_near, y0, z0 + unit),
                        project(x_near, y0 + rise, z0 + unit),
                        project(x_far, y0 + rise, z0 + unit),
                    ],
                    left_c,
                );
            }

            // Right side wall (x = x_near)
            let mut side_pts = Vec::with_capacity(samples + 3);
            for i in 0..=samples {
                let t = i as f64 / samples as f64;
                side_pts.push(project(x_near, height_at(t), z0 + t * unit));
            }
            side_pts.push(project(x_near, y0, z0 + unit));
            side_pts.push(project(x_near, y0, z0));
            push_poly(out, &side_pts, right_c);

            // Top swept ribbon
            let mut top_pts = Vec::with_capacity((samples + 1) * 2);
            for i in 0..=samples {
                let t = i as f64 / samples as f64;
                top_pts.push(project(x_far, height_at(t), z0 + t * unit));
            }
            for i in (0..=samples).rev() {
                let t = i as f64 / samples as f64;
                top_pts.push(project(x_near, height_at(t), z0 + t * unit));
            }
            push_poly(out, &top_pts, top_c);
        }
    }
}

fn draw_archway(
    out: &mut Vec<PathElement>,
    x0: f64,
    y0: f64,
    z0: f64,
    unit: f64,
    height: f64,
    along_x: bool,
    top_c: &str,
    front_c: &str,
    side_c: &str,
    inner_c: &str,
) {
    let thick = unit * 0.28;
    let samples = 14usize;

    if along_x {
        let z_front = z0 + unit;
        let z_back = z0 + unit - thick;

        let mut inner_pts = Vec::with_capacity(samples + 2);
        for i in 0..=samples {
            let t = i as f64 / samples as f64;
            let x = x0 + unit * 0.18 + t * unit * 0.64;
            let arch_y = y0 + height * 0.46 + (PI * t).sin() * (height * 0.34);
            inner_pts.push(project(x, arch_y, z_back));
        }
        inner_pts.push(project(x0 + unit * 0.82, y0, z_back));
        inner_pts.push(project(x0 + unit * 0.18, y0, z_back));
        push_poly(out, &inner_pts, inner_c);

        push_poly(
            out,
            &[
                project(x0 + unit, y0, z_back),
                project(x0 + unit, y0, z_front),
                project(x0 + unit, y0 + height * 0.56, z_front),
                project(x0 + unit, y0 + height * 0.56, z_back),
            ],
            side_c,
        );

        let mut top_pts = Vec::with_capacity((samples + 1) * 2);
        for i in 0..=samples {
            let t = i as f64 / samples as f64;
            let x = x0 + t * unit;
            let y = y0 + height * 0.56 + (PI * t).sin() * (height * 0.44);
            top_pts.push(project(x, y, z_back));
        }
        for i in (0..=samples).rev() {
            let t = i as f64 / samples as f64;
            let x = x0 + t * unit;
            let y = y0 + height * 0.56 + (PI * t).sin() * (height * 0.44);
            top_pts.push(project(x, y, z_front));
        }
        push_poly(out, &top_pts, top_c);

        let mut outer = Vec::new();
        outer.push(project(x0, y0, z_front));
        for i in 0..=samples {
            let t = i as f64 / samples as f64;
            let x = x0 + t * unit;
            let y = y0 + height * 0.56 + (PI * t).sin() * (height * 0.44);
            outer.push(project(x, y, z_front));
        }
        outer.push(project(x0 + unit, y0, z_front));
        outer.push(project(x0 + unit * 0.78, y0, z_front));
        for i in (0..=samples).rev() {
            let t = i as f64 / samples as f64;
            let x = x0 + unit * 0.22 + t * unit * 0.56;
            let y = y0 + height * 0.42 + (PI * t).sin() * (height * 0.34);
            outer.push(project(x, y, z_front));
        }
        outer.push(project(x0 + unit * 0.22, y0, z_front));
        push_poly(out, &outer, front_c);
    } else {
        let x_front = x0 + unit;
        let x_back = x0 + unit - thick;

        let mut inner_pts = Vec::with_capacity(samples + 2);
        for i in 0..=samples {
            let t = i as f64 / samples as f64;
            let z = z0 + unit * 0.18 + t * unit * 0.64;
            let arch_y = y0 + height * 0.46 + (PI * t).sin() * (height * 0.34);
            inner_pts.push(project(x_back, arch_y, z));
        }
        inner_pts.push(project(x_back, y0, z0 + unit * 0.82));
        inner_pts.push(project(x_back, y0, z0 + unit * 0.18));
        push_poly(out, &inner_pts, inner_c);

        let mut top_pts = Vec::with_capacity((samples + 1) * 2);
        for i in 0..=samples {
            let t = i as f64 / samples as f64;
            let z = z0 + t * unit;
            let y = y0 + height * 0.56 + (PI * t).sin() * (height * 0.44);
            top_pts.push(project(x_back, y, z));
        }
        for i in (0..=samples).rev() {
            let t = i as f64 / samples as f64;
            let z = z0 + t * unit;
            let y = y0 + height * 0.56 + (PI * t).sin() * (height * 0.44);
            top_pts.push(project(x_front, y, z));
        }
        push_poly(out, &top_pts, top_c);

        let mut outer = Vec::new();
        outer.push(project(x_front, y0, z0));
        for i in 0..=samples {
            let t = i as f64 / samples as f64;
            let z = z0 + t * unit;
            let y = y0 + height * 0.56 + (PI * t).sin() * (height * 0.44);
            outer.push(project(x_front, y, z));
        }
        outer.push(project(x_front, y0, z0 + unit));
        outer.push(project(x_front, y0, z0 + unit * 0.78));
        for i in (0..=samples).rev() {
            let t = i as f64 / samples as f64;
            let z = z0 + unit * 0.22 + t * unit * 0.56;
            let y = y0 + height * 0.42 + (PI * t).sin() * (height * 0.34);
            outer.push(project(x_front, y, z));
        }
        outer.push(project(x_front, y0, z0 + unit * 0.22));
        push_poly(out, &outer, side_c);
    }
}

fn draw_dome(
    out: &mut Vec<PathElement>,
    x0: f64,
    y0: f64,
    z0: f64,
    unit: f64,
    top_c: &str,
    side_c: &str,
) {
    let cx = x0 + unit * 0.5;
    let cz = z0 + unit * 0.5;
    let r = unit * 0.38;
    let base = project(cx, y0, cz);
    let d = format!(
        "M {:.2} {:.2} A {:.2} {:.2} 0 1 1 {:.2} {:.2} Z",
        base.x - r, base.y + 4.0, r, r * 1.05, base.x + r, base.y + 4.0
    );
    out.push(PathElement {
        d,
        closed: true,
        fill: Some(side_c.to_string()),
        even_odd: false,
    });
    // Sunlit dome highlight cap
    let cap_d = format!(
        "M {:.2} {:.2} A {:.2} {:.2} 0 1 1 {:.2} {:.2} A {:.2} {:.2} 0 0 1 {:.2} {:.2} Z",
        base.x - r * 0.72, base.y - r * 0.36, r * 0.72, r * 0.65, base.x + r * 0.42, base.y - r * 0.58,
        r * 0.6, r * 0.4, base.x - r * 0.72, base.y - r * 0.36
    );
    out.push(PathElement {
        d: cap_d,
        closed: true,
        fill: Some(top_c.to_string()),
        even_odd: false,
    });
}

pub fn generate_isometric_architecture<R: Rng>(
    rng: &mut R,
    dna: &ShapeDna,
    palette: &[String],
) -> Vec<PathElement> {
    let unit = 54.0;
    let level_h = unit * 0.70;
    let n: usize = match dna.complexity {
        Complexity::Simple => 3,
        Complexity::Balanced => 3,
        Complexity::Intricate => 4,
    };

    // 1. Build a connected stepped heightmap (-1 = empty, 0..=3 = terrace height)
    let mut hmap = vec![vec![-1_i32; n]; n];
    let style = rng.gen_range(0..3);
    for gx in 0..n {
        for gz in 0..n {
            let h = match style {
                // Cascading corner ziggurat (highest at back 0,0)
                0 => {
                    let dist = gx + gz;
                    if dist > n + 1 { -1 } else { ((n * 2 - 2 - dist) / 2).min(3) as i32 }
                }
                // Stepped courtyard / L-terrace
                1 => {
                    if gx == n - 1 && gz == n - 1 {
                        -1
                    } else if gx == 0 || gz == 0 {
                        2 - ((gx + gz) / 2).min(2) as i32
                    } else {
                        0
                    }
                }
                // Central citadel with outer steps
                _ => {
                    if gx == 0 && gz == 0 {
                        2
                    } else if gx <= 1 && gz <= 1 {
                        1
                    } else if (gx + gz) <= n {
                        0
                    } else {
                        -1
                    }
                }
            };
            hmap[gx][gz] = h;
        }
    }

    // Unified Monument 3-tone palette + secondary accent
    let main_hex = &palette[0];
    let accent_hex = &palette[1 % palette.len()];

    let top_c = shade_hex(main_hex, 1.24);
    let left_c = main_hex.clone();
    let right_c = shade_hex(main_hex, 0.74);
    let inner_c = shade_hex(main_hex, 0.38);

    let acc_top = shade_hex(accent_hex, 1.22);
    let acc_left = accent_hex.clone();
    let acc_right = shade_hex(accent_hex, 0.74);

    let mut out = Vec::new();
    let offset = -(n as f64 * unit) / 2.0;

    // 2. Render back-to-front in strict Painter's order
    let mut coords: Vec<(usize, usize)> = Vec::new();
    for gx in 0..n {
        for gz in 0..n {
            if hmap[gx][gz] >= 0 {
                coords.push((gx, gz));
            }
        }
    }
    coords.sort_by_key(|&(gx, gz)| (gx + gz, gx));

    for (gx, gz) in coords {
        let h = hmap[gx][gz];
        let x0 = offset + gx as f64 * unit;
        let z0 = offset + gz as f64 * unit;

        // Check if this cell can host a 4-way connector climbing UP to an adjacent (h + 1) terrace
        let mut climb_dirs: Vec<Dir4> = Vec::new();
        if gx + 1 < n && hmap[gx + 1][gz] == h + 1 {
            climb_dirs.push(Dir4::PosX);
        }
        if gx > 0 && hmap[gx - 1][gz] == h + 1 {
            climb_dirs.push(Dir4::NegX);
        }
        if gz + 1 < n && hmap[gx][gz + 1] == h + 1 {
            climb_dirs.push(Dir4::PosZ);
        }
        if gz > 0 && hmap[gx][gz - 1] == h + 1 {
            climb_dirs.push(Dir4::NegZ);
        }

        // Draw base pedestal levels up to `h`
        let pedestal_levels = if !climb_dirs.is_empty() && h > 0 { h } else { h + 1 };
        for gy in 0..pedestal_levels {
            let y0 = gy as f64 * level_h;
            let is_top_ped = gy == pedestal_levels - 1 && climb_dirs.is_empty();
            if is_top_ped && rng.gen_bool(0.32) {
                let door_left = rng.gen_bool(0.5);
                draw_door_block(
                    &mut out, x0, y0, z0, unit, level_h, door_left,
                    &top_c, &left_c, &right_c, &inner_c,
                );
            } else {
                draw_box(&mut out, x0, y0, z0, unit, level_h, unit, &top_c, &left_c, &right_c);
            }
        }

        // Either place a connected 4-way Stair/Ramp OR a top architectural ornament
        if !climb_dirs.is_empty() && rng.gen_bool(0.75) {
            let dir = climb_dirs[rng.gen_range(0..climb_dirs.len())];
            let y_base = h as f64 * level_h;
            let narrow = rng.gen_bool(0.45);
            let use_accent = rng.gen_bool(0.4);
            let (tc, lc, rc) = if use_accent {
                (&acc_top, &acc_left, &acc_right)
            } else {
                (&top_c, &left_c, &right_c)
            };

            if rng.gen_bool(0.55) {
                let steps = rng.gen_range(4..=6);
                draw_stairs_4way(&mut out, x0, y_base, z0, unit, level_h, steps, dir, narrow, tc, lc, rc);
            } else {
                draw_ramp_4way(&mut out, x0, y_base, z0, unit, level_h, dir, narrow, tc, lc, rc);
            }
        } else {
            let y_top = (h + 1) as f64 * level_h;
            let topper = match rng.gen_range(0..5) {
                0 => ArchTop::Archway { along_x: true, tall: rng.gen_bool(0.4) },
                1 => ArchTop::Archway { along_x: false, tall: rng.gen_bool(0.4) },
                2 => ArchTop::Dome,
                3 => ArchTop::SteppedCap,
                _ => ArchTop::None,
            };

            match topper {
                ArchTop::Archway { along_x, tall } => {
                    let ah = if tall { level_h * 1.55 } else { level_h * 1.15 };
                    draw_archway(&mut out, x0, y_top, z0, unit, ah, along_x, &top_c, &left_c, &right_c, &inner_c);
                }
                ArchTop::Dome => {
                    draw_dome(&mut out, x0, y_top, z0, unit, &acc_top, &acc_right);
                }
                ArchTop::SteppedCap => {
                    let cap_u = unit * 0.68;
                    let pad = (unit - cap_u) * 0.5;
                    draw_box(
                        &mut out,
                        x0 + pad, y_top, z0 + pad,
                        cap_u, level_h * 0.45, cap_u,
                        &acc_top, &acc_left, &acc_right,
                    );
                }
                ArchTop::None => {}
            }
        }
    }

    out
}
