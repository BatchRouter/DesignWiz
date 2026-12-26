//! Opens the window of an app, also on a computer without a graphics driver.
//!
//! Wiz windows are drawn with OpenGL. Without the driver of a graphics card, as in many virtual
//! machines, Windows only has OpenGL 1.1, which is too old. DirectX 12 still works there, because
//! Windows can draw it on the processor. So it is the second choice on Windows. Nothing moves in a
//! window that the processor draws, see [`crate::motion::keep_still`].

use std::cell::RefCell;

use eframe::{AppCreator, Error, NativeOptions, Renderer};
use egui::ViewportBuilder;

const RENDERERS: &[(&str, Renderer)] = &[
    ("OpenGL", Renderer::Glow),
    #[cfg(windows)]
    ("DirectX 12", Renderer::Wgpu),
];

/// Opens the window and returns when it is closed, like [`eframe::run_native`]. If it cannot open,
/// a message box says why, and so does the error.
///
/// The renderer and the builder functions in `options` are not used.
pub fn run(name: &str, options: NativeOptions, create: AppCreator<'_>) -> Result<(), String> {
    open(name, options, create).inspect_err(|why| {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(name)
            .set_description(why)
            .show();
    })
}

/// The same as [`run`] without the message box, for an app that reports errors itself.
pub fn open(name: &str, options: NativeOptions, create: AppCreator<'_>) -> Result<(), String> {
    // eframe makes the app when it can draw. Until then `create` can go to the next renderer.
    let create = RefCell::new(Some(create));
    let framed =
        options.viewport.decorations == Some(false) && options.viewport.has_shadow == Some(true);
    let mut reasons = String::new();
    for &(title, renderer) in RENDERERS {
        let options = NativeOptions {
            renderer,
            viewport: if framed {
                fit(options.viewport.clone())
            } else {
                options.viewport.clone()
            },
            ..options.clone()
        };
        let app = |context: &eframe::CreationContext<'_>| {
            #[cfg(windows)]
            if let Some(state) = &context.wgpu_render_state
                && state.adapter.get_info().device_type == wgpu::DeviceType::Cpu
            {
                crate::motion::keep_still(&context.egui_ctx);
            }
            let create = create.take().expect("eframe makes the app once");
            let app = create(context)?;
            Ok(if framed { Box::new(Framed(app)) } else { app })
        };
        match eframe::run_native(name, options, Box::new(app)) {
            Ok(()) => return Ok(()),
            Err(Error::AppCreation(error)) => {
                return Err(format!("{name} could not start. {error}"));
            }
            Err(error @ (Error::Winit(_) | Error::WinitEventLoop(_))) => {
                return Err(format!("{name} could not open its window. {error}"));
            }
            Err(error) if create.borrow().is_none() => {
                return Err(format!(
                    "{name} could not draw its window any more. {error}"
                ));
            }
            Err(error) => reasons += &format!("\n{title}: {error}"),
        }
    }
    Err(format!(
        "{name} cannot draw its window on this computer. Install the driver of the graphics card, then open {name} again.\n{reasons}"
    ))
}

/// Prepares a [`crate::frameless`] window for round corners, after its size and
/// place are set. [`run`] and [`open`] do it for the first window of an app.
pub fn fit(mut builder: ViewportBuilder) -> ViewportBuilder {
    // Windows cuts the corners itself.
    if cfg!(windows) {
        return builder;
    }
    if crate::native::room() {
        let room = egui::Vec2::splat(crate::frame::ROOM);
        for size in [
            &mut builder.inner_size,
            &mut builder.min_inner_size,
            &mut builder.max_inner_size,
        ] {
            *size = size.map(|size| size + 2.0 * room);
        }
        builder.position = builder.position.map(|place| place - room);
    }
    builder.with_transparent(true)
}

/// An app in a window whose corners are not drawn, so nothing may be behind them.
struct Framed<'app>(Box<dyn eframe::App + 'app>);

impl eframe::App for Framed<'_> {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn logic(&mut self, context: &egui::Context, frame: &mut eframe::Frame) {
        self.0.logic(context, frame);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.0.ui(ui, frame);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.0.save(storage);
    }

    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.0.on_exit(gl);
    }

    fn auto_save_interval(&self) -> std::time::Duration {
        self.0.auto_save_interval()
    }

    fn persist_egui_memory(&self) -> bool {
        self.0.persist_egui_memory()
    }

    fn raw_input_hook(&mut self, context: &egui::Context, input: &mut egui::RawInput) {
        self.0.raw_input_hook(context, input);
    }
}
