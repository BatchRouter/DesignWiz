# Wiz product marks

The marks use the product palettes in [`tokens.json`](../tokens.json). The additional colors in the generator cover the directory, DesignWiz and the Windows previews. Each icon uses a 64-unit canvas, a rounded tile and an original pictogram. Transparent corners preserve the tile against light and dark backgrounds.

Use the SVG as an image for a README, favicon or product page. Set an accessible label when a graphic stands alone. Use empty alternative text when the adjacent product name already identifies it.

From the DesignWiz checkout, edit the pictograms in [`generate.mjs`](generate.mjs) and run these commands to regenerate and check the SVGs.

```sh
node marks/generate.mjs
node marks/generate.mjs --check
```

For PNG, ICO, ICNS and RGBA exports, install Pillow in your Python environment and provide the path to a Chromium or Chrome executable.

```sh
python marks/export.py --browser /path/to/chromium --out /path/to/output
```

- `png/` contains 128 × 128 RGBA PNGs for all marks.
- `native/` contains PNG, multi-size ICO and ICNS files for SearchWiz, SpaceWiz and ZipWiz. Their PNG dimensions match the desktop packages.
- `native/` also contains raw 64 × 64 straight RGBA pixels for ApiWiz, DiskWiz, FileWiz, KeyWiz and ShellWiz. The bytes are in row-major order. The desktop builds copy them into the icon structure directly.

To export one icon, append its SVG path to the command. The exports depend on the browser and Pillow versions. Use the same versions when comparing binaries byte for byte.
