# Gallery of the apps

One window with every control of `wiz-ui` in every state, and every kind of movement, in each palette. Use it while changing `wiz-ui`.

```sh
cd examples/gallery
cargo run --release
```

The switches in the header and the palette only count for this window.

`cargo run --release -- tile` opens one page. The names are the ones in the list on the left.

`narrow` after the page makes the window 420 points wide, `large` makes everything half as large again, and an app's name in small letters, such as `watchwiz`, starts with its palette. Pictures are taken with animations off unless `moving` is given.

`cargo run --release -- --pictures <folder>` saves one PNG of each page into the folder and leaves. Picture tests use this; run it on a private screen. `light`, `contrast` or both after the folder choose the look. `square`, `small` or `round` and `thin` or `thick` after a page or a folder choose the edges of the window.

The fixed states (under the pointer, pressed, focused) are drawn by `src/states.rs`, which gives each sample its own `egui::Context` with made-up input.
