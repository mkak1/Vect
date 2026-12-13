export type ShapeMode = 'organic' | 'geometric' | 'abstract';
export type Complexity = 'simple' | 'balanced' | 'intricate';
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
  stroke_width: number;
}

export interface GeneratedShape {
  id: string;
  mode: ShapeMode;
  seed: number;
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
