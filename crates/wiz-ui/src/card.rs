//! A box that holds what belongs together.

use egui::{CornerRadius, Frame, Label, Margin, Stroke, Ui, WidgetText};

use crate::control::PANEL_RADIUS;
use crate::{fonts, metrics};

/// A bordered box as wide as there is room, with a heading above its contents
/// when one is given. For settings, use [`crate::settings::settings_card`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// wiz_ui::card(ui, Some("Processor"), |ui| {
///     ui.label("8 cores, 16 threads");
/// });
/// # });
/// ```
pub fn card<R>(ui: &mut Ui, heading: Option<&str>, contents: impl FnOnce(&mut Ui) -> R) -> R {
    let palette = crate::palette(ui.ctx());
    Frame::new()
        .fill(palette.panel)
        .stroke(Stroke::new(1.0_f32, palette.line))
        .corner_radius(CornerRadius::same(PANEL_RADIUS))
        .inner_margin(Margin::same(metrics::CARD_PADDING as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(heading) = heading {
                let text = fonts::heading(ui.ctx(), heading)
                    .size(metrics::TITLE)
                    .color(palette.text);
                ui.add(Label::new(WidgetText::from(text)).wrap());
                ui.add_space(metrics::SPACE[0]);
            }
            contents(ui)
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{context, frame_at, narrow, node, rests};
    use egui::Shape;

    #[test]
    fn it_fills_the_width_and_wraps_long_words() {
        let context = context();
        let long = "Averylongheadingwithoutanybreakatallthatwillnotfit";
        let mut draw = |ui: &mut Ui| {
            narrow(ui, 200.0, |ui| {
                card(ui, Some(long), |ui| ui.label(long));
                ui.min_rect()
            })
        };
        let (rect, output) = frame_at(&context, None, vec![], &mut draw);
        assert!((rect.width() - 200.0).abs() < 2.5, "{rect:?}");
        for shape in &output.shapes {
            if let Shape::Text(text) = &shape.shape {
                assert!(text.visual_bounding_rect().right() <= rect.right());
            }
        }
        node(&output, long);
        assert!(rests(&context, |ui| {
            draw(ui);
        }));
    }
}
