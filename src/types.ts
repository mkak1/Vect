export type ShapeMode = 'organic' | 'geometric' | 'abstract';
export type Complexity = 'simple' | 'balanced' | 'intricate';
export type MixMode = 'auto' | 'pure' | 'modifier' | 'hybrid';
export type OutputUnit = 'px' | 'mm' | 'cm' | 'in';
export type LaserMode = 'standard' | 'cut' | 'engrave';
export type GuideKind =
  | 'none'
  | 'circle'
  | 'square'
  | 'rounded_square'
  | 'triangle'
  | 'hexagon'
  | 'star'
  | 'custom';
export type GuideAction = 'clip' | 'frame' | 'morph';

export interface GuideConfig {
  kind: GuideKind;
  action: GuideAction;
  custom_path: string | null;
  include_outline: boolean;
}

export type ColorTheory =
  | 'analogous'
  | 'complementary'
  | 'triadic'
  | 'monochromatic'
  | 'pastel'
  | 'vibrant'
  | 'random';

export interface GenerateParams {
  mode: ShapeMode;
  complexity: Complexity;
  color_theory: ColorTheory;
  mix_mode: MixMode;
  stroke_width: number;
  output_width: number;
  output_height: number;
  output_unit: OutputUnit;
  laser_mode: LaserMode;
  guide: GuideConfig;
}

export interface ShapeDna {
  mode: ShapeMode;
  complexity: Complexity;
  color_theory: ColorTheory;
  mix_mode: MixMode;
  stroke_width: number;
  output_width?: number;
  output_height?: number;
  output_unit?: OutputUnit;
  laser_mode?: LaserMode;
  guide?: GuideConfig;
  archetype: number;
  secondary_archetype: number;
  modifier_kind: number;
  symmetry: number;
  layers: number;
  harmonics: number;
  warp_amp: number;
  warp_freq: number;
  roughness: number;
  m: number;
  n1: number;
  n2: number;
  n3: number;
  twist: number;
  fillet: number;
  cutout_mode: boolean;
  base_hue: number;
  sub_seed: number;
}

export interface GeneratedShape {
  id: string;
  mode: ShapeMode;
  seed: number;
  dna: ShapeDna;
  svg: string;
}

export interface BoxInfo {
  name: string;
  shape_count: number;
}

export interface SavedShape {
  box_name: string;
  name: string;
  svg: string;
}

export interface AppConfig {
  history_limit: number;
  boxes_dir: string | null;
  theme: string;
}

export interface PrefsPayload {
  config: AppConfig;
  portable: boolean;
  active_boxes_dir: string;
  custom_theme_css: string | null;
}
