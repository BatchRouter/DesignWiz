<p align="center"><img src="marks/designwiz.svg" width="96" height="96" alt=""></p>
<h1 align="center">DesignWiz</h1>

<p align="center">Wiz Sunset icons, shared palettes and accessible controls for the Wiz suite.</p>

## Install

**[Open the pattern gallery](https://batchrouter.github.io/DesignWiz/)** or add the web styles to a Node.js project.

```sh
npm install https://github.com/BatchRouter/DesignWiz/releases/download/v0.7.0/batchrouter-designwiz-0.7.0.tgz
```

Then import `@batchrouter/designwiz/designwiz.css` through your bundler. [Offline gallery ZIP](https://github.com/BatchRouter/DesignWiz/releases/download/v0.7.0/DesignWiz-gallery-0.7.0.zip) · [SHA-256 manifest](https://github.com/BatchRouter/DesignWiz/releases/download/v0.7.0/SHA256SUMS).

[Website](https://batchrouter.github.io/DesignWiz/) · [Downloads](https://github.com/BatchRouter/DesignWiz/releases) · [Docs](#use-the-stylesheet) · [Contribute](CONTRIBUTING.md)

## Quick start

Open `index.html` from a checkout or extracted gallery ZIP in a browser. The gallery runs directly from disk and loads its Inter font locally. Change the palette, try the form controls and use the Settings search. With focus inside Settings, Ctrl+F or Command+F focuses the search, arrow keys move through matches and Esc clears the filter.

The gallery's Settings picker and palette swatches update the same browser preview. **Use app palette** restores CoreWiz in that preview. On desktop, Wiz apps can follow the shared per-user ShellWiz palette and fall back to their own product palette. See the [CoreWiz design guide](https://github.com/BatchRouter/CoreWiz/blob/dev/AI/instructions/design.md) for the persistence and Rust APIs.

## Features

### Hosted gallery

Explore the [DesignWiz gallery](https://batchrouter.github.io/DesignWiz/) or visit the [Wiz directory](https://batchrouter.github.io/). The hosted page uses the shared optional analytics control from CoreWiz. A page view requires consent. The settings search, palette selections and form contents stay in the browser. See the [privacy notice](https://batchrouter.github.io/DocWiz/privacy/).

Run `node gallery.mjs ../CoreWiz` for the Pages build. Keep the CoreWiz revision aligned in both workflows and `tokens.json`. Only the generated site includes the consent control. The local example and distributed stylesheet work offline without analytics.

### Use the stylesheet

DesignWiz includes shared palettes, layout and typography tokens, accessible native controls, and a Settings example. Native Rust components live in [CoreWiz](https://github.com/BatchRouter/CoreWiz/tree/dev/crates/wiz-ui).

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

- **Palettes** expose `--wiz-chrome-*` tokens. The base colors match CoreWiz and the interaction fills use the same blends.
- **Controls** use `wiz-check`, `wiz-radio`, `wiz-switch`, `wiz-slider`, `wiz-field` and `wiz-button`. Label each input. A switch is a checkbox with `role="switch"`. A mixed checkbox uses the native `indeterminate` DOM property. A slider is a range input. Set `--wiz-slider-part` to the chosen part of its length, from 0 to 1, whenever its value changes.
- **Layout and type** use `--wiz-space-1` through `--wiz-space-9`, `--wiz-type-*` and `--wiz-control-height`.
- **Settings** use `wiz-settings`, `wiz-settings-layout`, `wiz-settings-sidebar`, `wiz-settings-nav`, `wiz-settings-page`, `wiz-settings-card` and `wiz-settings-row`. Use buttons with `aria-current="true"` for the active page and `aria-controls` referencing the corresponding panel. Supply the navigation and filter behavior in your app.
- **Fonts** use an Inter-first system stack. The gallery includes a local [Inter subset](https://github.com/BatchRouter/DesignWiz/blob/main/fonts/SOURCE.md).

### Wiz Sunset

[Browse the collection](https://batchrouter.github.io/DesignWiz/#wiz-sunset) or [download the Windows icon pack](https://github.com/BatchRouter/DesignWiz/releases/download/v0.7.0/Wiz-Sunset-0.7.0.zip). It includes SVG originals and Windows ICO files at ten sizes from 16 to 256 pixels. Extract the pack to a permanent folder before choosing icons for shortcuts.

Import an SVG from `@batchrouter/designwiz/icons/svg/notepad.svg` or use the [Rust crate and Windows identity map](icons/README.md). ShellWiz applies the artwork to recognized items within its own surfaces. Windows system resources stay unchanged.

#### Match installed applications

The Apps collection includes ChatGPT, Steam, Claude, Slack, Chrome, Discord, Docker, WinRAR and other desktop software. These independent designs retain familiar shapes and colors. Each logo identifies the corresponding application. Names and trademarks belong to their respective owners.

ShellWiz checks Windows app identities, executable names and known shortcut labels locally. Unrecognized apps keep their native artwork when available. Choose native icons in ShellWiz settings to switch back. The downloadable pack includes a separate SVG and multi-size ICO for each design.

### Build a product website

The styles, header, footer, font and analytics control of the Wiz product websites are in [website](website/README.md). The same page shows how to see a website from an app's checkout.

### Use the product marks

The 25 Wiz product icons are part of Wiz Sunset. Download their SVGs from the [product gallery](https://batchrouter.github.io/DesignWiz/#marks) or import them through your bundler.

```js
import spaceWizIcon from "@batchrouter/designwiz/icons/svg/spacewiz.svg";
```

The `@batchrouter/designwiz/marks/spacewiz.svg` import provides the same SVG. Give the image an accessible name when it stands alone. Use empty alternative text when the adjacent product name identifies it. See the [product icon export guide](https://github.com/BatchRouter/DesignWiz/tree/main/marks) for native formats.

## Research and benchmarks

[The comparison test](test.mjs) checks the web palette, control sizes and font against CoreWiz. Run it with both checkouts to catch differences between the gallery and installed apps. It measures design consistency, not rendering speed.

## Build from source

### Development

Use Node.js 20 or newer. The test suite runs without installing dependencies.

```sh
npm test
node test.mjs ../CoreWiz
```

The optional CoreWiz path checks the shared Rust palette, available control metrics and font against the web package. CI uses the CoreWiz revision recorded in [tokens.json](tokens.json). When updating shared tokens, update that revision and the pinned CoreWiz checkout in the CI workflow together.

Build and verify the release artifacts from the repository root with npm, Python 3 and Cargo.

```sh
python3 package-release.py --out dist
npm pack --ignore-scripts --pack-destination dist
python3 package-release.py --out dist --verify
python3 icons/pack.py
python3 icons/pack.py --verify
```

- `batchrouter-designwiz-0.7.0.tgz` contains the stylesheet, Wiz Sunset SVGs and catalogs, this guide and the license notices.
- `DesignWiz-gallery-0.7.0.zip` contains the gallery, styles, controls, Wiz Sunset catalog and local Inter font. Extract it and open `index.html`.
- `Wiz-Sunset-0.7.0.zip` contains SVG and ICO files for all Wiz Sunset designs, including the 25 product and suite marks.
- The local `SHA256SUMS` covers the gallery ZIP and npm package. The release workflow adds the icon pack and `DesignWiz-Setup.ewz` after verifying them. The EWZ opens the offline gallery.

## The Wiz family

[Explore the other Wiz tools](https://batchrouter.github.io/) or [read the guides](https://batchrouter.github.io/DocWiz/).

## License

DesignWiz is licensed under [Apache 2.0](LICENSE). The gallery's Inter subset is licensed under the [SIL Open Font License 1.1](https://github.com/BatchRouter/DesignWiz/blob/main/fonts/Inter-LICENSE.txt).

### Contributing

See the [contribution guide](https://github.com/BatchRouter/DesignWiz/blob/main/CONTRIBUTING.md) for the branch and checks. Use the [security policy](https://github.com/BatchRouter/DesignWiz/blob/main/SECURITY.md) for private vulnerability reports.
