#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod browser;
mod cand;
mod deps;
#[cfg_attr(not(windows), allow(dead_code))]
mod detector;
mod fetch;
#[cfg(target_os = "linux")]
mod filemanager;
mod icon;
mod job;
#[cfg_attr(not(windows), allow(dead_code))]
mod net;
mod probe;
mod settings;
mod thumbs;
mod ui;
mod view;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--browser") {
        browser::run(
            args.get(2)
                .cloned()
                .unwrap_or_else(|| "https://duckduckgo.com".into()),
        );
        return Ok(());
    }
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([900.0, 640.0])
        .with_min_inner_size([760.0, 420.0]);
    // On macOS the window keeps the system's frame, its buttons, resizing and full screen included, with the title
    // bar made see-through: Camallo's dark bar shows under the buttons. Elsewhere Camallo draws the whole frame.
    viewport = if cfg!(target_os = "macos") {
        viewport
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
    } else {
        viewport.with_decorations(false)
    };
    if let Some((rgba, width, height)) = icon::rgba() {
        viewport = viewport.with_icon(eframe::egui::IconData {
            rgba,
            width,
            height,
        });
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Camallo",
        options,
        Box::new(|cc| {
            ui::fonts(&cc.egui_ctx);
            ui::apply(&cc.egui_ctx);
            Ok(Box::new(app::App::new(cc.egui_ctx.clone())))
        }),
    )
}
