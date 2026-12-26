//! What each system does for the edges of a window. eframe gives no handle of
//! the later windows of an app, so a window is found by its title among those
//! of this program.

#[cfg(all(feature = "window", target_os = "linux"))]
#[path = "native/linux.rs"]
mod system;
#[cfg(all(feature = "window", windows))]
#[path = "native/windows.rs"]
mod system;
#[cfg(not(all(feature = "window", any(windows, target_os = "linux"))))]
#[path = "native/other.rs"]
mod system;

pub(crate) use system::{Window, before_found, room};
