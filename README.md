<h1><img src="marks/designwiz.svg" width="42" height="42" alt=""> DesignWiz</h1>

Try the patterns that make Wiz feel like one suite, then use the same styles in your own project.

## Install

**[Open the pattern gallery](https://batchrouter.github.io/DesignWiz/)** or add the web styles to a Node.js project.

```sh
npm install https://github.com/BatchRouter/DesignWiz/releases/download/v0.3.1/batchrouter-designwiz-0.3.1.tgz
```

Then import `@batchrouter/designwiz/designwiz.css` through your bundler. [Offline gallery ZIP](https://github.com/BatchRouter/DesignWiz/releases/download/v0.3.1/DesignWiz-gallery-0.3.1.zip) · [SHA-256 manifest](https://github.com/BatchRouter/DesignWiz/releases/download/v0.3.1/SHA256SUMS).

[Website](https://batchrouter.github.io/DesignWiz/) · [Downloads](https://github.com/BatchRouter/DesignWiz/releases) · [Docs](#use-the-stylesheet) · [Contribute](CONTRIBUTING.md)

## Quick start

Open `index.html` from a checkout or extracted gallery ZIP in a browser. The gallery runs directly from disk and loads its Inter font locally. Change the palette, try the form controls and use the Settings search. With focus inside Settings, Ctrl+F or Command+F focuses the search, arrow keys move through matches and Esc clears the filter.

In the [Desktop title bar preview](index.html#titlebar), try the ZipWiz menus, click Settings to focus the gallery’s search, or double-click the blank space to switch between maximize and restore. Window actions are simulated locally in the gallery.

The gallery's Settings picker and palette swatches update the same browser preview. **Use app palette** restores CoreWiz in that preview. On desktop, Wiz apps can follow the shared per-user ShellWiz palette and fall back to their own product palette. See the [CoreWiz design guide](https://github.com/BatchRouter/CoreWiz/blob/dev/AI/instructions/design.md) for the persistence and Rust APIs.

## Hosted gallery

Explore the [DesignWiz gallery](https://batchrouter.github.io/DesignWiz/) or visit the [Wiz directory](https://batchrouter.github.io/). The hosted page uses the shared optional analytics control from CoreWiz. A page view requires consent. The settings search, palette selections and form contents stay in the browser. See the [privacy notice](https://batchrouter.github.io/DocWiz/privacy/).

Run `node gallery.mjs ../CoreWiz` for the Pages build. Keep the CoreWiz revision aligned in both workflows and `tokens.json`. Only the generated site includes the consent control. The local example and distributed stylesheet work offline without analytics.

## Use the stylesheet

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
- **Controls** use `wiz-check`, `wiz-radio`, `wiz-switch`, `wiz-field` and `wiz-button`. Label each input. A switch is a checkbox with `role="switch"`. A mixed checkbox uses the native `indeterminate` DOM property.
- **Layout and type** use `--wiz-space-1` through `--wiz-space-9`, `--wiz-type-*` and `--wiz-control-height`.
- **Desktop title bar** uses `wiz-titlebar` for the 36-point row, with the product identity, app menus, blank drag area, Settings and window controls in that order. Use labelled buttons with visible keyboard focus. In native apps, construct CoreWiz’s `WizTitleBar` with the product and frame mode, pass your app menus to `show`, and handle the returned Settings action in the app.
- **Settings** use `wiz-settings`, `wiz-settings-layout`, `wiz-settings-sidebar`, `wiz-settings-nav`, `wiz-settings-page`, `wiz-settings-card` and `wiz-settings-row`. Use buttons with `aria-current="true"` for the active page and `aria-controls` referencing the corresponding panel. Supply the navigation and filter behavior in your app.
- **Fonts** use an Inter-first system stack. The gallery includes a local [Inter subset](https://github.com/BatchRouter/DesignWiz/blob/main/fonts/SOURCE.md).

## Use the product marks

DesignWiz 0.3.1 ships 19 SVG marks. Browse them in the [gallery](https://batchrouter.github.io/DesignWiz/#marks), download a mark, or import it through your bundler.

```js
import spaceWizIcon from "@batchrouter/designwiz/marks/spacewiz.svg";
```

Give the image an accessible name when it stands alone. Use empty alternative text when the adjacent product name identifies it. The [mark sources and export guide](https://github.com/BatchRouter/DesignWiz/tree/main/marks) cover native icon formats.

## Development

Use Node.js 20 or newer. The test suite runs without installing dependencies.

```sh
npm test
node test.mjs ../CoreWiz
```

The optional CoreWiz path checks the shared Rust palette, available control metrics and font against the web package. CI uses the CoreWiz revision recorded in [tokens.json](tokens.json). When updating shared tokens, update that revision and the pinned CoreWiz checkout in the CI workflow together.

From the repository root, build and verify both release artifacts with npm and Python 3.

```sh
python3 package-release.py --out dist
npm pack --ignore-scripts --pack-destination dist
python3 package-release.py --out dist --verify
```

- `batchrouter-designwiz-0.3.1.tgz` contains the stylesheet, all 19 marks, this guide and the license notices.
- `DesignWiz-gallery-0.3.1.zip` contains the gallery, styles, controls, 19 marks and local Inter font. Extract it and open `index.html`. The offline gallery has no analytics.
- `SHA256SUMS` records the verified artifact digests.

## License

DesignWiz is licensed under [Apache 2.0](LICENSE). The gallery's Inter subset is licensed under the [SIL Open Font License 1.1](https://github.com/BatchRouter/DesignWiz/blob/main/fonts/Inter-LICENSE.txt).

## Contributing

See the [contribution guide](https://github.com/BatchRouter/DesignWiz/blob/main/CONTRIBUTING.md) for the branch and checks. Use the [security policy](https://github.com/BatchRouter/DesignWiz/blob/main/SECURITY.md) for private vulnerability reports.
