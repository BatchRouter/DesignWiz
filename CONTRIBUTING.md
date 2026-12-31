# Contributing to DesignWiz

## Report a problem or suggest an idea

Check the [open issues](https://github.com/BatchRouter/DesignWiz/issues) and use the **Bug report** or **Feature request** form. Include your version or URL, the relevant platform, and the behavior you expected. Follow [SECURITY.md](SECURITY.md) to report security issues privately.

## Make a change

1. Fork the repository and create a topic branch from `dev`.
2. Run the relevant checks below. Keep the changes focused and explain how you tested them.
3. Open a pull request against `dev` and link the related issue. A maintainer will review it.

Maintainers promote verified changes from `dev` to `main` by pull request.

## Check your changes

Use Node.js 20 or newer. Run `npm test` and open [index.html](index.html) locally to exercise the affected controls. Check keyboard navigation and a narrow browser viewport.

```sh
node gallery.mjs
```

The hosted gallery builds `_site/404.html` from the shared error page, header and footer. Without this file GitHub Pages shows its generic error screen. The build checks that the page stays out of search results and links back to the gallery from any depth. The offline gallery does not include it.

To check the hosted behavior, serve `_site/` at `/DesignWiz/` with `404.html` as the missing-file response. Open `/DesignWiz/missing/example/` and confirm HTTP 404. Use Tab and Enter to skip to the message, then follow **Go to DesignWiz**. Return to the missing address and check that **Get icons** opens the gallery at `#marks`.

Include the affected component and theme in the pull request. Shared Rust controls are in [crates/wiz-ui](crates/wiz-ui): run `cargo test --workspace` and look at the affected page of the [gallery of the apps](examples/gallery/README.md). Change colors and sizes in [tokens.json](tokens.json) and run `node tokens.mjs`.

A change in [website](website/README.md) reaches every product website. Run its two checks and build one website with it.

Contributions are covered by the [project license](LICENSE). Please follow our [code of conduct](CODE_OF_CONDUCT.md).
