use super::noise::Noise2D;
use super::PathElement;

#[derive(Clone, Copy)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

pub fn filleted_polygon_path(pts: &[Pt], fillet_ratio: f64) -> String {
    let n = pts.len();
    if n < 3 {
        return String::new();
    }
    let ratio = fillet_ratio.clamp(0.0, 0.45);
    if ratio < 0.02 {
        let mut d = format!("M {:.2} {:.2}", pts[0].x, pts[0].y);
        for p in &pts[1..] {
            d.push_str(&format!(" L {:.2} {:.2}", p.x, p.y));
        }
        d.push_str(" Z");
        return d;
    }

    let mut d = String::new();
    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let curr = pts[i];
        let next = pts[(i + 1) % n];

        let dx1 = prev.x - curr.x;
        let dy1 = prev.y - curr.y;
        let len1 = (dx1 * dx1 + dy1 * dy1).sqrt().max(1e-6);

        let dx2 = next.x - curr.x;
        let dy2 = next.y - curr.y;
        let len2 = (dx2 * dx2 + dy2 * dy2).sqrt().max(1e-6);

        let cut = (len1.min(len2) * ratio).max(0.5);
        let p_in = Pt {
            x: curr.x + (dx1 / len1) * cut,
            y: curr.y + (dy1 / len1) * cut,
        };
        let p_out = Pt {
            x: curr.x + (dx2 / len2) * cut,
            y: curr.y + (dy2 / len2) * cut,
        };

        if i == 0 {
            d.push_str(&format!("M {:.2} {:.2}", p_in.x, p_in.y));
        } else {
            d.push_str(&format!(" L {:.2} {:.2}", p_in.x, p_in.y));
        }
        d.push_str(&format!(
            " Q {:.2} {:.2} {:.2} {:.2}",
            curr.x, curr.y, p_out.x, p_out.y
        ));
    }
    d.push_str(" Z");
    d
}

pub fn tapered_ribbon_path(pts: &[Pt], max_half_width: f64) -> String {
    let n = pts.len();
    if n < 2 {
        return String::new();
    }

    let mut left = Vec::with_capacity(n);
    let mut right = Vec::with_capacity(n);

    for i in 0..n {
        let prev = if i == 0 { pts[0] } else { pts[i - 1] };
        let next = if i == n - 1 { pts[n - 1] } else { pts[i + 1] };

        let tx = next.x - prev.x;
        let ty = next.y - prev.y;
        let len = (tx * tx + ty * ty).sqrt().max(1e-6);
        let nx = -ty / len;
        let ny = tx / len;

        let t = i as f64 / (n - 1) as f64;
        let width = max_half_width * (std::f64::consts::PI * t).sin().powf(0.8);

        left.push(Pt {
            x: pts[i].x + nx * width,
            y: pts[i].y + ny * width,
        });
        right.push(Pt {
            x: pts[i].x - nx * width,
            y: pts[i].y - ny * width,
        });
    }

    let mut d = format!("M {:.2} {:.2}", left[0].x, left[0].y);
    for p in &left[1..] {
        d.push_str(&format!(" L {:.2} {:.2}", p.x, p.y));
    }
    for p in right.iter().rev() {
        d.push_str(&format!(" L {:.2} {:.2}", p.x, p.y));
    }
    d.push_str(" Z");
    d
}

#[derive(Clone)]
enum Token {
    Cmd(char),
    Num(f64),
}

fn tokenize_path(d: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = d.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_alphabetic() {
            tokens.push(Token::Cmd(c));
            chars.next();
        } else if c.is_ascii_digit() || c == '-' || c == '+' || c == '.' {
            let mut buf = String::new();
            while let Some(&nc) = chars.peek() {
                if nc.is_ascii_digit() || nc == '.' || ((nc == '-' || nc == '+') && buf.is_empty()) {
                    buf.push(nc);
                    chars.next();
                } else {
                    break;
                }
            }
            if let Ok(v) = buf.parse::<f64>() {
                tokens.push(Token::Num(v));
            }
        } else {
            chars.next();
        }
    }
    tokens
}

fn map_path_points<F>(d: &str, scale_r: f64, mut map_pt: F) -> String
where
    F: FnMut(f64, f64) -> (f64, f64),
{
    let tokens = tokenize_path(d);
    let mut out = String::new();
    let mut i = 0;
    let mut cmd = 'M';

    while i < tokens.len() {
        if let Token::Cmd(c) = tokens[i] {
            cmd = c;
            if !out.is_empty() {
                out.push(' ');
            }
            out.push(c);
            i += 1;
            continue;
        }
        match cmd {
            'M' | 'L' => {
                if i + 1 < tokens.len() {
                    if let (Token::Num(x), Token::Num(y)) = (&tokens[i], &tokens[i + 1]) {
                        let (nx, ny) = map_pt(*x, *y);
                        out.push_str(&format!(" {:.2} {:.2}", nx, ny));
                    }
                    i += 2;
                } else { i += 1; }
            }
            'Q' => {
                if i + 3 < tokens.len() {
                    if let (Token::Num(x1), Token::Num(y1), Token::Num(x), Token::Num(y)) =
                        (&tokens[i], &tokens[i + 1], &tokens[i + 2], &tokens[i + 3])
                    {
                        let (nx1, ny1) = map_pt(*x1, *y1);
                        let (nx, ny) = map_pt(*x, *y);
                        out.push_str(&format!(" {:.2} {:.2} {:.2} {:.2}", nx1, ny1, nx, ny));
                    }
                    i += 4;
                } else { i += 1; }
            }
            'C' => {
                if i + 5 < tokens.len() {
                    if let (
                        Token::Num(x1), Token::Num(y1),
                        Token::Num(x2), Token::Num(y2),
                        Token::Num(x), Token::Num(y),
                    ) = (&tokens[i], &tokens[i + 1], &tokens[i + 2], &tokens[i + 3], &tokens[i + 4], &tokens[i + 5])
                    {
                        let (nx1, ny1) = map_pt(*x1, *y1);
                        let (nx2, ny2) = map_pt(*x2, *y2);
                        let (nx, ny) = map_pt(*x, *y);
                        out.push_str(&format!(
                            " {:.2} {:.2}, {:.2} {:.2}, {:.2} {:.2}",
                            nx1, ny1, nx2, ny2, nx, ny
                        ));
                    }
                    i += 6;
                } else { i += 1; }
            }
            'A' => {
                if i + 6 < tokens.len() {
                    if let (
                        Token::Num(rx), Token::Num(ry), Token::Num(rot),
                        Token::Num(large), Token::Num(sweep),
                        Token::Num(x), Token::Num(y),
                    ) = (
                        &tokens[i], &tokens[i + 1], &tokens[i + 2],
                        &tokens[i + 3], &tokens[i + 4],
                        &tokens[i + 5], &tokens[i + 6],
                    ) {
                        let (nx, ny) = map_pt(*x, *y);
                        out.push_str(&format!(
                            " {:.2} {:.2} {:.0} {:.0} {:.0} {:.2} {:.2}",
                            rx * scale_r, ry * scale_r, rot, large, sweep, nx, ny
                        ));
                    }
                    i += 7;
                } else { i += 1; }
            }
            _ => { i += 1; }
        }
    }
    out
}

fn update_bounds(x: f64, y: f64, min_x: &mut f64, min_y: &mut f64, max_x: &mut f64, max_y: &mut f64) {
    if x < *min_x { *min_x = x; }
    if x > *max_x { *max_x = x; }
    if y < *min_y { *min_y = y; }
    if y > *max_y { *max_y = y; }
}

fn measure_path_bounds(d: &str, min_x: &mut f64, min_y: &mut f64, max_x: &mut f64, max_y: &mut f64) {
    let tokens = tokenize_path(d);
    let mut i = 0;
    let mut cmd = 'M';
    while i < tokens.len() {
        if let Token::Cmd(c) = tokens[i] {
            cmd = c;
            i += 1;
            continue;
        }
        match cmd {
            'M' | 'L' => {
                if i + 1 < tokens.len() {
                    if let (Token::Num(x), Token::Num(y)) = (&tokens[i], &tokens[i + 1]) {
                        update_bounds(*x, *y, min_x, min_y, max_x, max_y);
                    }
                    i += 2;
                } else { i += 1; }
            }
            'Q' => {
                if i + 3 < tokens.len() {
                    if let (Token::Num(x1), Token::Num(y1), Token::Num(x), Token::Num(y)) =
                        (&tokens[i], &tokens[i + 1], &tokens[i + 2], &tokens[i + 3])
                    {
                        update_bounds(*x1, *y1, min_x, min_y, max_x, max_y);
                        update_bounds(*x, *y, min_x, min_y, max_x, max_y);
                    }
                    i += 4;
                } else { i += 1; }
            }
            'C' => {
                if i + 5 < tokens.len() {
                    if let (
                        Token::Num(x1), Token::Num(y1),
                        Token::Num(x2), Token::Num(y2),
                        Token::Num(x), Token::Num(y),
                    ) = (&tokens[i], &tokens[i + 1], &tokens[i + 2], &tokens[i + 3], &tokens[i + 4], &tokens[i + 5])
                    {
                        update_bounds(*x1, *y1, min_x, min_y, max_x, max_y);
                        update_bounds(*x2, *y2, min_x, min_y, max_x, max_y);
                        update_bounds(*x, *y, min_x, min_y, max_x, max_y);
                    }
                    i += 6;
                } else { i += 1; }
            }
            'A' => {
                if i + 6 < tokens.len() {
                    if let (Token::Num(x), Token::Num(y)) = (&tokens[i + 5], &tokens[i + 6]) {
                        update_bounds(*x, *y, min_x, min_y, max_x, max_y);
                    }
                    i += 7;
                } else { i += 1; }
            }
            _ => { i += 1; }
        }
    }
}

/// Modifier 1: Warps any vector shape through a 2D FBM Perlin noise field.
pub fn apply_noise_warp(elements: &mut [PathElement], noise: &Noise2D, strength: f64, freq: f64) {
    let f = freq * 0.012;
    for el in elements.iter_mut() {
        el.d = map_path_points(&el.d, 1.0, |x, y| {
            let dx = noise.fbm(x * f, y * f, 2) * strength;
            let dy = noise.fbm(x * f + 17.3, y * f + 9.1, 2) * strength;
            (x + dx, y + dy)
        });
    }
}

/// Modifier 2: Arrays & rotates a shape symmetrically around `(200, 200)` like a mandala.
pub fn apply_radial_array(elements: Vec<PathElement>, folds: usize) -> Vec<PathElement> {
    let folds = folds.clamp(3, 8);
    let mut out = Vec::with_capacity(elements.len() * folds);
    let orbit_offset = 42.0;
    let scale = 0.56;

    for fold in 0..folds {
        let angle = (fold as f64 / folds as f64) * std::f64::consts::TAU;
        let cos_a = angle.cos();
        let sin_a = angle.sin();

        for el in &elements {
            let new_d = map_path_points(&el.d, scale, |x, y| {
                let lx = (x - 200.0) * scale;
                let ly = (y - 200.0) * scale + orbit_offset;
                let rx = lx * cos_a - ly * sin_a;
                let ry = lx * sin_a + ly * cos_a;
                (200.0 + rx, 200.0 + ry)
            });
            out.push(PathElement {
                d: new_d,
                closed: el.closed,
                fill: el.fill.clone(),
                even_odd: el.even_odd,
            });
        }
    }
    out
}

/// Modifier 3: Adds a counter-rotated scaled inner echo layer.
pub fn apply_echo_layer(elements: &mut Vec<PathElement>, twist_angle: f64, scale: f64) {
    let cos_a = twist_angle.cos();
    let sin_a = twist_angle.sin();
    let mut echoes = Vec::with_capacity(elements.len());

    for el in elements.iter() {
        let new_d = map_path_points(&el.d, scale, |x, y| {
            let lx = (x - 200.0) * scale;
            let ly = (y - 200.0) * scale;
            (200.0 + lx * cos_a - ly * sin_a, 200.0 + lx * sin_a + ly * cos_a)
        });
        echoes.push(PathElement {
            d: new_d,
            closed: el.closed,
            fill: el.fill.clone(),
            even_odd: el.even_odd,
        });
    }
    elements.extend(echoes);
}

/// Uniformly scales elements around `(200, 200)` (used for Hybrid overlay layers).
pub fn scale_elements(elements: &mut [PathElement], scale: f64) {
    for el in elements.iter_mut() {
        el.d = map_path_points(&el.d, scale, |x, y| {
            (200.0 + (x - 200.0) * scale, 200.0 + (y - 200.0) * scale)
        });
    }
}



/// Scales and centers all paths uniformly inside `(0, 0) .. (vb_w, vb_h)` with `margin` padding.
pub fn normalize_elements_to_box(elements: &mut [PathElement], vb_w: f64, vb_h: f64, margin: f64) {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for el in elements.iter() {
        measure_path_bounds(&el.d, &mut min_x, &mut min_y, &mut max_x, &mut max_y);
    }

    if !min_x.is_finite() || !max_x.is_finite() {
        return;
    }

    let w = (max_x - min_x).max(1.0);
    let h = (max_y - min_y).max(1.0);
    let target_w = (vb_w - margin * 2.0).max(40.0);
    let target_h = (vb_h - margin * 2.0).max(40.0);
    let scale = (target_w / w).min(target_h / h).clamp(0.25, 3.0);
    let cx = (min_x + max_x) / 2.0;
    let cy = (min_y + max_y) / 2.0;
    let dest_cx = vb_w / 2.0;
    let dest_cy = vb_h / 2.0;

    for el in elements.iter_mut() {
        el.d = map_path_points(&el.d, scale, |x, y| {
            (dest_cx + (x - cx) * scale, dest_cy + (y - cy) * scale)
        });
    }
}

/// Normalizes a single SVG path `d` string to fit inside `(0, 0) .. (vb_w, vb_h)` with `margin`.
pub fn normalize_single_path(d: &str, vb_w: f64, vb_h: f64, margin: f64) -> String {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    measure_path_bounds(d, &mut min_x, &mut min_y, &mut max_x, &mut max_y);
    if !min_x.is_finite() || !max_x.is_finite() {
        return String::new();
    }
    let w = (max_x - min_x).max(1.0);
    let h = (max_y - min_y).max(1.0);
    let target_w = (vb_w - margin * 2.0).max(40.0);
    let target_h = (vb_h - margin * 2.0).max(40.0);
    let scale = (target_w / w).min(target_h / h);
    let cx = (min_x + max_x) / 2.0;
    let cy = (min_y + max_y) / 2.0;
    let dest_cx = vb_w / 2.0;
    let dest_cy = vb_h / 2.0;

    map_path_points(d, scale, |x, y| {
        (dest_cx + (x - cx) * scale, dest_cy + (y - cy) * scale)
    })
}

/// Samples points along an SVG path (`M`, `L`, `Q`, `C`, `A`, `Z`) for Guide Morphing.
pub fn sample_path_polygon(d: &str, samples_per_seg: usize) -> Vec<Pt> {
    let tokens = tokenize_path(d);
    let mut pts = Vec::new();
    let mut i = 0;
    let mut cmd = 'M';
    let mut cur = Pt { x: 0.0, y: 0.0 };
    let steps = samples_per_seg.max(2);

    while i < tokens.len() {
        if let Token::Cmd(c) = tokens[i] {
            cmd = c;
            i += 1;
            continue;
        }
        match cmd {
            'M' => {
                if i + 1 < tokens.len() {
                    if let (Token::Num(x), Token::Num(y)) = (&tokens[i], &tokens[i + 1]) {
                        cur = Pt { x: *x, y: *y };
                        pts.push(cur);
                    }
                    i += 2;
                    cmd = 'L';
                } else { i += 1; }
            }
            'L' => {
                if i + 1 < tokens.len() {
                    if let (Token::Num(x), Token::Num(y)) = (&tokens[i], &tokens[i + 1]) {
                        let next = Pt { x: *x, y: *y };
                        for s in 1..=steps {
                            let t = s as f64 / steps as f64;
                            pts.push(Pt {
                                x: cur.x + (next.x - cur.x) * t,
                                y: cur.y + (next.y - cur.y) * t,
                            });
                        }
                        cur = next;
                    }
                    i += 2;
                } else { i += 1; }
            }
            'Q' => {
                if i + 3 < tokens.len() {
                    if let (Token::Num(x1), Token::Num(y1), Token::Num(x), Token::Num(y)) =
                        (&tokens[i], &tokens[i + 1], &tokens[i + 2], &tokens[i + 3])
                    {
                        for s in 1..=steps {
                            let t = s as f64 / steps as f64;
                            let mt = 1.0 - t;
                            pts.push(Pt {
                                x: mt * mt * cur.x + 2.0 * mt * t * (*x1) + t * t * (*x),
                                y: mt * mt * cur.y + 2.0 * mt * t * (*y1) + t * t * (*y),
                            });
                        }
                        cur = Pt { x: *x, y: *y };
                    }
                    i += 4;
                } else { i += 1; }
            }
            'C' => {
                if i + 5 < tokens.len() {
                    if let (
                        Token::Num(x1), Token::Num(y1),
                        Token::Num(x2), Token::Num(y2),
                        Token::Num(x), Token::Num(y),
                    ) = (&tokens[i], &tokens[i + 1], &tokens[i + 2], &tokens[i + 3], &tokens[i + 4], &tokens[i + 5])
                    {
                        for s in 1..=steps {
                            let t = s as f64 / steps as f64;
                            let mt = 1.0 - t;
                            pts.push(Pt {
                                x: mt * mt * mt * cur.x
                                    + 3.0 * mt * mt * t * (*x1)
                                    + 3.0 * mt * t * t * (*x2)
                                    + t * t * t * (*x),
                                y: mt * mt * mt * cur.y
                                    + 3.0 * mt * mt * t * (*y1)
                                    + 3.0 * mt * t * t * (*y2)
                                    + t * t * t * (*y),
                            });
                        }
                        cur = Pt { x: *x, y: *y };
                    }
                    i += 6;
                } else { i += 1; }
            }
            'A' => {
                if i + 6 < tokens.len() {
                    if let (Token::Num(rx), Token::Num(ry), Token::Num(x), Token::Num(y)) =
                        (&tokens[i], &tokens[i + 1], &tokens[i + 5], &tokens[i + 6])
                    {
                        // Sample arc midpoint & endpoint smoothly for circular/elliptical guides
                        let mx = (cur.x + *x) / 2.0;
                        let my = (cur.y + *y) / 2.0;
                        let _ = (rx, ry, mx, my);
                        let dx = *x - cur.x;
                        let dy = *y - cur.y;
                        let chord = (dx * dx + dy * dy).sqrt().max(1.0);
                        let nx = -dy / chord;
                        let ny = dx / chord;
                        let bulge = (rx + ry) * 0.25;
                        for s in 1..=steps {
                            let t = s as f64 / steps as f64;
                            let arc_lift = (std::f64::consts::PI * t).sin() * bulge;
                            pts.push(Pt {
                                x: cur.x + dx * t + nx * arc_lift,
                                y: cur.y + dy * t + ny * arc_lift,
                            });
                        }
                        cur = Pt { x: *x, y: *y };
                    }
                    i += 7;
                } else { i += 1; }
            }
            _ => { i += 1; }
        }
    }
    pts
}


/// Converts a closed loop of points into a smooth Cubic Bezier (`C`) SVG path.
pub fn catmull_rom_closed_path(pts: &[Pt], tension: f64) -> String {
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

/// Converts an open polyline into a smooth Cubic Bezier (`C`) SVG path.
pub fn catmull_rom_open_path(pts: &[Pt], tension: f64) -> String {
    let n = pts.len();
    if n < 2 {
        return String::new();
    }
    if n == 2 {
        return format!("M {:.2} {:.2} L {:.2} {:.2}", pts[0].x, pts[0].y, pts[1].x, pts[1].y);
    }
    let mut d = format!("M {:.2} {:.2}", pts[0].x, pts[0].y);
    let factor = tension / 6.0;
    for i in 0..(n - 1) {
        let p0 = if i == 0 { pts[0] } else { pts[i - 1] };
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let p3 = if i + 2 >= n { pts[n - 1] } else { pts[i + 2] };
        let c1x = p1.x + (p2.x - p0.x) * factor;
        let c1y = p1.y + (p2.y - p0.y) * factor;
        let c2x = p2.x - (p3.x - p1.x) * factor;
        let c2y = p2.y - (p3.y - p1.y) * factor;
        d.push_str(&format!(
            " C {:.2} {:.2}, {:.2} {:.2}, {:.2} {:.2}",
            c1x, c1y, c2x, c2y, p2.x, p2.y
        ));
    }
    d
}
