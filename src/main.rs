#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod brand;
mod browser;
mod cand;
mod deps;
#[cfg_attr(not(windows), allow(dead_code))]
mod detector;
mod fetch;
#[cfg(target_os = "linux")]
mod filemanager;
mod icon;
mod icons;
mod job;
mod look;
#[cfg_attr(not(windows), allow(dead_code))]
mod net;
mod probe;
mod settings;
mod skin;
mod thumbs;
mod ui;
mod view;

use gpui_kit::QuitMode;
use gpui_kit::prelude::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--browser") {
        browser::run(
            args.get(2)
                .cloned()
                .unwrap_or_else(|| "https://duckduckgo.com".into()),
        );
        return;
    }
    let set = settings::Settings::load();
    let app = gpui_kit::application()
        .with_assets(icons::AppAssets)
        .with_quit_mode(QuitMode::LastWindowClosed);
    app.run(move |cx| {
        gpui_kit::init(cx);
        skin::apply(set.mode, set.accent, 1.0, cx);
        skin::use_system_font(cx);
        ui::prepare(cx);
        view::bind_keys(cx);
        let mut options =
            skin::window_options("camallo", "Camallo", [900.0, 640.0], [760.0, 460.0], cx);
        options.icon = icon::rgba()
            .and_then(|(rgba, w, h)| image::RgbaImage::from_raw(w, h, rgba))
            .map(std::sync::Arc::new);
        let window = gpui_kit::open_window(options, cx, move |window, cx| {
            cx.new(|cx| app::Camallo::new(set, window, cx))
        });
        cx.spawn(async move |cx| match window.await {
            Ok((_window, _)) => {
                #[cfg(target_os = "macos")]
                cx.update(|cx| menu(_window, cx));
            }
            Err(e) => {
                eprintln!("Camallo: the window did not open: {e:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.activate(true);
    });
}

/// The menu every program has on a Mac, with its shortcuts.
#[cfg(target_os = "macos")]
fn menu(window: gpui_kit::AnyWindowHandle, cx: &mut gpui_kit::App) {
    use gpui_kit::{KeyBinding, Menu, MenuItem};
    gpui_kit::actions!(camallo_menu, [Hide, HideOthers, ShowAll, Quit]);
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(move |_: &Quit, cx| {
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, _| window.remove_window());
        });
    });
    cx.bind_keys([
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("alt-cmd-h", HideOthers, None),
        KeyBinding::new("cmd-q", Quit, None),
    ]);
    cx.set_menus([Menu::new("Camallo").items([
        MenuItem::action("Hide Camallo", Hide),
        MenuItem::action("Hide Others", HideOthers),
        MenuItem::action("Show All", ShowAll),
        MenuItem::separator(),
        MenuItem::action("Quit Camallo", Quit),
    ])]);
}
