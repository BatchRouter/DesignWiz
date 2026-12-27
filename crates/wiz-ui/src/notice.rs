//! A message that stays in the page: an error, a warning, a note or a success.

use egui::{
    Align, CornerRadius, Frame, Id, Layout, Margin, Rect, Sense, Stroke, Ui, UiBuilder, Vec2,
    WidgetInfo, WidgetType, accesskit, pos2,
    text::{LayoutJob, TextFormat, TextWrapping},
    text_selection::LabelSelectionState,
    vec2,
};

use crate::button::{Button, Role};
use crate::control::{self, PANEL_RADIUS};
use crate::icons::{self, Icon};
use crate::palette::{Palette, blend};
use crate::{CONTROL_HEIGHT, fonts, metrics};

/// Around the message, inside its line.
const PAD: f32 = metrics::SPACE[1];
/// Before the icon.
const INSET: f32 = metrics::SPACE[0];
/// The narrowest a message gets before its buttons go below it.
const LEAST_TEXT: f32 = 160.0;
/// How much of its colour the box takes on.
const TINT: f32 = 0.08;

/// The fill of the box. White takes on the colour in the light look, or dark
/// text in a pale accent's colour would be hard to read.
fn ground(palette: &Palette, color: egui::Color32) -> egui::Color32 {
    let under = if palette.light {
        palette.surface
    } else {
        palette.panel
    };
    blend(under, color, TINT)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Error,
    Warning,
    Info,
    Success,
}

impl Kind {
    fn icon(self) -> Icon {
        match self {
            Self::Error => Icon::Error,
            Self::Warning => Icon::Warning,
            Self::Info => Icon::Info,
            Self::Success => Icon::Success,
        }
    }

    fn color(self, palette: &Palette) -> egui::Color32 {
        match self {
            Self::Error => palette.danger,
            Self::Warning => palette.warning,
            Self::Info => palette.info,
            Self::Success => palette.success,
        }
    }

    /// What screen readers say before the message, in place of the icon.
    fn name(self) -> &'static str {
        match self {
            Self::Error => "Error",
            Self::Warning => "Warning",
            Self::Info => "Information",
            Self::Success => "Success",
        }
    }
}

/// Which button of a [`Notice`] was clicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeAnswer {
    Action,
    /// The button of [`Notice::second_action`].
    Second,
    Dismiss,
}

/// An icon and a message in a box of its kind's colour, as wide as there is
/// room. Long messages wrap, and their text can be selected and copied. Screen
/// readers hear it when it appears.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use wiz_ui::{Notice, NoticeAnswer};
/// let notice = Notice::success("Archive created.").action("Show in folder");
/// match notice.dismissible().show(ui) {
///     Some(NoticeAnswer::Action) => { /* show it */ }
///     Some(NoticeAnswer::Second) => {}
///     Some(NoticeAnswer::Dismiss) => { /* forget the message */ }
///     None => {}
/// }
/// # });
/// ```
#[must_use = "Show it with `show`"]
pub struct Notice<'a> {
    kind: Kind,
    text: &'a str,
    action: Option<&'a str>,
    second: Option<&'a str>,
    dismissible: bool,
    compact: bool,
    one_line: bool,
}

impl<'a> Notice<'a> {
    fn new(kind: Kind, text: &'a str) -> Self {
        Self {
            kind,
            text,
            action: None,
            second: None,
            dismissible: false,
            compact: false,
            one_line: false,
        }
    }

    pub fn error(text: &'a str) -> Self {
        Self::new(Kind::Error, text)
    }

    pub fn warning(text: &'a str) -> Self {
        Self::new(Kind::Warning, text)
    }

    pub fn info(text: &'a str) -> Self {
        Self::new(Kind::Info, text)
    }

    pub fn success(text: &'a str) -> Self {
        Self::new(Kind::Success, text)
    }

    /// A button on the right, such as "Try again".
    pub fn action(mut self, label: &'a str) -> Self {
        self.action = Some(label);
        self
    }

    /// A quieter button after [`Notice::action`], for a message with two ways
    /// to go on.
    pub fn second_action(mut self, label: &'a str) -> Self {
        self.second = Some(label);
        self
    }

    /// Only the icon and the message, without the box, for a row of a list or a
    /// bar. Without buttons it takes no more room than its words.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// Keeps the message on one line. One that is cut off shows whole in a
    /// tooltip.
    pub fn one_line(mut self) -> Self {
        self.one_line = true;
        self
    }

    /// A button at the right end that says the message has been read.
    pub fn dismissible(mut self) -> Self {
        self.dismissible = true;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Option<NoticeAnswer> {
        let palette = crate::palette(ui.ctx());
        if self.compact {
            return self.contents(ui, &palette);
        }
        let color = self.kind.color(&palette);
        Frame::new()
            .fill(ground(&palette, color))
            .stroke(Stroke::new(1.0_f32, blend(palette.line, color, 0.5)))
            .corner_radius(CornerRadius::same(PANEL_RADIUS))
            .inner_margin(Margin::same(PAD as i8 - 1))
            .show(ui, |ui| self.contents(ui, &palette))
            .inner
    }

    fn contents(&self, ui: &mut Ui, palette: &Palette) -> Option<NoticeAnswer> {
        let width = ui.available_width();
        let button = |label: &str| {
            let text = control::line(ui, label, metrics::BODY, fonts::LABEL, f32::INFINITY);
            (text.size().x + 2.0 * metrics::ACTION_PADDING).ceil()
        };
        let widths = [
            self.action.map(button),
            self.second.map(button),
            self.dismissible.then_some(CONTROL_HEIGHT),
        ];
        let count = widths.iter().flatten().count();
        let buttons =
            widths.iter().flatten().sum::<f32>() + count.saturating_sub(1) as f32 * metrics::GAP;

        let inset = if self.compact { 0.0 } else { INSET };
        let start = inset + icons::SIZE + metrics::GAP;
        let beside = if count > 0 {
            buttons + metrics::GAP
        } else {
            inset
        };
        let below = count > 0 && width - start - beside < LEAST_TEXT;
        let room = width - start - if below { inset } else { beside };
        // Two buttons that do not fit side by side stand under each other.
        let stacked = below && self.second.is_some() && buttons > width;

        let font = fonts::font(ui.ctx(), metrics::BODY, fonts::REGULAR);
        let mut job = LayoutJob::default();
        job.append(self.text, 0.0, TextFormat::simple(font, palette.text));
        job.wrap.max_width = room.max(0.0);
        if self.one_line {
            job.break_on_newline = false;
            job.wrap = TextWrapping::truncate_at_width(room.max(0.0));
        }
        let text = ui.painter().layout_job(job);

        // The first line stands level with the middle of a button.
        let row = text.rows.first().map_or(0.0, |row| row.height());
        // Without a box and buttons the line is as low as its words.
        let bare = self.compact && count == 0;
        let line = if bare {
            row.max(icons::SIZE)
        } else {
            CONTROL_HEIGHT
        };
        let above = ((line - row) * 0.5).max(0.0).round();
        let height = (text.size().y + 2.0 * above).max(line);
        let rows = if stacked { count as f32 } else { 1.0 };
        let under = if below {
            rows * (metrics::GAP + CONTROL_HEIGHT)
        } else {
            0.0
        };
        let wide = if bare {
            (start + text.size().x).min(width)
        } else {
            width
        };
        let (rect, _) = ui.allocate_exact_size(vec2(wide, height + under), Sense::hover());

        let color = self.kind.color(palette);
        let icon = Rect::from_center_size(
            pos2(
                rect.left() + inset + icons::SIZE * 0.5,
                rect.top() + line * 0.5,
            ),
            Vec2::splat(icons::SIZE),
        );
        icons::paint(ui.painter(), icon, self.kind.icon(), color, color);
        let at = pos2(rect.left() + start, rect.top() + above);
        let area = Rect::from_min_size(at, vec2(room.max(0.0), text.size().y));
        let id = ui.id().with(("wiz_notice", self.text));
        let selectable = ui.style().interaction.selectable_labels;
        // As a label does it: a finger that drags scrolls, and Tab passes by.
        let sense = if !selectable {
            Sense::hover()
        } else if ui.input(|input| input.any_touches()) {
            Sense::click() - Sense::FOCUSABLE
        } else {
            Sense::click_and_drag() - Sense::FOCUSABLE
        };
        let response = ui.interact(area, id, sense);
        let spoken = format!("{}: {}", self.kind.name(), self.text);
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &spoken));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_live(if self.kind == Kind::Error {
                accesskit::Live::Assertive
            } else {
                accesskit::Live::Polite
            });
        });
        let cut = text.elided;
        if !selectable {
            ui.painter().galley(at, text, palette.text);
        } else if ui.is_rect_visible(area) {
            let plain = Stroke::NONE;
            LabelSelectionState::label_text_selection(ui, &response, at, text, palette.text, plain);
        }
        if cut {
            crate::tooltip(response, self.text);
        }

        if count == 0 {
            return None;
        }
        let tall = if stacked {
            under - metrics::GAP
        } else {
            CONTROL_HEIGHT
        };
        let top = if below {
            rect.bottom() - tall
        } else {
            rect.top()
        };
        let left = if stacked {
            rect.left()
        } else {
            (rect.right() - buttons).max(rect.left())
        };
        let area = Rect::from_min_max(pos2(left, top), pos2(rect.right(), top + tall));
        let mut answer = None;
        let layout = if stacked {
            Layout::top_down(Align::Max)
        } else {
            Layout::left_to_right(Align::Center)
        };
        let id = Id::new(("wiz_notice_buttons", self.text));
        let builder = UiBuilder::new().id_salt(id).max_rect(area).layout(layout);
        let mut row = ui.new_child(builder);
        row.spacing_mut().item_spacing = Vec2::splat(metrics::GAP);
        if let Some(label) = self.action
            && row.add(Button::new(Role::Secondary, None, label)).clicked()
        {
            answer = Some(NoticeAnswer::Action);
        }
        if let Some(label) = self.second
            && row.add(Button::new(Role::Quiet, None, label)).clicked()
        {
            answer = Some(NoticeAnswer::Second);
        }
        if self.dismissible && row.add(Button::icon(Icon::Close, "Dismiss")).clicked() {
            answer = Some(NoticeAnswer::Dismiss);
        }
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{click, context, frame, frame_at, key, narrow, node, rests};
    use crate::palette::contrast as contrast_of;
    use crate::{Look, Product};
    use egui::{Context, Key, Pos2, Shape};

    const LONG: &str = "Could not save the palette: access to the file was denied by the system.";

    fn draw(ui: &mut Ui) -> Option<NoticeAnswer> {
        Notice::error(LONG)
            .action("Try again")
            .dismissible()
            .show(ui)
    }

    fn place(context: &Context, label: &str) -> Pos2 {
        let output = frame_at(context, None, vec![], draw).1;
        let bounds = node(&output, label).bounds().expect("a place");
        let scale = f64::from(context.pixels_per_point());
        pos2(
            ((bounds.x0 + bounds.x1) * 0.5 / scale) as f32,
            ((bounds.y0 + bounds.y1) * 0.5 / scale) as f32,
        )
    }

    #[test]
    fn the_buttons_answer_and_stand_on_the_right() {
        let context = context();
        frame(&context, vec![], draw);
        let action = place(&context, "Try again");
        let dismiss = place(&context, "Dismiss");
        assert!(
            action.x < dismiss.x && dismiss.x > 550.0,
            "{action:?} {dismiss:?}"
        );
        assert_eq!(action.y, dismiss.y);
        assert_eq!(click(&context, action, draw), Some(NoticeAnswer::Action));
        assert_eq!(click(&context, dismiss, draw), Some(NoticeAnswer::Dismiss));

        let context = self::context();
        frame(&context, vec![], draw);
        for expected in [NoticeAnswer::Action, NoticeAnswer::Dismiss] {
            frame(&context, key(Key::Tab), draw);
            frame(&context, vec![], draw);
            assert_eq!(frame(&context, key(Key::Enter), draw), Some(expected));
        }
    }

    #[test]
    fn screen_readers_hear_the_kind_with_the_message_once() {
        for (notice, name, live) in [
            (
                Notice::error("Full."),
                "Error: Full.",
                accesskit::Live::Assertive,
            ),
            (
                Notice::warning("Full."),
                "Warning: Full.",
                accesskit::Live::Polite,
            ),
            (
                Notice::info("Full."),
                "Information: Full.",
                accesskit::Live::Polite,
            ),
            (
                Notice::success("Full."),
                "Success: Full.",
                accesskit::Live::Polite,
            ),
        ] {
            let context = context();
            let mut notice = Some(notice);
            let (_, output) = frame_at(&context, None, vec![], |ui| {
                notice.take().and_then(|notice| notice.show(ui))
            });
            assert_eq!(node(&output, name).live(), Some(live), "{name}");
        }
    }

    #[test]
    fn a_narrow_place_wraps_the_message_and_puts_the_buttons_below() {
        for width in [420.0, 240.0, 130.0] {
            let context = context();
            let long = "Extraordinarilylongfoldernamewithoutanyspacesinitatall".repeat(2);
            let mut draw = |ui: &mut Ui| {
                narrow(ui, width, |ui| {
                    let notice = Notice::warning(&long).action("Show").dismissible();
                    notice.show(ui);
                    ui.min_rect()
                })
            };
            frame(&context, vec![], &mut draw);
            let (rect, output) = frame_at(&context, None, vec![], &mut draw);
            assert!(rect.width() <= width + 0.5, "{width}: {rect:?}");
            for shape in &output.shapes {
                if let Shape::Text(text) = &shape.shape {
                    let drawn = text.visual_bounding_rect();
                    assert!(drawn.right() <= rect.right() + 0.5, "{width}: {drawn:?}");
                }
            }
        }
    }

    /// The message is read on the box and the icon is told apart on it.
    #[test]
    fn every_kind_can_be_read_on_its_box_in_every_look() {
        for product in Product::ALL {
            for light in [false, true] {
                for contrast in [false, true] {
                    let look = Look {
                        light,
                        contrast,
                        ..Look::default()
                    };
                    let palette = look.palette(product);
                    for kind in [Kind::Error, Kind::Warning, Kind::Info, Kind::Success] {
                        let color = kind.color(&palette);
                        let ground = ground(&palette, color);
                        let what =
                            format!("{product:?} {kind:?} light {light} contrast {contrast}");
                        let text = contrast_of(palette.text, ground);
                        let least = if contrast { 7.0 } else { 4.5 };
                        assert!(text >= least, "{what}: text {text}");
                        let icon = contrast_of(color, ground);
                        assert!(icon >= 4.5, "{what}: icon {icon}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_message_can_be_selected_and_copied() {
        let context = context();
        let mut draw = |ui: &mut Ui| Notice::error("Full.").show(ui);
        let (_, output) = frame_at(&context, None, vec![], &mut draw);
        let shape = output.shapes.iter().find_map(|shape| match &shape.shape {
            Shape::Text(text) => Some(text.visual_bounding_rect()),
            _ => None,
        });
        let drawn = shape.expect("the message");
        let from = pos2(drawn.left() - 1.0, drawn.center().y);
        let to = pos2(drawn.right() + 4.0, drawn.center().y);
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(&context, vec![egui::Event::PointerMoved(from)], &mut draw);
        frame(&context, vec![press(from, true)], &mut draw);
        frame(&context, vec![egui::Event::PointerMoved(to)], &mut draw);
        frame(&context, vec![press(to, false)], &mut draw);
        let (_, output) = frame_at(&context, None, vec![egui::Event::Copy], &mut draw);
        assert_eq!(
            output.platform_output.commands,
            [egui::OutputCommand::CopyText("Full.".to_owned())]
        );
    }

    #[test]
    fn a_second_action_answers_by_pointer_and_keys() {
        let mut draw = |ui: &mut Ui| {
            Notice::warning("Missing.")
                .action("Put back")
                .second_action("Delete")
                .show(ui)
        };
        let context = context();
        let (_, output) = frame_at(&context, None, vec![], &mut draw);
        let middle = |label: &str| {
            let bounds = node(&output, label).bounds().expect("a place");
            let scale = f64::from(context.pixels_per_point());
            pos2(
                ((bounds.x0 + bounds.x1) * 0.5 / scale) as f32,
                ((bounds.y0 + bounds.y1) * 0.5 / scale) as f32,
            )
        };
        let (first, second) = (middle("Put back"), middle("Delete"));
        assert!(first.x < second.x && first.y == second.y);
        assert_eq!(
            click(&context, second, &mut draw),
            Some(NoticeAnswer::Second)
        );
        let context = self::context();
        frame(&context, vec![], &mut draw);
        for expected in [NoticeAnswer::Action, NoticeAnswer::Second] {
            frame(&context, key(Key::Tab), &mut draw);
            frame(&context, vec![], &mut draw);
            assert_eq!(frame(&context, key(Key::Enter), &mut draw), Some(expected));
        }
    }

    #[test]
    fn two_long_buttons_in_a_narrow_place_stand_under_each_other() {
        let context = context();
        let mut draw = |ui: &mut Ui| {
            narrow(ui, 200.0, |ui| {
                let notice = Notice::warning("Missing.")
                    .action("Put the old one back")
                    .second_action("Delete the old version");
                notice.show(ui);
                ui.min_rect()
            })
        };
        frame(&context, vec![], &mut draw);
        let (rect, output) = frame_at(&context, None, vec![], &mut draw);
        let first = node(&output, "Put the old one back")
            .bounds()
            .expect("a place");
        let second = node(&output, "Delete the old version")
            .bounds()
            .expect("a place");
        assert!(second.y0 >= first.y1, "{first:?} {second:?}");
        assert!(rect.width() <= 200.5, "{rect:?}");
    }

    #[test]
    fn compact_takes_the_room_of_its_words_and_one_line_stays_one() {
        let size = |notice: fn() -> Notice<'static>| {
            let context = context();
            let mut draw = |ui: &mut Ui| {
                narrow(ui, 300.0, |ui| {
                    notice().show(ui);
                    ui.min_rect().size()
                })
            };
            frame(&context, vec![], &mut draw);
            frame(&context, vec![], &mut draw)
        };
        let boxed = size(|| Notice::warning("Full."));
        let compact = size(|| Notice::warning("Full.").compact());
        assert!(
            compact.x < 100.0 && compact.y < boxed.y - 10.0,
            "{compact:?}"
        );
        let long = size(|| Notice::warning(LONG).compact());
        let one = size(|| Notice::warning(LONG).compact().one_line());
        assert!(one.x <= 300.5 && one.y < long.y, "{one:?} {long:?}");
    }

    #[test]
    fn at_rest_it_asks_for_nothing() {
        let context = context();
        assert!(rests(&context, |ui| {
            draw(ui);
        }));
    }
}
