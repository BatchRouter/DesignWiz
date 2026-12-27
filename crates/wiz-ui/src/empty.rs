//! A page with nothing on it.

use egui::{
    Align, CornerRadius, Layout, Rect, Response, Sense, Spinner, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo, WidgetType,
    text::{LayoutJob, TextFormat},
    vec2,
};

use crate::button::{Button, Role};
use crate::control::{self, PANEL_RADIUS};
use crate::icons::{self, Icon};
use crate::{CONTROL_HEIGHT, fonts, metrics, motion};

const ICON: f32 = 48.0;
const WIDTH: f32 = 320.0;
const GAP: f32 = metrics::SPACE[1];

/// A large quiet icon, a title, one sentence and perhaps a button or two, in
/// the middle of the space that is there. It can show that it is loading, and
/// that files may be dropped on it.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use wiz_ui::{Empty, Icon};
/// let empty = Empty::new(Icon::Folder, "No files yet", "Files you add show here.");
/// if empty.button("Add files").show(ui).is_some_and(|button| button.clicked()) {
///     // add them
/// }
/// # });
/// ```
#[must_use = "Show it with `show`"]
pub struct Empty<'a> {
    icon: Icon,
    title: &'a str,
    sentence: &'a str,
    button: Option<&'a str>,
    main: Option<&'a str>,
    error: bool,
    loading: bool,
    takes_files: bool,
}

impl<'a> Empty<'a> {
    /// An empty `sentence` leaves no gap, for a title that says it all.
    pub fn new(icon: Icon, title: &'a str, sentence: &'a str) -> Self {
        Self {
            icon,
            title,
            sentence,
            button: None,
            main: None,
            error: false,
            loading: false,
            takes_files: false,
        }
    }

    pub fn button(mut self, label: &'a str) -> Self {
        self.button = Some(label);
        self
    }

    /// The one main thing to do here, filled with the accent. It stands after
    /// [`Empty::button`].
    pub fn main_button(mut self, label: &'a str) -> Self {
        self.main = Some(label);
        self
    }

    /// A spinner in place of the icon while something is read. With animations
    /// off the icon stays.
    pub fn loading(mut self) -> Self {
        self.loading = true;
        self
    }

    /// Outlines the whole place in the accent while files are dragged over the
    /// window. The app takes the dropped files itself.
    pub fn takes_files(mut self) -> Self {
        self.takes_files = true;
        self
    }

    /// Draws the icon in the danger color, for a page that failed to load.
    pub fn error(mut self) -> Self {
        self.error = true;
        self
    }

    /// Returns the main button's response, or without one the other button's.
    pub fn show(self, ui: &mut Ui) -> Option<Response> {
        let (main, button) = self.show_buttons(ui);
        main.or(button)
    }

    /// [`Empty::show`] for a place with both buttons: the response of the main
    /// one and of the other one.
    pub fn show_buttons(self, ui: &mut Ui) -> (Option<Response>, Option<Response>) {
        let palette = crate::palette(ui.ctx());
        let available = ui.available_width();
        let width = WIDTH.min(available);
        let title = control::title(ui, self.title, available, Align::Center);
        let font = fonts::font(ui.ctx(), metrics::BODY, fonts::REGULAR);
        let mut job = LayoutJob::default();
        job.append(self.sentence, 0.0, TextFormat::simple(font, palette.muted));
        job.wrap.max_width = width;
        job.halign = Align::Center;
        let sentence = ui.painter().layout_job(job);
        let said = if self.sentence.is_empty() {
            0.0
        } else {
            GAP + sentence.size().y
        };

        let labels = [self.button, self.main];
        let count = labels.iter().flatten().count();
        let both: f32 = labels
            .iter()
            .flatten()
            .map(|label| {
                let text = control::line(ui, label, metrics::BODY, fonts::BRAND, f32::INFINITY);
                text.size().x.ceil() + 2.0 * metrics::ACTION_PADDING
            })
            .sum::<f32>()
            + metrics::GAP;
        let side_by_side = count == 2 && both <= available;
        let rows = if side_by_side { 1 } else { count };
        let buttons = if rows > 0 {
            metrics::SPACE[3] + rows as f32 * (CONTROL_HEIGHT + metrics::GAP) - metrics::GAP
        } else {
            0.0
        };
        let words = title.size().y + said + buttons;
        let room = ui.available_height();
        // A place too low for the icon shows only the words.
        let pictured = !room.is_finite() || room >= ICON + metrics::SPACE[2] + words;
        let height = if pictured {
            ICON + metrics::SPACE[2] + words
        } else {
            words
        };
        // In something that scrolls there is no middle to go to.
        let above = if room.is_finite() {
            ((room - height) * 0.5).max(0.0)
        } else {
            0.0
        };
        let dragged = self.takes_files
            && ui.is_enabled()
            && ui.input(|input| !input.raw.hovered_files.is_empty());
        if dragged {
            let size = vec2(
                available,
                if room.is_finite() {
                    room.max(height)
                } else {
                    height + 2.0 * metrics::SPACE[3]
                },
            );
            let place = Rect::from_min_size(ui.cursor().min, size).shrink(2.0);
            ui.painter().rect(
                place,
                CornerRadius::same(PANEL_RADIUS),
                palette.accent.gamma_multiply(0.08),
                Stroke::new(2.0_f32, palette.accent),
                StrokeKind::Inside,
            );
        }
        ui.allocate_ui_with_layout(
            vec2(available, above + height),
            Layout::top_down(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(above);
                let progress = |response: &Response| {
                    if self.loading {
                        response.widget_info(|| {
                            WidgetInfo::labeled(WidgetType::ProgressIndicator, true, self.title)
                        });
                    }
                };
                if pictured {
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::splat(ICON), Sense::hover());
                    let quiet = if self.error {
                        palette.danger
                    } else if dragged {
                        palette.accent
                    } else {
                        control::faded(&palette)
                    };
                    progress(&response);
                    if self.loading && motion::on(ui.ctx()) {
                        let spinner = Spinner::new().color(palette.accent);
                        spinner.paint_at(ui, rect.shrink(8.0));
                    } else {
                        icons::paint(ui.painter(), rect, self.icon, quiet, quiet);
                    }
                    ui.add_space(metrics::SPACE[2]);
                }

                let elided = title.elided;
                let (rect, response) = ui.allocate_exact_size(title.size(), Sense::hover());
                response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, self.title));
                if !pictured {
                    progress(&response);
                }
                // Centred lines are laid out around the anchor's x.
                ui.painter().galley(rect.center_top(), title, palette.text);
                if elided {
                    crate::tooltip(response, self.title);
                }

                if !self.sentence.is_empty() {
                    ui.add_space(GAP);
                    let size = vec2(width, sentence.size().y);
                    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
                    response.widget_info(|| {
                        WidgetInfo::labeled(WidgetType::Label, true, self.sentence)
                    });
                    // Centred lines are laid out around the anchor's x.
                    ui.painter()
                        .galley(rect.center_top(), sentence, palette.muted);
                }

                if count > 0 {
                    ui.add_space(metrics::SPACE[3]);
                }
                let button = |ui: &mut Ui, role, label: Option<&str>| {
                    label.map(|label| ui.add(Button::new(role, None, label)))
                };
                if side_by_side {
                    let size = vec2(both, CONTROL_HEIGHT);
                    let layout = Layout::left_to_right(Align::Center);
                    ui.allocate_ui_with_layout(size, layout, |ui| {
                        ui.spacing_mut().item_spacing.x = metrics::GAP;
                        let other = button(ui, Role::Secondary, self.button);
                        (button(ui, Role::Primary, self.main), other)
                    })
                    .inner
                } else {
                    ui.spacing_mut().item_spacing.y = metrics::GAP;
                    let main = button(ui, Role::Primary, self.main);
                    (main, button(ui, Role::Secondary, self.button))
                }
            },
        )
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{SCREEN, click, context, frame, frame_at, key, narrow, rests};
    use egui::{Key, Shape};

    fn draw(ui: &mut Ui) -> Response {
        Empty::new(
            Icon::Folder,
            "No files yet",
            "Files that you add will show up here.",
        )
        .button("Add files")
        .show(ui)
        .expect("a button")
    }

    #[test]
    fn a_long_title_wraps_and_stays_inside() {
        let context = context();
        let long = "No results for a name that goes on and on and on in a narrow place";
        let mut draw = |ui: &mut Ui| {
            narrow(ui, 200.0, |ui| {
                Empty::new(Icon::Search, long, "").show(ui);
                ui.min_rect()
            })
        };
        frame(&context, vec![], &mut draw);
        let (rect, output) = frame_at(&context, None, vec![], &mut draw);
        let title = output.shapes.iter().find_map(|shape| match &shape.shape {
            Shape::Text(text) if text.galley.text() == long => Some((
                text.galley.rows.len(),
                text.galley.elided,
                text.visual_bounding_rect(),
            )),
            _ => None,
        });
        let (rows, elided, drawn) = title.expect("the title");
        assert!(rows > 1 && !elided, "{rows} {elided}");
        assert!(drawn.left() >= rect.left() - 0.5 && drawn.right() <= rect.right() + 0.5);
    }

    #[test]
    fn a_low_place_shows_only_the_words() {
        let drawn = |height: f32| {
            let context = context();
            let mut draw = |ui: &mut Ui| {
                let size = vec2(400.0, height);
                let layout = Layout::top_down(Align::Min);
                ui.allocate_ui_with_layout(size, layout, |ui| {
                    ui.set_max_height(height);
                    Empty::new(Icon::Folder, "No files yet", "Add some.").show(ui);
                });
            };
            frame(&context, vec![], &mut draw);
            let (_, output) = frame_at(&context, None, vec![], &mut draw);
            let lines = output.shapes.iter().filter_map(|shape| match &shape.shape {
                Shape::Text(text) => Some(text.visual_bounding_rect().bottom()),
                _ => None,
            });
            let bottom = lines.fold(0.0, f32::max);
            (output.shapes.len(), bottom)
        };
        let (with_icon, _) = drawn(300.0);
        let (words, bottom) = drawn(60.0);
        assert!(words == 2 && with_icon > words, "{with_icon} {words}");
        assert!(bottom <= 70.0, "{bottom}");
    }

    #[test]
    fn it_sits_in_the_middle_and_its_button_works_at_once() {
        let context = context();
        let button = frame(&context, vec![], draw);
        assert!((button.rect.center().x - SCREEN.center().x).abs() < 2.0);
        assert!(button.rect.bottom() > SCREEN.center().y);
        assert!(button.rect.bottom() < SCREEN.height() - 80.0);
        assert!(click(&context, button.rect.center(), draw).clicked());
        button.request_focus();
        frame(&context, vec![], draw);
        assert!(frame(&context, key(Key::Enter), draw).clicked());
    }

    #[test]
    fn a_narrow_place_wraps_the_sentence_and_cuts_the_title() {
        let context = context();
        let (_, output) = frame_at(&context, None, vec![], |ui| narrow(ui, 80.0, draw));
        let edge = 80.0 + 8.0 + 0.5;
        for shape in &output.shapes {
            if let Shape::Text(text) = &shape.shape
                && !text.galley.job.text.starts_with("Add")
            {
                let drawn = text.visual_bounding_rect();
                assert!(drawn.left() >= 0.0 && drawn.right() <= edge, "{drawn:?}");
            }
        }
    }

    #[test]
    fn without_a_sentence_the_button_moves_up() {
        let context = context();
        let gap = |sentence: &str| {
            let mut draw = |ui: &mut Ui| {
                let empty = Empty::new(Icon::Recent, "No matching runs", sentence);
                empty.main_button("Run").show(ui).expect("a button").rect
            };
            let (button, output) = frame_at(&context, None, vec![], &mut draw);
            let title = crate::control::testing::node(&output, "No matching runs");
            let below = title.bounds().expect("a place").y1 as f32 / context.pixels_per_point();
            button.top() - below
        };
        assert!((gap("") - metrics::SPACE[3]).abs() <= 1.0);
        assert!(gap("Nothing here.") > metrics::SPACE[3] + GAP);
    }

    #[test]
    fn at_rest_it_asks_for_nothing() {
        let context = context();
        assert!(rests(&context, |ui| {
            draw(ui);
        }));
    }

    fn two(ui: &mut Ui) -> (Option<Response>, Option<Response>) {
        Empty::new(Icon::Archive, "Drop files here", "Or choose them.")
            .button("Open archive…")
            .main_button("Create archive…")
            .show_buttons(ui)
    }

    #[test]
    fn two_buttons_stand_side_by_side_and_one_above_the_other_when_narrow() {
        let context = context();
        let (main, other) = frame(&context, vec![], two);
        let (main, other) = (main.expect("main").rect, other.expect("other").rect);
        assert!(other.right() < main.left() && other.top() == main.top());
        let middle = (other.left() + main.right()) * 0.5;
        assert!((middle - SCREEN.center().x).abs() < 2.0, "{middle}");
        let clicked = click(&context, main.center(), two);
        assert!(clicked.0.is_some_and(|button| button.clicked()));

        let (main, other) = frame(&context, vec![], |ui| narrow(ui, 200.0, two));
        let (main, other) = (main.expect("main").rect, other.expect("other").rect);
        assert!(main.bottom() < other.top());
        assert!(main.width() <= 200.0 && other.width() <= 200.0);
    }

    #[test]
    fn dragged_files_outline_it_and_loading_is_said() {
        let context = context();
        let accent = crate::palette(&context).accent;
        let draw = |ui: &mut Ui| {
            Empty::new(Icon::Folder, "Drop a folder", "To look through it.")
                .takes_files()
                .loading()
                .show(ui)
        };
        let outlined = |hovered: bool| {
            let input = egui::RawInput {
                screen_rect: Some(SCREEN),
                hovered_files: if hovered {
                    vec![egui::HoveredFile::default()]
                } else {
                    vec![]
                },
                ..Default::default()
            };
            let output = context.run_ui(input, |ui| {
                draw(ui);
            });
            output.shapes.iter().any(|shape| {
                matches!(&shape.shape, Shape::Rect(rect)
                    if rect.stroke.color == accent && rect.rect.width() > 400.0)
            })
        };
        assert!(!outlined(false));
        assert!(outlined(true));
        let (_, output) = frame_at(&context, None, vec![], draw);
        let spinner = crate::control::testing::node(&output, "Drop a folder");
        assert!(!spinner.is_disabled());
        // With animations off it asks for nothing.
        assert!(rests(&context, |ui| {
            draw(ui);
        }));
    }
}
