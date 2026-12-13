# Vect

**Vect** is an open-source, lightweight procedural vector shape generator built with **Rust + Tauri v2** and **Vanilla TypeScript + CSS**.

Generate clean, editable SVG shapes in three mathematical modes (**Organic**, **Geometric**, **Abstract**), preview 4 variations at a time on a 2×2 canvas, right-click to copy directly into **Adobe Illustrator**, **CorelDRAW**, or **Inkscape**, and organize favorites into local folder-based **Boxes**.

## Features
- **3 Mathematical Generators (Rust VGE):**
  - **Organic:** Radial Fourier harmonics + Catmull-Rom to Cubic Bézier smoothing and multi-lobe organic forms (closed paths).
  - **Geometric:** Gielis Superformula, concentric rosettes, and faceted radial symmetries with harmonic symmetrical coloring (closed multi-path).
  - **Abstract:** Flow-field Bézier ribbons, Truchet modular arcs, and brutalist clusters (open & closed paths).
- **2×2 Interactive Canvas:** Left-click to maximize/minimize, right-click to copy multi-format vector data (`image/svg+xml` + `CF_UNICODETEXT` + `CF_HDROP`).
- **Color Theory & Stroke Control:** Analogous, Complementary, Triadic, Monochromatic, Pastel, Vibrant, and Random palettes; manual numeric stroke input (`0–20px`).
- **Boxes (Local Folders):** Real `.svg` files inside folders, create/rename/delete Boxes, name/rename shapes, and instant name search.
- **Blender/Godot-Style Portable Mode:** Place a `data/` folder next to `Vect.exe` to keep config, themes, and Boxes self-contained.
- **Custom CSS Themes:** Built with CSS custom properties for effortless theming.

## Building on Windows 11

### Prerequisites
1. [Rust](https://rustup.rs/) (stable MSVC toolchain)
2. [Node.js](https://nodejs.org/) (v18+)
3. Microsoft Visual Studio Build Tools (C++ workload) — WebView2 is pre-installed on Windows 11.

### Run in Development
```bash
npm install
npm run tauri dev
```

### Build Portable ZIP (Like Blender / Godot)
```bash
npm install
npm run tauri build -- --no-bundle
```
Then create a folder with:
- `Vect.exe` (from `src-tauri/target/release/vect.exe`)
- `data/` (empty folder — enables Portable Mode automatically)
- `LICENSE`

Zip that folder into `vect-portable-win64.zip` and run `Vect.exe` from anywhere.

## License
MIT — see [LICENSE](LICENSE).
