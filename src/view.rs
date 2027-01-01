//! Everything that is drawn: title bar, address bar, settings, the list of videos, the bottom toolbar, the one question.
//! The state lives in `app`; this file reads a snapshot of it, and what the user does goes back as an `Action`.

use crate::app::{Action, Camallo, Found, Setup, Snapshot, best_cands};
use crate::detector::Kind as Media;
use crate::icons::Glyph;
use crate::job::{Job, Opts, State};
use crate::look::Mode;
use crate::probe::{Info, human_duration, human_size};
use crate::settings::{Container, MAX_PARALLEL, Quality, Settings};
use crate::skin::{
    self, ACCENT, ACCENT_DIM, ACCENT_TEXT, BG, CARD, DANGER, DANGER_DIM, Kind, LINE, MUTED, PANEL,
    STRONG, SUCCESS, T_BODY, T_CAPTION, T_TITLE, TEXT, bar, col, segmented, shade, swatches, text,
    u, whole_on_hover,
};
use crate::ui::{
    self, SMALL, T_NAME, THUMB, button, card, check, chip, clipped, close, field, fold, folded,
    icon_button, only_if, pick, pill, say, setting, tip,
};
use gpui_kit::base::FocusTrapElement as _;
use gpui_kit::component::{h_flex, scroll::ScrollableElement as _, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, BoxShadow, ClickEvent, Context, Div, Entity, Focusable as _, KeyBinding, Role,
    SharedString, Stateful, Window, actions, div, px,
};
use std::path::PathBuf;

/// The names of the accents, in the order of `Accent::ALL`.
const TINTS: [&str; 7] = [
    "Teal", "Blue", "Violet", "Magenta", "Red", "Green", "Graphite",
];
/// Height of the card of a video: its picture, the margin and the edge. All are the same, so the ones far from the
/// part of the list in view can be left as empty room.
const CARD_HEIGHT: f32 = THUMB + 26.0;
/// Downloads shown in the history.
const PAST: usize = 30;

actions!(camallo, [Dismiss]);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", Dismiss, Some("Camallo"))]);
}

/// What decides where each thing of the list is. While it stays the same, the places of the last drawing still hold.
#[derive(Clone, Copy, PartialEq)]
pub struct Shape {
    items: usize,
    found: usize,
    show_found: bool,
    show_history: bool,
    show_settings: bool,
}

/// The click that carries out what `make` gives.
fn on(
    cx: &Context<Camallo>,
    make: impl Fn() -> Action + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |app: &mut Camallo, _: &ClickEvent, window, cx| {
        cx.stop_propagation();
        app.act(make(), window, cx);
    })
}

/// The choice in a list that changes a setting: `edit` gets the settings and the place in the list.
fn sets(
    cx: &Context<Camallo>,
    edit: impl Fn(&mut Settings, usize) + 'static,
) -> impl Fn(usize, &mut Window, &mut App) + 'static {
    let app = cx.weak_entity();
    move |n, window, cx| {
        let _ = app.update(cx, |app, cx| app.change(|set| edit(set, n), window, cx));
    }
}

fn muted(s: impl Into<SharedString>) -> Div {
    text(s, T_CAPTION, MUTED)
}

/// A row with text on the left, which gives way, and buttons at its right end. In the order they are read, so the Tab
/// key goes from left to right.
fn split_row(left: impl IntoElement, right: Vec<AnyElement>) -> Div {
    h_flex()
        .w_full()
        .gap(u(8.0))
        .child(div().flex_1().min_w_0().child(left))
        .child(h_flex().flex_shrink_0().gap(u(8.0)).children(right))
}

/// What the file will be, in the selector of a video: "Best available", "1080p  ~240 MB", "Audio only (MP3)".
fn choice_label(o: &Opts, info: Option<&Info>) -> String {
    if o.audio {
        return "Audio only (MP3)".into();
    }
    let size = info
        .and_then(|i| i.size_for(o.height))
        .map(|s| format!("  ~{}", human_size(s)))
        .unwrap_or_default();
    match o.height {
        Some(h) => format!("{h}p{size}"),
        None => format!("Best available{size}"),
    }
}

/// The ways a video can be had, as type and height: best, each height that exists, or only the sound.
fn choices_of(info: Option<&Info>) -> Vec<(bool, Option<u32>)> {
    let mut all = vec![(false, None)];
    if let Some(info) = info {
        all.extend(info.qualities.iter().map(|q| (false, Some(q.height))));
        if info.has_audio {
            all.push((true, None));
        }
    }
    all
}

/// The line of the bottom bar that says what is going on.
fn status_line(snap: &Snapshot) -> String {
    if snap.status != "Ready" {
        return snap.status.clone();
    }
    let count = |want: fn(&Job) -> bool| snap.jobs.iter().filter(|j| want(j)).count();
    let running = count(|j| matches!(j.state, State::Running(_)));
    let waiting = count(|j| j.state == State::Queued);
    let reading = count(|j| !j.hidden && j.state == State::Fetching);
    let mut parts = vec![];
    if reading > 0 {
        parts.push(format!("{reading} being read"));
    }
    if running > 0 {
        parts.push(format!("{running} downloading"));
    }
    if waiting > 0 {
        parts.push(format!("{waiting} waiting"));
    }
    if parts.is_empty() {
        snap.ytdlp.clone()
    } else {
        parts.join(" · ")
    }
}

impl Camallo {
    /// Whether the keyboard is in this field.
    fn lit(
        state: &Entity<gpui_kit::component::input::InputState>,
        window: &Window,
        cx: &App,
    ) -> bool {
        state.read(cx).focus_handle(cx).is_focused(window)
    }

    /// Field, Add, browser, settings. The field has the focus at start, ready for a paste.
    fn address_bar(&self, snap: &Snapshot, window: &Window, cx: &Context<Self>) -> Div {
        let browser = cx.listener(|app: &mut Self, _: &ClickEvent, window, cx| {
            let typed = app.input.read(cx).value().to_string();
            let url =
                crate::job::valid_url(&typed).unwrap_or_else(|| "https://duckduckgo.com".into());
            app.act(Action::Browser(url), window, cx);
        });
        let settings = cx.listener(|app: &mut Self, _: &ClickEvent, _, cx| {
            app.show_settings = !app.show_settings;
            cx.notify();
        });
        let lit = Self::lit(&self.input, window, cx);
        let row = h_flex()
            .w_full()
            .gap(u(8.0))
            .child(div().flex_1().min_w_0().child(field(
                &self.input,
                "Address of a video or a playlist",
                T_NAME,
                38.0,
                lit,
            )))
            .child(
                pill("add", (Glyph::Plus, "Add"), Kind::Primary, T_NAME, cx)
                    .on_click(on(cx, || Action::AddTyped)),
            )
            .child(
                tip(
                    icon_button("browser", Glyph::Globe, false, "Built-in browser"),
                    "Open a page and let Camallo find the video",
                )
                .on_click(browser),
            )
            .child(
                tip(
                    icon_button("settings", Glyph::Settings, self.show_settings, "Settings"),
                    "Settings",
                )
                .on_click(settings),
            );
        let wrong = self.bad_input.then(|| {
            text(
                "That does not look like a link: it should start with http:// or https://",
                T_CAPTION,
                DANGER,
            )
            .pt(u(6.0))
        });
        v_flex()
            .flex_shrink_0()
            .w_full()
            .px(u(16.0))
            .py(u(12.0))
            .bg(col(PANEL))
            .border_b_1()
            .border_color(col(LINE))
            .child(row)
            .children(wrong)
            .when(self.show_settings, |s| {
                s.child(
                    div()
                        .pt(u(10.0))
                        .child(self.settings_card(snap, window, cx)),
                )
            })
    }

    fn settings_card(&self, snap: &Snapshot, window: &Window, cx: &Context<Self>) -> Div {
        let set = &snap.set;
        let dir = set.dir.display().to_string();
        let look = sets(cx, |set, n| set.mode = Mode::ALL[n]);
        let app = cx.weak_entity();
        let tint = move |accent, window: &mut Window, cx: &mut App| {
            let _ = app.update(cx, |app, cx| {
                app.change(|set| set.accent = accent, window, cx)
            });
        };
        let start = cx.listener(|app: &mut Self, _: &ClickEvent, window, cx| {
            app.change(|set| set.auto_start = !set.auto_start, window, cx)
        });
        let ytdlp = if snap.ytdlp.is_empty() {
            "starting…".to_string()
        } else {
            snap.ytdlp.clone()
        };
        let lit = Self::lit(&self.subdir, window, cx);
        ui::settings_box()
            .child(
                setting("Save to")
                    .child(
                        button("change", (Glyph::Pencil, "Change"), Kind::Soft, cx)
                            .on_click(on(cx, || Action::ChangeFolder)),
                    )
                    .child(
                        button(
                            "open-folder",
                            (Glyph::Folder, "Open folder"),
                            Kind::Soft,
                            cx,
                        )
                        .on_click(on(cx, || Action::OpenFolder)),
                    )
                    .child(
                        clipped("folder", dir.clone(), T_CAPTION, MUTED, dir)
                            .flex_1()
                            .pl(u(4.0)),
                    ),
            )
            .child(setting("Subfolder").child(div().w(u(200.0)).child(field(
                &self.subdir,
                "Subfolder",
                T_BODY,
                32.0,
                lit,
            ))))
            .child(
                setting("Downloads at once").child(pick(
                    "parallel",
                    "Downloads at once",
                    set.parallel.to_string(),
                    70.0,
                    (1..=MAX_PARALLEL)
                        .map(|n| (n.to_string().into(), n == set.parallel))
                        .collect(),
                    cx,
                    sets(cx, |set, n| set.parallel = n + 1),
                )),
            )
            .child(
                setting("Start at once").child(
                    check(
                        "auto-start",
                        "Start at once",
                        "Download a video as soon as it has been read",
                        set.auto_start,
                    )
                    .on_click(start),
                ),
            )
            .child(
                setting("Appearance")
                    .child(
                        segmented(
                            "look",
                            &["System", "Light", "Dark"],
                            Mode::ALL.iter().position(|m| *m == set.mode).unwrap_or(0),
                            true,
                            look,
                        )
                        .w(u(226.0)),
                    )
                    .child(
                        swatches("tint", TINTS, set.accent, tint)
                            .flex_shrink_0()
                            .pl(u(10.0)),
                    ),
            )
            .child(setting("yt-dlp").child(say(ytdlp, T_CAPTION, MUTED)))
    }

    /// yt-dlp and ffmpeg could not be had, or are being downloaded the first time: nothing can be read or downloaded
    /// until they are, so it is said at the top of the list, with the way out.
    fn setup_card(&self, snap: &Snapshot, cx: &Context<Self>) -> Option<Div> {
        let status = &snap.status;
        match &snap.setup {
            Setup::Failed(why) => Some(
                card(DANGER_DIM, DANGER)
                    .gap(u(4.0))
                    .child(text("yt-dlp and ffmpeg are not ready", 16.0, STRONG))
                    .child(say(why.clone(), T_CAPTION, TEXT))
                    .child(text(
                        "Camallo downloads them the first time it starts. Check the connection, then try again; \
                         what is in the list goes ahead once they are ready.",
                        T_CAPTION,
                        TEXT,
                    ))
                    .child(
                        h_flex().pt(u(6.0)).child(
                            button("retry-setup", (Glyph::RotateCw, "Try again"), Kind::Primary, cx)
                                .on_click(on(cx, || Action::RetrySetup)),
                        ),
                    ),
            ),
            // Only while something is downloaded: the quick check at every start would make it flash.
            Setup::Working
                if ["Downloading", "Unpacking", "Looking for"]
                    .iter()
                    .any(|w| status.starts_with(w)) =>
            {
                let words = v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(u(2.0))
                    .child(text(status.clone(), T_NAME, STRONG))
                    .child(muted(
                        "Camallo gets yt-dlp and ffmpeg once, the first time it starts. Links can be added meanwhile.",
                    ));
                Some(
                    card(CARD, LINE).child(
                        h_flex()
                            .gap(u(12.0))
                            .child(ui::spinner(18.0, ACCENT_TEXT))
                            .child(words),
                    ),
                )
            }
            _ => None,
        }
    }

    /// Something the user has to read, closed with OK.
    fn notice_card(&self, said: &str, cx: &Context<Self>) -> Div {
        card(DANGER_DIM, DANGER).child(split_row(
            say(said.to_string(), 14.0, TEXT),
            vec![
                button("notice-ok", "OK", Kind::Soft, cx)
                    .on_click(on(cx, || Action::DismissNotice))
                    .into_any_element(),
            ],
        ))
    }

    fn detected_card(&self, snap: &Snapshot, cx: &Context<Self>) -> Div {
        let found = &snap.found;
        let only_page = found.iter().all(|f| f.kind == Media::Page);
        let (first, best) = (found[0].cand(), best_cands(found));
        let title = snap.page_title.clone();
        let words = v_flex()
            .w_full()
            .gap(u(2.0))
            .child(text("Video detected", T_TITLE, ACCENT_TEXT))
            .when(!title.is_empty(), |s| {
                s.child(clipped(
                    "page-title",
                    title.clone(),
                    T_CAPTION,
                    MUTED,
                    title,
                ))
            })
            .when(only_page, |s| {
                s.child(muted(
                    "No stream address was seen; the page itself can be tried.",
                ))
            });
        let buttons = vec![
            button(
                "found-add",
                (Glyph::ListPlus, "Add to list"),
                Kind::Soft,
                cx,
            )
            .tooltip("Read it with yt-dlp and choose quality first")
            .on_click(on(cx, move || Action::AddCand(first.clone())))
            .into_any_element(),
            pill(
                "found-download",
                (Glyph::Download, "Download"),
                Kind::Primary,
                16.0,
                cx,
            )
            .on_click(on(cx, move || Action::DownloadAll(best.clone())))
            .into_any_element(),
        ];
        let head = h_flex()
            .w_full()
            .gap(u(12.0))
            .child(ui::play_badge())
            .child(split_row(words, buttons).flex_1().min_w_0());
        let more = (found.len() > 1).then(|| {
            let toggle = cx.listener(|app: &mut Self, _: &ClickEvent, _, cx| {
                app.show_found = !app.show_found;
                cx.notify();
            });
            fold(
                "all-found",
                format!("All {} addresses found", found.len()),
                T_BODY,
                self.show_found,
            )
            .mt(u(6.0))
            .on_click(toggle)
        });
        card(ACCENT_DIM, ACCENT).child(head).children(more).when(
            found.len() > 1 && self.show_found,
            |s| {
                s.child(
                    folded().children(
                        found
                            .iter()
                            .enumerate()
                            .map(|(n, f)| self.found_row(n, f, cx)),
                    ),
                )
            },
        )
    }

    fn found_row(&self, n: usize, f: &Found, cx: &Context<Self>) -> Div {
        let name = if f.title.is_empty() { &f.url } else { &f.title };
        let (now, later) = (f.cand(), f.cand());
        let words = h_flex()
            .w_full()
            .gap(u(8.0))
            .child(chip(f.kind.badge()))
            .children(f.size.map(|s| chip(human_size(s))))
            .child(clipped(
                ("found", n),
                name.clone(),
                T_CAPTION,
                MUTED,
                f.url.clone(),
            ));
        let buttons = vec![
            pill(
                ("found-get", n),
                (Glyph::Download, "Download"),
                Kind::Soft,
                SMALL,
                cx,
            )
            .on_click(on(cx, move || Action::Download(now.clone())))
            .into_any_element(),
            pill(
                ("found-list", n),
                (Glyph::ListPlus, "Add to list"),
                Kind::Ghost,
                SMALL,
                cx,
            )
            .on_click(on(cx, move || Action::AddCand(later.clone())))
            .into_any_element(),
        ];
        split_row(words, buttons)
    }

    /// Header over the videos of one playlist, with the actions that act on all of them.
    fn group_header(
        &self,
        name: &str,
        batch: u64,
        jobs: &[(usize, &Job)],
        cx: &Context<Self>,
    ) -> Div {
        let count = |want: fn(&Job) -> bool| {
            jobs.iter()
                .filter(|(_, j)| j.batch == batch && want(j))
                .count()
        };
        let ready = count(|j| j.state == State::Ready);
        let reading = count(|j| j.state == State::Fetching);
        let total = count(|_| true);
        let n = if reading > 0 {
            format!("{total} videos, {reading} being read")
        } else {
            format!("{total} videos")
        };
        let mut right = vec![muted(n).into_any_element()];
        if ready > 0 {
            right.push(
                pill(
                    ("batch-start", batch as usize),
                    (Glyph::Download, format!("Download {ready}")),
                    Kind::Soft,
                    SMALL,
                    cx,
                )
                .on_click(on(cx, move || Action::StartBatch(batch)))
                .into_any_element(),
            );
        }
        right.push(
            close(("batch-hide", batch as usize), "Remove these from the list")
                .on_click(on(cx, move || Action::HideBatch(batch)))
                .into_any_element(),
        );
        let words = h_flex()
            .w_full()
            .gap(u(8.0))
            .child(
                gpui_kit::component::Icon::new(Glyph::Folder)
                    .size(u(17.0))
                    .flex_shrink_0()
                    .text_color(col(ACCENT_TEXT)),
            )
            .child(clipped(
                ("batch", batch as usize),
                name.to_string(),
                T_NAME,
                STRONG,
                "",
            ));
        // The "x" stands above the ones of the cards.
        split_row(words, right).h(u(ui::ROW)).pl(u(2.0)).pr(u(13.0))
    }

    fn video_card(&self, i: usize, j: &Job, snap: &Snapshot, cx: &Context<Self>) -> Div {
        let outline = match &j.state {
            State::Failed(_) | State::NoInfo(_) => DANGER_DIM,
            _ => LINE,
        };
        let picture = j.thumb.as_ref().and_then(|u| snap.thumbs.get(u)).cloned();
        let why = |why: &str, or: &str| {
            let first = why.lines().next().filter(|l| !l.is_empty()).unwrap_or(or);
            clipped(
                ("why", i),
                first.to_string(),
                T_CAPTION,
                DANGER,
                why.to_string(),
            )
        };
        // Under the title: what is going on, then what it is.
        let first: Option<AnyElement> = match &j.state {
            State::Running(p) => Some(
                div()
                    .w_full()
                    .py(u(3.0))
                    .child(bar(("bar", i), Some(p / 100.0), ACCENT, cx))
                    .into_any_element(),
            ),
            State::Fetching => Some(muted("Reading with yt-dlp…").into_any_element()),
            State::NoInfo(e) => {
                Some(why(e, "yt-dlp could not read this address").into_any_element())
            }
            _ => None,
        };
        let second: Option<AnyElement> = match &j.state {
            State::Queued => Some(muted("Waiting").into_any_element()),
            State::Running(p) => {
                Some(muted(format!("Downloading {}%", p.round() as u32)).into_any_element())
            }
            State::Done => Some(text("Done", T_CAPTION, SUCCESS).into_any_element()),
            State::Cancelled => Some(muted("Cancelled").into_any_element()),
            State::Failed(e) => Some(why(e, "Failed").into_any_element()),
            State::NoInfo(_) => Some(
                muted("Open the page in the built-in browser and play the video.")
                    .truncate()
                    .into_any_element(),
            ),
            State::Fetching | State::Ready => None,
        };
        let wrong = matches!(j.state, State::Failed(_) | State::NoInfo(_));
        let chosen = matches!(j.state, State::Queued | State::Running(_) | State::Done);
        let words = v_flex()
            .flex_1()
            .min_w_0()
            .h(u(THUMB))
            .overflow_hidden()
            .gap(u(5.0))
            .child(clipped(
                ("title", i),
                j.label().to_string(),
                T_NAME,
                STRONG,
                j.url.clone(),
            ))
            .children(first)
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .gap(u(8.0))
                    .children(second)
                    .when(!wrong, |s| s.child(chip(ui::host_of(&j.url))))
                    .when(chosen, |s| s.child(chip(choice_label(&j.opts, None)))),
            );
        h_flex()
            .w_full()
            .h(u(CARD_HEIGHT))
            .px(u(12.0))
            .gap(u(12.0))
            .rounded(px(12.0))
            .bg(col(CARD))
            .border_1()
            .border_color(col(outline))
            .child(ui::thumb(
                picture,
                j.state == State::Fetching,
                j.duration.map(human_duration),
            ))
            .child(words)
            .child(
                h_flex()
                    .flex_shrink_0()
                    .gap(u(8.0))
                    .children(self.card_buttons(i, j, cx)),
            )
    }

    /// The buttons of a card in the order they are read; the "x" that removes it is always last.
    fn card_buttons(&self, i: usize, j: &Job, cx: &Context<Self>) -> Vec<AnyElement> {
        let remove = || {
            close(("remove", i), "Remove from the list")
                .on_click(on(cx, move || Action::Hide(i)))
                .into_any_element()
        };
        let retry = |kind| {
            button(("retry", i), (Glyph::RotateCw, "Retry"), kind, cx)
                .on_click(on(cx, move || Action::Retry(i)))
                .into_any_element()
        };
        let browse = {
            let url = j.url.clone();
            move || Action::Browser(url.clone())
        };
        match &j.state {
            State::Fetching => vec![remove()],
            State::NoInfo(_) => vec![
                ui::suggested(("browse", i), (Glyph::Globe, "Open in browser"), cx)
                    .tooltip("Open the page and let Camallo find the video")
                    .on_click(on(cx, browse))
                    .into_any_element(),
                retry(Kind::Ghost),
                remove(),
            ],
            State::Ready => vec![
                self.format_select(i, j, cx),
                button(
                    ("start", i),
                    (Glyph::Download, "Download"),
                    Kind::Primary,
                    cx,
                )
                .on_click(on(cx, move || Action::Start(i)))
                .into_any_element(),
                remove(),
            ],
            // A round "x" where the card's own "x" was: a second click on Download lands on nothing.
            State::Queued | State::Running(_) => vec![
                close(("cancel", i), "Cancel the download")
                    .on_click(on(cx, move || Action::Cancel(i)))
                    .into_any_element(),
            ],
            State::Done => {
                let mut all = vec![];
                if let Some(p) = &j.out {
                    let (open, show) = (p.clone(), p.clone());
                    all.push(
                        button(("open", i), (Glyph::Play, "Open"), Kind::Primary, cx)
                            .on_click(on(cx, move || Action::Open(open.clone())))
                            .into_any_element(),
                    );
                    all.push(
                        button(("show", i), (Glyph::Folder, "Show"), Kind::Soft, cx)
                            .tooltip("Show in the folder")
                            .on_click(on(cx, move || Action::Reveal(show.clone())))
                            .into_any_element(),
                    );
                }
                all.push(remove());
                all
            }
            State::Cancelled => vec![retry(Kind::Soft), remove()],
            State::Failed(_) => vec![
                retry(Kind::Soft),
                button(("browse", i), (Glyph::Globe, "Browser"), Kind::Ghost, cx)
                    .tooltip("Open the page in the built-in browser")
                    .on_click(on(cx, browse))
                    .into_any_element(),
                remove(),
            ],
        }
    }

    /// The choice of one video.
    fn format_select(&self, i: usize, j: &Job, cx: &Context<Self>) -> AnyElement {
        let info = j.info.as_ref();
        let all = choices_of(info);
        let lines = all
            .iter()
            .map(|&(audio, height)| {
                let o = Opts {
                    audio,
                    height,
                    ..j.opts
                };
                let on = j.opts.audio == audio && (audio || j.opts.height == height);
                (choice_label(&o, info).into(), on)
            })
            .collect();
        let app = cx.weak_entity();
        pick(
            ("format", i),
            "Type and quality",
            choice_label(&j.opts, info),
            238.0,
            lines,
            cx,
            move |n, window, cx| {
                let (audio, height) = all[n];
                let _ = app.update(cx, |app, cx| {
                    app.act(Action::Choose(i, audio, height), window, cx)
                });
            },
        )
    }

    fn empty_list(&self) -> Div {
        v_flex()
            .w_full()
            .items_center()
            .pt(u(44.0))
            .gap(u(4.0))
            .child(ui::empty_icon().mb(u(8.0)))
            .child(text("Add a video or a playlist", 19.0, STRONG))
            .child(muted(
                "Paste a link above and press Add. Camallo reads it with yt-dlp,",
            ))
            .child(muted(
                "you choose type and quality for each video, then press Download.",
            ))
            .child(
                muted(
                    "If a site is not supported, open it in the built-in browser and play the video.",
                )
                .pt(u(6.0)),
            )
    }

    fn history_list(&self, snap: &Snapshot, cx: &Context<Self>) -> Div {
        let toggle = cx.listener(|app: &mut Self, _: &ClickEvent, _, cx| {
            app.show_history = !app.show_history;
            cx.notify();
        });
        let rows = snap.history.iter().rev().take(PAST).enumerate();
        let rows = rows.map(|(n, h)| {
            let mut right = vec![];
            if !h.path.is_empty() {
                let (open, show) = (PathBuf::from(&h.path), PathBuf::from(&h.path));
                right.push(
                    pill(
                        ("past-open", n),
                        (Glyph::Play, "Open"),
                        Kind::Soft,
                        SMALL,
                        cx,
                    )
                    .on_click(on(cx, move || Action::Open(open.clone())))
                    .into_any_element(),
                );
                right.push(
                    pill(
                        ("past-show", n),
                        (Glyph::Folder, "Show"),
                        Kind::Ghost,
                        SMALL,
                        cx,
                    )
                    .on_click(on(cx, move || Action::Reveal(show.clone())))
                    .into_any_element(),
                );
            }
            let name = clipped(
                ("past", n),
                h.title.clone(),
                T_CAPTION,
                MUTED,
                h.url.clone(),
            );
            split_row(name, right).min_h(u(ui::ROW))
        });
        v_flex()
            .w_full()
            .pt(u(6.0))
            .child(
                fold(
                    "history",
                    format!("History ({})", snap.history.len()),
                    T_NAME,
                    self.show_history,
                )
                .on_click(toggle),
            )
            .when(self.show_history, |s| {
                s.child(
                    folded()
                        .child(
                            h_flex().child(
                                pill(
                                    "clear-history",
                                    (Glyph::Trash, "Clear history"),
                                    Kind::Ghost,
                                    SMALL,
                                    cx,
                                )
                                .on_click(on(cx, || Action::AskClearHistory)),
                            ),
                        )
                        .children(rows),
                )
            })
    }

    /// Whether the thing at `place` in the list is in view or near it, going by where it was when drawn last.
    fn in_reach(&self, place: usize, window: &Window) -> bool {
        let Some(b) = self.scroll.bounds_for_item(place) else {
            return true;
        };
        let reach = window.viewport_size().height;
        let top = b.origin.y + self.scroll.offset().y - self.scroll.bounds().origin.y;
        top + b.size.height > -reach && top < reach * 2.0
    }

    fn list(&mut self, snap: &Snapshot, window: &Window, cx: &Context<Self>) -> Div {
        // Newest address first; the videos of a playlist keep their order inside it.
        let mut order: Vec<(usize, &Job)> = snap
            .jobs
            .iter()
            .enumerate()
            .filter(|(_, j)| !j.hidden)
            .collect();
        order.sort_by(|(ia, a), (ib, b)| b.batch.cmp(&a.batch).then(ia.cmp(ib)));

        let mut items: Vec<AnyElement> = vec![];
        items.extend(self.setup_card(snap, cx).map(IntoElement::into_any_element));
        if let Some(said) = &snap.notice {
            items.push(self.notice_card(said, cx).into_any_element());
        }
        let detected = snap.armed && !snap.found.is_empty();
        if detected {
            items.push(self.detected_card(snap, cx).into_any_element());
        }
        if order.is_empty() {
            items.push(self.empty_list().into_any_element());
        }
        // A channel can hold hundreds of videos. When nothing moved since the last drawing, the ones far from the
        // part in view are only room of the same height.
        let shape = Shape {
            items: items.len() + order.len(),
            found: if detected { snap.found.len() } else { 0 },
            show_found: self.show_found,
            show_history: self.show_history,
            show_settings: self.show_settings,
        };
        let same = self.drawn.replace(shape) == Some(shape);
        let mut last_batch = None;
        for &(i, j) in &order {
            if j.is_entry && last_batch != Some(j.batch) {
                let name = j.group.as_deref().unwrap_or("Playlist");
                items.push(
                    self.group_header(name, j.batch, &order, cx)
                        .into_any_element(),
                );
            }
            last_batch = Some(j.batch);
            items.push(if same && !self.in_reach(items.len(), window) {
                div().h(u(CARD_HEIGHT)).into_any_element()
            } else {
                self.video_card(i, j, snap, cx).into_any_element()
            });
        }
        if !snap.history.is_empty() {
            items.push(self.history_list(snap, cx).into_any_element());
        }
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .id("list")
                    .size_full()
                    // Room for the scroll bar, beside the cards and not over their buttons.
                    .pr(u(16.0))
                    .flex()
                    .flex_col()
                    .gap(u(10.0))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .children(
                        items
                            .into_iter()
                            .map(|item| div().w_full().flex_shrink_0().child(item)),
                    ),
            )
            .vertical_scrollbar(&self.scroll)
    }

    /// The bottom bar, in the order it is read: folder, clear, the choices for all, what is going on, Download.
    fn toolbar(&self, snap: &Snapshot, cx: &Context<Self>) -> Div {
        let set = &snap.set;
        let ready = snap
            .jobs
            .iter()
            .filter(|j| !j.hidden && j.state == State::Ready)
            .count();
        // Video formats say nothing about a sound alone.
        let containers = if set.audio_only {
            vec![]
        } else {
            Container::ALL.to_vec()
        };
        let qualities = if set.audio_only {
            vec![]
        } else {
            Quality::ALL.to_vec()
        };
        let status = status_line(snap);
        let color = if status.starts_with("Setup failed") {
            DANGER
        } else {
            MUTED
        };
        let line = h_flex()
            .flex_1()
            .min_w_0()
            .justify_end()
            .child(text(status.clone(), T_CAPTION, color).min_w_0().truncate());
        let label = if ready > 1 {
            format!("Download all ({ready})")
        } else {
            "Download".to_string()
        };
        let download = pill(
            "download-all",
            (Glyph::Download, label),
            Kind::Primary,
            16.0,
            cx,
        );
        h_flex()
            .flex_shrink_0()
            .w_full()
            .px(u(16.0))
            .py(u(10.0))
            .gap(u(8.0))
            .bg(col(PANEL))
            .border_t_1()
            .border_color(col(LINE))
            .child(
                tip(
                    icon_button(
                        "folder-button",
                        Glyph::Folder,
                        false,
                        "Open the download folder",
                    ),
                    "Open the download folder",
                )
                .on_click(on(cx, || Action::OpenFolder)),
            )
            .child(
                tip(
                    icon_button("clear", Glyph::Trash, false, "Clear finished and failed"),
                    "Clear finished and failed downloads from the list",
                )
                .on_click(on(cx, || Action::ClearOver)),
            )
            .child(muted("For all:").flex_shrink_0())
            .child(
                segmented(
                    "type",
                    &["Video", "Audio (MP3)"],
                    usize::from(set.audio_only),
                    true,
                    sets(cx, |set, n| set.audio_only = n == 1),
                )
                .flex_shrink_0()
                .w(u(192.0)),
            )
            .child(pick(
                "container",
                "Container",
                set.container.short(),
                80.0,
                containers
                    .iter()
                    .map(|c| (c.label().into(), *c == set.container))
                    .collect(),
                cx,
                sets(cx, |set, n| set.container = Container::ALL[n]),
            ))
            .child(pick(
                "quality",
                "Quality",
                set.quality.label(),
                106.0,
                qualities
                    .iter()
                    .map(|q| (q.label().into(), *q == set.quality))
                    .collect(),
                cx,
                sets(cx, |set, n| set.quality = Quality::ALL[n]),
            ))
            .child(whole_on_hover(line, "status", status, T_CAPTION))
            .child(only_if(ready > 0, download).on_click(on(cx, || Action::StartAll)))
    }

    /// "Clear history" asks first: the list of past downloads is saved, and once cleared it is gone.
    fn clear_question(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        if !self.confirm_clear {
            return None;
        }
        let title = "Clear the history?";
        // The safe answer leads; the one that throws the list away is red and last.
        let answers = h_flex()
            .pt(u(18.0))
            .gap(u(8.0))
            .child(
                button("keep-history", "Keep history", Kind::Primary, cx)
                    .on_click(on(cx, || Action::KeepHistory)),
            )
            .child(
                button(
                    "yes-clear",
                    (Glyph::Trash, "Clear history"),
                    Kind::Danger,
                    cx,
                )
                .on_click(on(cx, || Action::ClearHistory)),
            );
        let sheet = v_flex()
            .id("sheet")
            .role(Role::AlertDialog)
            .aria_label(title)
            .occlude()
            .w(u(412.0))
            .p(u(16.0))
            .rounded(px(12.0))
            .bg(col(PANEL))
            .border_1()
            .border_color(col(LINE))
            .shadow(vec![
                BoxShadow::new(px(0.0), px(8.0), shade(0.4)).blur_radius(px(20.0)),
            ])
            .child(text(title, T_TITLE, STRONG))
            .child(
                muted(
                    "The list of past downloads is emptied for good. The downloaded files stay where they are.",
                )
                .pt(u(8.0)),
            )
            .child(answers);
        Some(
            div()
                .id("over-the-window")
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(shade(0.4))
                .on_click(on(cx, || Action::KeepHistory))
                .child(sheet.focus_trap("question", &self.question)),
        )
    }
}

impl Render for Camallo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (snap, gone) = self.snapshot();
        for picture in gone {
            cx.drop_image(picture, Some(window));
        }
        let labels = skin::TitleLabels {
            minimize: "Minimize".into(),
            maximize: "Maximize".into(),
            restore: "Restore".into(),
            close: "Close".into(),
        };
        let title = skin::title_bar("Camallo", labels, window, |window, _| {
            window.remove_window()
        });
        let address = self.address_bar(&snap, window, cx);
        let list = self.list(&snap, window, cx);
        v_flex()
            .id("camallo")
            .relative()
            .size_full()
            .bg(col(BG))
            .text_size(u(T_BODY))
            .text_color(col(TEXT))
            .line_height(ui::line_height())
            .key_context("Camallo")
            .track_focus(&self.focus)
            .on_action(cx.listener(|app, _: &Dismiss, window, cx| {
                if app.confirm_clear {
                    app.act(Action::KeepHistory, window, cx);
                }
            }))
            // A press takes the keyboard from whatever had it; a field under the pointer takes it for itself right after.
            .capture_any_mouse_down(cx.listener(|app, _, window, cx| app.take_keyboard(window, cx)))
            .child(title)
            .child(address)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .py(u(16.0))
                    .pl(u(16.0))
                    .child(list),
            )
            .child(self.toolbar(&snap, cx))
            .children(self.clear_question(cx))
    }
}
