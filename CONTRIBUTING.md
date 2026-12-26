# Contributing to DesignWiz

## Report a problem or suggest an idea

Check the [open issues](https://github.com/BatchRouter/DesignWiz/issues) and use the **Bug report** or **Feature request** form. Include your version or URL, the relevant platform, and the behavior you expected. Follow [SECURITY.md](SECURITY.md) to report security issues privately.

## Make a change

1. Fork the repository and create a topic branch from `dev`.
2. Run the relevant checks below. Keep the changes focused and explain how you tested them.
3. Open a pull request against `dev` and link the related issue. A maintainer will review it.

Maintainers promote verified changes from `dev` to `main` by pull request.

## Check your changes

Use Node.js 20 or newer. Run `npm test` and open [index.html](index.html) locally to exercise the affected controls. Check keyboard navigation and a narrow browser viewport. The hosted build needs a CoreWiz checkout at the revision in [tokens.json](tokens.json).

```sh
node gallery.mjs ../CoreWiz
```

Include the affected component and theme in the pull request. Shared Rust controls are in [crates/wiz-ui](crates/wiz-ui): run `cargo test --workspace` and look at the affected page of the [gallery of the apps](examples/gallery/README.md). Change colors and sizes in [tokens.json](tokens.json) and run `node tokens.mjs`.

A change in [website](website/README.md) reaches every product website. Run its two checks and build one website with it.

Contributions are covered by the [project license](LICENSE). Please follow our [code of conduct](CODE_OF_CONDUCT.md).
