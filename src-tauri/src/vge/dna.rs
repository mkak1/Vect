use rand::Rng;
use serde::{Deserialize, Serialize};

use super::guide::GuideConfig;
use super::{
    default_dim, ColorTheory, Complexity, GenerateParams, LaserMode, MixMode, OutputUnit, ShapeMode,
};

/// Parametric "Genome" for deterministic shape generation and mutation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShapeDna {
    pub mode: ShapeMode,
    pub complexity: Complexity,
    pub color_theory: ColorTheory,
    pub mix_mode: MixMode,
    pub stroke_width: f64,
    #[serde(default = "default_dim")]
    pub output_width: f64,
    #[serde(default = "default_dim")]
    pub output_height: f64,
    #[serde(default)]
    pub output_unit: OutputUnit,
    #[serde(default)]
    pub laser_mode: LaserMode,
    #[serde(default)]
    pub guide: GuideConfig,
    pub archetype: usize,
    pub secondary_archetype: usize,
    pub modifier_kind: usize,
    pub symmetry: usize,
    pub layers: usize,
    pub harmonics: usize,
    pub warp_amp: f64,
    pub warp_freq: f64,
    pub roughness: f64,
    pub m: f64,
    pub n1: f64,
    pub n2: f64,
    pub n3: f64,
    pub twist: f64,
    pub fillet: f64,
    pub cutout_mode: bool,
    pub base_hue: f64,
    pub sub_seed: u64,
}

impl ShapeDna {
    pub fn random<R: Rng>(
        rng: &mut R,
        params: &GenerateParams,
        archetype_override: Option<usize>,
        effective_mix: Option<MixMode>,
    ) -> Self {
        let archetype = archetype_override.unwrap_or_else(|| rng.gen_range(0..10)) % 10;
        let resolved_mix = effective_mix.unwrap_or_else(|| match params.mix_mode {
            MixMode::Auto => match rng.gen_range(0..3) {
                0 => MixMode::Pure,
                1 => MixMode::Modifier,
                _ => MixMode::Hybrid,
            },
            other => other,
        });

        let (sym_min, sym_max, layer_min, layer_max, harm_min, harm_max) = match params.complexity {
            Complexity::Simple => (3, 7, 1, 3, 2, 4),
            Complexity::Balanced => (5, 11, 2, 4, 3, 6),
            Complexity::Intricate => (8, 17, 3, 6, 4, 8),
        };

        Self {
            mode: params.mode,
            complexity: params.complexity,
            color_theory: params.color_theory,
            mix_mode: resolved_mix,
            stroke_width: params.stroke_width,
            output_width: params.output_width,
            output_height: params.output_height,
            output_unit: params.output_unit,
            laser_mode: params.laser_mode,
            guide: params.guide.clone(),
            archetype,
            secondary_archetype: rng.gen_range(0..10),
            modifier_kind: rng.gen_range(0..3),
            symmetry: rng.gen_range(sym_min..=sym_max),
            layers: rng.gen_range(layer_min..=layer_max),
            harmonics: rng.gen_range(harm_min..=harm_max),
            warp_amp: rng.gen_range(0.05..0.38),
            warp_freq: rng.gen_range(1.0..4.5),
            roughness: rng.gen_range(0.18..0.44),
            m: rng.gen_range(3..=12) as f64,
            n1: rng.gen_range(0.45..4.2),
            n2: rng.gen_range(0.55..4.8),
            n3: rng.gen_range(0.55..4.8),
            twist: rng.gen_range(-0.65..0.65),
            fillet: if rng.gen_bool(0.55) { rng.gen_range(0.12..0.40) } else { 0.0 },
            cutout_mode: rng.gen_bool(0.38),
            base_hue: rng.gen_range(0.0..360.0),
            sub_seed: rng.gen(),
        }
    }

    pub fn mutate<R: Rng>(&self, rng: &mut R) -> Self {
        let mut child = self.clone();

        if rng.gen_bool(0.55) {
            let delta: isize = if rng.gen_bool(0.5) { 1 } else { -1 };
            child.symmetry = (self.symmetry as isize + delta).clamp(3, 18) as usize;
        }
        if rng.gen_bool(0.45) {
            let delta: isize = if rng.gen_bool(0.5) { 1 } else { -1 };
            child.layers = (self.layers as isize + delta).clamp(1, 6) as usize;
        }

        child.warp_amp = (self.warp_amp + rng.gen_range(-0.09..0.09)).clamp(0.02, 0.45);
        child.warp_freq = (self.warp_freq + rng.gen_range(-0.6..0.6)).clamp(1.0, 5.0);
        child.roughness = (self.roughness + rng.gen_range(-0.07..0.07)).clamp(0.12, 0.48);

        if rng.gen_bool(0.4) {
            let m_delta: f64 = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
            child.m = (self.m + m_delta).clamp(3.0, 14.0);
        }
        child.n1 = (self.n1 * rng.gen_range(0.82..1.18)).clamp(0.35, 5.0);
        child.n2 = (self.n2 * rng.gen_range(0.82..1.18)).clamp(0.45, 5.5);
        child.n3 = (self.n3 * rng.gen_range(0.82..1.18)).clamp(0.45, 5.5);
        child.twist = (self.twist + rng.gen_range(-0.22..0.22)).clamp(-0.85, 0.85);
        child.fillet = (self.fillet + rng.gen_range(-0.10..0.10)).clamp(0.0, 0.44);

        if rng.gen_bool(0.2) {
            child.cutout_mode = !self.cutout_mode;
        }

        child.base_hue = (self.base_hue + rng.gen_range(-24.0..24.0)).rem_euclid(360.0);
        if rng.gen_bool(0.35) {
            child.sub_seed = rng.gen();
        }

        child
    }
}
