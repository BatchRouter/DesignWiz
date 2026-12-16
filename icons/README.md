<p align="center"><img src="svg/designwiz.svg" width="96" height="96" alt=""></p>
<h1 align="center">Wiz Sunset</h1>

Flat, multicolor artwork for Wiz products, Windows apps, file types, folders, devices and tools. Use the shared outline icons for toolbar actions.

## Rust

```toml
[dependencies]
wiz-icons = { git = "https://github.com/BatchRouter/DesignWiz.git", tag = "v0.6.0", features = ["raster"] }
```

```rust
use wiz_icons::{identity, render, svg};
let id = identity::app("SpaceWiz.exe").unwrap();
assert_eq!(id, "spacewiz");
assert!(svg(id).is_some());
let premultiplied_rgba = render(id, 32).unwrap();
```

The default build contains static SVGs and lookups without a rasterizer. `identity::app` accepts a known executable, shell app ID or display label. Prefer the actual app ID and retain native artwork for unknown apps. `identity::folder` and `identity::file` choose a family by name or extension. `identity::stock` maps numeric Windows SHSTOCKICONID values to artwork, with related devices and media sharing designs. These mappings are for use by applications. They do not patch Windows, install a shell extension or change associations.

## Artwork

Use a 32-unit view box, an approximately 28-unit silhouette, large flat shapes, rounded ends, directional depth and details that remain distinct at 20 pixels. Use the shared [palette and drawing helpers](draw.mjs). Test at real size over both light and dark backgrounds. Keep a stable slug for each drawing.

Edit the appropriate family module, then regenerate the SVGs, JavaScript and JSON catalogs and Rust lookup table from the DesignWiz root.

```sh
node icons/generate.mjs
npm test
cargo test --manifest-path icons/Cargo.toml --locked --release --features raster
python icons/pack.py
python icons/pack.py --verify
```

The packer builds the Rust exporter and checks each PNG frame inside every ICO. It writes the resulting ZIP under `dist/`. The licensing terms are in the repository [LICENSE](../LICENSE) and [NOTICE](../NOTICE).
