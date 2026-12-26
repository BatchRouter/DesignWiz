//! On X11 a see-through window draws its own shadow and tells the window
//! manager how wide it is, as GTK apps do. On Wayland no app can say so with
//! winit, so there is no shadow of ours there.

use std::sync::OnceLock;

use x11rb::{
    connection::Connection,
    protocol::{
        shape::{self, ConnectionExt as _},
        xproto::{AtomEnum, ClipOrdering, ConnectionExt as _, PropMode, Rectangle},
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

use crate::frame::{Cut, Known, Wanted};

x11rb::atom_manager! {
    Atoms: AtomsCookie {
        _NET_SUPPORTED,
        _NET_CLIENT_LIST,
        _NET_WM_PID,
        _GTK_FRAME_EXTENTS,
    }
}

struct Server {
    connection: RustConnection,
    atoms: Atoms,
    root: u32,
    /// Something blends the windows, so that they can be see-through.
    blends: bool,
    /// The window manager knows windows with a shadow of their own.
    shadows: bool,
}

/// Found out once. A desktop does not change these while an app runs.
fn server() -> Option<&'static Server> {
    static SERVER: OnceLock<Option<Server>> = OnceLock::new();
    SERVER
        .get_or_init(|| {
            if wayland() {
                return None;
            }
            connect().ok()
        })
        .as_ref()
}

/// The same question as in winit.
fn wayland() -> bool {
    ["WAYLAND_DISPLAY", "WAYLAND_SOCKET"]
        .into_iter()
        .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

fn connect() -> Result<Server, Box<dyn std::error::Error>> {
    let (connection, screen) = x11rb::connect(None)?;
    let atoms = Atoms::new(&connection)?.reply()?;
    let root = connection.setup().roots[screen].root;
    let owner = connection
        .intern_atom(false, format!("_NET_WM_CM_S{screen}").as_bytes())?
        .reply()?
        .atom;
    let blends = connection.get_selection_owner(owner)?.reply()?.owner != x11rb::NONE;
    let supported = numbers(&connection, root, atoms._NET_SUPPORTED, AtomEnum::ATOM);
    let shadows = blends && supported.contains(&atoms._GTK_FRAME_EXTENTS);
    Ok(Server {
        connection,
        atoms,
        root,
        blends,
        shadows,
    })
}

fn numbers(connection: &RustConnection, window: u32, name: u32, kind: AtomEnum) -> Vec<u32> {
    connection
        .get_property(false, window, name, kind, 0, 4096)
        .ok()
        .and_then(|cookie| cookie.reply().ok())
        .and_then(|reply| reply.value32().map(Iterator::collect))
        .unwrap_or_default()
}

pub(crate) struct Window(u32);

impl Window {
    /// Also finds a window that is not shown yet and one inside the frame of a
    /// window manager.
    pub(crate) fn find(known: Known<'_>) -> Option<Self> {
        let server = server()?;
        let place = known.place?;
        let connection = &server.connection;
        let mut all = numbers(
            connection,
            server.root,
            server.atoms._NET_CLIENT_LIST,
            AtomEnum::WINDOW,
        );
        if let Some(tree) = connection
            .query_tree(server.root)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
        {
            all.extend(tree.children);
        }
        all.into_iter()
            .filter(|window| !known.taken.contains(&(*window as usize)))
            .find(|window| server.is_ours(*window) && server.is_at(*window, place))
            .map(Self)
    }

    pub(crate) fn id(&self) -> usize {
        self.0 as usize
    }

    pub(crate) fn apply(&self, wanted: &Wanted) -> Cut {
        let Some(server) = server() else {
            return Cut::Nobody;
        };
        // A lost connection shows in the window itself, and it ends the app.
        if server.shadows {
            let _ = server.tell(self.0, wanted);
        }
        before_found()
    }
}

impl Server {
    fn is_ours(&self, window: u32) -> bool {
        let kind = AtomEnum::CARDINAL;
        numbers(&self.connection, window, self.atoms._NET_WM_PID, kind) == [std::process::id()]
    }

    /// egui counts in points, so the last pixel can be lost on the way.
    fn is_at(&self, window: u32, place: egui::Rect) -> bool {
        let found = || -> Result<egui::Rect, x11rb::errors::ReplyError> {
            let size = self.connection.get_geometry(window)?;
            let corner = self
                .connection
                .translate_coordinates(window, self.root, 0, 0)?;
            let (size, corner) = (size.reply()?, corner.reply()?);
            Ok(egui::Rect::from_min_size(
                egui::pos2(corner.dst_x.into(), corner.dst_y.into()),
                egui::vec2(size.width.into(), size.height.into()),
            ))
        };
        found().is_ok_and(|found| {
            let (one, other) = (found.min - place.min, found.max - place.max);
            one.abs().max_elem() <= 2.0 && other.abs().max_elem() <= 2.0
        })
    }

    /// How wide the shadow is, and that a click on it is for what is below.
    fn tell(&self, window: u32, wanted: &Wanted) -> Result<(), Box<dyn std::error::Error>> {
        let room = wanted.room;
        self.connection.change_property32(
            PropMode::REPLACE,
            window,
            self.atoms._GTK_FRAME_EXTENTS,
            AtomEnum::CARDINAL,
            &[room; 4],
        )?;
        let inner = |side: u32| u16::try_from(side.saturating_sub(2 * room)).unwrap_or(u16::MAX);
        let area = Rectangle {
            x: i16::try_from(room)?,
            y: i16::try_from(room)?,
            width: inner(wanted.size[0]),
            height: inner(wanted.size[1]),
        };
        self.connection.shape_rectangles(
            shape::SO::SET,
            shape::SK::INPUT,
            ClipOrdering::UNSORTED,
            window,
            0,
            0,
            &[area],
        )?;
        self.connection.flush()?;
        Ok(())
    }
}

pub(crate) fn before_found() -> Cut {
    if wayland() || server().is_some_and(|server| server.blends) {
        Cut::Us
    } else {
        Cut::Nobody
    }
}

pub(crate) fn room() -> bool {
    server().is_some_and(|server| server.shadows)
}
