//! macOS, and apps that open their window without [`crate::start`].

use crate::frame::{Cut, Wanted};

/// Never made here.
pub(crate) enum Window {}

impl Window {
    pub(crate) fn find(_title: &str, _taken: &[usize]) -> Option<Self> {
        None
    }

    pub(crate) fn id(&self) -> usize {
        match *self {}
    }

    pub(crate) fn apply(&self, _wanted: &Wanted) -> Cut {
        match *self {}
    }
}

pub(crate) fn before_found() -> Cut {
    // macOS draws the shadow of a see-through window from what is in it.
    #[cfg(all(feature = "window", target_os = "macos"))]
    return Cut::Us;
    #[cfg(not(all(feature = "window", target_os = "macos")))]
    Cut::Nobody
}

pub(crate) fn room() -> bool {
    false
}
