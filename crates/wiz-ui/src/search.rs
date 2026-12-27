//! A field to search in.

use egui::{
    Color32, CornerRadius, EventFilter, Frame, Id, Key, Layout, Margin, Modifiers, Rect, Response,
    Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2, Widget, pos2, vec2,
};

use crate::button::Button;
use crate::control::{self, ICON_PADDING, RADIUS};
use crate::icons::{self, Icon};
use crate::{CONTROL_HEIGHT, metrics};

/// The narrowest the field gets.
const LEAST: f32 = 96.0;

/// A search icon, the words that are searched for and, while there are any, a
/// button that clears them. Escape clears them too, and leaves the field when
/// there is nothing left to clear. The icon is left out where it would cut the
/// hint.
///
/// The response is the text field's: `changed` is true when the words changed,
/// by typing or clearing. `hint` shows while the field is empty and names it
/// for screen readers.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let mut query = String::new();
/// let search = wiz_ui::SearchField::new(&mut query, "Search apps or publishers");
/// if ui.add(search.shortcut()).changed() {
///     // search
/// }
/// # });
/// ```
#[must_use = "Add it with `ui.add`"]
pub struct SearchField<'a> {
    text: &'a mut String,
    hint: &'a str,
    id: Option<Id>,
    width: Option<f32>,
    shortcut: bool,
}

impl<'a> SearchField<'a> {
    pub fn new(text: &'a mut String, hint: &'a str) -> Self {
        Self {
            text,
            hint,
            id: None,
            width: None,
            shortcut: false,
        }
    }

    /// The id of the text field, for an app that gives it the focus itself.
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    /// As wide as there is room without this.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Ctrl+F, or Cmd+F on a Mac, puts the keyboard in this field.
    pub fn shortcut(mut self) -> Self {
        self.shortcut = true;
        self
    }
}

impl Widget for SearchField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let palette = crate::palette(ui.ctx());
        let id = self
            .id
            .unwrap_or_else(|| ui.make_persistent_id(("wiz_search", self.hint)));
        let room = ui.available_width();
        let width = self.width.unwrap_or(room).min(room).max(LEAST);
        let (rect, _) = ui.allocate_exact_size(vec2(width, CONTROL_HEIGHT), Sense::hover());

        let enabled = ui.is_enabled();
        // Not when something lies over it, such as a dialog.
        if self.shortcut
            && enabled
            && ui.memory(|memory| memory.allows_interaction(ui.layer_id()))
            && ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::F))
        {
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        let mut changed = false;
        if ui.memory(|memory| memory.has_focus(id))
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))
        {
            if self.text.is_empty() {
                ui.memory_mut(|memory| memory.surrender_focus(id));
            } else {
                self.text.clear();
                changed = true;
            }
        }
        let clear = !self.text.is_empty();

        // A click beside the words is a click in the field.
        let around = ui.interact(rect, id.with("box"), Sense::CLICK);
        if around.clicked() {
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        let corner = CornerRadius::same(RADIUS);
        ui.painter().rect_filled(rect, corner, palette.bg);
        // In a very narrow place the icon makes room, so that the hint, which
        // says what the field is for, is not cut.
        let font = egui::TextStyle::Body.resolve(ui.style());
        let hint = ui
            .painter()
            .layout_no_wrap(self.hint.to_owned(), font, Color32::PLACEHOLDER);
        let mut start = ICON_PADDING + icons::SIZE + metrics::GAP;
        if hint.size().x > width - start - ICON_PADDING {
            start = ICON_PADDING;
        } else {
            let color = if enabled {
                palette.muted
            } else {
                control::faded(&palette)
            };
            let icon = Rect::from_center_size(
                pos2(
                    rect.left() + ICON_PADDING + icons::SIZE * 0.5,
                    rect.center().y,
                ),
                Vec2::splat(icons::SIZE),
            );
            icons::paint(ui.painter(), icon, Icon::Search, color, color);
        }

        let end = if clear { CONTROL_HEIGHT } else { ICON_PADDING };
        let area = Rect::from_min_max(
            pos2(rect.left() + start, rect.top()),
            pos2(rect.right() - end, rect.bottom()),
        );
        // Without a frame the field is as high as its line, so the layout
        // puts it in the middle.
        let layout = Layout::left_to_right(egui::Align::Center);
        let mut inside = ui.new_child(UiBuilder::new().max_rect(area).layout(layout));
        let edit = TextEdit::singleline(self.text)
            .id(id)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .hint_text(self.hint)
            .desired_width(area.width());
        let mut response = inside.add(edit);
        if response.has_focus() {
            // Escape is this field's, until it has left it.
            ui.memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    id,
                    EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: true,
                        ..EventFilter::default()
                    },
                );
            });
        }
        ui.ctx()
            .accesskit_node_builder(id, |node| node.set_label(self.hint));

        if clear {
            let area =
                Rect::from_min_max(pos2(rect.right() - CONTROL_HEIGHT, rect.top()), rect.max);
            let layout = Layout::left_to_right(egui::Align::Center);
            let mut end = ui.new_child(UiBuilder::new().max_rect(area).layout(layout));
            if end.add(Button::icon(Icon::Close, "Clear search")).clicked() {
                self.text.clear();
                changed = true;
                ui.memory_mut(|memory| memory.request_focus(id));
                ui.ctx().request_repaint();
            }
        }

        // Over the button, so that its hover does not cover the edge.
        let (line, color): (f32, Color32) = if response.has_focus() {
            (1.5, palette.accent)
        } else {
            (1.0, palette.line)
        };
        let stroke = Stroke::new(line, color);
        ui.painter()
            .rect_stroke(rect, corner, stroke, StrokeKind::Inside);
        if changed {
            response.mark_changed();
        }
        response.rect = rect;
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{click, context, frame, frame_at, key, narrow, node, rests};
    use egui::{Context, Event};

    const HINT: &str = "Search apps or publishers";

    fn draw(ui: &mut Ui, text: &mut String) -> Response {
        ui.add(SearchField::new(text, HINT).shortcut())
    }

    fn send(context: &Context, text: &mut String, events: Vec<Event>) -> Response {
        let response = frame(context, events, |ui| draw(ui, text));
        frame(context, vec![], |ui| draw(ui, text));
        response
    }

    fn command_f() -> Vec<Event> {
        vec![Event::Key {
            key: Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }]
    }

    fn focused(context: &Context, text: &mut String) -> bool {
        frame(context, vec![], |ui| draw(ui, text)).has_focus()
    }

    #[test]
    fn the_shortcut_focuses_it_only_when_asked_for() {
        let context = context();
        let mut text = String::new();
        frame(&context, vec![], |ui| {
            ui.add(SearchField::new(&mut text, HINT))
        });
        frame(&context, command_f(), |ui| {
            ui.add(SearchField::new(&mut text, HINT))
        });
        assert!(context.memory(|memory| memory.focused()).is_none());
        send(&context, &mut text, command_f());
        assert!(focused(&context, &mut text));
    }

    #[test]
    fn escape_clears_and_then_leaves() {
        let context = context();
        let mut text = String::new();
        send(&context, &mut text, command_f());
        assert!(send(&context, &mut text, vec![Event::Text("zip".into())]).changed());
        assert_eq!(text, "zip");
        let response = send(&context, &mut text, key(Key::Escape));
        assert!(
            response.changed() && response.has_focus(),
            "cleared, still here"
        );
        assert_eq!(text, "");
        send(&context, &mut text, key(Key::Escape));
        assert!(!focused(&context, &mut text));
    }

    #[test]
    fn the_clear_button_is_there_only_with_words_and_keeps_the_keyboard() {
        let context = context();
        let mut text = String::new();
        let output = frame_at(&context, None, vec![], |ui| draw(ui, &mut text)).1;
        let nodes = output
            .platform_output
            .accesskit_update
            .expect("nodes")
            .nodes;
        assert!(
            !nodes
                .iter()
                .any(|(_, node)| node.label() == Some("Clear search"))
        );

        text = "zip".into();
        let (response, output) = frame_at(&context, None, vec![], |ui| draw(ui, &mut text));
        let field = node(&output, HINT);
        assert_eq!(field.value(), Some("zip"));
        let button = node(&output, "Clear search").bounds().expect("a place");
        let scale = f64::from(context.pixels_per_point());
        let at = pos2(
            ((button.x0 + button.x1) * 0.5 / scale) as f32,
            ((button.y0 + button.y1) * 0.5 / scale) as f32,
        );
        assert!(response.rect.contains(at), "{at:?} in {:?}", response.rect);
        assert!(click(&context, at, |ui| draw(ui, &mut text)).changed());
        assert_eq!(text, "");
        frame(&context, vec![], |ui| draw(ui, &mut text));
        assert!(focused(&context, &mut text));

        // By keyboard: from the field to the button.
        send(&context, &mut text, vec![Event::Text("a".into())]);
        send(&context, &mut text, key(Key::Tab));
        send(&context, &mut text, key(Key::Enter));
        assert_eq!(text, "");
    }

    #[test]
    fn the_words_and_the_hint_stand_in_the_middle() {
        let context = context();
        for words in ["", "zip"] {
            let mut text = words.to_owned();
            for _ in 0..2 {
                frame(&context, vec![], |ui| draw(ui, &mut text));
            }
            let (response, output) = frame_at(&context, None, vec![], |ui| draw(ui, &mut text));
            let shown = if words.is_empty() { HINT } else { words };
            let found = output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == shown => {
                    Some(text.visual_bounding_rect())
                }
                _ => None,
            });
            let found = found.expect("the words");
            let off = found.center().y - response.rect.center().y;
            assert!(off.abs() <= 2.0, "{words:?}: {off}");
        }
    }

    #[test]
    fn a_very_narrow_field_gives_up_its_icon_before_its_hint() {
        let context = context();
        let mut text = String::new();
        let mut shown = |width: f32| {
            let mut field = |ui: &mut Ui| narrow(ui, width, |ui| draw(ui, &mut text));
            frame(&context, vec![], &mut field);
            let output = frame_at(&context, None, vec![], &mut field).1;
            let hint = output.shapes.iter().any(|shape| {
                matches!(&shape.shape, egui::Shape::Text(found)
                    if found.galley.text() == HINT && !found.galley.elided)
            });
            let icon = output
                .shapes
                .iter()
                .any(|shape| matches!(shape.shape, egui::Shape::Circle(_) | egui::Shape::Path(_)));
            (hint, icon)
        };
        assert_eq!(shown(400.0), (true, true));
        assert_eq!(shown(210.0), (true, false));
    }

    #[test]
    fn it_has_a_name_keeps_inside_a_narrow_place_and_rests() {
        let context = context();
        let mut text = "words".to_owned();
        let (response, output) = frame_at(&context, None, vec![], |ui| {
            narrow(ui, 150.0, |ui| draw(ui, &mut text))
        });
        assert!(response.rect.width() <= 150.0 && response.rect.height() == CONTROL_HEIGHT);
        node(&output, HINT);
        assert!(rests(&context, |ui| {
            draw(ui, &mut text);
        }));
    }
}
