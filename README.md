<p align="center"><img src="marks/designwiz.svg" width="96" height="96" alt=""></p>
<h1 align="center">DesignWiz</h1>

<p align="center">Wiz Sunset icons, shared palettes and accessible controls for the Wiz suite.</p>

## Install

**[Open the pattern gallery](https://batchrouter.github.io/DesignWiz/)** or add the web styles to a Node.js project.

```sh
npm install https://github.com/BatchRouter/DesignWiz/releases/download/v0.9.1/batchrouter-designwiz-0.9.1.tgz
```

Then import `@batchrouter/designwiz/designwiz.css` through your bundler. [Offline gallery ZIP](https://github.com/BatchRouter/DesignWiz/releases/download/v0.9.1/DesignWiz-gallery-0.9.1.zip) · [SHA-256 manifest](https://github.com/BatchRouter/DesignWiz/releases/download/v0.9.1/SHA256SUMS).

[Website](https://batchrouter.github.io/DesignWiz/) · [Downloads](https://github.com/BatchRouter/DesignWiz/releases) · [Docs](#use-the-stylesheet) · [Contribute](CONTRIBUTING.md)

## Quick start

Open `index.html` from a checkout or extracted gallery ZIP in a browser. The gallery runs directly from disk and loads its Inter font locally. Change the palette, try the form controls and use the Settings search. With focus inside Settings, Ctrl+F or Command+F focuses the search, arrow keys move through matches and Esc clears the filter.

The gallery's Settings picker and palette swatches update the same browser preview. **Use app palette** restores CoreWiz in that preview. On desktop, Wiz apps can follow the shared per-user ShellWiz palette and fall back to their own product palette. See the [CoreWiz design guide](https://github.com/BatchRouter/CoreWiz/blob/dev/AI/instructions/design.md) for the persistence and Rust APIs.

## Features

In DesignWiz 0.9.1, the Docs link in the shared website header opens the product manual for ContextWiz, NoteWiz and TermWiz. Rebuild the product site with the updated [website files](website/README.md) to use the new links. Settings panels and groups have borders by default. Apps using the new controls can follow the shared border preference from ShellWiz.

### Hosted gallery

Explore the [DesignWiz gallery](https://batchrouter.github.io/DesignWiz/) or visit the [Wiz directory](https://batchrouter.github.io/). The hosted page uses the shared header, footer and optional analytics control from [website/](website/README.md). A page view requires consent. The settings search, palette selections and form contents stay in the browser. See the [privacy notice](https://batchrouter.github.io/DocWiz/privacy/).

Run `node gallery.mjs` for the Pages build. Only the generated site includes the consent control. The local example and distributed stylesheet work offline without analytics.

### Use the stylesheet

DesignWiz includes shared palettes, layout and typography tokens, accessible native controls, and a Settings example. The controls for desktop apps are [Rust code in the same repository](#build-a-desktop-app).

Serve [designwiz.css](designwiz.css) directly or import `@batchrouter/designwiz/designwiz.css` through your bundler. Apply the theme class to an application container and choose a product key such as `spacewiz`. Omitting the key uses CoreWiz.

```html
<section class="wiz-chrome" data-wiz-product="spacewiz">
  <div class="wiz-panel">
    <label class="wiz-choice">
      <input type="checkbox" class="wiz-check" checked>
      Show folder sizes
    </label>
    <button class="wiz-button wiz-button--primary">Apply</button>
  </div>
</section>
```

- **Palettes** expose `--wiz-chrome-*` tokens. The desktop apps have the same colors.
- **Controls** use `wiz-check`, `wiz-radio`, `wiz-switch`, `wiz-slider`, `wiz-field` and `wiz-button`. Label each input. A switch is a checkbox with `role="switch"`. A mixed checkbox uses the native `indeterminate` DOM property. A slider is a range input. Set `--wiz-slider-part` to the chosen part of its length, from 0 to 1, whenever its value changes.
- **Layout and type** use `--wiz-space-1` through `--wiz-space-9`, `--wiz-type-*` and `--wiz-control-height`. Corners are `--wiz-radius` for controls and `--wiz-radius-panel` for what holds them. `--wiz-shadow-popup` and `--wiz-shadow-window` are the shadows of the apps. A window has `--wiz-radius-window` or `--wiz-radius-window-small`, a line of `--wiz-line` or `--wiz-line-thick`, and `--wiz-shadow-frame`.
- **Settings** use `wiz-settings`, `wiz-settings-layout`, `wiz-settings-sidebar`, `wiz-settings-nav`, `wiz-settings-page`, `wiz-settings-card` and `wiz-settings-row`. Use buttons with `aria-current="true"` for the active page and `aria-controls` referencing the corresponding panel. Supply the navigation and filter behavior in your app.
- **Fonts** use an Inter-first system stack. The gallery includes a local [Inter subset](https://github.com/BatchRouter/DesignWiz/blob/main/fonts/SOURCE.md).

### Build a desktop app

`wiz-ui` in [crates/wiz-ui](crates/wiz-ui) has the window header, colors, icons, buttons, fields, search fields, menus, dialogs, notices, cards, tabs, lists, sortable table headers, progress bars, settings pages and windows, and movements of the Wiz apps, for [egui](https://github.com/emilk/egui). It works on Windows, Linux and macOS.

```toml
[dependencies]
wiz-ui = { git = "https://github.com/BatchRouter/DesignWiz.git", rev = "..." }
```

Use the full commit you have looked at as `rev`. Call `wiz_ui::configure_product` once when the app starts. On Linux, take the [changed winit](third-party/README.md) too.

#### Corners and the line of a window

A person chooses once for all Wiz apps how round the corners of windows are (square, a little, round) and how thick the line around them is (thin, thick). There always is a line. `wiz_ui::Frame` in the shared `Look` holds the choice, and open windows follow it at once.

An app gets this with the feature `window` of `wiz-ui`:

1. Build the window with `wiz_ui::frameless` and open it with `wiz_ui::start::run`.
2. Call `Header::window` on its header.
3. Pass the builder of any later window through `wiz_ui::start::fit` after its size is set.

| System | Corners | Shadow |
| --- | --- | --- |
| Windows 11 | Cut by Windows, at 4 or 8 points | From Windows. It draws a smaller one or none when the corners are a little round or square |
| Windows 10 | Square | None |
| Linux with X11 | Cut by `wiz-ui` | Drawn by `wiz-ui` when the window manager knows `_GTK_FRAME_EXTENTS`, as those of Linux Mint, GNOME and KDE do |
| Linux with Wayland | Cut by `wiz-ui` | Only what the desktop draws |
| macOS | Cut by `wiz-ui`, not looked at on a Mac yet | From macOS |

A window that fills the screen has square corners and no line.

The [gallery of the apps](examples/gallery/README.md) shows every control in every state, in each palette and look:

```sh
cd examples/gallery
cargo run --release
```

### Change a color or a size

Colors, spacing, corners, lines, shadows and text sizes are in [tokens.json](tokens.json). `node tokens.mjs` writes them into the stylesheet and the Rust controls. `npm test` fails when one of them was changed by hand.

### Wiz Sunset

[Browse the collection](https://batchrouter.github.io/DesignWiz/#wiz-sunset) or [download the Windows icon pack](https://github.com/BatchRouter/DesignWiz/releases/download/v0.9.1/Wiz-Sunset-0.9.1.zip). It includes SVG originals and Windows ICO files at ten sizes from 16 to 256 pixels. Extract the pack to a permanent folder before choosing icons for shortcuts.

Import an SVG from `@batchrouter/designwiz/icons/svg/notepad.svg` or use the [Rust crate and Windows identity map](icons/README.md). ShellWiz applies the artwork to recognized items within its own surfaces. Windows system resources stay unchanged.

#### Match installed applications

The Apps collection includes ChatGPT, Steam, Claude, Slack, Chrome, Discord, Docker, WinRAR and other desktop software. These independent designs retain familiar shapes and colors. Each logo identifies the corresponding application. Names and trademarks belong to their respective owners.

ShellWiz checks Windows app identities, executable names and known shortcut labels locally. Unrecognized apps keep their native artwork when available. Choose native icons in ShellWiz settings to switch back. The downloadable pack includes a separate SVG and multi-size ICO for each design.

### Build a product website

The styles, header, footer, font and analytics control of the Wiz product websites are in [website](website/README.md). The same page shows how to see a website from an app's checkout.

### Use the product marks

The 28 Wiz product icons are part of Wiz Sunset. Download their SVGs from the [product gallery](https://batchrouter.github.io/DesignWiz/#marks) or import them through your bundler.

```js
import spaceWizIcon from "@batchrouter/designwiz/icons/svg/spacewiz.svg";
```

The `@batchrouter/designwiz/marks/spacewiz.svg` import provides the same SVG. Give the image an accessible name when it stands alone. Use empty alternative text when the adjacent product name identifies it. See the [product icon export guide](https://github.com/BatchRouter/DesignWiz/tree/main/marks) for native formats.

## Research and benchmarks

A Rust test compares the colors of the web styles with those the apps draw, for all products. Another one measures that text stays readable in the dark, light and high contrast looks. They check the design and not the speed.

## Build from source

### Development

Use Node.js 20 or newer, and Rust 1.92 or newer for the controls. The Node tests run without installing dependencies.

```sh
npm test
cargo test --workspace --all-features
```

Build and verify the release artifacts from the repository root with npm, Python 3 and Cargo.

```sh
python3 package-release.py --out dist
npm pack --ignore-scripts --pack-destination dist
python3 package-release.py --out dist --verify
python3 icons/pack.py
python3 icons/pack.py --verify
```

- `batchrouter-designwiz-0.9.1.tgz` contains the stylesheet, Wiz Sunset SVGs and catalogs, this guide and the license notices.
- `DesignWiz-gallery-0.9.1.zip` contains the gallery, styles, controls, Wiz Sunset catalog and local Inter font. Extract it and open `index.html`.
- `Wiz-Sunset-0.9.1.zip` contains SVG and ICO files for all Wiz Sunset designs, including the 28 product and suite marks.
- The local `SHA256SUMS` covers the gallery ZIP and npm package. The release workflow adds the icon pack and `DesignWiz-Setup.ewz` after verifying them. The EWZ opens the offline gallery.

## The Wiz family

[Explore the other Wiz tools](https://batchrouter.github.io/) or [read the guides](https://batchrouter.github.io/DocWiz/).

## License

DesignWiz is licensed under [Apache 2.0](LICENSE). The gallery's Inter subset is licensed under the [SIL Open Font License 1.1](https://github.com/BatchRouter/DesignWiz/blob/main/fonts/Inter-LICENSE.txt).

### Contributing

See the [contribution guide](https://github.com/BatchRouter/DesignWiz/blob/main/CONTRIBUTING.md) for the branch and checks. Use the [security policy](https://github.com/BatchRouter/DesignWiz/blob/main/SECURITY.md) for private vulnerability reports.
