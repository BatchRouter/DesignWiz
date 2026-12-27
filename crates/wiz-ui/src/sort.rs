//! The names above the columns of a table, which also sort it.

use egui::{Align2, Rect, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, WidgetType, pos2, vec2};

use crate::control::{self, RADIUS, Touch};
use crate::{CONTROL_HEIGHT, fonts, metrics};

/// Before and after the name in its column.
const PAD: f32 = metrics::SPACE[1];
/// Room for the mark that says which way, with the space beside it.
const MARK: f32 = 16.0;

/// One column of a [`sort_header`]. `width` is the app's, so that the rows
/// below line up; a column without width is left out.
#[derive(Clone, Copy, Debug)]
pub struct Column<'a, K> {
    key: Option<K>,
    title: &'a str,
    width: f32,
    right: bool,
}

impl<'a, K> Column<'a, K> {
    /// A column the table can be sorted by.
    pub fn new(key: K, title: &'a str, width: f32) -> Self {
        Self {
            key: Some(key),
            title,
            width,
            right: false,
        }
    }

    /// A column that only has a name.
    pub fn plain(title: &'a str, width: f32) -> Self {
        Self {
            key: None,
            title,
            width,
            right: false,
        }
    }

    /// Sets the name at the right end, above numbers.
    pub fn right(mut self) -> Self {
        self.right = true;
        self
    }
}

/// The header of a table that is sorted by `sorted`, smallest first when
/// `ascending`. Returns the column that was clicked: the app sorts, and turns
/// the order around when it is the same one.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use wiz_ui::{Column, sort_header};
/// #[derive(Clone, Copy, PartialEq)]
/// enum Sort {
///     Name,
///     Size,
/// }
/// let (mut sorted, mut ascending) = (Sort::Name, true);
/// let columns = [
///     Column::new(Sort::Name, "Name", 240.0),
///     Column::new(Sort::Size, "Size", 90.0).right(),
/// ];
/// if let Some(column) = sort_header(ui, &columns, sorted, ascending) {
///     ascending = column != sorted || !ascending;
///     sorted = column;
/// }
/// # });
/// ```
pub fn sort_header<K: Copy + PartialEq>(
    ui: &mut Ui,
    columns: &[Column<'_, K>],
    sorted: K,
    ascending: bool,
) -> Option<K> {
    let palette = crate::palette(ui.ctx());
    let total: f32 = columns.iter().map(|column| column.width.max(0.0)).sum();
    let (rect, _) = ui.allocate_exact_size(vec2(total, CONTROL_HEIGHT), Sense::hover());
    ui.painter().rect_filled(rect, RADIUS, palette.surface);

    let mut clicked = None;
    let mut left = rect.left();
    for (index, column) in columns.iter().enumerate() {
        if column.width <= 0.0 {
            continue;
        }
        let cell = Rect::from_min_size(pos2(left, rect.top()), vec2(column.width, rect.height()));
        left = cell.right();
        let chosen = column.key == Some(sorted);
        let sense = if column.key.is_some() {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = ui.interact(cell, ui.id().with(("wiz_sort", index)), sense);
        response.widget_info(|| {
            if column.key.is_none() {
                return WidgetInfo::labeled(WidgetType::Label, true, column.title);
            }
            let order = match (chosen, ascending) {
                (false, _) => "",
                (true, true) => ", ascending",
                (true, false) => ", descending",
            };
            let label = format!("Sort by {}{order}", column.title);
            WidgetInfo::selected(WidgetType::Button, ui.is_enabled(), chosen, label)
        });
        let near = column.key.is_some() && (response.hovered() || response.has_focus());
        let touch = Touch::of(ui, &response, near);
        let painter = ui.painter();
        let clear = egui::Color32::TRANSPARENT;
        painter.rect_filled(
            cell,
            RADIUS,
            touch.color(clear, palette.hover, palette.active),
        );
        if response.has_focus() {
            control::focus_ring(painter, cell.shrink(2.5), &palette);
        }

        let room = column.width - 2.0 * PAD - if chosen { MARK } else { 0.0 };
        let title = control::line(ui, column.title, metrics::CAPTION, fonts::LABEL, room);
        let (size, elided) = (title.size(), title.elided);
        let color = if chosen {
            palette.accent
        } else {
            palette.muted
        };
        let x = if column.right {
            cell.right() - PAD - size.x
        } else {
            cell.left() + PAD
        };
        painter
            .with_clip_rect(cell)
            .galley(pos2(x, cell.center().y - size.y * 0.5), title, color);
        if chosen {
            // On the inner side of the name, pointing up for smallest first.
            let middle = if column.right {
                x - MARK * 0.5
            } else {
                x + size.x + MARK * 0.5
            };
            let at = Align2::CENTER_CENTER
                .anchor_size(pos2(middle, cell.center().y), Vec2::new(8.0, 4.0));
            let (ends, point) = if ascending {
                (at.bottom(), at.top())
            } else {
                (at.top(), at.bottom())
            };
            let line = vec![
                pos2(at.left(), ends),
                pos2(at.center().x, point),
                pos2(at.right(), ends),
            ];
            let mark = Shape::line(line, Stroke::new(1.5_f32, color));
            painter.with_clip_rect(cell).add(mark);
        }

        if column.key.is_some() {
            if response.clicked() {
                clicked = column.key;
            }
            let hint = format!("Sort by {}", column.title);
            crate::tooltip(response, &hint);
        } else if elided {
            crate::tooltip(response, column.title);
        }
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::testing::{click, context, frame, frame_at, key, node, rests};
    use crate::{Look, Product, palette::contrast};
    use egui::Key;

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum By {
        Name,
        Size,
    }

    fn draw(ui: &mut Ui, ascending: bool) -> Option<By> {
        let columns = [
            Column::new(By::Name, "Name", 200.0),
            Column::plain("Status", 80.0),
            Column::new(By::Size, "Size", 90.0).right(),
            Column::plain("Hidden", 0.0),
        ];
        sort_header(ui, &columns, By::Name, ascending)
    }

    #[test]
    fn it_says_which_way_the_sorted_column_goes() {
        for (ascending, name) in [
            (true, "Sort by Name, ascending"),
            (false, "Sort by Name, descending"),
        ] {
            let context = context();
            let output = frame_at(&context, None, vec![], |ui| draw(ui, ascending)).1;
            node(&output, name);
            node(&output, "Sort by Size");
            node(&output, "Status");
            let nodes = output
                .platform_output
                .accesskit_update
                .expect("nodes")
                .nodes;
            assert!(!nodes.iter().any(|(_, node)| node.label() == Some("Hidden")));
        }
    }

    #[test]
    fn a_click_and_the_keyboard_give_the_column() {
        let context = context();
        let mut table = |ui: &mut Ui| draw(ui, true);
        let at = pos2(8.0 + 200.0 + 80.0 + 40.0, 8.0 + 16.0);
        frame(&context, vec![], &mut table);
        assert_eq!(click(&context, at, &mut table), Some(By::Size));
        let status = pos2(8.0 + 240.0, at.y);
        assert_eq!(click(&context, status, &mut table), None);

        let context = self::context();
        frame(&context, vec![], &mut table);
        for expected in [By::Name, By::Size] {
            frame(&context, key(Key::Tab), &mut table);
            frame(&context, vec![], &mut table);
            assert_eq!(frame(&context, key(Key::Enter), &mut table), Some(expected));
        }
    }

    #[test]
    fn its_names_can_be_read_in_every_look() {
        for product in Product::ALL {
            for light in [false, true] {
                for contrasting in [false, true] {
                    let look = Look {
                        light,
                        contrast: contrasting,
                        ..Look::default()
                    };
                    let palette = look.palette(product);
                    for ground in [palette.surface, palette.hover] {
                        for color in [palette.muted, palette.accent] {
                            let found = contrast(color, ground);
                            assert!(found >= 4.5, "{product:?} {light} {contrasting}: {found}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn at_rest_it_asks_for_nothing() {
        let context = context();
        assert!(rests(&context, |ui| {
            draw(ui, true);
        }));
    }
}
