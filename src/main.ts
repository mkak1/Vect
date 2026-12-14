import './styles/themes/dark.css';
import './styles/themes/light.css';
import * as api from './tauri-bridge';
import type {
  AppConfig,
  BoxInfo,
  ColorTheory,
  Complexity,
  GeneratedShape,
  GuideAction,
  GuideConfig,
  GuideKind,
  LaserMode,
  MixMode,
  OutputUnit,
  SavedShape,
  ShapeDna,
  ShapeMode,
} from './types';

interface AppState {
  mode: ShapeMode;
  complexity: Complexity;
  mixMode: MixMode;
  colorTheory: ColorTheory;
  strokeWidth: number;
  outputWidth: number;
  outputHeight: number;
  outputUnit: OutputUnit;
  laserMode: LaserMode;
  guide: GuideConfig;
  history: GeneratedShape[][];
  historyIndex: number;
  historyLimit: number;
  maximizedIndex: number | null;
  previewSavedShape: SavedShape | null;
  hoveredIndex: number | null;
  boxes: BoxInfo[];
  activeBox: string | null;
  searchQuery: string;
  config: AppConfig;
}

const state: AppState = {
  mode: 'geometric',
  complexity: 'balanced',
  mixMode: 'auto',
  colorTheory: 'analogous',
  strokeWidth: 0,
  outputWidth: 400,
  outputHeight: 400,
  outputUnit: 'px',
  laserMode: 'standard',
  guide: { kind: 'none', action: 'clip', custom_path: null, include_outline: true },
  history: [],
  historyIndex: -1,
  historyLimit: 25,
  maximizedIndex: null,
  previewSavedShape: null,
  hoveredIndex: null,
  boxes: [],
  activeBox: null,
  searchQuery: '',
  config: { history_limit: 25, boxes_dir: null, theme: 'dark' },
};

// DOM Elements
const shapeGrid = document.getElementById('shape-grid') as HTMLElement;
const complexitySelect = document.getElementById('complexity-select') as HTMLSelectElement;
const mixModeSelect = document.getElementById('mix-mode-select') as HTMLSelectElement;
const colorTheorySelect = document.getElementById('color-theory-select') as HTMLSelectElement;
const strokeInput = document.getElementById('stroke-input') as HTMLInputElement;
const btnGenerate = document.getElementById('btn-generate') as HTMLButtonElement;
const btnBack = document.getElementById('btn-history-back') as HTMLButtonElement;
const btnForward = document.getElementById('btn-history-forward') as HTMLButtonElement;
const btnToggleBoxes = document.getElementById('btn-toggle-boxes') as HTMLButtonElement;
const btnPreferences = document.getElementById('btn-preferences') as HTMLButtonElement;
const boxesDrawer = document.getElementById('boxes-drawer') as HTMLElement;
const boxListEl = document.getElementById('box-list') as HTMLElement;
const boxShapesGrid = document.getElementById('box-shapes-grid') as HTMLElement;
const activeBoxTitle = document.getElementById('active-box-title') as HTMLElement;
const activeBoxActions = document.getElementById('active-box-actions') as HTMLElement;
const searchInput = document.getElementById('shape-search-input') as HTMLInputElement;
const toastEl = document.getElementById('toast') as HTMLElement;

// Modals
const saveModal = document.getElementById('save-modal') as HTMLElement;
const saveShapeForm = document.getElementById('save-shape-form') as HTMLFormElement;
const saveShapeName = document.getElementById('save-shape-name') as HTMLInputElement;
const saveShapeBox = document.getElementById('save-shape-box') as HTMLSelectElement;
const prefsModal = document.getElementById('prefs-modal') as HTMLElement;
const prefHistoryLimit = document.getElementById('pref-history-limit') as HTMLInputElement;
const prefBoxesDir = document.getElementById('pref-boxes-dir') as HTMLInputElement;
const prefBoxesPathDisplay = document.getElementById('pref-boxes-path-display') as HTMLElement;
const prefPortableBadge = document.getElementById('pref-portable-badge') as HTMLElement;
const prefTheme = document.getElementById('pref-theme') as HTMLSelectElement;
const btnSavePrefs = document.getElementById('btn-save-prefs') as HTMLButtonElement;

let toastTimer: number | undefined;
let pendingSaveSvg: string | null = null;

function showToast(msg: string, isError = false): void {
  toastEl.textContent = msg;
  toastEl.classList.toggle('error', isError);
  toastEl.hidden = false;
  window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => {
    toastEl.hidden = true;
  }, 2200);
}

function applyTheme(theme: string, customCss: string | null): void {
  const safeTheme = theme === 'light' ? 'light' : 'dark';
  document.documentElement.setAttribute('data-theme', safeTheme);

  let customStyle = document.getElementById('custom-user-theme') as HTMLStyleElement | null;
  if (customCss && customCss.trim().length > 0) {
    if (!customStyle) {
      customStyle = document.createElement('style');
      customStyle.id = 'custom-user-theme';
      document.head.appendChild(customStyle);
    }
    customStyle.textContent = customCss;
  } else if (customStyle) {
    customStyle.remove();
  }
}

function currentBatch(): GeneratedShape[] {
  if (state.historyIndex < 0 || state.historyIndex >= state.history.length) {
    return [];
  }
  return state.history[state.historyIndex];
}

function updateHistoryButtons(): void {
  btnBack.disabled = state.historyIndex <= 0;
  btnForward.disabled = state.historyIndex >= state.history.length - 1;
}

function extractDnaFromSvg(svg: string): ShapeDna | null {
  const match = svg.match(/<metadata id="vect-dna">([\s\S]*?)<\/metadata>/);
  if (!match) return null;
  try {
    return JSON.parse(match[1]) as ShapeDna;
  } catch {
    return null;
  }
}

function renderCanvas(): void {
  shapeGrid.innerHTML = '';

  if (state.previewSavedShape) {
    shapeGrid.classList.add('maximized');
    const savedDna = extractDnaFromSvg(state.previewSavedShape.svg);
    const card = createShapeCard(
      state.previewSavedShape.svg,
      `${state.previewSavedShape.box_name} / ${state.previewSavedShape.name}`,
      true,
      () => {
        state.previewSavedShape = null;
        renderCanvas();
      },
      () => handleCopySvg(state.previewSavedShape!.svg),
      undefined,
      savedDna ? () => mutateFromDna(savedDna) : undefined
    );
    shapeGrid.appendChild(card);
    return;
  }

  const batch = currentBatch();
  const isMax = state.maximizedIndex !== null && batch[state.maximizedIndex] !== undefined;
  shapeGrid.classList.toggle('maximized', isMax);

  if (isMax && state.maximizedIndex !== null) {
    const shape = batch[state.maximizedIndex];
    const card = createShapeCard(
      shape.svg,
      `${shape.mode} · ${shape.dna.mix_mode} · click to minimize`,
      true,
      () => {
        state.maximizedIndex = null;
        renderCanvas();
      },
      () => handleCopySvg(shape.svg),
      () => openSaveModal(shape.svg),
      () => mutateFromDna(shape.dna)
    );
    shapeGrid.appendChild(card);
    return;
  }

  batch.forEach((shape, idx) => {
    const card = createShapeCard(
      shape.svg,
      `${shape.mode} · ${shape.dna.mix_mode}`,
      false,
      () => {
        state.maximizedIndex = idx;
        renderCanvas();
      },
      () => handleCopySvg(shape.svg),
      () => openSaveModal(shape.svg),
      () => mutateFromDna(shape.dna)
    );
    card.addEventListener('mouseenter', () => {
      state.hoveredIndex = idx;
    });
    card.addEventListener('mouseleave', () => {
      if (state.hoveredIndex === idx) state.hoveredIndex = null;
    });
    shapeGrid.appendChild(card);
  });
}

function createShapeCard(
  svg: string,
  label: string,
  isMaximized: boolean,
  onLeftClick: () => void,
  onRightClick: () => void,
  onSave?: () => void,
  onMutate?: () => void
): HTMLElement {
  const card = document.createElement('div');
  card.className = `shape-card${isMaximized ? ' is-maximized' : ''}`;
  card.innerHTML = `
    <div class="shape-svg-wrap">${svg}</div>
    <div class="shape-card-overlay">
      <span class="shape-label">${escapeHtml(label)}</span>
      <div class="shape-card-actions">
        ${onMutate ? '<button class="mini-btn mutate-btn" title="Mutate Variations (M)">Mutate</button>' : ''}
        ${onSave ? '<button class="mini-btn save-btn" title="Save to Box (Ctrl+S)">Save</button>' : ''}
        <button class="mini-btn copy-btn" title="Copy SVG (Right-Click)">Copy</button>
      </div>
    </div>
  `;

  card.addEventListener('click', (e) => {
    const target = e.target as HTMLElement;
    if (target.closest('.mutate-btn')) {
      e.stopPropagation();
      onMutate?.();
      return;
    }
    if (target.closest('.save-btn')) {
      e.stopPropagation();
      onSave?.();
      return;
    }
    if (target.closest('.copy-btn')) {
      e.stopPropagation();
      onRightClick();
      return;
    }
    onLeftClick();
  });

  card.addEventListener('contextmenu', (e) => {
    e.preventDefault();
    onRightClick();
  });

  return card;
}

async function handleCopySvg(svg: string): Promise<void> {
  try {
    await api.copySvg(svg);
    showToast('Copied vector to clipboard!');
  } catch (err) {
    showToast(`Copy failed: ${err}`, true);
  }
}

function pushBatchToHistory(batch: GeneratedShape[]): void {
  if (state.historyIndex < state.history.length - 1) {
    state.history = state.history.slice(0, state.historyIndex + 1);
  }
  state.history.push(batch);

  while (state.history.length > state.historyLimit) {
    state.history.shift();
  }
  state.historyIndex = state.history.length - 1;
  updateHistoryButtons();
  renderCanvas();
}

async function generateNewBatch(): Promise<void> {
  state.previewSavedShape = null;
  state.maximizedIndex = null;
  const stroke = Number.isFinite(parseFloat(strokeInput.value))
    ? Math.max(0, Math.min(20, parseFloat(strokeInput.value)))
    : 0;

  try {
    const batch = await api.generateBatch({
      mode: state.mode,
      complexity: state.complexity,
      color_theory: state.colorTheory,
      mix_mode: state.mixMode,
      stroke_width: stroke,
      output_width: state.outputWidth,
      output_height: state.outputHeight,
      output_unit: state.outputUnit,
      laser_mode: state.laserMode,
      guide: state.guide,
    });
    pushBatchToHistory(batch);
  } catch (err) {
    showToast(`Generation error: ${err}`, true);
  }
}

async function mutateFromDna(dna: ShapeDna): Promise<void> {
  state.previewSavedShape = null;
  state.maximizedIndex = null;
  try {
    const batch = await api.mutateShape(dna);
    pushBatchToHistory(batch);
    showToast('Generated 4 DNA variations');
  } catch (err) {
    showToast(`Mutation error: ${err}`, true);
  }
}

function stepHistory(delta: number): void {
  const next = state.historyIndex + delta;
  if (next < 0 || next >= state.history.length) return;
  state.historyIndex = next;
  state.maximizedIndex = null;
  state.previewSavedShape = null;
  updateHistoryButtons();
  renderCanvas();
}

function setMode(mode: ShapeMode): void {
  state.mode = mode;
  document.querySelectorAll<HTMLButtonElement>('.mode-group .seg-btn').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.mode === mode);
  });
}

// --- Boxes Management ---

async function refreshBoxes(): Promise<void> {
  try {
    state.boxes = await api.listBoxes();
    if (!state.activeBox || !state.boxes.some((b) => b.name === state.activeBox)) {
      state.activeBox = state.boxes[0]?.name ?? null;
    }
    renderBoxList();
    await refreshBoxShapes();
  } catch (err) {
    showToast(`Failed to load Boxes: ${err}`, true);
  }
}

function renderBoxList(): void {
  boxListEl.innerHTML = '';
  state.boxes.forEach((box) => {
    const item = document.createElement('button');
    item.className = `box-item${box.name === state.activeBox && !state.searchQuery ? ' active' : ''}`;
    item.innerHTML = `
      <span class="box-name">${escapeHtml(box.name)}</span>
      <span class="box-count">${box.shape_count}</span>
    `;
    item.addEventListener('click', () => {
      state.searchQuery = '';
      searchInput.value = '';
      state.activeBox = box.name;
      renderBoxList();
      refreshBoxShapes();
    });
    boxListEl.appendChild(item);
  });
}

async function refreshBoxShapes(): Promise<void> {
  boxShapesGrid.innerHTML = '';
  const query = state.searchQuery.trim();

  let shapes: SavedShape[] = [];
  if (query.length > 0) {
    activeBoxTitle.textContent = `Search: "${query}"`;
    activeBoxActions.hidden = true;
    shapes = await api.searchShapes(query);
  } else if (state.activeBox) {
    activeBoxTitle.textContent = state.activeBox;
    activeBoxActions.hidden = false;
    shapes = await api.listShapes(state.activeBox);
  } else {
    activeBoxTitle.textContent = 'No Box Selected';
    activeBoxActions.hidden = true;
    return;
  }

  if (shapes.length === 0) {
    boxShapesGrid.innerHTML = `<div class="empty-state">No shapes here yet.</div>`;
    return;
  }

  shapes.forEach((shape) => {
    const tile = document.createElement('div');
    tile.className = 'saved-shape-tile';
    tile.innerHTML = `
      <div class="saved-svg">${shape.svg}</div>
      <div class="saved-meta">
        <span class="saved-name" title="${escapeHtml(shape.name)}">${escapeHtml(shape.name)}</span>
        <div class="saved-actions">
          <button class="icon-mini rename-shape" title="Rename">&#9998;</button>
          <button class="icon-mini delete-shape" title="Delete">&times;</button>
        </div>
      </div>
    `;

    tile.querySelector('.saved-svg')?.addEventListener('click', () => {
      state.previewSavedShape = shape;
      renderCanvas();
    });
    tile.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      handleCopySvg(shape.svg);
    });
    tile.querySelector('.rename-shape')?.addEventListener('click', async (e) => {
      e.stopPropagation();
      const next = window.prompt('Rename shape:', shape.name);
      if (!next || next.trim() === shape.name) return;
      try {
        await api.renameShape(shape.box_name, shape.name, next.trim());
        showToast('Shape renamed');
        await refreshBoxShapes();
      } catch (err) {
        showToast(`${err}`, true);
      }
    });
    tile.querySelector('.delete-shape')?.addEventListener('click', async (e) => {
      e.stopPropagation();
      if (!window.confirm(`Delete "${shape.name}"?`)) return;
      try {
        await api.deleteShape(shape.box_name, shape.name);
        showToast('Shape deleted');
        await refreshBoxes();
      } catch (err) {
        showToast(`${err}`, true);
      }
    });

    boxShapesGrid.appendChild(tile);
  });
}

function getActiveSvgForAction(): string | null {
  if (state.previewSavedShape) return state.previewSavedShape.svg;
  const batch = currentBatch();
  if (state.maximizedIndex !== null && batch[state.maximizedIndex]) {
    return batch[state.maximizedIndex].svg;
  }
  if (state.hoveredIndex !== null && batch[state.hoveredIndex]) {
    return batch[state.hoveredIndex].svg;
  }
  return batch[0]?.svg ?? null;
}

function getActiveDnaForMutate(): ShapeDna | null {
  if (state.previewSavedShape) {
    return extractDnaFromSvg(state.previewSavedShape.svg);
  }
  const batch = currentBatch();
  if (state.maximizedIndex !== null && batch[state.maximizedIndex]) {
    return batch[state.maximizedIndex].dna;
  }
  if (state.hoveredIndex !== null && batch[state.hoveredIndex]) {
    return batch[state.hoveredIndex].dna;
  }
  return batch[0]?.dna ?? null;
}

function openSaveModal(svg: string): void {
  pendingSaveSvg = svg;
  saveShapeBox.innerHTML = '';
  state.boxes.forEach((b) => {
    const opt = document.createElement('option');
    opt.value = b.name;
    opt.textContent = b.name;
    if (b.name === state.activeBox) opt.selected = true;
    saveShapeBox.appendChild(opt);
  });
  saveShapeName.value = `${state.mode}-${Date.now().toString().slice(-4)}`;
  saveModal.hidden = false;
  saveShapeName.focus();
  saveShapeName.select();
}

async function openPreferencesModal(): Promise<void> {
  try {
    const payload = await api.getPreferences();
    state.config = payload.config;
    prefHistoryLimit.value = String(payload.config.history_limit);
    prefBoxesDir.value = payload.config.boxes_dir ?? '';
    prefBoxesPathDisplay.textContent = payload.active_boxes_dir;
    prefPortableBadge.hidden = !payload.portable;
    prefTheme.value = payload.config.theme;
    prefsModal.hidden = false;
  } catch (err) {
    showToast(`Failed to load preferences: ${err}`, true);
  }
}

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

// --- Event Wiring ---

document.querySelectorAll<HTMLButtonElement>('.mode-group .seg-btn').forEach((btn) => {
  btn.addEventListener('click', () => {
    const mode = btn.dataset.mode as ShapeMode;
    setMode(mode);
  });
});

complexitySelect.addEventListener('change', () => {
  state.complexity = complexitySelect.value as Complexity;
});

mixModeSelect.addEventListener('change', () => {
  state.mixMode = mixModeSelect.value as MixMode;
});

colorTheorySelect.addEventListener('change', () => {
  state.colorTheory = colorTheorySelect.value as ColorTheory;
});

strokeInput.addEventListener('change', () => {
  const val = parseFloat(strokeInput.value);
  state.strokeWidth = Number.isFinite(val) ? Math.max(0, Math.min(20, val)) : 0;
  strokeInput.value = String(state.strokeWidth);
});

btnGenerate.addEventListener('click', generateNewBatch);
btnBack.addEventListener('click', () => stepHistory(-1));
btnForward.addEventListener('click', () => stepHistory(1));

btnToggleBoxes.addEventListener('click', () => {
  boxesDrawer.classList.toggle('collapsed');
});

btnPreferences.addEventListener('click', openPreferencesModal);

document.getElementById('btn-new-box')?.addEventListener('click', async () => {
  const name = window.prompt('New Box name:');
  if (!name) return;
  try {
    const created = await api.createBox(name);
    state.activeBox = created.name;
    await refreshBoxes();
    showToast(`Created Box "${created.name}"`);
  } catch (err) {
    showToast(`${err}`, true);
  }
});

document.getElementById('btn-rename-box')?.addEventListener('click', async () => {
  if (!state.activeBox) return;
  const next = window.prompt('Rename Box:', state.activeBox);
  if (!next || next.trim() === state.activeBox) return;
  try {
    state.activeBox = await api.renameBox(state.activeBox, next.trim());
    await refreshBoxes();
    showToast('Box renamed');
  } catch (err) {
    showToast(`${err}`, true);
  }
});

document.getElementById('btn-delete-box')?.addEventListener('click', async () => {
  if (!state.activeBox) return;
  if (!window.confirm(`Delete Box "${state.activeBox}" and all its shapes?`)) return;
  try {
    await api.deleteBox(state.activeBox);
    state.activeBox = null;
    await refreshBoxes();
    showToast('Box deleted');
  } catch (err) {
    showToast(`${err}`, true);
  }
});

searchInput.addEventListener('input', () => {
  state.searchQuery = searchInput.value;
  renderBoxList();
  refreshBoxShapes();
});

saveShapeForm.addEventListener('submit', async (e) => {
  e.preventDefault();
  if (!pendingSaveSvg) return;
  try {
    await api.saveShape(saveShapeBox.value, saveShapeName.value, pendingSaveSvg);
    saveModal.hidden = true;
    state.activeBox = saveShapeBox.value;
    await refreshBoxes();
    showToast(`Saved "${saveShapeName.value}"`);
  } catch (err) {
    showToast(`${err}`, true);
  }
});

btnSavePrefs.addEventListener('click', async () => {
  const limit = Math.max(1, Math.min(200, parseInt(prefHistoryLimit.value, 10) || 25));
  const nextConfig: AppConfig = {
    history_limit: limit,
    boxes_dir: prefBoxesDir.value.trim() || null,
    theme: prefTheme.value,
  };
  try {
    const payload = await api.savePreferences(nextConfig);
    state.config = payload.config;
    state.historyLimit = payload.config.history_limit;
    while (state.history.length > state.historyLimit) {
      state.history.shift();
      state.historyIndex = Math.max(0, state.historyIndex - 1);
    }
    updateHistoryButtons();
    applyTheme(payload.config.theme, payload.custom_theme_css);
    prefsModal.hidden = true;
    await refreshBoxes();
    showToast('Preferences saved');
  } catch (err) {
    showToast(`Failed to save preferences: ${err}`, true);
  }
});

document.querySelectorAll<HTMLElement>('.modal-close').forEach((btn) => {
  btn.addEventListener('click', () => {
    const id = btn.dataset.close;
    if (id) document.getElementById(id)!.hidden = true;
  });
});

document.querySelectorAll<HTMLButtonElement>('.prefs-tab').forEach((tab) => {
  tab.addEventListener('click', () => {
    const target = tab.dataset.tab;
    document.querySelectorAll('.prefs-tab').forEach((t) => t.classList.remove('active'));
    document.querySelectorAll('.prefs-panel').forEach((p) => p.classList.remove('active'));
    tab.classList.add('active');
    document.getElementById(`tab-${target}`)?.classList.add('active');
  });
});


// --- Guide & Size Popovers + Custom Sketch Modal (v0.3.0) ---
const btnGuidePopover = document.getElementById('btn-guide-popover') as HTMLButtonElement;
const guidePopover = document.getElementById('guide-popover') as HTMLElement;
const guideSummary = document.getElementById('guide-summary') as HTMLElement;
const guideActionSelect = document.getElementById('guide-action-select') as HTMLSelectElement;
const guideOutlineCheck = document.getElementById('guide-outline-check') as HTMLInputElement;
const btnOpenSketch = document.getElementById('btn-open-sketch') as HTMLButtonElement;

const btnSizePopover = document.getElementById('btn-size-popover') as HTMLButtonElement;
const sizePopover = document.getElementById('size-popover') as HTMLElement;
const sizeSummary = document.getElementById('size-summary') as HTMLElement;
const outputWidthInput = document.getElementById('output-width-input') as HTMLInputElement;
const outputHeightInput = document.getElementById('output-height-input') as HTMLInputElement;
const outputUnitSelect = document.getElementById('output-unit-select') as HTMLSelectElement;
const laserModeSelect = document.getElementById('laser-mode-select') as HTMLSelectElement;

const guideModal = document.getElementById('guide-modal') as HTMLElement;
const sketchSvg = document.getElementById('sketch-svg') as unknown as SVGSVGElement;
const sketchPreviewPath = document.getElementById('sketch-preview-path') as unknown as SVGPathElement;
const customSvgInput = document.getElementById('custom-svg-input') as HTMLTextAreaElement;
const btnClearSketch = document.getElementById('btn-clear-sketch') as HTMLButtonElement;
const btnApplyGuide = document.getElementById('btn-apply-guide') as HTMLButtonElement;

const GUIDE_LABELS: Record<GuideKind, string> = {
  none: 'None',
  circle: 'Circle',
  square: 'Square',
  rounded_square: 'Rounded',
  triangle: 'Triangle',
  hexagon: 'Hexagon',
  star: 'Star',
  custom: 'Custom',
};

function updateGuideUi(): void {
  guideSummary.textContent = GUIDE_LABELS[state.guide.kind] ?? 'None';
  document.querySelectorAll<HTMLButtonElement>('#guide-kind-chips .chip-btn').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.guide === state.guide.kind);
  });
}

function updateSizeUi(): void {
  const laserTag =
    state.laserMode === 'cut' ? ' · Cut' : state.laserMode === 'engrave' ? ' · Engrave' : '';
  sizeSummary.textContent = `${state.outputWidth}×${state.outputHeight} ${state.outputUnit}${laserTag}`;
}

function closeAllPopovers(): void {
  guidePopover.hidden = true;
  sizePopover.hidden = true;
}

btnGuidePopover.addEventListener('click', (e) => {
  e.stopPropagation();
  const next = guidePopover.hidden;
  closeAllPopovers();
  guidePopover.hidden = !next;
});

btnSizePopover.addEventListener('click', (e) => {
  e.stopPropagation();
  const next = sizePopover.hidden;
  closeAllPopovers();
  sizePopover.hidden = !next;
});

guidePopover.addEventListener('click', (e) => e.stopPropagation());
sizePopover.addEventListener('click', (e) => e.stopPropagation());
document.addEventListener('click', closeAllPopovers);

document.querySelectorAll<HTMLButtonElement>('#guide-kind-chips .chip-btn').forEach((btn) => {
  btn.addEventListener('click', () => {
    const kind = btn.dataset.guide as GuideKind;
    if (kind === 'custom' && !state.guide.custom_path) {
      closeAllPopovers();
      guideModal.hidden = false;
      return;
    }
    state.guide.kind = kind;
    updateGuideUi();
    generateNewBatch();
  });
});

guideActionSelect.addEventListener('change', () => {
  state.guide.action = guideActionSelect.value as GuideAction;
  if (state.guide.kind !== 'none') generateNewBatch();
});

guideOutlineCheck.addEventListener('change', () => {
  state.guide.include_outline = guideOutlineCheck.checked;
  if (state.guide.kind !== 'none') generateNewBatch();
});

btnOpenSketch.addEventListener('click', () => {
  closeAllPopovers();
  if (state.guide.custom_path) {
    customSvgInput.value = state.guide.custom_path;
    if (!state.guide.custom_path.includes('<')) {
      sketchPreviewPath.setAttribute('d', state.guide.custom_path);
    }
  }
  guideModal.hidden = false;
});

function syncDimensionsFromInputs(): void {
  const w = parseFloat(outputWidthInput.value);
  const h = parseFloat(outputHeightInput.value);
  state.outputWidth = Number.isFinite(w) && w > 0 ? Math.min(5000, w) : 400;
  state.outputHeight = Number.isFinite(h) && h > 0 ? Math.min(5000, h) : 400;
  state.outputUnit = outputUnitSelect.value as OutputUnit;
  state.laserMode = laserModeSelect.value as LaserMode;
  updateSizeUi();
}

[outputWidthInput, outputHeightInput, outputUnitSelect, laserModeSelect].forEach((el) => {
  el.addEventListener('change', () => {
    syncDimensionsFromInputs();
    generateNewBatch();
  });
});

document.querySelectorAll<HTMLButtonElement>('#size-preset-chips .chip-btn').forEach((btn) => {
  btn.addEventListener('click', () => {
    outputWidthInput.value = btn.dataset.w ?? '400';
    outputHeightInput.value = btn.dataset.h ?? '400';
    outputUnitSelect.value = btn.dataset.u ?? 'px';
    syncDimensionsFromInputs();
    generateNewBatch();
  });
});

// Interactive Sketch Pad (Freehand / Circle / Rect)
let sketchTool: 'freehand' | 'circle' | 'rect' = 'freehand';
let isDrawing = false;
let startPt: { x: number; y: number } | null = null;
let freehandPts: Array<{ x: number; y: number }> = [];

document.querySelectorAll<HTMLButtonElement>('[data-sketch-tool]').forEach((btn) => {
  btn.addEventListener('click', () => {
    sketchTool = btn.dataset.sketchTool as 'freehand' | 'circle' | 'rect';
    document.querySelectorAll<HTMLButtonElement>('[data-sketch-tool]').forEach((b) => {
      b.classList.toggle('active', b === btn);
    });
  });
});

function toSvgCoords(e: PointerEvent): { x: number; y: number } {
  const rect = sketchSvg.getBoundingClientRect();
  return {
    x: Math.round(((e.clientX - rect.left) / rect.width) * 400),
    y: Math.round(((e.clientY - rect.top) / rect.height) * 400),
  };
}

sketchSvg.addEventListener('pointerdown', (e) => {
  isDrawing = true;
  sketchSvg.setPointerCapture(e.pointerId);
  startPt = toSvgCoords(e);
  freehandPts = [startPt];
});

sketchSvg.addEventListener('pointermove', (e) => {
  if (!isDrawing || !startPt) return;
  const pt = toSvgCoords(e);
  let d = '';
  if (sketchTool === 'freehand') {
    const last = freehandPts[freehandPts.length - 1];
    if (Math.hypot(pt.x - last.x, pt.y - last.y) >= 4) {
      freehandPts.push(pt);
    }
    if (freehandPts.length >= 2) {
      d = `M ${freehandPts[0].x} ${freehandPts[0].y} ` +
        freehandPts.slice(1).map((p) => `L ${p.x} ${p.y}`).join(' ') + ' Z';
    }
  } else if (sketchTool === 'circle') {
    const r = Math.max(10, Math.round(Math.hypot(pt.x - startPt.x, pt.y - startPt.y)));
    d = `M ${startPt.x - r} ${startPt.y} A ${r} ${r} 0 1 0 ${startPt.x + r} ${startPt.y} A ${r} ${r} 0 1 0 ${startPt.x - r} ${startPt.y} Z`;
  } else {
    const x0 = Math.min(startPt.x, pt.x);
    const y0 = Math.min(startPt.y, pt.y);
    const w = Math.max(10, Math.abs(pt.x - startPt.x));
    const h = Math.max(10, Math.abs(pt.y - startPt.y));
    d = `M ${x0} ${y0} L ${x0 + w} ${y0} L ${x0 + w} ${y0 + h} L ${x0} ${y0 + h} Z`;
  }
  if (d) {
    sketchPreviewPath.setAttribute('d', d);
    customSvgInput.value = d;
  }
});

sketchSvg.addEventListener('pointerup', () => {
  isDrawing = false;
  startPt = null;
});

btnClearSketch.addEventListener('click', () => {
  sketchPreviewPath.setAttribute('d', '');
  customSvgInput.value = '';
});

btnApplyGuide.addEventListener('click', () => {
  const val = customSvgInput.value.trim();
  if (!val) {
    showToast('Draw a shape or paste an SVG path first', true);
    return;
  }
  state.guide.custom_path = val;
  state.guide.kind = 'custom';
  guideModal.hidden = true;
  updateGuideUi();
  generateNewBatch();
});

// Traditional Keyboard Shortcuts
window.addEventListener('keydown', (e) => {
  const activeTag = (document.activeElement as HTMLElement | null)?.tagName;
  const isTyping = activeTag === 'INPUT' || activeTag === 'TEXTAREA' || activeTag === 'SELECT';

  if (e.key === 'Escape') {
    closeAllPopovers();
    if (!guideModal.hidden) {
      guideModal.hidden = true;
      return;
    }
    if (!saveModal.hidden) {
      saveModal.hidden = true;
      return;
    }
    if (!prefsModal.hidden) {
      prefsModal.hidden = true;
      return;
    }
    if (state.maximizedIndex !== null || state.previewSavedShape !== null) {
      state.maximizedIndex = null;
      state.previewSavedShape = null;
      renderCanvas();
    }
    return;
  }

  if (e.ctrlKey && e.key.toLowerCase() === 'g') {
    e.preventDefault();
    generateNewBatch();
    return;
  }
  if (e.ctrlKey && e.key.toLowerCase() === 's') {
    e.preventDefault();
    const svg = getActiveSvgForAction();
    if (svg) openSaveModal(svg);
    return;
  }
  if (e.ctrlKey && e.key.toLowerCase() === 'b') {
    e.preventDefault();
    boxesDrawer.classList.toggle('collapsed');
    return;
  }
  if (e.ctrlKey && e.key.toLowerCase() === 'f') {
    e.preventDefault();
    boxesDrawer.classList.remove('collapsed');
    searchInput.focus();
    searchInput.select();
    return;
  }
  if (e.ctrlKey && e.key === ',') {
    e.preventDefault();
    openPreferencesModal();
    return;
  }
  if (e.ctrlKey && e.key.toLowerCase() === 'c' && !isTyping) {
    const svg = getActiveSvgForAction();
    if (svg) {
      e.preventDefault();
      handleCopySvg(svg);
    }
    return;
  }
  if (e.altKey && e.key === 'ArrowLeft') {
    e.preventDefault();
    stepHistory(-1);
    return;
  }
  if (e.altKey && e.key === 'ArrowRight') {
    e.preventDefault();
    stepHistory(1);
    return;
  }

  if (isTyping) return;

  if (e.code === 'Space') {
    e.preventDefault();
    generateNewBatch();
  } else if (e.key.toLowerCase() === 'm') {
    const dna = getActiveDnaForMutate();
    if (dna) mutateFromDna(dna);
  } else if (e.key === '1') {
    setMode('organic');
  } else if (e.key === '2') {
    setMode('geometric');
  } else if (e.key === '3') {
    setMode('abstract');
  }
});

// Boot
async function init(): Promise<void> {
  try {
    const payload = await api.getPreferences();
    state.config = payload.config;
    state.historyLimit = payload.config.history_limit;
    applyTheme(payload.config.theme, payload.custom_theme_css);
  } catch {
    // Running outside Tauri or first boot
  }
  await refreshBoxes();
  await generateNewBatch();
}

init();
