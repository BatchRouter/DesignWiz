//! A message that stays in the page: an error, a warning, a note or a success.

use egui::{
    Align, CornerRadius, Frame, Id, Layout, Margin, Rect, Sense, Stroke, Ui, UiBuilder, Vec2,
    WidgetInfo, WidgetType, accesskit, pos2, text::LayoutJob, text::TextFormat, vec2,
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
    Dismiss,
}

/// An icon and a message in a box of its kind's colour, as wide as there is
/// room. Long messages wrap. Screen readers hear it when it appears.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use wiz_ui::{Notice, NoticeAnswer};
/// let notice = Notice::success("Archive created.").action("Show in folder");
/// match notice.dismissible().show(ui) {
///     Some(NoticeAnswer::Action) => { /* show it */ }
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
    dismissible: bool,
}

impl<'a> Notice<'a> {
    fn new(kind: Kind, text: &'a str) -> Self {
        Self {
            kind,
            text,
            action: None,
            dismissible: false,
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

    /// A button at the right end that says the message has been read.
    pub fn dismissible(mut self) -> Self {
        self.dismissible = true;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Option<NoticeAnswer> {
        let palette = crate::palette(ui.ctx());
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
        let action = self.action.map(|label| {
            let text = control::line(ui, label, metrics::BODY, fonts::LABEL, f32::INFINITY);
            (text.size().x + 2.0 * metrics::ACTION_PADDING).ceil()
        });
        let dismiss = self.dismissible.then_some(CONTROL_HEIGHT);
        let count = usize::from(action.is_some()) + usize::from(dismiss.is_some());
        let buttons = action.unwrap_or(0.0)
            + dismiss.unwrap_or(0.0)
            + count.saturating_sub(1) as f32 * metrics::GAP;

        let start = INSET + icons::SIZE + metrics::GAP;
        let beside = if count > 0 {
            buttons + metrics::GAP
        } else {
            INSET
        };
        let below = count > 0 && width - start - beside < LEAST_TEXT;
        let room = width - start - if below { INSET } else { beside };

        let font = fonts::font(ui.ctx(), metrics::BODY, fonts::REGULAR);
        let mut job = LayoutJob::default();
        job.append(self.text, 0.0, TextFormat::simple(font, palette.text));
        job.wrap.max_width = room.max(0.0);
        let text = ui.painter().layout_job(job);

        // The first line stands level with the middle of a button.
        let row = text.rows.first().map_or(0.0, |row| row.height());
        let above = ((CONTROL_HEIGHT - row) * 0.5).max(0.0).round();
        let height = (text.size().y + 2.0 * above).max(CONTROL_HEIGHT);
        let under = if below {
            metrics::GAP + CONTROL_HEIGHT
        } else {
            0.0
        };
        let (rect, _) = ui.allocate_exact_size(vec2(width, height + under), Sense::hover());

        let color = self.kind.color(palette);
        let icon = Rect::from_center_size(
            pos2(
                rect.left() + INSET + icons::SIZE * 0.5,
                rect.top() + CONTROL_HEIGHT * 0.5,
            ),
            Vec2::splat(icons::SIZE),
        );
        icons::paint(ui.painter(), icon, self.kind.icon(), color, color);
        let at = pos2(rect.left() + start, rect.top() + above);
        let area = Rect::from_min_size(at, vec2(room.max(0.0), text.size().y));
        let id = ui.id().with(("wiz_notice", self.text));
        let response = ui.interact(area, id, Sense::hover());
        let spoken = format!("{}: {}", self.kind.name(), self.text);
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &spoken));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_live(if self.kind == Kind::Error {
                accesskit::Live::Assertive
            } else {
                accesskit::Live::Polite
            });
        });
        ui.painter().galley(at, text, palette.text);

        if count == 0 {
            return None;
        }
        let top = if below {
            rect.bottom() - CONTROL_HEIGHT
        } else {
            rect.top()
        };
        let area = Rect::from_min_max(
            pos2((rect.right() - buttons).max(rect.left()), top),
            pos2(rect.right(), top + CONTROL_HEIGHT),
        );
        let mut answer = None;
        let layout = Layout::left_to_right(Align::Center);
        let id = Id::new(("wiz_notice_buttons", self.text));
        let builder = UiBuilder::new().id_salt(id).max_rect(area).layout(layout);
        let mut row = ui.new_child(builder);
        row.spacing_mut().item_spacing.x = metrics::GAP;
        if let Some(label) = self.action
            && row.add(Button::new(Role::Secondary, None, label)).clicked()
        {
            answer = Some(NoticeAnswer::Action);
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
    fn at_rest_it_asks_for_nothing() {
        let context = context();
        assert!(rests(&context, |ui| {
            draw(ui);
        }));
    }
}
