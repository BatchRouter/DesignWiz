//! The corners of a window and the line around it, as the person chose them
//! for all Wiz apps.
//!
//! Windows 11 cuts the corners of a window itself. Elsewhere the window is
//! see-through, and what is drawn at its corners is made round here, so that no
//! app has to know about it. Where neither works the corners stay square, and
//! the line is there all the same.

use egui::{
    Color32, Context, CornerRadius, FullOutput, Id, LayerId, Order, Plugin, RawInput, Rect, Shape,
    Stroke, StrokeKind, Ui, ViewportId, epaint::ClippedShape, epaint::RectShape,
};
use std::{collections::HashMap, time::Duration};

use crate::tokens;

/// How round the corners of a window are. Windows can only draw these three, so
/// they are the same everywhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corners {
    Square,
    Small,
    #[default]
    Round,
}

impl Corners {
    pub const ALL: [Self; 3] = [Self::Square, Self::Small, Self::Round];

    /// In points.
    pub fn radius(self) -> u8 {
        match self {
            Self::Square => 0,
            Self::Small => tokens::CORNER_WINDOW_SMALL,
            Self::Round => tokens::CORNER_WINDOW,
        }
    }

    /// Its name in files.
    pub fn key(self) -> &'static str {
        match self {
            Self::Square => "square",
            Self::Small => "small",
            Self::Round => "round",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|corners| corners.key() == key)
    }
}

/// How thick the line around a window is. There always is one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Line {
    #[default]
    Thin,
    Thick,
}

impl Line {
    pub const ALL: [Self; 2] = [Self::Thin, Self::Thick];

    /// In points.
    pub fn width(self) -> f32 {
        match self {
            Self::Thin => tokens::LINE_THIN,
            Self::Thick => tokens::LINE_THICK,
        }
    }

    /// Its name in files.
    pub fn key(self) -> &'static str {
        match self {
            Self::Thin => "thin",
            Self::Thick => "thick",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|line| line.key() == key)
    }
}

/// What the person chose for the edges of all windows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    pub corners: Corners,
    pub line: Line,
}

/// Who makes the corners of a window round.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Cut {
    /// Nobody can.
    #[default]
    Nobody,
    /// The system does, also for what is drawn there.
    #[cfg_attr(not(all(windows, feature = "window")), expect(dead_code))]
    System,
    /// We do, in a see-through window.
    Us,
}

/// What the system has to know about a window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Wanted {
    pub corners: Corners,
    /// The room for the shadow on each side, in pixels.
    pub room: u32,
    /// The whole window with that room, in pixels.
    pub size: [u32; 2],
}

/// How a window is told from the others of this program.
#[derive(Clone, Copy)]
#[cfg_attr(
    not(all(feature = "window", any(windows, target_os = "linux"))),
    expect(dead_code)
)]
pub(crate) struct Known<'a> {
    #[cfg_attr(not(windows), allow(dead_code))]
    pub title: &'a str,
    /// Its contents on the screen, in pixels.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub place: Option<Rect>,
    /// These are other ones.
    pub taken: &'a [usize],
}

/// Space around a window for the shadow, where we have to draw it.
pub(crate) const ROOM: f32 = tokens::FRAME_ROOM;

/// A new window can take a moment until the system lists it.
const TRIES: u8 = 60;

#[derive(Default)]
struct Window {
    native: Option<crate::native::Window>,
    tries: u8,
    wanted: Option<Wanted>,
    cut: Cut,
}

/// What is drawn at the edges of the window that is being drawn now.
struct Edge {
    window: Rect,
    radius: u8,
    ground: Color32,
    shadow: bool,
}

#[derive(Default)]
pub(crate) struct Frames {
    windows: HashMap<ViewportId, Window>,
    edge: Option<Edge>,
}

/// Follows every window that draws its own frame.
pub(crate) fn follow(context: &Context) {
    if context.with_plugin(|_: &mut Frames| ()).is_none() {
        context.add_plugin(Frames::default());
    }
}

fn filled(input: &RawInput) -> bool {
    let viewport = input.viewport();
    viewport.maximized == Some(true) || viewport.fullscreen == Some(true)
}

/// Draws the line around the window and has its corners cut. For each frame.
pub(crate) fn show(ui: &Ui) {
    let context = ui.ctx();
    let (id, title, place, whole, window, scale, filled) = context.input(|input| {
        (
            input.raw.viewport_id,
            input.viewport().title.clone(),
            input.viewport().inner_rect,
            input.viewport_rect(),
            input.content_rect(),
            input.pixels_per_point,
            filled(&input.raw),
        )
    });
    let choice = crate::theme::look(context).frame;
    let palette = crate::palette(context);
    let in_use = crate::window::in_use(context);
    let room = if filled { 0.0 } else { ROOM };
    let wanted = Wanted {
        corners: if filled {
            Corners::Square
        } else {
            choice.corners
        },
        room: (room * scale).round() as u32,
        size: [whole.width(), whole.height()].map(|side| (side * scale).round() as u32),
    };
    let known = context.with_plugin(|frames: &mut Frames| {
        // Tests and pictures have no window, and so no title.
        let Some(title) = title.as_deref() else {
            return (Cut::Nobody, false, false);
        };
        let taken: Vec<_> = frames
            .windows
            .values()
            .filter_map(|window| window.native.as_ref().map(crate::native::Window::id))
            .collect();
        let new = !frames.windows.contains_key(&id);
        let own = frames.windows.entry(id).or_insert_with(|| Window {
            cut: crate::native::before_found(),
            ..Window::default()
        });
        if own.native.is_none() && own.tries < TRIES {
            own.tries += 1;
            own.native = crate::native::Window::find(Known {
                title,
                place: place.map(|place| place * scale),
                taken: &taken,
            });
        }
        if let Some(native) = &own.native
            && own.wanted != Some(wanted)
        {
            own.cut = native.apply(&wanted);
            own.wanted = Some(wanted);
        }
        let waits = own.native.is_none() && own.tries < TRIES;
        (own.cut, new && crate::native::room(), waits)
    });
    let (cut, again, waits) = known.unwrap_or_default();
    if again {
        // The room for the shadow counts from the next pass on.
        context.request_discard("room for the shadow of the window");
    }
    if waits {
        context.request_repaint_after(Duration::from_millis(50));
    }
    let radius = match cut {
        Cut::Nobody => 0,
        Cut::System | Cut::Us => choice.corners.radius(),
    };
    // The window itself has no color, so an app that leaves a place empty needs
    // the ground in every window, whoever cuts its corners.
    let ours = cut == Cut::Us && !filled;
    context.with_plugin(|frames: &mut Frames| {
        frames.edge = Some(Edge {
            window,
            radius: if ours { radius } else { 0 },
            ground: palette.bg,
            shadow: ours && window != whole,
        });
    });
    if filled {
        return;
    }
    let line = Stroke::new(
        choice.line.width(),
        crate::window::outline(&palette, in_use),
    );
    context
        .layer_painter(LayerId::new(
            Order::Foreground,
            Id::new("wiz-window-outline"),
        ))
        .rect_stroke(window, CornerRadius::same(radius), line, StrokeKind::Inside);
}

impl Plugin for Frames {
    fn debug_name(&self) -> &'static str {
        "Wiz window frame"
    }

    fn input_hook(&mut self, input: &mut RawInput) {
        self.windows
            .retain(|id, _| input.viewports.contains_key(id));
        let room = self.windows.contains_key(&input.viewport_id)
            && crate::native::room()
            && !filled(input);
        // egui keeps the last value of any window for the next one.
        let room = egui::epaint::MarginF32::same(if room { ROOM } else { 0.0 });
        input.safe_area_insets = Some(egui::SafeAreaInsets(room));
    }

    fn output_hook(&mut self, output: &mut FullOutput) {
        let Some(edge) = self.edge.take() else {
            return;
        };
        for clipped in &mut output.shapes {
            let clip = clipped.clip_rect;
            round(&mut clipped.shape, clip, edge.window, edge.radius);
        }
        let ground = RectShape::filled(edge.window, edge.radius, edge.ground);
        let mut below = vec![ground];
        if edge.shadow {
            let (offset, blur) = tokens::FRAME_SHADOW;
            let shadow = egui::Shadow {
                offset,
                blur,
                spread: 0,
                color: Color32::from_black_alpha(110),
            };
            below.insert(0, shadow.as_shape(edge.window, edge.radius));
        }
        output.shapes.splice(
            0..0,
            below.into_iter().map(|shape| ClippedShape {
                clip_rect: Rect::EVERYTHING,
                shape: shape.into(),
            }),
        );
    }
}

/// Makes the corners of a shape round where it reaches into those of the window.
fn round(shape: &mut Shape, clip: Rect, window: Rect, radius: u8) {
    match shape {
        Shape::Vec(shapes) => {
            for shape in shapes {
                round(shape, clip, window, radius);
            }
        }
        Shape::Rect(rect) if rect.fill != Color32::TRANSPARENT && rect.brush.is_none() => {
            round_rect(rect, clip.intersect(window), window, radius);
        }
        _ => {}
    }
}

fn round_rect(shape: &mut RectShape, clip: Rect, window: Rect, radius: u8) {
    let seen = shape.rect.intersect(clip);
    if !seen.is_positive() {
        return;
    }
    let old = shape.corner_radius;
    let whole = shape.rect;
    let mut changed = false;
    // `near` is how far the seen corner is from the one of the window. A shape
    // that is cut off has its own corner somewhere else.
    let mut corner = |own: u8, seen: egui::Pos2, whole: egui::Pos2, window: egui::Pos2| {
        let near = (seen - window).abs();
        let own = if seen == whole { own } else { 0 };
        let needed = (f32::from(radius) - near.x.min(near.y)).ceil();
        if near.x < f32::from(radius) && near.y < f32::from(radius) && needed > f32::from(own) {
            changed = true;
            needed as u8
        } else {
            own
        }
    };
    let new = CornerRadius {
        nw: corner(old.nw, seen.left_top(), whole.left_top(), window.left_top()),
        ne: corner(
            old.ne,
            seen.right_top(),
            whole.right_top(),
            window.right_top(),
        ),
        sw: corner(
            old.sw,
            seen.left_bottom(),
            whole.left_bottom(),
            window.left_bottom(),
        ),
        se: corner(
            old.se,
            seen.right_bottom(),
            whole.right_bottom(),
            window.right_bottom(),
        ),
    };
    if changed {
        (shape.rect, shape.corner_radius) = (seen, new);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2};

    const WINDOW: Rect = Rect::from_min_max(pos2(20.0, 20.0), pos2(420.0, 320.0));

    fn rounded(rect: Rect, own: u8, clip: Rect) -> (Rect, CornerRadius) {
        let mut shape = Shape::from(RectShape::filled(rect, own, Color32::RED));
        round(&mut shape, clip, WINDOW, 8);
        match shape {
            Shape::Rect(shape) => (shape.rect, shape.corner_radius),
            _ => unreachable!(),
        }
    }

    #[test]
    fn a_panel_gets_only_the_corners_it_shares_with_the_window() {
        let header = Rect::from_min_size(WINDOW.min, vec2(400.0, 52.0));
        let top = CornerRadius {
            nw: 8,
            ne: 8,
            sw: 0,
            se: 0,
        };
        assert_eq!(rounded(header, 0, WINDOW), (header, top));
        let list = Rect::from_min_max(pos2(20.0, 72.0), pos2(200.0, 320.0));
        let corner = CornerRadius {
            sw: 8,
            ..CornerRadius::ZERO
        };
        assert_eq!(rounded(list, 0, WINDOW), (list, corner));
    }

    #[test]
    fn what_is_inside_the_window_stays_as_it_is() {
        let card = WINDOW.shrink(40.0);
        assert_eq!(rounded(card, 9, WINDOW), (card, CornerRadius::same(9)));
        // Close to a side but not to a corner.
        let row = Rect::from_min_size(pos2(20.0, 150.0), vec2(400.0, 30.0));
        assert_eq!(rounded(row, 3, WINDOW), (row, CornerRadius::same(3)));
    }

    #[test]
    fn a_long_list_is_cut_where_the_window_ends() {
        let long = Rect::from_min_max(pos2(20.0, 100.0), pos2(420.0, 900.0));
        let (rect, corners) = rounded(long, 5, WINDOW);
        assert_eq!(rect.max, WINDOW.max);
        assert_eq!(
            corners,
            CornerRadius {
                nw: 5,
                ne: 5,
                sw: 8,
                se: 8
            }
        );
    }

    #[test]
    fn a_row_just_inside_the_corner_follows_it() {
        let row = Rect::from_min_max(pos2(22.0, 290.0), pos2(418.0, 318.0));
        let (_, corners) = rounded(row, 0, WINDOW);
        assert_eq!((corners.sw, corners.se, corners.nw), (6, 6, 0));
    }

    #[test]
    fn every_choice_has_a_name_that_is_read_again() {
        for corners in Corners::ALL {
            assert_eq!(Corners::from_key(corners.key()), Some(corners));
        }
        for line in Line::ALL {
            assert_eq!(Line::from_key(line.key()), Some(line));
            assert!(line.width() >= 1.0, "there is always a line");
        }
        assert_eq!(Corners::from_key("oval"), None);
    }

    #[test]
    fn an_app_that_leaves_a_place_empty_shows_the_ground_there() {
        let whole = Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 300.0));
        for maximized in [false, true] {
            let context = Context::default();
            follow(&context);
            let mut input = RawInput {
                screen_rect: Some(whole),
                ..RawInput::default()
            };
            input
                .viewports
                .entry(ViewportId::ROOT)
                .or_default()
                .maximized = Some(maximized);
            let output = context.run_ui(input, |ui| show(ui));
            let Shape::Rect(ground) = &output.shapes[0].shape else {
                panic!("maximized {maximized}: no ground");
            };
            assert_eq!(ground.rect, whole, "maximized {maximized}");
            assert_eq!(ground.fill, crate::palette(&context).bg);
            assert_eq!(ground.corner_radius, CornerRadius::ZERO);
        }
    }

    /// Runs one window with a shadow as on X11.
    #[test]
    fn a_window_we_cut_has_a_ground_with_a_shadow_below_everything() {
        let context = Context::default();
        follow(&context);
        let output = context.run_ui(RawInput::default(), |ui| {
            ui.painter().rect_filled(WINDOW, 0, Color32::RED);
            ui.ctx().with_plugin(|frames: &mut Frames| {
                frames.edge = Some(Edge {
                    window: WINDOW,
                    radius: 8,
                    ground: Color32::BLUE,
                    shadow: true,
                });
            });
        });
        let rects: Vec<_> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                Shape::Rect(rect) => Some(rect),
                _ => None,
            })
            .collect();
        assert!(rects[0].blur_width > 0.0);
        assert_eq!((rects[1].rect, rects[1].fill), (WINDOW, Color32::BLUE));
        assert_eq!(rects[2].corner_radius, CornerRadius::same(8));
        // The next window starts without it.
        let output = context.run_ui(RawInput::default(), |_| {});
        assert!(output.shapes.is_empty());
    }

    #[test]
    fn the_shadow_fits_into_its_room() {
        let ([right, down], blur) = tokens::FRAME_SHADOW;
        let needed = f32::from(blur) / 2.0 + f32::from(right.max(down));
        assert!(needed <= ROOM);
    }
}
