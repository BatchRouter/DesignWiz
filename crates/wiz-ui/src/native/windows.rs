//! Windows 11 cuts the corners and draws the shadow. Windows 10 has neither
//! setting and says so, and the window stays square there.

use windows_sys::Win32::{
    Foundation::{HWND, LPARAM},
    Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
        DWMWCP_ROUND, DWMWCP_ROUNDSMALL, DwmSetWindowAttribute,
    },
    System::Threading::GetCurrentThreadId,
    UI::WindowsAndMessaging::{EnumThreadWindows, GetWindowTextW},
};
use windows_sys::core::BOOL;

use crate::frame::{Corners, Cut, Known, Wanted};

pub(crate) struct Window(HWND);

// Only its number is kept, and Windows takes it from every thread.
unsafe impl Send for Window {}
unsafe impl Sync for Window {}

struct Search<'a> {
    title: Vec<u16>,
    taken: &'a [usize],
    found: Option<HWND>,
}

unsafe extern "system" fn visit(window: HWND, search: LPARAM) -> BOOL {
    // SAFETY: `find` passes its own search and waits for the end of the visits.
    let search = unsafe { &mut *(search as *mut Search<'_>) };
    let mut title = [0; 256];
    // SAFETY: the length is that of the buffer.
    let length = unsafe { GetWindowTextW(window, title.as_mut_ptr(), title.len() as i32) };
    let title = &title[..length.max(0) as usize];
    if title == search.title && !search.taken.contains(&(window as usize)) {
        search.found = Some(window);
        return 0;
    }
    1
}

impl Window {
    /// All windows of eframe belong to the thread that draws them.
    pub(crate) fn find(known: Known<'_>) -> Option<Self> {
        let mut search = Search {
            title: known.title.encode_utf16().take(255).collect(),
            taken: known.taken,
            found: None,
        };
        // SAFETY: `visit` runs only during this call.
        unsafe {
            EnumThreadWindows(GetCurrentThreadId(), Some(visit), &raw mut search as LPARAM);
        }
        search.found.map(Self)
    }

    pub(crate) fn id(&self) -> usize {
        self.0 as usize
    }

    fn set(&self, what: i32, value: u32) -> bool {
        // SAFETY: both settings are four bytes long. A window that is gone is an error.
        unsafe { DwmSetWindowAttribute(self.0, what as u32, (&raw const value).cast(), 4) >= 0 }
    }

    pub(crate) fn apply(&self, wanted: &Wanted) -> Cut {
        let corners = match wanted.corners {
            Corners::Square => DWMWCP_DONOTROUND,
            Corners::Small => DWMWCP_ROUNDSMALL,
            Corners::Round => DWMWCP_ROUND,
        };
        if !self.set(DWMWA_WINDOW_CORNER_PREFERENCE, corners as u32) {
            return Cut::Nobody;
        }
        // Ours is drawn inside the window, in the thickness that was chosen.
        self.set(DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE);
        Cut::System
    }
}

pub(crate) fn before_found() -> Cut {
    Cut::Nobody
}

pub(crate) fn room() -> bool {
    false
}
