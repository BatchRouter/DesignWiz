//! Wiz Sunset. The default build provides static SVG strings and portable
//! identity lookups. Enable `raster` for direct, premultiplied RGBA rendering.
mod catalog;
pub use catalog::{ICONS, svg};
pub mod identity;

#[cfg(feature = "raster")]
pub fn render(id: &str, pixels: u32) -> Option<resvg::tiny_skia::Pixmap> {
    use resvg::{tiny_skia, usvg};
    if !(1..=1024).contains(&pixels) {
        return None;
    }
    let tree = usvg::Tree::from_str(svg(id)?, &usvg::Options::default()).ok()?;
    let scale = pixels as f32 / tree.size().width();
    let mut image = tiny_skia::Pixmap::new(pixels, pixels)?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut image.as_mut(),
    );
    Some(image)
}

#[cfg(all(test, feature = "raster"))]
mod tests {
    use super::*;
    #[test]
    fn small_art_is_distinct_visible_and_multicolored() {
        for size in [16, 20, 24, 28, 32, 48, 64] {
            let mut seen = std::collections::HashSet::new();
            for &id in ICONS {
                let image = render(id, size).unwrap_or_else(|| panic!("Invalid SVG {id}"));
                let solid: Vec<_> = image.pixels().iter().filter(|p| p.alpha() > 200).collect();
                assert!(
                    solid.len() > (size * size / 8) as usize,
                    "Sparse {id} at {size}"
                );
                assert!(solid.iter().any(|p| *p != solid[0]), "Flat {id}");
                assert!(seen.insert(image.take()), "Duplicate {id} at {size}");
            }
        }
        assert!(render("unknown", 24).is_none());
        assert!(render("app", 4096).is_none());
    }
}
