//! Settings layout shared by the Wiz desktop apps.
//!
//! Settings are grouped into pages. A sidebar lists the pages under a search
//! box, and the selected page fills the space beside it. Each page groups
//! related controls in titled cards. The sidebar and cards follow the shared
//! settings border choice. Apps keep their own pages, wording and logic.

use std::io;

use egui::{
    Align, Context, CornerRadius, Event, Frame, Id, Key, KeyboardShortcut, Layout, Margin,
    ModifierNames, Modifiers, Painter, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind,
    Ui, UiBuilder, Vec2, WidgetInfo, WidgetType, vec2,
};

use crate::{
    CONTROL_HEIGHT,
    button::Button,
    control::{self, RADIUS, Touch},
    dialog, fonts,
    icons::Icon,
    metrics,
    motion::Speed,
    notice::Notice,
    palette::Product,
    search::SearchField,
    tokens,
};

/// Width of the page sidebar, unless the name of a page needs more.
pub const SIDEBAR_WIDTH: f32 = 196.0;
/// Between the name of a page and the right end of its row.
const NAME_END: f32 = 6.0;
/// The picture before the name of a page, and the room after it.
const PICTURE: f32 = 18.0;
const PICTURE_GAP: f32 = 10.0;
/// Between the sidebar and the page.
const BESIDE: f32 = 16.0;
/// The name above a group of pages.
const GROUP_HEIGHT: f32 = 20.0;
/// How far from its place a new page starts.
const FAR: f32 = 32.0;
const GROUP_TEXT: f32 = 11.5;
/// Where the rows of the sidebar start.
const START: f32 = 10.0;

/// One page of settings.
#[derive(Clone, Copy, Debug)]
pub struct SettingsPage<'a> {
    /// Stable identifier, used to remember the selection.
    pub id: &'a str,
    pub title: &'a str,
    /// Other words that find this page in the sidebar search, such as the
    /// names of the settings it contains.
    pub keywords: &'a [&'a str],
}

impl SettingsPage<'_> {
    /// Whether every word of `query` appears in the title or a keyword,
    /// ignoring case.
    pub fn matches(&self, query: &str) -> bool {
        if query.trim().is_empty() {
            return true;
        }
        let query = query.to_lowercase();
        let title = self.title.to_lowercase();
        let keywords: Vec<String> = self
            .keywords
            .iter()
            .map(|word| word.to_lowercase())
            .collect();
        query.split_whitespace().all(|word| {
            title.contains(word) || keywords.iter().any(|keyword| keyword.contains(word))
        })
    }
}

/// Selection and search text of a settings view. Keep it for as long as the
/// settings stay open.
#[derive(Clone, Debug, Default)]
pub struct SettingsState {
    selected: Option<String>,
    query: String,
}

impl SettingsState {
    /// Open the settings on a given page.
    pub fn on_page(id: &str) -> Self {
        Self {
            selected: Some(id.to_owned()),
            query: String::new(),
        }
    }

    pub fn select(&mut self, id: &str) {
        self.selected = Some(id.to_owned());
    }

    /// The selected page, or the first page when none is selected yet.
    pub fn selected<'p>(&self, pages: &'p [SettingsPage<'p>]) -> Option<&'p SettingsPage<'p>> {
        self.selected
            .as_deref()
            .and_then(|id| pages.iter().find(|page| page.id == id))
            .or_else(|| pages.first())
    }

    pub fn query(&self) -> &str {
        &self.query
    }
}

/// Draw the sidebar and the selected page. `page` receives the selected
/// page's ID and draws its contents below the page title. Returns what
/// `page` returned, or `None` when no page matches the search.
pub fn settings_view<R>(
    ui: &mut Ui,
    state: &mut SettingsState,
    pages: &[SettingsPage<'_>],
    page: impl FnOnce(&mut Ui, &str) -> R,
) -> Option<R> {
    grouped_settings_view(ui, state, &[("", pages)], page)
}

/// Like [`settings_view`], with a heading above each group of pages in the
/// sidebar. A group without a title has no heading.
pub fn grouped_settings_view<R>(
    ui: &mut Ui,
    state: &mut SettingsState,
    groups: &[(&str, &[SettingsPage<'_>])],
    page: impl FnOnce(&mut Ui, &str) -> R,
) -> Option<R> {
    SettingsView::new(groups).show(ui, state, page)
}

/// Draws the picture of the page with this ID into the place.
type PagePicture<'a> = &'a dyn Fn(&Painter, Rect, &str);

/// What [`grouped_settings_view`] draws, with more to choose.
#[must_use = "Show it with `show`"]
pub struct SettingsView<'a> {
    groups: &'a [(&'a str, &'a [SettingsPage<'a>])],
    pictures: Option<PagePicture<'a>>,
}

impl<'a> SettingsView<'a> {
    pub fn new(groups: &'a [(&'a str, &'a [SettingsPage<'a>])]) -> Self {
        Self {
            groups,
            pictures: None,
        }
    }

    /// A small picture before the name of every page in the sidebar.
    pub fn pictures(mut self, draw: PagePicture<'a>) -> Self {
        self.pictures = Some(draw);
        self
    }

    pub fn show<R>(
        self,
        ui: &mut Ui,
        state: &mut SettingsState,
        page: impl FnOnce(&mut Ui, &str) -> R,
    ) -> Option<R> {
        view(ui, state, self.groups, self.pictures, page)
    }
}

fn view<R>(
    ui: &mut Ui,
    state: &mut SettingsState,
    groups: &[(&str, &[SettingsPage<'_>])],
    pictures: Option<PagePicture<'_>>,
    page: impl FnOnce(&mut Ui, &str) -> R,
) -> Option<R> {
    let pages: Vec<_> = groups
        .iter()
        .flat_map(|(_, pages)| *pages)
        .copied()
        .collect();
    let pages = pages.as_slice();
    let palette = crate::palette(ui.ctx());
    let width = sidebar_width(ui, groups, pictures.is_some());
    let height = ui.available_height();
    let mut result = None;
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(vec2(width, height), Layout::top_down(Align::Min), |ui| {
            sidebar(ui, state, groups, pages, pictures)
        });
        ui.add_space(BESIDE);
        let rest = vec2(ui.available_width(), height);
        ui.allocate_ui_with_layout(rest, Layout::top_down(Align::Min), |ui| {
            let visible: Vec<_> = pages.iter().filter(|p| p.matches(&state.query)).collect();
            let Some(current) = state
                .selected(pages)
                .filter(|current| visible.iter().any(|page| page.id == current.id))
            else {
                ui.label(RichText::new("No settings match your search.").color(palette.muted));
                return;
            };
            let place = pages.iter().position(|page| page.id == current.id);
            let side = side(ui, place.unwrap_or_default());
            let entered = crate::motion::enter(ui.ctx(), "wiz_settings_page", current.id);
            crate::motion::show(ui, entered, vec2(side * FAR, 0.0), |ui| {
                ui.label(RichText::new(current.title).size(tokens::PAGE).strong());
                ui.add_space(metrics::SPACE[1]);
                egui::ScrollArea::vertical()
                    .id_salt(("wiz_settings_page", current.id))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let before = focus_drawn(ui);
                        result = Some(page(ui, current.id));
                        follow_focus(ui, before);
                    });
            });
        });
    });
    result
}

/// The control with the keyboard, if it is already drawn in this frame.
fn focus_drawn(ui: &Ui) -> Option<egui::Id> {
    let focused = ui.memory(|memory| memory.focused())?;
    ui.ctx()
        .viewport(|view| view.this_pass.widgets.contains(focused))
        .then_some(focused)
}

/// Brings the control that a key went to into view. What was drawn before the
/// page is not on it.
fn follow_focus(ui: &Ui, before: Option<egui::Id>) {
    let now = focus_drawn(ui).filter(|_| before.is_none());
    let seen = ui.id().with("wiz_settings_focus");
    let last = ui.data_mut(|data| {
        let last = data.get_temp::<Option<egui::Id>>(seen).flatten();
        data.insert_temp(seen, now);
        last
    });
    // Under the pointer nothing may move away.
    let pointer = ui.input(|input| input.pointer.any_down() || input.pointer.any_released());
    if now == last || pointer {
        return;
    }
    if let Some(control) = now.and_then(|id| ui.ctx().read_response(id)) {
        ui.scroll_to_rect(control.rect.expand(metrics::SPACE[2]), None);
    }
}

/// Where the page comes from: 1 is the right, for a page further down the list
/// than the one before it, and -1 is the left.
fn side(ui: &Ui, place: usize) -> f32 {
    let id = ui.id().with("wiz_settings_side");
    ui.data_mut(|data| {
        let last = data.get_temp_mut_or_insert_with(id, || (place, 0.0));
        if last.0 != place {
            *last = (place, if place > last.0 { 1.0 } else { -1.0 });
        }
        last.1
    })
}

// Keep the stroke width even when the frame is invisible so that the
// controls stay in place when the person switches styles.
fn settings_frame(ui: &Ui, fill: egui::Color32, inset: f32) -> Frame {
    let palette = crate::palette(ui.ctx());
    let frame = Frame::new()
        .fill(fill)
        .stroke(Stroke::new(tokens::LINE_THIN, palette.line))
        .corner_radius(CornerRadius::same(metrics::PANEL_CORNER))
        .inner_margin(Margin::same(inset as i8));
    if crate::theme::settings_borders(ui.ctx()) {
        frame
    } else {
        frame.multiply_with_opacity(0.0)
    }
}

fn sidebar_frame(ui: &Ui) -> Frame {
    settings_frame(ui, crate::palette(ui.ctx()).bg, metrics::GAP)
}

/// Wide enough for the longest name, also with larger text, as long as the
/// page keeps two thirds.
fn sidebar_width(ui: &Ui, groups: &[(&str, &[SettingsPage<'_>])], pictures: bool) -> f32 {
    let room = ui.available_width();
    let usual = (room * 0.30).clamp(148.0, SIDEBAR_WIDTH);
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut widest = 0.0_f32;
    for (_, pages) in groups {
        for page in *pages {
            let name = page.title.to_owned();
            let name = ui
                .painter()
                .layout_no_wrap(name, font.clone(), egui::Color32::PLACEHOLDER);
            widest = widest.max(inset(pictures) + name.size().x);
        }
    }
    // The name of the chosen page is bolder, and a little wider.
    let around = sidebar_frame(ui).total_margin().sum().x + NAME_END;
    let needed = (widest * 1.06 + around).ceil() + 1.0;
    needed.min((room / 3.0).floor()).max(usual)
}

/// Where the name of a page starts.
fn inset(picture: bool) -> f32 {
    let before = if picture { PICTURE + PICTURE_GAP } else { 0.0 };
    START + before
}

fn sidebar(
    ui: &mut Ui,
    state: &mut SettingsState,
    groups: &[(&str, &[SettingsPage<'_>])],
    pages: &[SettingsPage<'_>],
    pictures: Option<PagePicture<'_>>,
) {
    let palette = crate::palette(ui.ctx());
    sidebar_frame(ui).show(ui, |ui| {
        ui.set_min_size(ui.available_size());
        let id = ui.make_persistent_id("wiz_settings_search");
        let field = SearchField::new(&mut state.query, "Search settings");
        let search = ui.add(field.id(id).shortcut());
        ui.add_space(4.0);
        let visible: Vec<&SettingsPage<'_>> = pages
            .iter()
            .filter(|page| page.matches(&state.query))
            .collect();
        // A page with this name comes before pages that only mention it.
        let query = state.query.trim().to_lowercase();
        if search.changed()
            && !query.is_empty()
            && let Some(named) = visible
                .iter()
                .find(|page| page.title.to_lowercase().starts_with(&query))
        {
            state.select(named.id);
        }
        // While searching, follow the results so the page beside the
        // sidebar always shows a match.
        if !visible.is_empty()
            && !visible
                .iter()
                .any(|page| Some(page.id) == state.selected(pages).map(|p| p.id))
        {
            state.select(visible[0].id);
        }
        let position = visible
            .iter()
            .position(|page| Some(page.id) == state.selected(pages).map(|p| p.id));
        if search.has_focus() || ui.memory(|memory| memory.focused().is_none()) {
            let (up, down) = ui.input_mut(|input| {
                (
                    input.consume_key(Modifiers::NONE, Key::ArrowUp),
                    input.consume_key(Modifiers::NONE, Key::ArrowDown),
                )
            });
            if let Some(position) = position {
                let next = if up {
                    position.saturating_sub(1)
                } else if down {
                    (position + 1).min(visible.len() - 1)
                } else {
                    position
                };
                state.select(visible[next].id);
            }
        }
        if visible.is_empty() {
            ui.label(
                RichText::new("No matching pages")
                    .small()
                    .color(palette.muted),
            );
        }
        egui::ScrollArea::vertical()
            .id_salt("wiz_settings_navigation")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let corner = ui.max_rect().min.to_vec2();
                // Its place is only known below, and it is under the names.
                let mark = ui.painter().add(Shape::Noop);
                let mut chosen = None;
                // A click counts from the next frame on. Otherwise a page
                // further up would leave this one without a mark.
                let now = state.selected(pages).map(|page| page.id);
                // The page that was brought into view last. Something else
                // may have opened another one since.
                let seen = ui.id().with("wiz_settings_seen");
                let before = ui.data(|data| data.get_temp::<egui::Id>(seen));
                for (title, group) in groups {
                    let mut shown = group
                        .iter()
                        .filter(|page| visible.iter().any(|other| other.id == page.id))
                        .peekable();
                    if shown.peek().is_some() && !title.is_empty() {
                        group_title(ui, title);
                    }
                    for page in shown {
                        let selected = now == Some(page.id);
                        let item = nav_item(ui, page, selected, pictures);
                        if selected {
                            chosen = Some(item.rect);
                            let this = egui::Id::new(page.id);
                            if before != Some(this) || search.changed() {
                                item.scroll_to_me(None);
                                ui.data_mut(|data| data.insert_temp(seen, this));
                            }
                        }
                        if item.gained_focus() {
                            item.scroll_to_me(None);
                        }
                        if item.clicked() {
                            state.select(page.id);
                        }
                    }
                }
                if let Some(place) = chosen {
                    // Counted from the corner, so that it does not lag
                    // behind when the list scrolls.
                    let place = place.translate(-corner);
                    let id = ui.id().with("wiz_settings_mark");
                    let place = crate::motion::rect(ui.ctx(), id, place, Speed::Panel);
                    ui.painter()
                        .set(mark, nav_mark(place.translate(corner), &palette));
                }
            });
    });
}

fn nav_mark(rect: Rect, palette: &crate::Palette) -> Shape {
    Shape::Vec(vec![Shape::rect_filled(rect, RADIUS, palette.active)])
}

/// The name of a group of pages. It must not look like a page: it is small,
/// bold and quieter, and has room above it.
fn group_title(ui: &mut Ui, title: &str) {
    let palette = crate::palette(ui.ctx());
    let above = if ui.cursor().top() > ui.max_rect().top() + 1.0 {
        14.0
    } else {
        4.0
    };
    ui.add_space(above);
    let size = vec2(ui.available_width(), GROUP_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, title));
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    let job = egui::text::LayoutJob {
        wrap: egui::text::TextWrapping::truncate_at_width(rect.width() - 24.0),
        ..egui::text::LayoutJob::simple_singleline(
            title.to_owned(),
            crate::fonts::font(ui.ctx(), GROUP_TEXT, crate::fonts::HEADING),
            palette.muted,
        )
    };
    let galley = painter.layout_job(job);
    let at = rect.left_center() + vec2(START, -galley.size().y / 2.0);
    painter.galley(at, galley, palette.muted);
}

fn nav_item(
    ui: &mut Ui,
    page: &SettingsPage<'_>,
    selected: bool,
    pictures: Option<PagePicture<'_>>,
) -> Response {
    let title = page.title;
    let inset = inset(pictures.is_some());
    let palette = crate::palette(ui.ctx());
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), CONTROL_HEIGHT), Sense::click());
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, title));
    let touch = Touch::of(ui, &response, response.hovered());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if !selected {
            // On the chosen page it would cover the mark.
            painter.rect_filled(rect, RADIUS, palette.surface.gamma_multiply(touch.near));
        }
        if response.has_focus() {
            painter.rect_stroke(
                rect,
                RADIUS,
                Stroke::new(1.0_f32, palette.accent),
                StrokeKind::Inside,
            );
        }
        if let Some(draw) = pictures {
            let place = rect.left_center() + vec2(START + PICTURE * 0.5, 0.0);
            draw(
                painter,
                Rect::from_center_size(place, Vec2::splat(PICTURE)),
                page.id,
            );
        }
        // Pages can be chosen, so they are easier to see than the names above.
        let color = palette.text;
        let mut font = egui::TextStyle::Body.resolve(ui.style());
        if selected {
            font = fonts::font(ui.ctx(), font.size, fonts::LABEL);
        }
        let job = egui::text::LayoutJob {
            wrap: egui::text::TextWrapping::truncate_at_width(rect.width() - inset - NAME_END),
            ..egui::text::LayoutJob::simple_singleline(title.to_owned(), font, color)
        };
        let galley = painter.layout_job(job);
        let pos = rect.left_center() + vec2(inset, -galley.size().y / 2.0);
        painter.galley(pos, galley, color);
    }
    response.on_hover_text(title)
}

/// A full-width card for related settings, with a title and an optional description.
pub fn settings_card<R>(
    ui: &mut Ui,
    title: &str,
    description: Option<&str>,
    contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let palette = crate::palette(ui.ctx());
    let inner = settings_frame(ui, palette.surface, metrics::SPACE[2])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Stands above the names of the options, which are bold themselves.
            let font = fonts::font(ui.ctx(), tokens::TITLE, fonts::BRAND);
            ui.label(RichText::new(title).font(font).color(palette.text));
            if let Some(description) = description {
                ui.label(RichText::new(description).small().color(palette.muted));
            }
            ui.add_space(metrics::SPACE[0]);
            contents(ui)
        })
        .inner;
    ui.add_space(metrics::GAP);
    inner
}

/// The box over the window that holds the settings: a title, a button that
/// closes it, what the app draws in it, such as [`settings_view`], and perhaps
/// a line below. The rest of the window is dimmed and takes no clicks.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use wiz_ui::settings::{SettingsPage, SettingsState, SettingsWindow, settings_view};
/// # let mut open = true;
/// let pages = [SettingsPage { id: "view", title: "View", keywords: &[] }];
/// let mut state = SettingsState::default();
/// let close = SettingsWindow::new().show(ui.ctx(), |ui| {
///     settings_view(ui, &mut state, &pages, |_ui, _page| {});
/// });
/// if close {
///     open = false;
/// }
/// # });
/// ```
#[must_use = "Show it with `show`"]
pub struct SettingsWindow<'a> {
    title: &'a str,
    size: Vec2,
    footer: Option<&'a str>,
    keep_open: bool,
    busy: bool,
}

impl Default for SettingsWindow<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> SettingsWindow<'a> {
    pub fn new() -> Self {
        Self {
            title: "Settings",
            size: vec2(720.0, 480.0),
            footer: None,
            keep_open: false,
            busy: false,
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }

    /// The size inside the box, 720 by 480 without this. A small window makes
    /// it smaller.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = vec2(width, height);
        self
    }

    /// A quiet line at the bottom, such as "Changes apply right away."
    pub fn footer(mut self, text: &'a str) -> Self {
        self.footer = Some(text);
        self
    }

    /// Escape and a click outside do nothing while `keep` is true, for example
    /// while a shortcut is being recorded. The close button still counts.
    pub fn keep_open(mut self, keep: bool) -> Self {
        self.keep_open = keep;
        self
    }

    /// Something is still being saved: nothing closes it, and the close button
    /// is off.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Call this in every frame while the settings are open. `true` means
    /// close them.
    pub fn show(self, context: &Context, contents: impl FnOnce(&mut Ui)) -> bool {
        let id = Id::new("wiz_settings_window");
        dialog::age(context, id);
        let frame = dialog::frame(context);
        let room = context.content_rect().size()
            - frame.total_margin().sum()
            - Vec2::splat(metrics::SECTION_GAP);
        let size = self.size.min(room).max(Vec2::ZERO);
        let modal = dialog::modal(context, id, frame).show(context, |ui| {
            ui.set_width(size.x);
            ui.set_height(size.y);
            self.contents(ui, contents)
        });
        // Asked for in any case, so that Escape does not reach what is behind.
        let outside = modal.should_close() && !self.keep_open;
        !self.busy && (modal.inner || outside)
    }

    /// Returns whether the close button was clicked.
    fn contents(&self, ui: &mut Ui, contents: impl FnOnce(&mut Ui)) -> bool {
        let palette = crate::palette(ui.ctx());
        let width = ui.available_width();
        let (bar, _) = ui.allocate_exact_size(vec2(width, CONTROL_HEIGHT), Sense::hover());
        // A quiet button shows no edge, so its words end where the cards and
        // the line below do, and its padding reaches into the margin.
        let mut end = bar;
        end.max.x += metrics::ACTION_PADDING;
        let layout = Layout::right_to_left(Align::Center);
        let mut end = ui.new_child(UiBuilder::new().max_rect(end).layout(layout));
        let button = Button::quiet(Icon::Close, "Close");
        let button = end.add_enabled(!self.busy, button);
        let close = button.clicked();

        let room = (button.rect.left() - metrics::GAP - bar.left()).max(0.0);
        let title = control::line(ui, self.title, tokens::PAGE, fonts::HEADING, room);
        let rect = Rect::from_min_size(bar.min, vec2(room, bar.height()));
        let response = ui.interact(rect, ui.id().with("title"), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, self.title));
        let at = rect.left_center() - vec2(0.0, title.size().y * 0.5);
        ui.painter().galley(at, title, palette.text);
        ui.add_space(metrics::SPACE[0]);

        let footer = self.footer.map(|text| {
            let font = egui::FontId::proportional(metrics::CAPTION);
            let color = palette.muted;
            (
                text,
                ui.painter().layout(text.to_owned(), font, color, width),
            )
        });
        // The line and the space around it come with the text.
        let below = footer.as_ref().map_or(0.0, |(_, galley)| {
            galley.size().y + metrics::SPACE[1] + 2.0 * ui.spacing().item_spacing.y
        });
        let body = vec2(width, (ui.available_height() - below).max(0.0));
        ui.allocate_ui_with_layout(body, Layout::top_down(Align::Min), |ui| {
            ui.set_min_size(body);
            contents(ui);
        });
        if let Some((text, galley)) = footer {
            ui.add(egui::Separator::default().spacing(metrics::SPACE[1]));
            let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, text));
            ui.painter().galley(rect.min, galley, palette.muted);
        }
        close
    }
}

/// A card that chooses the palette all Wiz apps share, and saves the choice.
/// `app` is the app it is in, whose colors come back when nothing is chosen.
/// Why a choice was not saved is said below.
pub fn palette_card(ui: &mut Ui, app: Product) -> Response {
    palette_card_with(ui, app, crate::theme::write)
}

/// [`palette_card`] that saves with `save`, for a preview or a test that must
/// not touch the person's own choice.
pub fn palette_card_with(
    ui: &mut Ui,
    app: Product,
    save: impl FnOnce(Option<Product>) -> io::Result<()>,
) -> Response {
    let failed = ui.id().with("wiz_palette_card");
    settings_card(
        ui,
        "Wiz palette",
        Some("One palette for all Wiz apps. Without one, each app has its own colors."),
        |ui| {
            let current = crate::theme::selected(ui.ctx());
            let mut chosen = current;
            let options: Vec<(Option<Product>, &str)> =
                std::iter::once((None, "Each app's own colors"))
                    .chain(Product::ALL.map(|product| (Some(product), product.name())))
                    .collect();
            let response = crate::dropdown(ui, "Palette", &mut chosen, &options);
            if chosen != current {
                match save(chosen) {
                    Ok(()) => {
                        crate::theme::apply(ui.ctx(), app, chosen);
                        ui.data_mut(|data| data.remove::<String>(failed));
                    }
                    Err(error) => {
                        let message = format!("Could not save the palette: {error}");
                        ui.data_mut(|data| data.insert_temp(failed, message));
                        ui.ctx().request_repaint();
                    }
                }
            }
            if let Some(error) = ui.data(|data| data.get_temp::<String>(failed)) {
                ui.add_space(metrics::SPACE[0]);
                let _ = Notice::error(&error).show(ui);
            }
            response
        },
    )
}

/// State of a [`shortcut_recorder`].
#[derive(Clone, Copy, Debug, Default)]
pub struct ShortcutRecorder {
    recording: bool,
}

impl ShortcutRecorder {
    pub fn is_recording(&self) -> bool {
        self.recording
    }

    /// Stop recording without a result, for example when settings close.
    pub fn cancel(&mut self) {
        self.recording = false;
    }
}

/// What happened in a [`shortcut_recorder`] this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recording {
    /// The user clicked the field and it now waits for keys.
    Started,
    /// A key was pressed together with Ctrl, Alt or Command.
    Recorded(KeyboardShortcut),
    /// Escape, a click elsewhere or [`ShortcutRecorder::cancel`].
    Cancelled,
}

/// Format a shortcut the way the recorder shows it, such as `Ctrl+Shift+K`.
pub fn format_shortcut(shortcut: &KeyboardShortcut) -> String {
    shortcut.format(&ModifierNames::NAMES, cfg!(target_os = "macos"))
}

/// A field that shows `current` and records a new key combination: click it,
/// press the keys, and it returns [`Recording::Recorded`]. Escape cancels.
/// A combination needs Ctrl, Alt or Command; the app decides which keys it
/// supports. Apps with a global shortcut should suspend it while recording,
/// or the system delivers that combination to the shortcut instead.
pub fn shortcut_recorder(
    ui: &mut Ui,
    recorder: &mut ShortcutRecorder,
    current: &str,
    enabled: bool,
) -> Option<Recording> {
    let palette = crate::palette(ui.ctx());
    let size = vec2(190.0_f32.min(ui.available_width()), CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let mut event = None;
    if enabled && response.clicked() && !recorder.recording {
        recorder.recording = true;
        response.request_focus();
        event = Some(Recording::Started);
    }
    let mut held = Modifiers::NONE;
    if recorder.recording {
        if !enabled || (response.lost_focus() && event.is_none()) {
            recorder.recording = false;
            return Some(Recording::Cancelled);
        }
        response.request_focus();
        // Take every key event so no other control reacts while recording.
        let events = ui.input_mut(|input| {
            held = input.modifiers;
            let keys: Vec<(Key, Modifiers)> = input
                .events
                .iter()
                .filter_map(|event| match event {
                    Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        modifiers,
                        ..
                    } => Some((*key, *modifiers)),
                    // Presses of these come as the commands they stand for.
                    Event::Copy => Some((Key::C, held)),
                    Event::Cut => Some((Key::X, held)),
                    Event::Paste(_) => Some((Key::V, held)),
                    // With nothing to paste, only the release comes.
                    Event::Key {
                        key: Key::V,
                        pressed: false,
                        modifiers,
                        ..
                    } if modifiers.command => Some((Key::V, *modifiers)),
                    _ => None,
                })
                .collect();
            input.events.retain(|event| {
                !matches!(
                    event,
                    Event::Key { .. } | Event::Text(_) | Event::Copy | Event::Cut | Event::Paste(_)
                )
            });
            keys
        });
        for (key, modifiers) in events {
            if key == Key::Escape && modifiers.is_none() {
                recorder.recording = false;
                return Some(Recording::Cancelled);
            }
            if modifiers.ctrl || modifiers.alt || modifiers.mac_cmd || modifiers.command {
                recorder.recording = false;
                response.surrender_focus();
                return Some(Recording::Recorded(KeyboardShortcut::new(modifiers, key)));
            }
        }
        ui.ctx().request_repaint();
    }
    let label = if recorder.recording {
        let names = ModifierNames::NAMES.format(&held, cfg!(target_os = "macos"));
        if names.is_empty() {
            "Press the keys…".to_owned()
        } else {
            format!("{names}+…")
        }
    } else {
        current.to_owned()
    };
    response.widget_info(|| {
        WidgetInfo::labeled(
            WidgetType::Button,
            enabled,
            if recorder.recording {
                "Recording shortcut. Press the keys, or Escape to cancel"
            } else {
                "Shortcut. Click, then press the new keys"
            },
        )
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let stroke = if recorder.recording || response.has_focus() {
            Stroke::new(1.5_f32, palette.accent)
        } else if response.hovered() && enabled {
            Stroke::new(1.0_f32, palette.muted)
        } else {
            Stroke::new(1.0_f32, palette.line)
        };
        painter.rect_filled(rect, RADIUS, palette.bg);
        painter.rect_stroke(rect, RADIUS, stroke, StrokeKind::Inside);
        let color = if !enabled || (recorder.recording && held.is_none()) {
            palette.muted
        } else {
            palette.text
        };
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::TextStyle::Monospace.resolve(ui.style()),
            color,
        );
    }
    if !recorder.recording && enabled {
        response.on_hover_text("Click, then press the new key combination");
    }
    event
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGES: [SettingsPage<'static>; 3] = [
        SettingsPage {
            id: "sources",
            title: "Search sources",
            keywords: &["drives", "folders"],
        },
        SettingsPage {
            id: "storage",
            title: "Index storage",
            keywords: &["move", "compact", "folder"],
        },
        SettingsPage {
            id: "launch",
            title: "Launch and startup",
            keywords: &["shortcut", "sign in"],
        },
    ];

    #[test]
    fn the_list_of_pages_follows_the_keyboard() {
        use crate::control::testing::{SCREEN, context, frame, key};

        let names: Vec<String> = (0..40).map(|number| format!("Page {number}")).collect();
        let pages: Vec<_> = names
            .iter()
            .map(|name| SettingsPage {
                id: name,
                title: name,
                keywords: &[],
            })
            .collect();
        let context = context();
        let mut state = SettingsState::default();
        let mut draw = |events| {
            frame(&context, events, |ui| {
                settings_view(ui, &mut state, &pages, |_, _| {});
            });
        };
        draw(vec![]);
        // The search field and then thirty pages, far below what fits.
        for _ in 0..31 {
            draw(key(egui::Key::Tab));
        }
        // The list glides there.
        for _ in 0..90 {
            draw(vec![]);
        }
        let focused = context.memory(|memory| memory.focused()).unwrap();
        let entry = context.read_response(focused).unwrap();
        assert!(SCREEN.contains_rect(entry.rect), "{:?}", entry.rect);
    }

    #[test]
    fn the_page_follows_the_keyboard_and_not_the_pointer() {
        use crate::control::testing::{SCREEN, context, frame, key};

        let page = [SettingsPage {
            id: "one",
            title: "One",
            keywords: &[],
        }];
        let context = context();
        let mut state = SettingsState::default();
        let mut draw = |events| {
            let mut rects = Vec::new();
            frame(&context, events, |ui| {
                settings_view(ui, &mut state, &page, |ui, _| {
                    rects = (0..60)
                        .map(|number| ui.button(format!("Option {number}")).rect)
                        .collect();
                });
            });
            rects
        };
        let top = draw(vec![])[0].top();
        // The search field, the page in the list, and then forty options.
        for _ in 0..42 {
            draw(key(egui::Key::Tab));
        }
        for _ in 0..90 {
            draw(vec![]);
        }
        let focused = context.memory(|memory| memory.focused()).unwrap();
        let rects = draw(vec![]);
        let option = context.read_response(focused).unwrap().rect;
        assert_eq!(option, rects[39]);
        assert!(SCREEN.contains_rect(option), "{option}");
        assert!(rects[0].top() < top);
        // The wheel can still move it out of view.
        let wheel = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, 5000.0),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
        };
        draw(vec![egui::Event::PointerMoved(option.center()), wheel]);
        for _ in 0..90 {
            draw(vec![]);
        }
        assert_eq!(draw(vec![])[0].top(), top);
    }

    #[test]
    fn the_list_of_pages_is_as_wide_as_its_longest_name() {
        use crate::control::testing::{context, frame};

        let width = |title| {
            let page = [SettingsPage {
                id: "one",
                title,
                keywords: &[],
            }];
            let mut width = 0.0;
            frame(&context(), vec![], |ui| {
                ui.set_width(900.0);
                width = sidebar_width(ui, &[("Group", &page)], false);
            });
            width
        };
        assert_eq!(width("Short"), SIDEBAR_WIDTH);
        let longer = width("A page with a rather long name");
        assert!(longer > SIDEBAR_WIDTH + 10.0 && longer < 300.0, "{longer}");
        // The page beside it keeps its room.
        assert_eq!(width(&"long ".repeat(40)), 300.0);
    }

    #[test]
    fn pages_match_titles_and_keywords_word_by_word() {
        assert!(PAGES[0].matches(""));
        assert!(PAGES[0].matches("SEARCH"));
        assert!(PAGES[0].matches("drive"));
        assert!(PAGES[1].matches("folder compact"));
        assert!(!PAGES[1].matches("folder shortcut"));
        assert!(PAGES[2].matches("short"));
    }

    #[test]
    fn selection_defaults_to_the_first_page() {
        let mut state = SettingsState::default();
        assert_eq!(state.selected(&PAGES).unwrap().id, "sources");
        state.select("launch");
        assert_eq!(state.selected(&PAGES).unwrap().id, "launch");
        state.select("removed");
        assert_eq!(state.selected(&PAGES).unwrap().id, "sources");
        assert_eq!(
            SettingsState::on_page("storage")
                .selected(&PAGES)
                .unwrap()
                .id,
            "storage"
        );
    }

    /// The top of the mark, which is the only `Shape::Vec` in this color.
    fn mark(shape: &Shape, fill: egui::Color32) -> Option<f32> {
        match shape {
            Shape::Vec(parts) => match parts.first() {
                Some(Shape::Rect(back)) if back.fill == fill => Some(back.rect.top()),
                _ => parts.iter().find_map(|part| mark(part, fill)),
            },
            _ => None,
        }
    }

    #[test]
    fn the_mark_glides_from_page_to_page_and_never_leaves() {
        use crate::control::testing::{button, context};

        let context = context();
        context.all_styles_mut(|style| style.animation_time = crate::motion::LENGTH);
        let fill = crate::palette(&context).active;
        let mut state = SettingsState::on_page("launch");
        let mut first = egui::Pos2::ZERO;
        let mut draw = |time, events| {
            let input = egui::RawInput {
                time: Some(time),
                predicted_dt: 0.0,
                events,
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700.0, 500.0))),
                ..Default::default()
            };
            let output = context.run_ui(input, |ui| {
                settings_view(ui, &mut state, &PAGES, |_, _| ());
            });
            let tops: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|clipped| mark(&clipped.shape, fill))
                .collect();
            assert_eq!(tops.len(), 1, "one mark at {time}");
            tops[0]
        };
        draw(0.0, vec![]);
        let low = draw(0.5, vec![]);
        // The first page is two rows further up.
        first.x = 60.0;
        first.y = low - 2.0 * CONTROL_HEIGHT;
        draw(1.0, vec![Event::PointerMoved(first)]);
        draw(1.1, button(first, true));
        assert_eq!(draw(1.2, button(first, false)), low);
        assert_eq!(draw(1.21, vec![]), low);
        let between = draw(1.24, vec![]);
        assert!(between < low, "{between} from {low}");
        let high = draw(2.0, vec![]);
        assert!(between > high && high < low - CONTROL_HEIGHT, "{high}");
    }

    #[test]
    fn a_page_comes_from_the_side_it_is_on_in_the_list() {
        let context = crate::control::testing::context();
        context.all_styles_mut(|style| style.animation_time = crate::motion::LENGTH);
        let mut at = 0.0;
        let mut left = |id: &str, time: f64| {
            at += time;
            let input = egui::RawInput {
                time: Some(at),
                predicted_dt: 0.0,
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700.0, 500.0))),
                ..Default::default()
            };
            let color = egui::Color32::from_rgb(1, 2, 3);
            let mut state = SettingsState::on_page(id);
            let output = context.run_ui(input, |ui| {
                settings_view(ui, &mut state, &PAGES, |ui, _| {
                    let (rect, _) = ui.allocate_exact_size(vec2(50.0, 50.0), Sense::hover());
                    ui.painter().rect_filled(rect, 0, color);
                });
            });
            let mut boxes = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    Shape::Rect(shape) if shape.fill.r() == 1 || shape.fill.a() < 255 => {
                        (shape.rect.width() == 50.0).then_some(shape.rect.left())
                    }
                    _ => None,
                });
            let found = boxes.next();
            assert!(boxes.next().is_none(), "two pages at once");
            found
        };
        left("storage", 0.0);
        let still = left("storage", 1.0).expect("the page is drawn");
        // A new page starts out see-through, so there is nothing to see yet.
        assert_eq!(left("launch", 1.0), None);
        let coming = left("launch", 0.05).expect("the page is drawn");
        assert!(still < coming && coming < still + FAR, "{coming}");
        assert_eq!(left("launch", 1.0), Some(still));
        left("sources", 1.0);
        let coming = left("sources", 0.05).expect("the page is drawn");
        assert!(still - FAR < coming && coming < still, "{coming}");
        assert_eq!(left("sources", 1.0), Some(still));
    }

    #[test]
    fn a_page_that_is_opened_from_elsewhere_comes_into_view() {
        let ids: Vec<_> = (0..40).map(|at| format!("page {at}")).collect();
        let page = |id| SettingsPage {
            id,
            title: id,
            keywords: &[],
        };
        let pages: Vec<_> = ids.iter().map(|id| page(id)).collect();
        let context = crate::control::testing::context();
        let mut at = 0.0;
        let mut top = |id: &str, frames: usize, time: f64| {
            let mut state = SettingsState::on_page(id);
            let mut found = None;
            for _ in 0..frames {
                at += time;
                let input = egui::RawInput {
                    time: Some(at),
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(700.0, 500.0))),
                    ..Default::default()
                };
                let output = context.run_ui(input, |ui| {
                    settings_view(ui, &mut state, &pages, |_, _| ());
                });
                let fill = crate::palette(&context).active;
                found = output
                    .shapes
                    .iter()
                    .find_map(|clipped| mark(&clipped.shape, fill));
            }
            found.expect("the mark is drawn")
        };
        // The whole row is on the screen.
        let lowest = 500.0 - CONTROL_HEIGHT;
        for id in ["page 39", "page 0", "page 20"] {
            let top = top(id, 40, 0.1);
            assert!((40.0..=lowest).contains(&top), "{id} at {top}");
        }
        // Without animations it is there at once.
        crate::motion::set(&context, false);
        for id in ["page 39", "page 0"] {
            let top = top(id, 3, 0.01);
            assert!((40.0..=lowest).contains(&top), "{id} at {top}");
        }
    }

    #[test]
    fn copy_cut_and_paste_can_be_recorded() {
        let released = Event::Key {
            key: Key::V,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        for (event, key) in [
            (Event::Copy, Key::C),
            (Event::Cut, Key::X),
            (Event::Paste("text".into()), Key::V),
            (released, Key::V),
        ] {
            let context = egui::Context::default();
            let mut recorder = ShortcutRecorder { recording: true };
            let mut frame = |events| {
                let mut result = None;
                let input = egui::RawInput {
                    modifiers: Modifiers::COMMAND,
                    events,
                    ..Default::default()
                };
                let _ = context.run_ui(input, |ui| {
                    result = result.or(shortcut_recorder(ui, &mut recorder, "", true));
                });
                result
            };
            assert_eq!(frame(vec![]), None);
            let expected = KeyboardShortcut::new(Modifiers::COMMAND, key);
            assert_eq!(frame(vec![event]), Some(Recording::Recorded(expected)));
        }
    }

    #[test]
    fn shortcuts_are_formatted_with_full_modifier_names() {
        let shortcut = KeyboardShortcut::new(Modifiers::CTRL | Modifiers::SHIFT, Key::K);
        #[cfg(not(target_os = "macos"))]
        assert_eq!(format_shortcut(&shortcut), "Ctrl+Shift+K");
        #[cfg(target_os = "macos")]
        assert!(format_shortcut(&shortcut).ends_with('K'));
    }

    #[test]
    fn a_filter_selects_a_matching_page_and_hides_unrelated_controls() {
        for product in [
            crate::Product::SearchWiz,
            crate::Product::SpaceWiz,
            crate::Product::ZipWiz,
        ] {
            let context = egui::Context::default();
            crate::configure_product_local(&context, product);
            let mut state = SettingsState::default();
            for (query, expected) in [
                ("compact FOLDER", Some("storage")),
                ("unmatched", None),
                ("", Some("storage")),
                ("shortcut", Some("launch")),
            ] {
                state.query = query.to_owned();
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(520., 320.))),
                    ..Default::default()
                };
                let _ = context.run_ui(input, |ui| {
                    let drawn = settings_view(ui, &mut state, &PAGES, |_, id| id.to_owned());
                    assert_eq!(drawn.as_deref(), expected);
                    assert!(ui.min_rect().width() <= 521.0, "{:?}", ui.min_rect());
                });
            }
        }
    }

    #[test]
    fn find_shortcut_then_arrow_keys_navigate_the_filtered_list() {
        let context = egui::Context::default();
        let mut state = SettingsState::default();
        let key = |key, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let mut frame = |events| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut shown = None;
            let _ = context.run_ui(input, |ui| {
                shown = settings_view(ui, &mut state, &PAGES, |_, id| id.to_owned());
            });
            shown
        };
        frame(vec![]);
        frame(vec![key(Key::F, Modifiers::COMMAND)]);
        assert_eq!(
            frame(vec![Event::Text("folder".into())]).as_deref(),
            Some("sources")
        );
        assert_eq!(
            frame(vec![key(Key::ArrowDown, Modifiers::NONE)]).as_deref(),
            Some("storage")
        );
        assert_eq!(
            frame(vec![key(Key::ArrowUp, Modifiers::NONE)]).as_deref(),
            Some("sources")
        );
        assert_eq!(state.query(), "folder");
    }

    #[test]
    fn typing_a_page_name_selects_that_page_before_others_that_mention_it() {
        const APPS: [SettingsPage<'static>; 2] = [
            SettingsPage {
                id: "themes",
                title: "Themes",
                keywords: &["colors of apps"],
            },
            SettingsPage {
                id: "apps",
                title: "Apps",
                keywords: &["default startup"],
            },
        ];
        let context = egui::Context::default();
        let mut state = SettingsState::default();
        let mut frame = |events| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut shown = None;
            let _ = context.run_ui(input, |ui| {
                shown = settings_view(ui, &mut state, &APPS, |_, id| id.to_owned());
            });
            shown
        };
        frame(vec![]);
        frame(vec![Event::Key {
            key: Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }]);
        let type_text = |text: &str| vec![Event::Text(text.to_owned())];
        assert_eq!(frame(type_text("colors")).as_deref(), Some("themes"));
        let clear = |_| Event::Key {
            key: Key::Backspace,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        frame((0..6).map(clear).collect());
        assert_eq!(frame(type_text("app")).as_deref(), Some("apps"));
    }

    #[test]
    fn sidebar_and_card_frame_their_contents_at_narrow_and_regular_widths() {
        use crate::control::testing::{context, frame_at};

        for (width, pictures) in [(360.0, false), (600.0, true)] {
            let context = context();
            let palette = crate::palette(&context);
            let mut state = SettingsState::default();
            let mut draw = |ui: &mut Ui| {
                ui.set_width(width);
                let groups = [("", PAGES.as_slice())];
                let mut view = SettingsView::new(&groups);
                if pictures {
                    view = view.pictures(&|_, _, _| {});
                }
                view.show(ui, &mut state, |ui, id| {
                    settings_card(ui, "Card", Some("Description"), |ui| ui.label(id).rect)
                })
            };
            let (control, output) = frame_at(&context, None, vec![], &mut draw);
            let mut panels = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    Shape::Rect(panel)
                        if panel.corner_radius == CornerRadius::same(metrics::PANEL_CORNER)
                            && panel.stroke == Stroke::new(tokens::LINE_THIN, palette.line) =>
                    {
                        Some(panel)
                    }
                    _ => None,
                });
            let sidebar = panels.next().expect("sidebar");
            let card = panels.next().expect("settings card");
            assert_eq!(sidebar.fill, palette.bg);
            assert_eq!(card.fill, palette.surface);
            assert!(sidebar.rect.right() < card.rect.left());
            assert!(card.rect.right() <= width + 1.0, "{:?}", card.rect);
            assert!(card.rect.contains_rect(control.expect("selected page")));

            crate::theme::apply_settings_borders(&context, false);
            let (flat_control, flat) = frame_at(&context, None, vec![], &mut draw);
            assert_eq!(flat_control, control);
            for panel in [sidebar, card] {
                assert!(!flat.shapes.iter().any(|part| {
                    matches!(&part.shape, Shape::Rect(shape)
                        if shape.rect == panel.rect
                        && (shape.fill != egui::Color32::TRANSPARENT || !shape.stroke.is_empty()))
                }));
            }
            crate::theme::apply_settings_borders(&context, true);
            let (restored, _) = frame_at(&context, None, vec![], &mut draw);
            assert_eq!(restored, control);
        }
    }

    /// The settings window with the middle of the named button, if there is one.
    struct Open {
        context: Context,
        keep: bool,
        busy: bool,
    }

    impl Open {
        fn new(keep: bool, busy: bool) -> Self {
            let open = Self {
                context: crate::control::testing::context(),
                keep,
                busy,
            };
            for _ in 0..3 {
                assert!(!open.frame(vec![]));
            }
            open
        }

        fn draw(&self, ui: &mut Ui) -> bool {
            SettingsWindow::new()
                .size(660.0, 390.0)
                .footer("Changes apply right away.")
                .keep_open(self.keep)
                .busy(self.busy)
                .show(ui.ctx(), |ui| {
                    settings_view(ui, &mut SettingsState::default(), &PAGES, |_, _| {});
                })
        }

        fn frame(&self, events: Vec<Event>) -> bool {
            crate::control::testing::frame(&self.context, events, |ui| self.draw(ui))
        }

        fn output(&self) -> egui::FullOutput {
            use crate::control::testing::frame_at;
            frame_at(&self.context, None, vec![], |ui| self.draw(ui)).1
        }

        fn click(&self, at: egui::Pos2) -> bool {
            crate::control::testing::click(&self.context, at, |ui| self.draw(ui))
        }

        fn place(&self, label: &str) -> egui::Pos2 {
            let bounds = crate::control::testing::node(&self.output(), label)
                .bounds()
                .expect("a place");
            let scale = f64::from(self.context.pixels_per_point());
            egui::pos2(
                ((bounds.x0 + bounds.x1) * 0.5 / scale) as f32,
                ((bounds.y0 + bounds.y1) * 0.5 / scale) as f32,
            )
        }
    }

    #[test]
    fn the_settings_window_closes_by_button_escape_and_outside_unless_told_not_to() {
        use crate::control::testing::{SCREEN, key};

        for (keep, busy, outside, button) in [
            (false, false, true, true),
            (true, false, false, true),
            (false, true, false, false),
        ] {
            let open = Open::new(keep, busy);
            assert_eq!(open.frame(key(Key::Escape)), outside);
            open.frame(vec![]);
            assert_eq!(open.click(egui::pos2(3.0, 3.0)), outside);
            let close = open.place("Close");
            assert!(SCREEN.contains(close), "{close:?}");
            assert_eq!(open.click(close), button);
            for label in ["Settings", "Changes apply right away."] {
                assert!(SCREEN.contains(open.place(label)), "{label}");
            }
        }
    }

    #[test]
    fn the_words_of_the_close_button_end_where_the_contents_do() {
        let open = Open::new(false, false);
        let close = crate::control::testing::node(&open.output(), "Close")
            .bounds()
            .expect("a place");
        let area = open
            .context
            .memory(|memory| memory.area_rect(Id::new("wiz_settings_window")))
            .expect("a window");
        let edge = area.right() - metrics::CARD_PADDING - 1.0;
        let end = close.x1 as f32 / open.context.pixels_per_point() - metrics::ACTION_PADDING;
        assert!((end - edge).abs() <= 1.0, "{end} and {edge}");
    }

    #[test]
    fn escape_in_the_search_field_clears_it_before_it_closes_the_window() {
        use crate::control::testing::{context, frame, key};

        let context = context();
        let mut state = SettingsState {
            query: "short".into(),
            ..SettingsState::default()
        };
        let mut draw = |ui: &mut Ui| {
            let close = SettingsWindow::new().show(ui.ctx(), |ui| {
                settings_view(ui, &mut state, &PAGES, |_, _| {});
            });
            (close, state.query().to_owned())
        };
        for _ in 0..3 {
            frame(&context, vec![], &mut draw);
        }
        frame(&context, key(Key::Tab), &mut draw);
        frame(&context, key(Key::Tab), &mut draw);
        let command_f = vec![Event::Key {
            key: Key::F,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }];
        frame(&context, command_f, &mut draw);
        frame(&context, vec![], &mut draw);
        for expected in [(false, ""), (false, ""), (true, "")] {
            let (close, query) = frame(&context, key(Key::Escape), &mut draw);
            assert_eq!((close, query.as_str()), expected);
            frame(&context, vec![], &mut draw);
        }
    }

    #[test]
    fn a_small_window_makes_the_settings_window_smaller() {
        for (width, height) in [(420.0, 320.0), (900.0, 700.0)] {
            let context = crate::control::testing::context();
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, height))),
                ..Default::default()
            };
            for _ in 0..3 {
                let _ = context.run_ui(input.clone(), |ui| {
                    SettingsWindow::new().footer("Saved.").show(ui.ctx(), |ui| {
                        settings_view(ui, &mut SettingsState::default(), &PAGES, |_, _| {});
                    });
                });
            }
            let area = context
                .memory(|memory| memory.area_rect(Id::new("wiz_settings_window")))
                .expect("a window");
            assert!(area.width() <= width && area.height() <= height, "{area:?}");
            assert!(area.width() > width.min(720.0) - 80.0, "{area:?}");
        }
    }

    #[test]
    fn the_settings_window_takes_the_keyboard_from_what_is_behind() {
        use crate::control::testing::{context, frame, key};

        let context = context();
        frame(&context, vec![], |ui| ui.button("Behind").request_focus());
        let behind = context.memory(|memory| memory.focused());
        let mut draw = |ui: &mut Ui| {
            let _ = ui.button("Behind");
            SettingsWindow::new().show(ui.ctx(), |ui| {
                settings_view(ui, &mut SettingsState::default(), &PAGES, |_, _| {});
            })
        };
        for _ in 0..3 {
            frame(&context, vec![], &mut draw);
        }
        frame(&context, key(Key::Tab), &mut draw);
        frame(&context, vec![], &mut draw);
        let focused = context.memory(|memory| memory.focused());
        assert!(focused.is_some() && focused != behind);
    }

    #[test]
    fn a_chosen_palette_is_saved_and_a_failure_is_said() {
        use crate::control::testing::{context, frame, frame_at, key, node};

        for fails in [false, true] {
            let context = context();
            let saved = std::cell::Cell::new(None);
            let mut draw = |ui: &mut Ui| {
                palette_card_with(ui, Product::WatchWiz, |chosen| {
                    saved.set(chosen);
                    if fails {
                        Err(io::Error::other("the disk is full"))
                    } else {
                        Ok(())
                    }
                })
            };
            frame(&context, vec![], &mut draw).request_focus();
            frame(&context, vec![], &mut draw);
            for press in [Key::Enter, Key::ArrowDown, Key::Enter] {
                frame(&context, key(press), &mut draw);
                frame(&context, vec![], &mut draw);
            }
            assert_eq!(saved.get(), Some(Product::CoreWiz));
            let message = "Error: Could not save the palette: the disk is full";
            let output = frame_at(&context, None, vec![], &mut draw).1;
            if fails {
                node(&output, message);
                assert_eq!(crate::theme::selected(&context), None);
            } else {
                assert_eq!(crate::theme::selected(&context), Some(Product::CoreWiz));
            }
        }
    }
}
