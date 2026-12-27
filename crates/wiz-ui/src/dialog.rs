//! A question over the window.

use egui::{
    Align, Context, CornerRadius, EventFilter, FocusDirection, Frame, Id, Key, Label, Layout,
    Margin, Modal, Modifiers, Rect, Response, RichText, ScrollArea, Sense, Stroke, Ui, Vec2,
    WidgetInfo, WidgetType, pos2, text_edit::TextEditState, vec2,
};

use crate::control::{self, ICON_PADDING, PANEL_RADIUS, RADIUS, Touch};
use crate::{
    CONTROL_HEIGHT,
    button::Button,
    button::Role,
    fonts,
    icons::{self, Icon},
    metrics,
    notice::Notice,
    palette::blend,
};

const WIDTH: f32 = 360.0;
/// How many frames a new dialog takes to put the focus in its place. In the
/// first one it is only measured.
const OPENING: u32 = 3;

/// A title, a sentence or two and two answers. The rest of the window is dimmed
/// and takes no clicks. The safe answer has the focus; Escape and a click
/// outside give it too.
///
/// With [`Dialog::show_with`] there can be fields between the sentence and the
/// answers. Then the first of them has the focus, and Enter in a field of one
/// line answers yes. In a [`Dialog::danger`] one the safe answer keeps the
/// focus and Enter in a field does nothing.
///
/// ```
/// # let context = egui::Context::default();
/// # let _ = context.run_ui(Default::default(), |ui| {
/// let dialog = wiz_ui::Dialog::new("Empty the bin?", "This cannot be undone.");
/// match dialog.yes("Empty").no("Keep").danger().show(ui.ctx()) {
///     Some(true) => { /* empty it */ }
///     Some(false) => { /* stop asking */ }
///     None => {}
/// }
/// # });
/// ```
///
/// ```
/// # let context = egui::Context::default();
/// # let _ = context.run_ui(Default::default(), |ui| {
/// let mut name = String::new();
/// let dialog = wiz_ui::Dialog::new("Save request", "").yes("Save");
/// let answer = dialog.ready(!name.is_empty()).show_with(ui.ctx(), |ui| {
///     ui.add(wiz_ui::text_edit(ui, &mut name).hint_text("Request name"));
/// });
/// # });
/// ```
#[must_use = "Show it with `show` or `show_with`"]
pub struct Dialog<'a> {
    title: &'a str,
    text: &'a str,
    yes: &'a str,
    no: &'a str,
    danger: bool,
    icon: Option<Icon>,
    width: f32,
    ready: bool,
    error: Option<&'a str>,
    keep_open: bool,
    busy: bool,
}

impl<'a> Dialog<'a> {
    pub fn new(title: &'a str, text: &'a str) -> Self {
        Self {
            title,
            text,
            yes: "OK",
            no: "Cancel",
            danger: false,
            icon: None,
            width: WIDTH,
            ready: true,
            error: None,
            keep_open: false,
            busy: false,
        }
    }

    /// The answer that does it.
    pub fn yes(mut self, label: &'a str) -> Self {
        self.yes = label;
        self
    }

    /// The safe answer.
    pub fn no(mut self, label: &'a str) -> Self {
        self.no = label;
        self
    }

    /// An icon before the words of the answer that does it. The answer keeps
    /// its name.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Draws the answer that does it in the danger color, with a warning
    /// triangle unless [`Dialog::icon`] gives another: some palettes have an
    /// accent as red as that, so the color is not the only sign.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// The width inside the dialog, when 360 points are not enough for its
    /// fields. A small window makes it narrower.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Whether yes can be answered. Say `false` while a field is empty or
    /// wrong.
    pub fn ready(mut self, ready: bool) -> Self {
        self.ready = ready;
        self
    }

    /// Says what went wrong, above the answers. Nothing with `None`.
    pub fn error(mut self, message: impl Into<Option<&'a str>>) -> Self {
        self.error = message.into();
        self
    }

    /// Escape and a click outside do nothing while `keep` is true, so that a
    /// stray one does not lose work. The two answers still count.
    pub fn keep_open(mut self, keep: bool) -> Self {
        self.keep_open = keep;
        self
    }

    /// Something that was asked for is still running: neither answer can be
    /// given, and Escape and a click outside do nothing.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Call this in every frame while the question is open. `Some(true)` is
    /// yes, `Some(false)` is no.
    pub fn show(self, context: &Context) -> Option<bool> {
        self.run(context, None::<fn(&mut Ui)>)
    }

    /// [`Dialog::show`] with `body` between the sentence and the answers. It
    /// scrolls when the window is too low for all of it. An empty sentence is
    /// left out.
    pub fn show_with(self, context: &Context, body: impl FnOnce(&mut Ui)) -> Option<bool> {
        self.run(context, Some(body))
    }

    fn run(self, context: &Context, body: Option<impl FnOnce(&mut Ui)>) -> Option<bool> {
        let frame = frame(context);
        let width = self.width.min(
            context.content_rect().width() - frame.total_margin().sum().x - metrics::SECTION_GAP,
        );
        let id = Id::new("wiz_dialog").with(self.title);
        let age = age(context, id);
        let has_body = body.is_some();
        let focused = context.memory(|memory| memory.focused());
        let modal = modal(context, id, frame).show(context, |ui| {
            ui.set_width(width);
            self.contents(ui, width, age, body)
        });
        let (yes, no) = &modal.inner;
        let top = modal.is_top_modal || context.memory(|memory| memory.top_modal_layer().is_none());
        let mut entered = false;
        if top && !has_body {
            hold_focus(context, yes, no);
        } else if top {
            let nothing = context.memory(|memory| memory.focused().is_none());
            // A dangerous one starts on the safe answer, any other one on its
            // first field. Without one there, the safe answer has it too.
            if (self.danger && age < OPENING) || (age + 1 == OPENING && nothing) {
                no.request_focus();
                context.request_repaint();
            }
            // Enter takes the focus from a field of one line.
            let field = focused.filter(|&field| {
                context.input(|input| input.key_pressed(Key::Enter))
                    && TextEditState::load(context, field).is_some()
                    && context.memory(|memory| memory.focused() != Some(field))
            });
            if let Some(field) = field {
                entered = !self.danger && self.ready && !self.busy;
                // Back to the field, when nothing else has asked for it.
                if context.memory(|memory| memory.focused().is_none()) {
                    context.memory_mut(|memory| memory.request_focus(field));
                    context.request_repaint();
                }
            }
        }
        // Asked for in any case, so that Escape does not reach what is behind.
        let close = modal.should_close() && !self.keep_open && !self.busy;
        if yes.clicked() || entered {
            Some(true)
        } else if no.clicked() || close {
            Some(false)
        } else {
            None
        }
    }

    /// Returns the two buttons.
    fn contents(
        &self,
        ui: &mut Ui,
        width: f32,
        age: u32,
        body: Option<impl FnOnce(&mut Ui)>,
    ) -> (Response, Response) {
        let palette = crate::palette(ui.ctx());
        let title = control::title(ui, self.title, width, Align::LEFT);
        let elided = title.elided;
        let (rect, response) = ui.allocate_exact_size(vec2(width, title.size().y), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, self.title));
        ui.painter().galley(rect.min, title, palette.text);
        if elided {
            crate::tooltip(response, self.title);
        }

        let icon = self.icon.or(self.danger.then_some(Icon::Warning));
        let needed: f32 = [(self.yes, icon), (self.no, None)]
            .map(|(label, icon)| {
                control::line(ui, label, metrics::BODY, fonts::BRAND, f32::INFINITY)
                    .size()
                    .x
                    + before_words(icon)
                    + metrics::ACTION_PADDING
            })
            .iter()
            .sum();
        let side_by_side = needed + metrics::GAP <= width;

        // What the title and the answers leave of the window.
        let rows = if side_by_side { 1.0 } else { 2.0 };
        let around = ui.min_rect().height()
            + rows * (CONTROL_HEIGHT + metrics::GAP)
            + metrics::SPACE[2]
            + 2.0 * (metrics::CARD_PADDING + metrics::SECTION_GAP);
        let room = (ui.ctx().content_rect().height() - around).max(2.0 * CONTROL_HEIGHT);
        ScrollArea::vertical()
            .max_height(room)
            .min_scrolled_height(room)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.set_width(width);
                if !self.text.is_empty() {
                    ui.add(Label::new(RichText::new(self.text).color(palette.muted)).wrap());
                }
                if let Some(body) = body {
                    if !self.text.is_empty() {
                        ui.add_space(metrics::SPACE[0]);
                    }
                    let opening = !self.danger && (1..OPENING).contains(&age);
                    if opening && ui.memory(|memory| memory.focused().is_none()) {
                        // The next widget that takes the keyboard gets it.
                        ui.memory_mut(|memory| memory.move_focus(FocusDirection::Next));
                    }
                    body(ui);
                    if opening {
                        ui.memory_mut(|memory| memory.move_focus(FocusDirection::None));
                    }
                    show_focused(ui);
                }
                if let Some(error) = self.error {
                    ui.add_space(metrics::SPACE[0]);
                    let _ = Notice::error(error).show(ui);
                }
            });
        ui.add_space(metrics::SPACE[2]);

        let yes = |ui: &mut Ui| {
            let ready = self.ready && !self.busy;
            match icon {
                Some(icon) if self.danger => {
                    ui.add_enabled(ready, |ui: &mut Ui| danger_button(ui, icon, self.yes))
                }
                _ => ui.add_enabled(ready, Button::new(Role::Primary, icon, self.yes)),
            }
        };
        let no = |ui: &mut Ui| {
            let button = Button::new(Role::Secondary, None, self.no);
            ui.add_enabled(!self.busy, button)
        };
        if side_by_side {
            let size = vec2(width, CONTROL_HEIGHT);
            ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                (yes(ui), no(ui))
            })
            .inner
        } else {
            (yes(ui), no(ui))
        }
    }
}

/// Scrolls to what has just been given the focus.
fn show_focused(ui: &Ui) {
    let focused = ui.memory(|memory| memory.focused());
    let widget = focused.and_then(|id| ui.ctx().read_response(id));
    if let Some(widget) = widget.filter(|widget| widget.gained_focus()) {
        ui.scroll_to_rect(widget.rect, None);
    }
}

/// The box of a dialog and of the settings window.
pub(crate) fn frame(context: &Context) -> Frame {
    let palette = crate::palette(context);
    Frame::new()
        .fill(palette.panel)
        .stroke(Stroke::new(1.0_f32, palette.line))
        .corner_radius(CornerRadius::same(PANEL_RADIUS))
        .inner_margin(Margin::same(metrics::CARD_PADDING as i8))
}

/// A box over the dimmed window.
pub(crate) fn modal(context: &Context, id: Id, frame: Frame) -> Modal {
    let palette = crate::palette(context);
    Modal::new(id)
        .backdrop_color(palette.bg.gamma_multiply(0.75))
        .frame(frame)
}

/// How many frames the box `id` has been shown without a break, from 0. A new
/// one takes the focus from what is behind it, or the Tab key would never
/// reach it.
pub(crate) fn age(context: &Context, id: Id) -> u32 {
    let pass = context.cumulative_pass_nr();
    let id = id.with("age");
    let last: Option<(u64, u32)> = context.data(|data| data.get_temp(id));
    let age = match last {
        Some((seen, age)) if seen == pass => age,
        Some((seen, age)) if seen + 1 == pass => age.saturating_add(1),
        _ => {
            context.memory_mut(|memory| {
                if let Some(behind) = memory.focused() {
                    memory.surrender_focus(behind);
                }
            });
            0
        }
    };
    context.data_mut(|data| data.insert_temp(id, (pass, age)));
    age
}

/// Keeps the focus on the two answers, the safe one first.
fn hold_focus(context: &Context, yes: &Response, no: &Response) {
    // An answer that is off cannot have it.
    if !yes.enabled() || !no.enabled() {
        if no.enabled() && !no.has_focus() {
            no.request_focus();
            context.request_repaint();
        }
        return;
    }
    let other = if yes.has_focus() {
        no
    } else if no.has_focus() {
        yes
    } else {
        no.request_focus();
        context.request_repaint();
        return;
    };
    let focused = if other.id == no.id { yes } else { no };
    context.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            focused.id,
            EventFilter {
                tab: true,
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
            },
        );
    });
    let moved = context.input_mut(|input| {
        [
            Key::Tab,
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::ArrowUp,
            Key::ArrowDown,
        ]
        .into_iter()
        .filter(|&key| input.consume_key(Modifiers::NONE, key))
        .count()
    });
    if moved % 2 == 1 {
        other.request_focus();
        context.request_repaint();
    }
}

/// From the left edge of a button to its words, as [`Button`] has it.
fn before_words(icon: Option<Icon>) -> f32 {
    match icon {
        Some(_) => ICON_PADDING + icons::SIZE + metrics::GAP,
        None => metrics::ACTION_PADDING,
    }
}

fn danger_button(ui: &mut Ui, icon: Icon, label: &str) -> Response {
    let palette = crate::palette(ui.ctx());
    let before = before_words(Some(icon));
    let room = ui.available_width() - before - metrics::ACTION_PADDING;
    let galley = control::line(ui, label, metrics::BODY, fonts::BRAND, room);
    let size = vec2(
        before + galley.size().x + metrics::ACTION_PADDING,
        CONTROL_HEIGHT,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));
    let enabled = response.enabled();
    // Like the main button, a faded one while it is off.
    let (red, ink) = if enabled {
        (palette.danger, palette.ink)
    } else {
        let red = blend(palette.surface, palette.danger, 0.18);
        (red, control::faded(&palette))
    };
    let touch = Touch::of(ui, &response, response.hovered() || response.has_focus());
    let (near, held) = (blend(red, palette.text, 0.2), blend(red, palette.ink, 0.12));
    let fill = touch.color(red, near, held);
    let painter = ui.painter();
    painter.rect_filled(rect, RADIUS, fill);
    if response.has_focus() {
        control::focus_ring(painter, rect, &palette);
    }
    let place = Rect::from_center_size(
        pos2(
            rect.left() + ICON_PADDING + icons::SIZE * 0.5,
            rect.center().y,
        ),
        Vec2::splat(icons::SIZE),
    );
    icons::paint(painter, place, icon, ink, ink);
    let at = pos2(
        rect.left() + before,
        rect.center().y - galley.size().y * 0.5,
    );
    painter.galley(at, galley, ink);
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{SCREEN, click, context, frame, frame_at, key, node, rests};
    use egui::{Event, Pos2};

    fn ask(ui: &mut Ui) -> Option<bool> {
        Dialog::new("Delete the folder?", "Everything in it is lost.")
            .yes("Delete")
            .no("Keep")
            .danger()
            .show(ui.ctx())
    }

    /// The dialog after it has settled.
    fn open(context: &Context) {
        for _ in 0..3 {
            assert_eq!(frame(context, vec![], ask), None);
        }
    }

    fn place(context: &Context, label: &str) -> Pos2 {
        let output = frame_at(context, None, vec![], ask).1;
        let bounds = node(&output, label).bounds().expect("a place");
        let scale = f64::from(context.pixels_per_point());
        pos2(
            ((bounds.x0 + bounds.x1) * 0.5 / scale) as f32,
            ((bounds.y0 + bounds.y1) * 0.5 / scale) as f32,
        )
    }

    #[test]
    fn enter_gives_the_safe_answer_and_the_focus_stays_inside() {
        let context = context();
        open(&context);
        assert_eq!(frame(&context, key(Key::Enter), ask), Some(false));

        for (presses, answer) in [(1, true), (2, false), (3, true)] {
            let context = self::context();
            open(&context);
            for _ in 0..presses {
                assert_eq!(frame(&context, key(Key::Tab), ask), None);
                frame(&context, vec![], ask);
            }
            assert_eq!(frame(&context, key(Key::Enter), ask), Some(answer));
        }
    }

    #[test]
    fn a_long_title_wraps_instead_of_being_cut() {
        let context = context();
        let long = "Delete the folder with a name that goes on and on and on and on and on?";
        let ask = |ui: &mut Ui| {
            Dialog::new(long, "")
                .yes("Delete")
                .no("Keep")
                .show(ui.ctx())
        };
        for _ in 0..3 {
            frame(&context, vec![], ask);
        }
        let output = frame_at(&context, None, vec![], ask).1;
        let title = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == long => {
                Some((text.galley.rows.len(), text.galley.elided))
            }
            _ => None,
        });
        let (rows, elided) = title.expect("the title");
        assert!(rows > 1 && !elided, "{rows} {elided}");
    }

    #[test]
    fn escape_and_a_click_outside_mean_no() {
        let context = context();
        open(&context);
        assert_eq!(frame(&context, key(Key::Escape), ask), Some(false));
        let context = self::context();
        open(&context);
        assert_eq!(click(&context, pos2(5.0, 5.0), ask), Some(false));
    }

    #[test]
    fn a_click_answers_in_the_same_frame_and_nothing_behind_takes_it() {
        let context = context();
        let mut behind = false;
        let mut both = |ui: &mut Ui| {
            behind |= ui.button("Behind").clicked();
            ask(ui)
        };
        for _ in 0..3 {
            frame(&context, vec![], &mut both);
        }
        assert_eq!(click(&context, pos2(20.0, 10.0), &mut both), Some(false));
        assert!(!behind);
        let context = self::context();
        open(&context);
        let at = place(&context, "Delete");
        assert_eq!(click(&context, at, ask), Some(true));
    }

    #[test]
    fn it_fits_a_narrow_window_and_rests() {
        let context = context();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, vec2(150.0, 400.0))),
            ..Default::default()
        };
        for _ in 0..3 {
            let _ = context.run_ui(input.clone(), |ui| {
                ask(ui);
            });
        }
        let area = context
            .memory(|memory| memory.area_rect(Id::new("wiz_dialog").with("Delete the folder?")))
            .expect("a dialog");
        assert!(area.width() <= SCREEN.width());
        let output = context.run_ui(input, |ui| {
            ask(ui);
        });
        for label in ["Delete", "Keep"] {
            let bounds = node(&output, label).bounds().expect("a place");
            let scale = f64::from(context.pixels_per_point());
            assert!(
                bounds.x0 / scale >= 0.0 && bounds.x1 / scale <= 150.0,
                "{label}"
            );
        }
        let context = self::context();
        assert!(rests(&context, |ui| {
            ask(ui);
        }));
    }

    /// A question with a name to type, as an app has it.
    #[derive(Default)]
    struct Form {
        name: String,
        danger: bool,
        keep: bool,
        busy: bool,
        error: Option<&'static str>,
    }

    impl Form {
        fn ask(&mut self, ui: &mut Ui) -> Option<bool> {
            let mut dialog = Dialog::new("Save request", "Saved requests stay here.")
                .yes("Save")
                .width(380.0)
                .ready(!self.name.is_empty())
                .keep_open(self.keep)
                .busy(self.busy)
                .error(self.error);
            if self.danger {
                dialog = dialog.danger();
            }
            dialog.show_with(ui.ctx(), |ui| {
                let field = ui.add(crate::text_edit(ui, &mut self.name));
                field.widget_info(|| {
                    WidgetInfo::labeled(WidgetType::TextEdit, true, "Request name")
                });
            })
        }

        fn frame(&mut self, context: &Context, events: Vec<Event>) -> Option<bool> {
            frame(context, events, |ui| self.ask(ui))
        }

        fn open(&mut self, context: &Context) {
            for _ in 0..4 {
                assert_eq!(self.frame(context, vec![]), None);
            }
        }

        /// The name of what has the focus.
        fn focus(&mut self, context: &Context) -> String {
            let output = frame_at(context, None, vec![], |ui| self.ask(ui)).1;
            let update = output
                .platform_output
                .accesskit_update
                .expect("accessibility");
            let found = update.nodes.iter().find(|(id, _)| *id == update.focus);
            let node = &found.expect("a focused node").1;
            node.label().unwrap_or_default().to_owned()
        }
    }

    fn typed(text: &str) -> Vec<Event> {
        vec![Event::Text(text.into())]
    }

    #[test]
    fn the_first_field_has_the_focus_and_enter_in_it_says_yes_once_it_may() {
        let context = context();
        let mut form = Form::default();
        form.open(&context);
        assert_eq!(form.focus(&context), "Request name");
        assert_eq!(
            form.frame(&context, key(Key::Enter)),
            None,
            "nothing typed yet"
        );
        form.frame(&context, vec![]);
        form.frame(&context, typed("Health"));
        assert_eq!(form.name, "Health", "the field kept the focus");
        assert_eq!(form.frame(&context, key(Key::Enter)), Some(true));
    }

    #[test]
    fn tab_goes_round_the_fields_and_answers_and_stays_inside() {
        let context = context();
        let mut form = Form {
            name: "a".into(),
            ..Form::default()
        };
        let mut behind = |ui: &mut Ui| {
            let _ = ui.button("Behind");
            form.ask(ui)
        };
        // A button behind the question had the focus when it opened.
        frame(&context, vec![], |ui| ui.button("Behind").request_focus());
        for _ in 0..4 {
            frame(&context, vec![], &mut behind);
        }
        let mut names = Vec::new();
        for _ in 0..4 {
            frame(&context, key(Key::Tab), &mut behind);
            frame(&context, vec![], &mut behind);
            let output = frame_at(&context, None, vec![], &mut behind).1;
            let update = output
                .platform_output
                .accesskit_update
                .expect("accessibility");
            let found = update.nodes.iter().find(|(id, _)| *id == update.focus);
            names.push(found.and_then(|(_, node)| node.label()).map(str::to_owned));
        }
        assert!(!names.contains(&Some("Behind".into())), "{names:?}");
        for name in ["Request name", "Save", "Cancel"] {
            assert!(names.contains(&Some(name.into())), "{name}: {names:?}");
        }
    }

    #[test]
    fn a_dangerous_one_keeps_the_safe_answer_and_enter_in_a_field_does_nothing() {
        let context = context();
        let mut form = Form {
            name: "a".into(),
            danger: true,
            ..Form::default()
        };
        form.open(&context);
        assert_eq!(form.focus(&context), "Cancel");
        assert_eq!(form.frame(&context, key(Key::Enter)), Some(false));

        let context = self::context();
        form.open(&context);
        // Backwards from the safe answer: yes, then the field.
        let mut seen = String::new();
        for _ in 0..4 {
            form.frame(&context, key(Key::Tab));
            form.frame(&context, vec![]);
            seen = form.focus(&context);
            if seen == "Request name" {
                break;
            }
        }
        assert_eq!(seen, "Request name");
        assert_eq!(form.frame(&context, key(Key::Enter)), None);
    }

    #[test]
    fn closing_can_be_refused_and_nothing_answers_while_busy() {
        for (keep, busy, escape) in [
            (false, false, Some(false)),
            (true, false, None),
            (false, true, None),
        ] {
            let context = context();
            let mut form = Form {
                name: "a".into(),
                keep,
                busy,
                ..Form::default()
            };
            form.open(&context);
            assert_eq!(form.frame(&context, key(Key::Escape)), escape);
            form.frame(&context, vec![]);
            let outside = click(&context, pos2(5.0, 5.0), |ui| form.ask(ui));
            assert_eq!(outside, escape);
            let cancel = place_in(&context, "Cancel", |ui| form.ask(ui));
            let answer = click(&context, cancel, |ui| form.ask(ui));
            assert_eq!(answer, (!busy).then_some(false));
        }
    }

    #[test]
    fn a_yes_that_is_off_cannot_be_clicked_and_the_error_is_shown() {
        for danger in [false, true] {
            let context = context();
            let mut form = Form {
                danger,
                error: Some("That name is taken."),
                ..Form::default()
            };
            form.open(&context);
            let at = place_in(&context, "Save", |ui| form.ask(ui));
            assert_eq!(click(&context, at, |ui| form.ask(ui)), None);
            let output = frame_at(&context, None, vec![], |ui| form.ask(ui)).1;
            assert!(node(&output, "Save").is_disabled());
            node(&output, "Error: That name is taken.");
        }
        // Without a body too, where the focus stays on the safe answer.
        let context = context();
        let mut off = |ui: &mut Ui| Dialog::new("Wait", "Not yet.").ready(false).show(ui.ctx());
        for _ in 0..3 {
            frame(&context, vec![], &mut off);
        }
        frame(&context, key(Key::Tab), &mut off);
        frame(&context, vec![], &mut off);
        assert_eq!(frame(&context, key(Key::Enter), &mut off), Some(false));
    }

    #[test]
    fn a_tall_body_scrolls_and_the_answers_stay_in_the_window() {
        let context = context();
        let mut draw = |ui: &mut Ui| {
            Dialog::new("Much to say", "").show_with(ui.ctx(), |ui| {
                for line in 0..60 {
                    ui.label(format!("Line {line}"));
                }
            })
        };
        for _ in 0..4 {
            frame(&context, vec![], &mut draw);
        }
        for label in ["OK", "Cancel"] {
            let at = place_in(&context, label, &mut draw);
            assert!(SCREEN.contains(at), "{label} at {at:?}");
        }
        assert!(rests(&context, |ui| {
            draw(ui);
        }));
    }

    fn place_in<R>(context: &Context, label: &str, draw: impl FnMut(&mut Ui) -> R) -> Pos2 {
        let output = frame_at(context, None, vec![], draw).1;
        let bounds = node(&output, label).bounds().expect("a place");
        let scale = f64::from(context.pixels_per_point());
        pos2(
            ((bounds.x0 + bounds.x1) * 0.5 / scale) as f32,
            ((bounds.y0 + bounds.y1) * 0.5 / scale) as f32,
        )
    }

    #[test]
    fn a_dangerous_yes_has_an_icon_besides_its_color_and_keeps_its_name() {
        let place = |dialog: fn(Dialog<'static>) -> Dialog<'static>| {
            let context = context();
            let mut draw = |ui: &mut Ui| {
                dialog(Dialog::new("Remove it?", "It goes away.").yes("Remove")).show(ui.ctx())
            };
            for _ in 0..3 {
                frame(&context, vec![], &mut draw);
            }
            let output = frame_at(&context, None, vec![], &mut draw).1;
            let bounds = node(&output, "Remove").bounds().expect("a place");
            let lines = output
                .shapes
                .iter()
                .filter(|shape| matches!(shape.shape, egui::Shape::Path(_)))
                .count();
            ((bounds.x1 - bounds.x0) as f32, lines)
        };
        let plain = place(|dialog| dialog);
        let danger = place(Dialog::danger);
        let binned = place(|dialog| dialog.danger().icon(Icon::Trash));
        let ordinary = place(|dialog| dialog.icon(Icon::Trash));
        assert_eq!(plain.1, 0, "no icon on an ordinary yes");
        assert!(danger.1 > 0 && binned.1 > 0 && danger.1 != binned.1);
        assert!(danger.0 > plain.0 && ordinary.0 == danger.0);
        assert_eq!(binned.0, danger.0);
    }
}
