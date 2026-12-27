//! The controls that several apps drew themselves, with words from those apps.
//! They work: nothing here is saved.

use eframe::egui::{self, Align, Id, Layout, RichText, Ui, vec2};
use wiz_ui::settings::palette_card_with;
use wiz_ui::{
    Column, Empty, Icon, Notice, NoticeAnswer, Product, SearchField, card, metrics, sort_header,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Name,
    Kind,
    Size,
    Modified,
}

const FILES: [(&str, &str, &str, &str); 3] = [
    ("Photos", "Folder", "412 MB", "2026-11-02"),
    ("invoice-october.pdf", "PDF", "88 kB", "2026-10-31"),
    ("notes.txt", "TXT", "2 kB", "2026-09-14"),
];

pub struct Shared {
    empty: String,
    words: String,
    focused: String,
    /// Frames in which the third field still asks for the keyboard.
    asking: u8,
    notices: [bool; 4],
    sorted: Sort,
    ascending: bool,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            empty: String::new(),
            words: "firefox".to_owned(),
            focused: "report".to_owned(),
            asking: 4,
            notices: [true; 4],
            sorted: Sort::Name,
            ascending: true,
        }
    }
}

fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(metrics::SPACE[2]);
    let color = wiz_ui::palette(ui.ctx()).muted;
    ui.label(RichText::new(text).small().color(color));
}

impl Shared {
    pub fn show(&mut self, ui: &mut Ui) {
        ui.set_max_width(ui.available_width().min(720.0));
        self.search(ui);
        self.notices(ui);
        self.cards(ui);
    }

    /// The page with what stands where there is nothing yet, and a table.
    pub fn places(&mut self, ui: &mut Ui) {
        ui.set_max_width(ui.available_width().min(720.0));
        self.empty_pages(ui);
        self.table(ui);
    }

    fn search(&mut self, ui: &mut Ui) {
        heading(ui, "Search field: empty, with words, with the keyboard");
        let hint = "Search apps or publishers";
        ui.add(SearchField::new(&mut self.empty, hint).shortcut());
        ui.add(SearchField::new(&mut self.words, "Search name or PID"));
        let id = Id::new("gallery_search");
        if self.asking > 0 {
            self.asking -= 1;
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        ui.add(SearchField::new(&mut self.focused, "Search for a file or folder").id(id));
    }

    fn notices(&mut self, ui: &mut Ui) {
        heading(ui, "Notices");
        let [error, warning, info, success] = &mut self.notices;
        if *error {
            let notice = Notice::error("Cannot save the palette: access is denied.");
            if notice.dismissible().show(ui).is_some() {
                *error = false;
            }
        }
        if *warning {
            let notice = Notice::warning(
                "Writing erases everything on the drive. Copy what you want to keep to \
                 another one first.",
            );
            let _ = notice.show(ui);
        }
        if *info {
            let notice = Notice::info("2 selected members are outside this filter.");
            if notice.action("Clear filter").show(ui).is_some() {
                *info = false;
            }
        }
        if *success {
            let notice = Notice::success("Archive created: holiday-photos.zwz");
            let answer = notice.action("Show in folder").dismissible().show(ui);
            if answer == Some(NoticeAnswer::Dismiss) {
                *success = false;
            }
        }
        let notice = Notice::warning("The last update did not finish.");
        let _ = notice
            .action("Put it back")
            .second_action("Delete it")
            .show(ui);
        let _ = Notice::info("Compact: the icon and the words, without a box.")
            .compact()
            .show(ui);
        let long = "Compact, on one line: a message that is too long for its row is cut \
                    off and shows whole in a tooltip when the pointer rests on it.";
        let _ = Notice::warning(long).compact().one_line().show(ui);
        if self.notices != [true; 4] && ui.button("Show the notices again").clicked() {
            self.notices = [true; 4];
        }
    }

    fn cards(&mut self, ui: &mut Ui) {
        heading(ui, "Cards, one of them chooses the palette");
        card(ui, Some("Files to check"), |ui| {
            ui.add(egui::Label::new("Drop files or folders here, or choose them.").wrap());
        });
        card(ui, None, |ui| {
            ui.add(egui::Label::new("A card without a heading.").wrap());
        });
        palette_card_with(ui, crate::PRODUCT, |_: Option<Product>| Ok(()));
    }

    fn empty_pages(&mut self, ui: &mut Ui) {
        heading(ui, "Empty, with two buttons and while loading");
        // In an app it has the whole page; here each one gets a part of it.
        let part = |ui: &mut Ui, height: f32, contents: &mut dyn FnMut(&mut Ui)| {
            card(ui, None, |ui| {
                let size = vec2(ui.available_width(), height);
                ui.allocate_ui(size, |ui| {
                    ui.set_min_size(size);
                    contents(ui);
                });
            });
        };
        part(ui, 260.0, &mut |ui| {
            let _ = Empty::new(
                Icon::Archive,
                "Drop files or folders here",
                "Drop one archive to open it, or source files to create an archive.",
            )
            .button("Open archive…")
            .main_button("Create archive…")
            .takes_files()
            .show_buttons(ui);
        });
        // As it looks while files are dragged over the window.
        ui.input_mut(|input| input.raw.hovered_files.push(Default::default()));
        part(ui, 150.0, &mut |ui| {
            let _ = Empty::new(Icon::Folder, "Drop the folder", "To look through it.")
                .takes_files()
                .show(ui);
        });
        ui.input_mut(|input| input.raw.hovered_files.clear());
        part(ui, 150.0, &mut |ui| {
            let _ = Empty::new(Icon::Folder, "Reading the folder", "This takes a moment.")
                .loading()
                .show(ui);
        });
    }

    fn table(&mut self, ui: &mut Ui) {
        heading(ui, "Sort header");
        let width = ui.available_width();
        // As the apps do: the last column goes in a narrow window.
        let modified = if width >= 520.0 { 130.0 } else { 0.0 };
        let (kind, size) = (80.0, 90.0);
        let name = width - kind - size - modified;
        let columns = [
            Column::new(Sort::Name, "Name", name),
            Column::new(Sort::Kind, "Type", kind),
            Column::new(Sort::Size, "Size", size).right(),
            Column::new(Sort::Modified, "Modified", modified),
        ];
        ui.spacing_mut().item_spacing.y = 0.0;
        if let Some(column) = sort_header(ui, &columns, self.sorted, self.ascending) {
            self.ascending = column != self.sorted || !self.ascending;
            self.sorted = column;
        }
        for (file, type_, bytes, date) in FILES {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (column, text, right) in [
                    (name, file, false),
                    (kind, type_, false),
                    (size, bytes, true),
                    (modified, date, false),
                ] {
                    if column <= 0.0 {
                        continue;
                    }
                    let layout = if right {
                        Layout::right_to_left(Align::Center)
                    } else {
                        Layout::left_to_right(Align::Center)
                    };
                    ui.allocate_ui_with_layout(vec2(column, 28.0), layout, |ui| {
                        ui.set_min_size(vec2(column, 28.0));
                        ui.add_space(metrics::SPACE[1]);
                        ui.add(egui::Label::new(text).truncate());
                    });
                }
            });
        }
    }
}
