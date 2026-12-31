// Release builds on Windows open without a console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod raster;
mod text;
mod tools;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut screenshot: Option<std::path::PathBuf> = None;
    let mut open_file: Option<std::path::PathBuf> = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--screenshot" {
            screenshot = args.get(i + 1).map(std::path::PathBuf::from);
            i += 2;
        } else {
            open_file = Some(std::path::PathBuf::from(&args[i]));
            i += 1;
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("untitled - PaintCraft")
        .with_inner_size([820.0, 620.0])
        .with_min_inner_size([420.0, 320.0]);

    let mut options = eframe::NativeOptions::default();
    if screenshot.is_some() {
        // Never steal focus from the person while a check runs.
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
        #[cfg(target_os = "macos")]
        {
            options.event_loop_builder = Some(Box::new(|builder| {
                use winit::platform::macos::EventLoopBuilderExtMacOS;
                builder.with_activate_ignoring_other_apps(false);
            }));
        }
    }
    options.viewport = viewport;

    eframe::run_native(
        "PaintCraft",
        options,
        Box::new(move |cc| Ok(Box::new(app::PaintApp::new(cc, screenshot, open_file)))),
    )
}
