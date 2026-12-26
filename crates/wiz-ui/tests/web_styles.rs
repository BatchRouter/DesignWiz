//! The web styles have the same colours as the controls. The sizes come from
//! the same file, which `node tokens.mjs --check` looks after.

use egui::Color32;
use wiz_ui::Product;

fn assert_token(css: &str, name: &str, color: Color32) {
    let [red, green, blue, _] = color.to_array();
    let token = format!("--wiz-{name}: #{red:02x}{green:02x}{blue:02x};");
    assert!(css.contains(&token), "missing {token}");
}

#[test]
fn the_web_styles_have_the_same_colours() {
    let css = include_str!("../../../designwiz.css");
    for product in Product::ALL {
        let selector = format!(".wiz-chrome[data-wiz-product=\"{}\"] {{", product.key());
        let (_, block) = css
            .split_once(&selector)
            .unwrap_or_else(|| panic!("{} is not in the web styles", product.key()));
        let (block, _) = block.split_once('}').unwrap();
        let palette = product.palette();
        // Three of them are mixed by both sides on their own.
        for (name, color) in [
            ("chrome-bg", palette.bg),
            ("chrome-raised", palette.panel),
            ("chrome-line", palette.line),
            ("chrome-muted", palette.muted),
            ("chrome-accent", palette.accent),
            ("chrome-surface", palette.surface),
            ("chrome-hover", palette.hover),
            ("chrome-active", palette.active),
        ] {
            assert_token(block, name, color);
        }
        assert_token(css, "chrome-text", palette.text);
        assert_token(css, "chrome-ink", palette.ink);
        assert_token(css, "error", palette.danger);
        assert_token(css, "warning", palette.warning);
    }
}
