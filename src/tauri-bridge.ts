import { invoke } from '@tauri-apps/api/core';
import type {
  AppConfig,
  BoxInfo,
  GenerateParams,
  GeneratedShape,
  PrefsPayload,
  SavedShape,
  ShapeDna,
} from './types';

const isTauri = (): boolean =>
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export async function generateBatch(params: GenerateParams): Promise<GeneratedShape[]> {
  if (isTauri()) {
    return invoke<GeneratedShape[]>('cmd_generate_batch', { params });
  }
  throw new Error('Vect Rust backend not detected. Run via `npm run tauri dev`.');
}

export async function mutateShape(dna: ShapeDna): Promise<GeneratedShape[]> {
  if (isTauri()) {
    return invoke<GeneratedShape[]>('cmd_mutate_shape', { dna });
  }
  throw new Error('Vect Rust backend not detected. Run via `npm run tauri dev`.');
}

export async function copySvg(svg: string): Promise<void> {
  if (isTauri()) {
    try {
      await invoke<void>('cmd_copy_svg', { svg });
      return;
    } catch {
      // Fall back to Web Clipboard API on Linux/macOS if native bridge defers
    }
  }
  await navigator.clipboard.writeText(svg);
}

export async function getPreferences(): Promise<PrefsPayload> {
  return invoke<PrefsPayload>('cmd_get_preferences');
}

export async function savePreferences(config: AppConfig): Promise<PrefsPayload> {
  return invoke<PrefsPayload>('cmd_save_preferences', { config });
}

export async function listBoxes(): Promise<BoxInfo[]> {
  return invoke<BoxInfo[]>('cmd_list_boxes');
}

export async function createBox(name: string): Promise<BoxInfo> {
  return invoke<BoxInfo>('cmd_create_box', { name });
}

export async function renameBox(oldName: string, newName: string): Promise<string> {
  return invoke<string>('cmd_rename_box', { oldName, newName });
}

export async function deleteBox(name: string): Promise<void> {
  return invoke<void>('cmd_delete_box', { name });
}

export async function listShapes(boxName: string): Promise<SavedShape[]> {
  return invoke<SavedShape[]>('cmd_list_shapes', { boxName });
}

export async function saveShape(
  boxName: string,
  shapeName: string,
  svg: string
): Promise<SavedShape> {
  return invoke<SavedShape>('cmd_save_shape', { boxName, shapeName, svg });
}

export async function renameShape(
  boxName: string,
  oldName: string,
  newName: string
): Promise<string> {
  return invoke<string>('cmd_rename_shape', { boxName, oldName, newName });
}

export async function deleteShape(boxName: string, shapeName: string): Promise<void> {
  return invoke<void>('cmd_delete_shape', { boxName, shapeName });
}

export async function searchShapes(query: string): Promise<SavedShape[]> {
  return invoke<SavedShape[]>('cmd_search_shapes', { query });
}
