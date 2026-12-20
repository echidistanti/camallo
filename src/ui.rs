//! Look of the window: colours, text sizes and the few widgets egui does not draw the way this app wants.
//! Icons are drawn with shapes, so they do not depend on which glyphs a font has.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Margin, Painter, PointerButton, Pos2, Rect,
    ResizeDirection, Response, RichText, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui, Vec2,
    ViewportCommand, pos2, vec2,
};

pub const BG: Color32 = Color32::from_rgb(0x1a, 0x1c, 0x1e);
pub const PANEL: Color32 = Color32::from_rgb(0x22, 0x25, 0x27);
pub const CARD: Color32 = Color32::from_rgb(0x2a, 0x2d, 0x30);
pub const FIELD: Color32 = Color32::from_rgb(0x34, 0x38, 0x3b);
pub const LINE: Color32 = Color32::from_rgb(0x3b, 0x40, 0x44);
pub const TEXT: Color32 = Color32::from_rgb(0xe8, 0xea, 0xec);
pub const MUTED: Color32 = Color32::from_rgb(0x9b, 0xa1, 0xa7);
pub const TITLE: Color32 = Color32::from_rgb(0x0f, 0x10, 0x11);
/// Fill of the main buttons, the progress ring, the video badge and the icon tile: a dusty violet, since each app
/// of the family has its own accent. White on it reads at 5.5:1.
pub const ACCENT: Color32 = Color32::from_rgb(0x6a, 0x5d, 0xb0);
/// Under the pointer, a little lighter: white stays above 4.5:1.
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x74, 0x68, 0xbb);
/// The accent as text or outline on a dark background: lighter, so it stays readable.
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0xc3, 0xbb, 0xec);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(0x2a, 0x27, 0x40);
pub const ON_ACCENT: Color32 = Color32::WHITE;
pub const DANGER: Color32 = Color32::from_rgb(0xf0, 0x5d, 0x5d);
pub const DANGER_DIM: Color32 = Color32::from_rgb(0x41, 0x25, 0x28);

const HOVER: Color32 = Color32::from_rgb(0x42, 0x47, 0x4c);
const PRESSED: Color32 = Color32::from_rgb(0x4c, 0x52, 0x58);

/// Dark theme with one accent colour, rounded shapes and a bit more air than egui's default.
pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |s| {
        let v = &mut s.visuals;
        v.dark_mode = true;
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.window_stroke = Stroke::new(1.0, LINE);
        v.window_corner_radius = CornerRadius::same(14);
        v.menu_corner_radius = CornerRadius::same(10);
        v.extreme_bg_color = FIELD;
        v.faint_bg_color = CARD;
        v.hyperlink_color = ACCENT_TEXT;
        v.selection.bg_fill = ACCENT_DIM;
        v.selection.stroke = Stroke::new(1.0, ACCENT_TEXT);

        let r = CornerRadius::same(9);
        let w = &mut v.widgets;
        w.noninteractive.bg_fill = PANEL;
        w.noninteractive.weak_bg_fill = PANEL;
        w.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
        w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        w.noninteractive.corner_radius = r;
        w.inactive.bg_fill = FIELD;
        w.inactive.weak_bg_fill = FIELD;
        w.inactive.bg_stroke = Stroke::NONE;
        w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        w.inactive.corner_radius = r;
        w.hovered.bg_fill = HOVER;
        w.hovered.weak_bg_fill = HOVER;
        w.hovered.bg_stroke = Stroke::new(1.0, MUTED);
        w.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        w.hovered.corner_radius = r;
        w.active.bg_fill = PRESSED;
        w.active.weak_bg_fill = PRESSED;
        w.active.bg_stroke = Stroke::new(1.0, ACCENT_TEXT);
        w.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        w.active.corner_radius = r;
        w.open.bg_fill = FIELD;
        w.open.weak_bg_fill = FIELD;
        w.open.bg_stroke = Stroke::new(1.0, MUTED);
        w.open.fg_stroke = Stroke::new(1.0, TEXT);
        w.open.corner_radius = r;

        s.spacing.item_spacing = vec2(8.0, 6.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.combo_width = 90.0;

        use egui::FontFamily::{Monospace, Proportional};
        s.text_styles = [
            (TextStyle::Heading, FontId::new(20.0, Proportional)),
            (TextStyle::Body, FontId::new(14.5, Proportional)),
            (TextStyle::Button, FontId::new(14.5, Proportional)),
            (TextStyle::Small, FontId::new(12.0, Proportional)),
            (TextStyle::Monospace, FontId::new(13.0, Monospace)),
        ]
        .into();
    });
}

/// Windows ships Segoe UI and macOS San Francisco, which read better than the bundled font; the bundled ones stay
/// as fallback.
#[cfg_attr(not(any(windows, target_os = "macos")), allow(unused_variables))]
pub fn fonts(ctx: &egui::Context) {
    #[cfg(target_os = "macos")]
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/SFNS.ttf") {
        let mut defs = egui::FontDefinitions::default();
        defs.font_data.insert(
            "sf".into(),
            std::sync::Arc::new(egui::FontData::from_owned(bytes)),
        );
        defs.families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "sf".into());
        ctx.set_fonts(defs);
    }
    #[cfg(windows)]
    {
        use std::sync::Arc;
        let dir = std::env::var_os("WINDIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "C:\\Windows".into())
            .join("Fonts");
        let mut defs = egui::FontDefinitions::default();
        let mut found = false;
        if let Ok(bytes) = std::fs::read(dir.join("segoeui.ttf")) {
            defs.font_data.insert(
                "segoeui".into(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            defs.families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "segoeui".into());
            found = true;
        }
        if let Ok(bytes) = std::fs::read(dir.join("seguisym.ttf")) {
            defs.font_data.insert(
                "seguisym".into(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            defs.families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .push("seguisym".into());
            found = true;
        }
        if found {
            ctx.set_fonts(defs);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// The one action of the moment.
    Primary,
    Soft,
    /// No background until hovered.
    Ghost,
    /// A choice that is on.
    Selected,
}

impl Kind {
    /// Text colour, fill, fill when hovered, outline.
    fn colors(self) -> (Color32, Color32, Color32, Stroke) {
        match self {
            Kind::Primary => (ON_ACCENT, ACCENT, ACCENT_HOVER, Stroke::NONE),
            Kind::Soft => (TEXT, FIELD, HOVER, Stroke::NONE),
            Kind::Ghost => (MUTED, Color32::TRANSPARENT, FIELD, Stroke::NONE),
            Kind::Selected => (
                ACCENT_TEXT,
                ACCENT_DIM,
                Color32::from_rgb(0x36, 0x32, 0x52),
                Stroke::new(1.0, ACCENT),
            ),
        }
    }
}

/// A rounded button. `size` is the text size, so the main action can be bigger.
pub fn pill(ui: &mut Ui, text: &str, kind: Kind, size: f32) -> Response {
    let (fg, fill, hover, stroke) = kind.colors();
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(size), fg);
    let pad = vec2(size * 0.95, size * 0.5);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::click());
    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        let bg = if !enabled {
            fill.gamma_multiply(0.45)
        } else if resp.is_pointer_button_down_on() {
            hover.gamma_multiply(0.85)
        } else if resp.hovered() {
            hover
        } else {
            fill
        };
        let text_color = if kind == Kind::Ghost && resp.hovered() {
            TEXT
        } else {
            fg
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(255),
            bg,
            stroke,
            StrokeKind::Inside,
        );
        let at = rect.center() - galley.size() / 2.0;
        let text_color = if enabled {
            text_color
        } else {
            text_color.gamma_multiply(0.5)
        };
        ui.painter()
            .galley_with_override_text_color(at, galley, text_color);
    }
    if resp.hovered() && ui.is_enabled() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Small button for the usual size of text.
pub fn button(ui: &mut Ui, text: &str, kind: Kind) -> Response {
    pill(ui, text, kind, 14.0)
}

/// A rounded box for one item of a list.
pub fn card<R>(ui: &mut Ui, fill: Color32, outline: Stroke, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(fill)
        .stroke(outline)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// A short label on a dark capsule: format, site, size.
pub fn chip(ui: &mut Ui, text: &str) {
    egui::Frame::new()
        .fill(FIELD)
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.0).color(MUTED));
        });
}

pub const BADGE: f32 = 52.0;

/// The round play mark of the "Video detected" banner.
pub fn play_badge(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(BADGE, BADGE), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    p.circle_filled(c, BADGE / 2.0 - 2.0, ACCENT);
    p.add(Shape::convex_polygon(
        vec![
            c + vec2(-6.0, -10.0),
            c + vec2(-6.0, 10.0),
            c + vec2(10.0, 0.0),
        ],
        ON_ACCENT,
        Stroke::NONE,
    ));
}

fn cross_lines(p: &egui::Painter, c: Pos2, d: f32, stroke: Stroke) {
    p.line_segment([c + vec2(-d, -d), c + vec2(d, d)], stroke);
    p.line_segment([c + vec2(-d, d), c + vec2(d, -d)], stroke);
}

/// A round "x" to remove an item from the list.
pub fn close(ui: &mut Ui) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hot = resp.hovered();
        if hot {
            ui.painter().circle_filled(rect.center(), 13.0, FIELD);
        }
        cross_lines(
            ui.painter(),
            rect.center(),
            4.5,
            Stroke::new(1.6, if hot { TEXT } else { MUTED }),
        );
        ui.ctx().set_cursor_icon(if hot {
            egui::CursorIcon::PointingHand
        } else {
            egui::CursorIcon::Default
        });
    }
    resp
}

/// Thin bar under the title of a running download.
pub fn bar(ui: &mut Ui, pct: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    let r = CornerRadius::same(3);
    ui.painter().rect_filled(rect, r, LINE);
    let w = rect.width() * (pct / 100.0).clamp(0.0, 1.0);
    if w > 0.5 {
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min, vec2(w.max(6.0), rect.height())),
            r,
            ACCENT,
        );
    }
}

/// Big picture for the empty list: a circle with an arrow going down into a tray.
pub fn empty_icon(ui: &mut Ui) {
    let size = 76.0;
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    p.circle_stroke(c, size / 2.0 - 2.0, Stroke::new(3.0, LINE));
    let ink = Stroke::new(3.5, MUTED);
    p.line_segment([c + vec2(0.0, -16.0), c + vec2(0.0, 8.0)], ink);
    p.add(Shape::line(
        vec![
            c + vec2(-10.0, -2.0),
            c + vec2(0.0, 9.0),
            c + vec2(10.0, -2.0),
        ],
        ink,
    ));
    p.add(Shape::line(
        vec![
            c + vec2(-14.0, 13.0),
            c + vec2(-14.0, 18.0),
            c + vec2(14.0, 18.0),
            c + vec2(14.0, 13.0),
        ],
        ink,
    ));
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    Gear,
    Folder,
    Trash,
    Close,
    Globe,
    Minimize,
    Maximize,
    Restore,
}

/// An icon about 16 px wide around `c`, drawn with lines.
pub fn draw_icon(p: &Painter, c: Pos2, icon: Icon, color: Color32) {
    let st = |w: f32| Stroke::new(w, color);
    let at = |x: f32, y: f32| c + vec2(x, y);
    match icon {
        Icon::Close => cross_lines(p, c, 5.0, st(1.6)),
        Icon::Minimize => {
            p.line_segment([at(-5.0, 0.0), at(5.0, 0.0)], st(1.3));
        }
        Icon::Maximize => {
            p.rect_stroke(
                Rect::from_center_size(c, vec2(10.0, 10.0)),
                CornerRadius::ZERO,
                st(1.3),
                StrokeKind::Middle,
            );
        }
        Icon::Restore => {
            p.rect_stroke(
                Rect::from_center_size(at(-1.0, 1.0), vec2(8.0, 8.0)),
                CornerRadius::ZERO,
                st(1.3),
                StrokeKind::Middle,
            );
            p.add(Shape::line(
                vec![at(-2.0, -5.0), at(5.0, -5.0), at(5.0, 2.0)],
                st(1.3),
            ));
        }
        Icon::Gear => {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let d = vec2(a.cos(), a.sin());
                p.line_segment([c + d * 5.5, c + d * 8.5], st(2.6));
            }
            p.circle_stroke(c, 5.5, st(2.0));
            p.circle_stroke(c, 2.0, st(1.5));
        }
        Icon::Folder => {
            p.add(Shape::closed_line(
                vec![
                    at(-8.0, -5.5),
                    at(-3.0, -5.5),
                    at(-1.0, -3.0),
                    at(8.0, -3.0),
                    at(8.0, 6.0),
                    at(-8.0, 6.0),
                ],
                st(1.7),
            ));
        }
        Icon::Trash => {
            p.line_segment([at(-7.0, -4.5), at(7.0, -4.5)], st(1.7));
            p.add(Shape::line(
                vec![at(-2.5, -4.5), at(-2.5, -7.5), at(2.5, -7.5), at(2.5, -4.5)],
                st(1.5),
            ));
            p.add(Shape::closed_line(
                vec![at(-5.5, -2.5), at(5.5, -2.5), at(4.5, 7.5), at(-4.5, 7.5)],
                st(1.7),
            ));
        }
        Icon::Globe => {
            p.circle_stroke(c, 7.5, st(1.6));
            p.line_segment([at(-7.5, 0.0), at(7.5, 0.0)], st(1.3));
            let meridian: Vec<Pos2> = (0..24)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / 24.0;
                    at(a.cos() * 3.4, a.sin() * 7.5)
                })
                .collect();
            p.add(Shape::closed_line(meridian, st(1.3)));
        }
    }
}

/// An icon in the flow of a row, taking the room of a small button.
pub fn draw_icon_inline(ui: &mut Ui, icon: Icon, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
    draw_icon(ui.painter(), rect.center(), icon, color);
}

/// The right-click menu of a text field, which egui does not have: cut, copy and paste, with the
/// keys that do the same. The field takes the focus back first, because the clipboard commands act
/// on the focused field.
pub fn edit_menu(field: &Response) {
    field.context_menu(|ui| {
        for (label, key, cmd) in [
            ("Cut", egui::Key::X, ViewportCommand::RequestCut),
            ("Copy", egui::Key::C, ViewportCommand::RequestCopy),
            ("Paste", egui::Key::V, ViewportCommand::RequestPaste),
        ] {
            let keys = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, key);
            let text = ui.ctx().format_shortcut(&keys);
            if ui
                .add(egui::Button::new(label).shortcut_text(text))
                .clicked()
            {
                field.request_focus();
                ui.ctx().send_viewport_cmd(cmd);
                ui.close();
            }
        }
    });
}

/// A round button with an icon, like the ones around the list in youtube-dl-gui.
pub fn icon_button(ui: &mut Ui, icon: Icon, on: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        let hot = resp.hovered() && enabled;
        if on {
            ui.painter().circle_filled(rect.center(), 17.0, ACCENT_DIM);
        } else if hot {
            ui.painter().circle_filled(rect.center(), 17.0, FIELD);
        }
        let color = match (on, hot) {
            (true, _) => ACCENT_TEXT,
            (false, true) => TEXT,
            _ => MUTED,
        };
        draw_icon(
            ui.painter(),
            rect.center(),
            icon,
            if enabled {
                color
            } else {
                color.gamma_multiply(0.4)
            },
        );
    }
    if resp.hovered() && ui.is_enabled() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// A button of the title bar. `danger` turns red when hovered, like the close button of Windows.
fn window_button(ui: &mut Ui, icon: Icon, danger: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(46.0, ui.available_height()), Sense::click());
    if resp.hovered() {
        let fill = if danger {
            Color32::from_rgb(0xe8, 0x11, 0x23)
        } else {
            Color32::from_rgb(0x2a, 0x2c, 0x2f)
        };
        ui.painter().rect_filled(rect, CornerRadius::ZERO, fill);
    }
    let color = if resp.hovered() {
        Color32::WHITE
    } else {
        MUTED
    };
    draw_icon(ui.painter(), rect.center(), icon, color);
    resp
}

pub const TITLE_HEIGHT: f32 = 34.0;

/// The arrow of the icon for a tile `w` wide centred on `c`, with the measures of assets/icon.svg (on 512):
/// shaft, head and tray.
fn download_mark(p: &Painter, c: Pos2, w: f32, ink: Color32) {
    let u = w / 480.0;
    let at = |x: f32, y: f32| c + vec2(x - 256.0, y - 256.0) * u;
    let r = CornerRadius::same((14.0 * u).round() as u8);
    p.rect_filled(
        Rect::from_min_max(at(222.0, 94.0), at(290.0, 270.0)),
        r,
        ink,
    );
    let head = vec![at(138.0, 240.0), at(374.0, 240.0), at(256.0, 366.0)];
    p.add(Shape::convex_polygon(head, ink, Stroke::NONE));
    let r = CornerRadius::same((22.0 * u).round() as u8);
    p.rect_filled(
        Rect::from_min_max(at(132.0, 382.0), at(380.0, 426.0)),
        r,
        ink,
    );
}

/// The window has no frame of the system, so this bar does what the frame did: name, move, minimise, maximise, close.
/// On macOS the system's own three buttons sit at its left end, so the name moves past them and Windows' are left out.
pub fn title_bar(ui: &mut Ui) {
    let past_buttons = if cfg!(target_os = "macos") { 64.0 } else { 0.0 };
    let ctx = ui.ctx().clone();
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let bar = ui.max_rect();
    // Added first, so the buttons on top of it win the pointer where they overlap.
    let drag = ui.interact(
        bar,
        ui.scope_id().with("title_drag"),
        Sense::click_and_drag(),
    );
    if drag.drag_started_by(PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if drag.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    }
    let p = ui.painter();
    // The icon of the program in small: the violet tile with the white download arrow.
    let mid = pos2(bar.left() + past_buttons + 25.0, bar.center().y);
    p.rect_filled(
        Rect::from_center_size(mid, vec2(16.0, 16.0)),
        CornerRadius::same(4),
        ACCENT,
    );
    download_mark(p, mid, 16.0, ON_ACCENT);
    p.text(
        pos2(bar.left() + past_buttons + 40.0, bar.center().y),
        Align2::LEFT_CENTER,
        "Camallo",
        FontId::proportional(13.0),
        MUTED,
    );
    if cfg!(target_os = "macos") {
        return;
    }

    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if window_button(ui, Icon::Close, true).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        let (icon, tip) = if maximized {
            (Icon::Restore, "Restore")
        } else {
            (Icon::Maximize, "Maximize")
        };
        if window_button(ui, icon, false).on_hover_text(tip).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        }
        if window_button(ui, Icon::Minimize, false)
            .on_hover_text("Minimize")
            .clicked()
        {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
    });
}

/// Which edge or corner of the window a point is on, within `m` pixels of the border.
pub fn edge_at(p: Pos2, r: Rect, m: f32) -> Option<ResizeDirection> {
    use ResizeDirection::*;
    let (l, rt, t, b) = (
        p.x - r.left() < m,
        r.right() - p.x < m,
        p.y - r.top() < m,
        r.bottom() - p.y < m,
    );
    match (l, rt, t, b) {
        (true, _, true, _) => Some(NorthWest),
        (_, true, true, _) => Some(NorthEast),
        (true, _, _, true) => Some(SouthWest),
        (_, true, _, true) => Some(SouthEast),
        (true, ..) => Some(West),
        (_, true, ..) => Some(East),
        (_, _, true, _) => Some(North),
        (_, _, _, true) => Some(South),
        _ => None,
    }
}

fn resize_cursor(d: ResizeDirection) -> egui::CursorIcon {
    use ResizeDirection::*;
    use egui::CursorIcon as C;
    match d {
        North => C::ResizeNorth,
        South => C::ResizeSouth,
        East => C::ResizeEast,
        West => C::ResizeWest,
        NorthEast => C::ResizeNorthEast,
        NorthWest => C::ResizeNorthWest,
        SouthEast => C::ResizeSouthEast,
        SouthWest => C::ResizeSouthWest,
    }
}

/// Without the system frame the window cannot be resized from its border unless this does it.
pub fn resize_edges(ctx: &egui::Context) {
    let (maximized, pos) = ctx.input(|i| {
        (
            i.viewport().maximized.unwrap_or(false),
            i.pointer.hover_pos(),
        )
    });
    let Some(pos) = pos.filter(|_| !maximized) else {
        return;
    };
    if let Some(dir) = edge_at(pos, ctx.content_rect(), 6.0) {
        ctx.set_cursor_icon(resize_cursor(dir));
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
        }
    }
}

/// A thin line around the window, since there is no frame to show where it ends.
pub fn border(ctx: &egui::Context) {
    ctx.layer_painter(egui::LayerId::debug()).rect_stroke(
        ctx.content_rect(),
        CornerRadius::ZERO,
        Stroke::new(1.0, LINE),
        StrokeKind::Inside,
    );
}

pub const THUMB: Vec2 = vec2(128.0, 72.0);

/// The picture of a video; a dark box with a spinner while it is read, or a play mark when there is none.
pub fn thumb(
    ui: &mut Ui,
    tex: Option<&egui::TextureHandle>,
    reading: bool,
    duration: Option<&str>,
) {
    let (rect, _) = ui.allocate_exact_size(THUMB, Sense::hover());
    let round = CornerRadius::same(8);
    match tex {
        Some(t) => egui::Image::new(t).corner_radius(round).paint_at(ui, rect),
        None => {
            ui.painter().rect_filled(rect, round, FIELD);
            if reading {
                egui::Spinner::new()
                    .size(22.0)
                    .color(MUTED)
                    .paint_at(ui, Rect::from_center_size(rect.center(), vec2(22.0, 22.0)));
            } else {
                let c = rect.center();
                ui.painter().add(Shape::convex_polygon(
                    vec![
                        c + vec2(-6.0, -9.0),
                        c + vec2(-6.0, 9.0),
                        c + vec2(11.0, 0.0),
                    ],
                    LINE,
                    Stroke::NONE,
                ));
            }
        }
    }
    if let Some(d) = duration {
        let galley =
            ui.painter()
                .layout_no_wrap(d.to_owned(), FontId::proportional(11.5), Color32::WHITE);
        let size = galley.size() + vec2(10.0, 4.0);
        let tag = Rect::from_min_size(rect.right_bottom() - size - vec2(5.0, 5.0), size);
        ui.painter()
            .rect_filled(tag, CornerRadius::same(4), Color32::from_black_alpha(190));
        ui.painter()
            .galley(tag.center() - galley.size() / 2.0, galley, Color32::WHITE);
    }
}

/// Site name of an address, for the line under the title.
pub fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = host.split(':').next().unwrap_or(host);
    host.strip_prefix("www.").unwrap_or(host).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    #[test]
    fn host_is_the_site_without_noise() {
        assert_eq!(
            host_of("https://www.youtube.com/watch?v=abc"),
            "youtube.com"
        );
        assert_eq!(
            host_of("http://user:pw@cdn.site.test:8080/a/b.m3u8"),
            "cdn.site.test"
        );
        assert_eq!(host_of("https://vimeo.com"), "vimeo.com");
        assert_eq!(host_of("https://a.test?x=1"), "a.test");
        assert_eq!(host_of("not a url"), "not a url");
    }

    #[test]
    fn border_zones_name_the_edge_or_corner() {
        use ResizeDirection::*;
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 80.0));
        assert_eq!(edge_at(pos2(50.0, 40.0), r, 6.0), None);
        assert_eq!(edge_at(pos2(2.0, 40.0), r, 6.0), Some(West));
        assert_eq!(edge_at(pos2(98.0, 40.0), r, 6.0), Some(East));
        assert_eq!(edge_at(pos2(50.0, 1.0), r, 6.0), Some(North));
        assert_eq!(edge_at(pos2(50.0, 79.0), r, 6.0), Some(South));
        assert_eq!(edge_at(pos2(1.0, 1.0), r, 6.0), Some(NorthWest));
        assert_eq!(edge_at(pos2(99.0, 1.0), r, 6.0), Some(NorthEast));
        assert_eq!(edge_at(pos2(1.0, 79.0), r, 6.0), Some(SouthWest));
        assert_eq!(edge_at(pos2(99.0, 79.0), r, 6.0), Some(SouthEast));
        assert_eq!(
            edge_at(pos2(7.0, 40.0), r, 6.0),
            None,
            "just inside the zone"
        );
    }
}
