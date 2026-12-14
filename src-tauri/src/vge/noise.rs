use rand::seq::SliceRandom;
use rand::Rng;

/// Classic 256-entry permutation table 2D Value/Gradient Noise + Curl Noise
/// (inspired by procedural terrain & fluid engines).
pub struct Noise2D {
    perm: [u8; 512],
}

impl Noise2D {
    pub fn new<R: Rng>(rng: &mut R) -> Self {
        let mut p: [u8; 256] = core::array::from_fn(|i| i as u8);
        p.shuffle(rng);
        let mut perm = [0u8; 512];
        for i in 0..512 {
            perm[i] = p[i & 255];
        }
        Self { perm }
    }

    #[inline]
    fn fade(t: f64) -> f64 {
        t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
    }

    #[inline]
    fn lerp(a: f64, b: f64, t: f64) -> f64 {
        a + t * (b - a)
    }

    #[inline]
    fn grad(hash: u8, x: f64, y: f64) -> f64 {
        match hash & 7 {
            0 => x + y,
            1 => -x + y,
            2 => x - y,
            3 => -x - y,
            4 => x,
            5 => -x,
            6 => y,
            _ => -y,
        }
    }

    /// Smooth 2D Perlin gradient noise in roughly `[-1.0, 1.0]`.
    pub fn sample(&self, x: f64, y: f64) -> f64 {
        let xi = (x.floor() as i32) & 255;
        let yi = (y.floor() as i32) & 255;
        let xf = x - x.floor();
        let yf = y - y.floor();

        let u = Self::fade(xf);
        let v = Self::fade(yf);

        let aa = self.perm[(self.perm[xi as usize] as usize + yi as usize) & 511];
        let ab = self.perm[(self.perm[xi as usize] as usize + ((yi + 1) & 255) as usize) & 511];
        let ba = self.perm[(self.perm[((xi + 1) & 255) as usize] as usize + yi as usize) & 511];
        let bb = self.perm
            [(self.perm[((xi + 1) & 255) as usize] as usize + ((yi + 1) & 255) as usize) & 511];

        let x1 = Self::lerp(Self::grad(aa, xf, yf), Self::grad(ba, xf - 1.0, yf), u);
        let x2 = Self::lerp(
            Self::grad(ab, xf, yf - 1.0),
            Self::grad(bb, xf - 1.0, yf - 1.0),
            u,
        );

        Self::lerp(x1, x2, v)
    }

    /// Fractal Brownian Motion (multi-octave 2D noise).
    pub fn fbm(&self, x: f64, y: f64, octaves: usize) -> f64 {
        let mut value = 0.0;
        let mut amp = 0.5;
        let mut freq = 1.0;
        let mut norm = 0.0;

        for _ in 0..octaves.max(1) {
            value += amp * self.sample(x * freq, y * freq);
            norm += amp;
            amp *= 0.5;
            freq *= 2.02;
        }
        if norm > 0.0 {
            value / norm
        } else {
            0.0
        }
    }

    /// Divergence-free 2D Curl vector for smooth, non-colliding streamlines.
    pub fn curl(&self, x: f64, y: f64) -> (f64, f64) {
        let eps = 0.01;
        let n1 = self.fbm(x, y + eps, 2);
        let n2 = self.fbm(x, y - eps, 2);
        let d_dy = (n1 - n2) / (2.0 * eps);

        let n3 = self.fbm(x + eps, y, 2);
        let n4 = self.fbm(x - eps, y, 2);
        let d_dx = (n3 - n4) / (2.0 * eps);

        (d_dy, -d_dx)
    }
}
