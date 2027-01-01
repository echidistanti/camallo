//! The controls of the window with the measures Camallo gives them, where they differ from the shared ones in skin.rs,
//! and the few that only Camallo has. The icons beside the words of a button come from icons.rs; the others are drawn
//! with shapes, so they do not depend on which glyphs a font has.

use crate::icons::Glyph;
use crate::skin::{
    self, ACCENT, ACCENT_DIM, ACCENT_DIM_HOVER, ACCENT_FILL, ACCENT_TEXT, CARD, DANGER, DANGER_DIM,
    DANGER_DIM_HOVER, EDGE, FIELD, Face, HOVER, Ink, Kind, LINE, MUTED, ON_ACCENT, PRESSED, T_BODY,
    T_CAPTION, T_SMALL, TEXT, WRITE, col, line, polygon, stroke, u,
};
use gpui_kit::base::Button as Press;
use gpui_kit::component::{
    Disableable as _, Icon, Sizable as _, Theme,
    button::{Button, ButtonCustomVariant, ButtonRounded, ButtonVariants as _},
    h_flex,
    input::{Copy, Cut, Input, InputState, Paste},
    label::Label,
    menu::{DropdownMenu as _, PopupMenuItem},
    scroll::ScrollbarMode,
    spinner::Spinner,
    tooltip::Tooltip,
    v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, BoxShadow, DefiniteLength, Div, ElementId, Entity, ObjectFit, PathBuilder,
    RenderImage, Role, SharedString, Stateful, Toggled, Window, black, canvas, div, img, point, px,
    relative, transparent_black, white,
};
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

/// The least height of a row that holds a control, or a label beside one.
pub const ROW: f32 = 30.0;
/// The text of a small button, in a row of a list.
pub const SMALL: f32 = 13.0;
/// The name of a video, of a playlist or of a part of the list.
pub const T_NAME: f32 = 15.0;
/// A button is as tall as the line of its text and half the text's size above and below.
const PILL: f32 = 2.25;

static LINE_HEIGHT: OnceLock<DefiniteLength> = OnceLock::new();

/// Once, before the window opens: measures the interface font, and has the scroll bars show only under the pointer.
pub fn prepare(cx: &mut App) {
    let _ = LINE_HEIGHT.set(skin::line_height(cx));
    Theme::update(cx, |t| t.scrollbar_mode = ScrollbarMode::Hover);
}

/// The height of a line of text, as a share of its size.
pub fn line_height() -> DefiniteLength {
    LINE_HEIGHT.get().copied().unwrap_or(relative(1.36))
}

// ---- text

/// A text the mouse can select, for what one may want to copy: why something did not work, a folder, a version.
#[track_caller]
pub fn say(text: impl Into<SharedString>, text_size: f32, color: Ink) -> Label {
    Label::new(text)
        .selectable(true)
        .text_size(u(text_size))
        .text_color(col(color))
        .line_height(line_height())
}

/// A line of text that stops at the edge instead of pushing the buttons away. `tip` shows under the pointer: an
/// address, or the whole of a message.
pub fn clipped(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    text_size: f32,
    color: Ink,
    tip: impl Into<SharedString>,
) -> Stateful<Div> {
    let tip: SharedString = tip.into();
    div()
        .id(id)
        .min_w_0()
        .max_w_full()
        .child(skin::text(text, text_size, color).truncate())
        .when(!tip.is_empty(), |s| {
            s.tooltip(move |window, cx| {
                Tooltip::new(tip.clone())
                    .max_w(u(512.0))
                    .text_size(u(T_BODY))
                    .build(window, cx)
            })
        })
}

// ---- things to press

fn ring() -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.0), px(0.0), col(ACCENT_TEXT)).spread_radius(px(2.0))]
}

/// What every hand-made control starts from: a role and a name for a screen reader, a stop of the Tab key that the list
/// scrolls to, the ring while the keyboard is on it. A click does not take the focus, so the ring stays the keyboard's.
pub fn press(
    id: impl Into<ElementId>,
    role: Role,
    name: impl Into<SharedString>,
    enabled: bool,
) -> Press {
    let el = Press::new(id)
        .role(role)
        .accessibility_label(name)
        .disabled(!enabled)
        .line_height(line_height());
    if enabled {
        el.cursor_pointer()
            .focus_visible(|s| s.shadow(ring()))
            .on_any_mouse_down(|_, window, _| window.prevent_default())
    } else {
        el.opacity(0.5)
    }
}

pub fn tip(el: Press, text: &'static str) -> Press {
    el.tooltip(move |window, cx| Tooltip::new(text).build(window, cx))
}

/// A rounded button. `text_size` lets the main action be bigger, and the ones in a row smaller.
pub fn pill(
    id: impl Into<ElementId>,
    face: impl Into<Face>,
    kind: Kind,
    text_size: f32,
    cx: &App,
) -> Button {
    let button = skin::pill(id, face, kind, text_size, cx)
        .h(u(text_size * PILL))
        .flex_shrink_0()
        .cursor_pointer();
    if kind != Kind::Danger {
        return button;
    }
    // The library draws the edge under the pointer in the colour of the variant.
    let look = ButtonCustomVariant::new(cx)
        .color(col(DANGER))
        .foreground(col(DANGER))
        .hover(col(DANGER_DIM_HOVER))
        .active(col(DANGER_DIM));
    button
        .custom(look)
        .bg(col(DANGER_DIM))
        .border_1()
        .border_color(col(DANGER))
}

/// The same for the usual size of text.
pub fn button(id: impl Into<ElementId>, face: impl Into<Face>, kind: Kind, cx: &App) -> Button {
    pill(id, face, kind, T_BODY, cx)
}

/// The main button, which fades as much as everything else that is off while it has nothing to do.
pub fn only_if(enabled: bool, button: Button) -> Button {
    if enabled {
        return button;
    }
    button
        .disabled(true)
        .cursor_default()
        .bg(col(ACCENT_FILL))
        .text_color(col(ON_ACCENT))
        .opacity(0.35)
}

/// The button that gets out of a card that went wrong: in the accent, without being the main one.
pub fn suggested(id: impl Into<ElementId>, face: impl Into<Face>, cx: &App) -> Button {
    let look = ButtonCustomVariant::new(cx)
        .color(col(ACCENT))
        .foreground(col(ACCENT_TEXT))
        .hover_foreground(col(ACCENT_TEXT))
        .hover(col(ACCENT_DIM_HOVER))
        .active(col(ACCENT_DIM_HOVER));
    button(id, face, Kind::Soft, cx)
        .custom(look)
        .bg(col(ACCENT_DIM))
        .border_1()
        .border_color(col(ACCENT))
}

/// A round button with an icon. `label` is what a screen reader says; `on` marks a button that shows something while it
/// is pressed in.
pub fn icon_button(id: &'static str, glyph: Glyph, on: bool, label: &'static str) -> Press {
    press(id, Role::Button, label, true)
        .flex_shrink_0()
        .size(u(34.0))
        .justify_center()
        .rounded_full()
        .text_color(col(if on { ACCENT_TEXT } else { MUTED }))
        .when(on, |s| s.bg(col(ACCENT_DIM)))
        .hover(move |s| {
            if on {
                s.bg(col(ACCENT_DIM_HOVER))
            } else {
                s.bg(col(FIELD)).text_color(col(TEXT))
            }
        })
        .child(Icon::new(glyph).size(u(19.0)))
}

/// A round "x" to remove something from the list. `label` is what a screen reader says and what the tooltip shows.
pub fn close(id: impl Into<ElementId>, label: &'static str) -> Press {
    let el = press(id, Role::Button, label, true)
        .flex_shrink_0()
        .size(u(28.0))
        .rounded_full()
        .text_color(col(MUTED))
        .hover(|s| s.bg(col(FIELD)).text_color(col(TEXT)))
        .child(
            canvas(
                |_, _, _| (),
                |b, _, window, _| {
                    let (c, d) = (b.center(), b.size.width * (4.5 / 28.0));
                    let ink = window.text_style().color;
                    stroke(window, &[c + point(-d, -d), c + point(d, d)], 1.6, ink);
                    stroke(window, &[c + point(-d, d), c + point(d, -d)], 1.6, ink);
                },
            )
            .size_full(),
        );
    tip(el, label)
}

/// A triangle in the colour of the text around it, on a drawing `side` points wide: `long` and `short` are half of its
/// two sides. It points down when `open`, right otherwise.
fn triangle(open: bool, long: f32, short: f32, side: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let (c, k) = (b.center(), b.size.width / side);
            let at = |x: f32, y: f32| c + point(k * x, k * y);
            let points = if open {
                [at(-long, -short), at(long, -short), at(0.0, short)]
            } else {
                [at(-short, -long), at(short, 0.0), at(-short, long)]
            };
            let ink = window.text_style().color;
            let mut path = PathBuilder::fill();
            path.add_polygon(&points, true);
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        },
    )
    .size_full()
}

/// The line that folds a part of the list away: a small triangle and a name. What it holds goes in `folded`.
pub fn fold(id: &'static str, label: impl Into<SharedString>, text_size: f32, open: bool) -> Press {
    let label: SharedString = label.into();
    press(id, Role::Button, label.clone(), true)
        .aria_expanded(open)
        .self_start()
        .justify_start()
        .h(u(ROW))
        .pr(u(6.0))
        .rounded(px(6.0))
        .text_size(u(text_size))
        .text_color(col(TEXT))
        .child(div().size(u(18.0)).child(triangle(open, 3.5, 3.0, 18.0)))
        .child(label)
}

/// What a fold holds, under its line and a little to the right of it, with a rule along its side.
pub fn folded() -> Div {
    let rule = div()
        .absolute()
        .left(u(8.5))
        .top_0()
        .bottom_0()
        .w(px(1.0))
        .bg(col(LINE));
    v_flex()
        .relative()
        .w_full()
        .pl(u(18.0))
        .gap(u(4.0))
        .child(rule)
}

/// A checkbox with its label after it. `name` is what a screen reader says.
pub fn check(id: &'static str, name: &'static str, label: &'static str, on: bool) -> Press {
    press(id, Role::CheckBox, name, true)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .group(id)
        .justify_start()
        .min_w_0()
        .min_h(u(ROW))
        .gap(u(8.0))
        .child(
            div()
                .flex_shrink_0()
                .size(u(16.0))
                .rounded(px(4.0))
                .border_1()
                .border_color(col(EDGE))
                .bg(col(WRITE))
                .group_hover(id, |s| s.bg(col(HOVER)))
                .when(on, |s| {
                    s.child(
                        canvas(
                            |_, _, _| (),
                            |b, _, window, _| {
                                let k = b.size.width / 14.0;
                                let at = |x: f32, y: f32| b.origin + point(k * x, k * y);
                                line(
                                    window,
                                    &[at(2.5, 6.8), at(5.8, 10.6), at(11.5, 2.8)],
                                    1.6,
                                    TEXT,
                                );
                            },
                        )
                        .size_full(),
                    )
                }),
        )
        .child(skin::text(label, T_BODY, TEXT).min_w_0())
}

// ---- fields

/// A field `width` points wide that opens a list to choose from, showing `shown` while it is closed. Each choice is its
/// label and whether it is the one in use. Without choices the field is greyed out.
pub fn pick(
    id: impl Into<ElementId>,
    name: &'static str,
    shown: impl Into<SharedString>,
    width: f32,
    choices: Vec<(SharedString, bool)>,
    cx: &App,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let shown: SharedString = shown.into();
    let (choices, on_pick) = (Rc::new(choices), Rc::new(on_pick));
    let look = ButtonCustomVariant::new(cx)
        .color(col(MUTED))
        .foreground(col(TEXT))
        .hover(col(HOVER))
        .active(col(PRESSED));
    Button::new(id)
        .accessibility_label(format!("{name}: {shown}"))
        .custom(look)
        .rounded(ButtonRounded::Size(px(9.0)))
        .flex_shrink_0()
        .w(u(width))
        .h(u(32.0))
        .px(u(11.0))
        .bg(col(FIELD))
        .border_1()
        .border_color(col(EDGE))
        .disabled(choices.is_empty())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(u(T_BODY))
                .line_height(line_height())
                .child(shown),
        )
        .child(
            div()
                .flex_shrink_0()
                .size(u(14.0))
                .text_color(col(TEXT))
                .child(triangle(true, 4.9, 3.15, 14.0)),
        )
        .dropdown_menu(move |menu, window, _| {
            let zoom = window.rem_size() / px(16.0);
            let menu = menu
                .min_w(px(width * zoom))
                .max_h(px(260.0 * zoom))
                .scrollable(true)
                .accessibility_label(name);
            choices
                .iter()
                .enumerate()
                .fold(menu, |menu, (n, (label, on))| {
                    let act = on_pick.clone();
                    menu.item(
                        list_line(label.clone(), *on)
                            .on_click(move |_, window, cx| act(n, window, cx)),
                    )
                })
        })
        .into_any_element()
}

/// One line of a list to choose from, highlighted while it is the choice in use.
fn list_line(label: SharedString, on: bool) -> PopupMenuItem {
    let spoken: SharedString = if on {
        format!("{label}, selected").into()
    } else {
        label.clone()
    };
    PopupMenuItem::element(move |_, _| {
        h_flex().flex_1().h(u(36.0)).mx(u(-6.0)).child(
            h_flex()
                .flex_1()
                .h(u(32.0))
                .px(u(10.7))
                .rounded(px(9.0))
                .border_1()
                .border_color(if on { col(EDGE) } else { transparent_black() })
                .line_height(line_height())
                .text_size(u(T_BODY))
                .text_color(col(if on { ACCENT_TEXT } else { TEXT }))
                .when(on, |s| s.bg(col(ACCENT_DIM)))
                .child(label.clone()),
        )
    })
    .accessibility_label(spoken)
}

/// A field for one line of text, as wide as the box around it, with Cut, Copy and Paste on the right button. `lit`
/// while it has the keyboard.
pub fn field(
    state: &Entity<InputState>,
    name: &'static str,
    text_size: f32,
    height: f32,
    lit: bool,
) -> Input {
    let input = Input::new(state)
        .aria_label(name)
        .focus_bordered(false)
        .border_color(col(if lit { ACCENT_TEXT } else { EDGE }))
        .context_menu(|menu, _, _| {
            menu.menu("Cut", Box::new(Cut))
                .menu("Copy", Box::new(Copy))
                .menu("Paste", Box::new(Paste))
        })
        .bg(col(WRITE))
        .px(u(height * 0.3))
        .text_size(u(text_size));
    // The method of this name that the field has of its own is for a field of many lines.
    Styled::h(input, u(height))
}

// ---- shapes

/// A rounded box for one item of the list.
pub fn card(fill: Ink, outline: Ink) -> Div {
    v_flex()
        .w_full()
        .p(u(12.0))
        .rounded(px(12.0))
        .bg(col(fill))
        .border_1()
        .border_color(col(outline))
}

/// A short label on a capsule: format, site, size.
pub fn chip(text: impl Into<SharedString>) -> Div {
    skin::text(text, T_SMALL, MUTED)
        .flex_shrink_0()
        .px(u(8.0))
        .py(u(2.0))
        .rounded_full()
        .bg(col(FIELD))
}

/// The round play mark of the "Video detected" banner.
pub fn play_badge() -> Div {
    div()
        .flex_shrink_0()
        .size(u(48.0))
        .rounded_full()
        .bg(col(ACCENT_FILL))
        .child(play(ON_ACCENT, 48.0, 10.0))
}

/// The triangle of a video, `tall` points from its middle to its top, in a box `side` points wide.
fn play(ink: Ink, side: f32, tall: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let (c, k) = (b.center(), b.size.width / side * tall / 10.0);
            let at = |x: f32, y: f32| c + point(k * x, k * y);
            polygon(
                window,
                &[at(-6.0, -10.0), at(-6.0, 10.0), at(10.0, 0.0)],
                ink,
            );
        },
    )
    .size_full()
}

/// Big picture for the empty list: a circle with an arrow going down into a tray.
pub fn empty_icon() -> Div {
    div()
        .size(u(76.0))
        .rounded_full()
        .border_3()
        .border_color(col(LINE))
        .child(
            canvas(
                |_, _, _| (),
                |b, _, window, _| {
                    let (c, k) = (b.center(), b.size.width / 70.0);
                    let at = |x: f32, y: f32| c + point(k * x, k * y);
                    line(window, &[at(0.0, -16.0), at(0.0, 8.0)], 3.5, MUTED);
                    line(
                        window,
                        &[at(-10.0, -2.0), at(0.0, 9.0), at(10.0, -2.0)],
                        3.5,
                        MUTED,
                    );
                    line(
                        window,
                        &[
                            at(-14.0, 13.0),
                            at(-14.0, 18.0),
                            at(14.0, 18.0),
                            at(14.0, 13.0),
                        ],
                        3.5,
                        MUTED,
                    );
                },
            )
            .size_full(),
        )
}

/// A wheel that turns while something is being read or fetched.
pub fn spinner(side: f32, color: Ink) -> Spinner {
    Spinner::new().with_size(px(side)).color(col(color))
}

/// Height of the picture of a video, and of the column of text beside it.
pub const THUMB: f32 = 72.0;

/// The picture of a video; a box with a spinner while it is read, or a play mark when there is none.
pub fn thumb(picture: Option<Arc<RenderImage>>, reading: bool, duration: Option<String>) -> Div {
    let round = px(8.0);
    let inside = match picture {
        Some(p) => img(p)
            .size_full()
            .object_fit(ObjectFit::Cover)
            .rounded(round)
            .into_any_element(),
        None if reading => h_flex()
            .size_full()
            .justify_center()
            .child(spinner(22.0, MUTED))
            .into_any_element(),
        None => play(EDGE, 128.0, 9.0).into_any_element(),
    };
    // The same on every picture, whatever the look of the window.
    let tag = duration.map(|d| {
        div()
            .absolute()
            .right(u(5.0))
            .bottom(u(5.0))
            .px(u(5.0))
            .py(u(1.0))
            .rounded(px(4.0))
            .bg(black().opacity(0.75))
            .text_size(u(11.5))
            .text_color(white())
            .child(d)
    });
    div()
        .relative()
        .flex_shrink_0()
        .w(u(128.0))
        .h(u(THUMB))
        .rounded(round)
        .bg(col(FIELD))
        .child(inside)
        .children(tag)
}

/// The name of a setting, in the column at the left of the settings.
pub fn setting(name: &'static str) -> Div {
    h_flex().w_full().gap(u(8.0)).min_h(u(ROW)).child(
        skin::text(name, T_CAPTION, MUTED)
            .flex_shrink_0()
            .w(u(122.0)),
    )
}

/// The box of the settings.
pub fn settings_box() -> Div {
    card(CARD, LINE).gap(u(6.0))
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
}
