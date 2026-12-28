<p align="center"><img src="designwiz.svg" width="96" height="96" alt=""></p>
<h1 align="center">Wiz product marks</h1>

The 28 marks are the [Wiz Sunset](../icons/README.md) product icons. They use a 32-unit canvas, flat multicolor shapes, directional depth and a transparent background. Each SVG in `marks/` is identical to its counterpart in [`icons/svg/`](../icons/svg).

Use the SVG as an image for a README, favicon or product page. Set an accessible label when a graphic stands alone. Use empty alternative text when the adjacent product name already identifies it.

Edit the product artwork in [`icons/products.mjs`](../icons/products.mjs). Run the Wiz Sunset generator from the DesignWiz checkout to update the SVGs and catalogs.

```sh
node icons/generate.mjs
npm test
```

The Wiz Sunset Windows pack includes ten ICO sizes from 16 to 256 pixels for each icon. For PNG, ICO, ICNS and raw RGBA files with the sizes used by current desktop packages, install Pillow and provide the path to a Chromium or Chrome executable.

```sh
python marks/export.py --browser /path/to/chromium --out /path/to/output
```

- `png/` contains 128 × 128 RGBA PNGs for all marks.
- `ico/` contains a Windows ICO for each mark with 16, 24, 32, 48, 64, 128 and 256 pixel frames.
- `native/` contains PNG, multi-size ICO and ICNS files for ContextWiz, NoteWiz, SearchWiz, SpaceWiz, TermWiz and ZipWiz. Their PNG dimensions match the desktop packages.
- `native/` also contains raw 64 × 64 straight RGBA pixels for ApiWiz, DiskWiz, ExeWiz, FileWiz, KeyWiz and ShellWiz. The bytes are in row-major order. The desktop builds copy them into the icon structure directly.

To export one icon, append its SVG path to the command. The exports depend on the browser and Pillow versions. Use the same versions when comparing binaries byte for byte.
