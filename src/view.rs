//! Everything that is drawn: title bar, address bar, the list of videos, the bottom toolbar.
//! The window state lives in `app`; this file only reads a snapshot and says what the user did.

use crate::app::{Action, App, Found, Setup, Snapshot, best_cands};
use crate::detector::Kind;
use crate::job::{Job, Opts, State};
use crate::probe::{Info, human_duration, human_size};
use crate::settings::{Container, HistoryItem, MAX_PARALLEL, Quality};
use crate::ui;
use eframe::egui::{self, Margin, RichText, Stroke};
use std::path::PathBuf;

fn muted(t: impl Into<String>) -> RichText {
    RichText::new(t.into()).color(ui::MUTED).size(13.0)
}

/// A line of text that stops at the edge instead of pushing the buttons away.
fn clipped(ui: &mut egui::Ui, text: RichText) -> egui::Response {
    ui.add(egui::Label::new(text).truncate())
}

/// A row with text on the left and buttons at its right end. Both are added in the order they are read, so the Tab
/// key goes from left to right. The buttons' width is measured as they are drawn and kept under `id` for the next
/// frame, so no row needs a width written in advance.
fn split_row(
    ui: &mut egui::Ui,
    id: egui::Id,
    height: f32,
    text: impl FnOnce(&mut egui::Ui),
    buttons: impl FnOnce(&mut egui::Ui),
) {
    let key = id.with("buttons");
    let gap = ui.spacing().item_spacing.x;
    let width: f32 = ui.data(|d| d.get_temp(key)).unwrap_or(0.0);
    let left = (ui.available_width() - width - gap).max(120.0);
    ui.allocate_ui_with_layout(
        egui::vec2(left, height),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_width(left);
            text(ui);
        },
    );
    ui::push_right(ui, width);
    let start = ui.cursor().left();
    buttons(ui);
    let used = (ui.cursor().left() - start - gap).max(0.0);
    if (used - width).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(key, used));
        ui.ctx().request_repaint();
    }
}

/// The round "x" that takes a card off the list.
fn remove_button(ui: &mut egui::Ui, i: usize, actions: &mut Vec<Action>) {
    let label = "Remove from the list";
    if ui::close(ui, label).on_hover_text(label).clicked() {
        actions.push(Action::Hide(i));
    }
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

/// The two ends of the card: picture on the left, a column of text, and the buttons on the right.
fn card_row(
    ui: &mut egui::Ui,
    id: egui::Id,
    thumb: impl FnOnce(&mut egui::Ui),
    text: impl FnOnce(&mut egui::Ui),
    buttons: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        thumb(ui);
        split_row(ui, id, ui::THUMB.y, text, buttons);
    });
}

/// Something the user has to read, closed with OK.
fn notice_card(ui: &mut egui::Ui, text: &str, actions: &mut Vec<Action>) {
    ui::card(ui, ui::DANGER_DIM, Stroke::new(1.0, ui::DANGER), |ui| {
        ui.horizontal(|ui| {
            let ok = ui::pill_width(ui, "OK", ui::BUTTON_TEXT);
            let left = (ui.available_width() - ok - ui.spacing().item_spacing.x).max(140.0);
            ui.allocate_ui_with_layout(
                egui::vec2(left, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(left);
                    ui.add(egui::Label::new(RichText::new(text).size(14.0).color(ui::TEXT)).wrap());
                },
            );
            if ui::button(ui, "OK", ui::Kind::Soft).clicked() {
                actions.push(Action::DismissNotice);
            }
        });
    });
}

fn detected_card(ui: &mut egui::Ui, found: &[Found], page_title: &str, actions: &mut Vec<Action>) {
    let only_page = found.iter().all(|f| f.kind == Kind::Page);
    let id = ui.make_persistent_id("detected");
    ui::card(ui, ui::ACCENT_DIM, Stroke::new(1.5, ui::ACCENT), |ui| {
        ui.horizontal(|ui| {
            ui::play_badge(ui);
            split_row(
                ui,
                id,
                ui::BADGE,
                |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new("Video detected")
                            .size(17.0)
                            .strong()
                            .color(ui::ACCENT_TEXT),
                    );
                    if !page_title.is_empty() {
                        clipped(ui, muted(page_title));
                    }
                    if only_page {
                        ui.label(muted(
                            "No stream address was seen; the page itself can be tried.",
                        ));
                    }
                },
                |ui| {
                    if ui::button(ui, (ui::Icon::ListPlus, "Add to list"), ui::Kind::Soft)
                        .on_hover_text("Read it with yt-dlp and choose quality first")
                        .clicked()
                    {
                        actions.push(Action::AddCand(found[0].cand()));
                    }
                    if ui::pill(
                        ui,
                        (ui::Icon::Download, "Download"),
                        ui::Kind::Primary,
                        16.0,
                    )
                    .clicked()
                    {
                        actions.push(Action::DownloadAll(best_cands(found)));
                    }
                },
            );
        });
        if found.len() > 1 {
            ui.collapsing(format!("All {} addresses found", found.len()), |ui| {
                for (n, f) in found.iter().enumerate() {
                    let row = ui.make_persistent_id(("found", n));
                    ui.horizontal(|ui| {
                        split_row(
                            ui,
                            row,
                            24.0,
                            |ui| {
                                ui.horizontal(|ui| {
                                    ui::chip(ui, f.kind.badge());
                                    if let Some(n) = f.size {
                                        ui::chip(ui, &human_size(n));
                                    }
                                    let name = if f.title.is_empty() {
                                        f.url.clone()
                                    } else {
                                        f.title.clone()
                                    };
                                    clipped(ui, muted(name)).on_hover_text(&f.url);
                                });
                            },
                            |ui| {
                                if ui::pill(
                                    ui,
                                    (ui::Icon::Download, "Download"),
                                    ui::Kind::Soft,
                                    13.0,
                                )
                                .clicked()
                                {
                                    actions.push(Action::Download(f.cand()));
                                }
                                if ui::pill(
                                    ui,
                                    (ui::Icon::ListPlus, "Add to list"),
                                    ui::Kind::Ghost,
                                    13.0,
                                )
                                .clicked()
                                {
                                    actions.push(Action::AddCand(f.cand()));
                                }
                            },
                        );
                    });
                }
            });
        }
    });
}

/// Header over the videos of one playlist, with the actions that act on all of them.
fn group_header(
    ui: &mut egui::Ui,
    name: &str,
    batch: u64,
    jobs: &[(usize, &Job)],
    actions: &mut Vec<Action>,
) {
    let mine = || jobs.iter().filter(|(_, j)| j.batch == batch);
    let ready = mine().filter(|(_, j)| j.state == State::Ready).count();
    let reading = mine().filter(|(_, j)| j.state == State::Fetching).count();
    let total = mine().count();
    let id = ui.make_persistent_id(("group", batch));
    ui.horizontal(|ui| {
        ui.add_space(2.0);
        ui::draw_icon_inline(ui, ui::Icon::Folder, ui::ACCENT_TEXT);
        split_row(
            ui,
            id,
            24.0,
            |ui| {
                ui.horizontal(|ui| {
                    clipped(ui, RichText::new(name).size(15.0).strong());
                });
            },
            |ui| {
                let n = if reading > 0 {
                    format!("{total} videos, {reading} being read")
                } else {
                    format!("{total} videos")
                };
                ui.label(muted(n));
                if ready > 0
                    && ui::pill(
                        ui,
                        (ui::Icon::Download, &*format!("Download {ready}")),
                        ui::Kind::Soft,
                        13.0,
                    )
                    .clicked()
                {
                    actions.push(Action::StartBatch(batch));
                }
                let label = "Remove these from the list";
                if ui::close(ui, label).on_hover_text(label).clicked() {
                    actions.push(Action::HideBatch(batch));
                }
            },
        );
    });
}

fn video_card(ui: &mut egui::Ui, i: usize, j: &Job, snap: &Snapshot, actions: &mut Vec<Action>) {
    let outline = match &j.state {
        State::Failed(_) => Stroke::new(1.0, ui::DANGER_DIM),
        State::NoInfo(_) => Stroke::new(1.0, ui::ACCENT_DIM),
        _ => Stroke::new(1.0, ui::LINE),
    };
    let tex = j.thumb.as_ref().and_then(|u| snap.thumbs.get(u));
    let duration = j.duration.map(human_duration);
    let reading = j.state == State::Fetching;
    let id = ui.make_persistent_id(("card", i));
    ui::card(ui, ui::CARD, outline, |ui| {
        card_row(
            ui,
            id,
            |ui| ui::thumb(ui, tex, reading, duration.as_deref()),
            |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                clipped(ui, RichText::new(j.label()).size(15.0).strong()).on_hover_text(&j.url);
                match &j.state {
                    State::Running(p) => ui::bar(ui, *p),
                    State::Fetching => {
                        ui.label(muted("Reading with yt-dlp…"));
                    }
                    State::NoInfo(why) => {
                        let first = why
                            .lines()
                            .next()
                            .unwrap_or("yt-dlp could not read this address");
                        clipped(ui, RichText::new(first).size(13.0).color(ui::DANGER))
                            .on_hover_text(why);
                    }
                    _ => {}
                }
                ui.horizontal(|ui| {
                    match &j.state {
                        State::Queued => {
                            ui.label(muted("Waiting"));
                        }
                        State::Running(p) => {
                            ui.label(muted(format!("Downloading {}%", p.round() as u32)));
                        }
                        State::Done => {
                            ui.label(RichText::new("Done").size(13.0).color(ui::ACCENT_TEXT));
                        }
                        State::Cancelled => {
                            ui.label(muted("Cancelled"));
                        }
                        State::Failed(why) => {
                            let first = why.lines().next().unwrap_or("Failed");
                            clipped(ui, RichText::new(first).size(13.0).color(ui::DANGER)).on_hover_text(why);
                        }
                        State::NoInfo(_) => {
                            ui.label(muted("Open the page in the built-in browser and play the video: a Download button will appear."));
                        }
                        State::Fetching | State::Ready => {}
                    }
                    if !matches!(j.state, State::Failed(_) | State::NoInfo(_)) {
                        ui::chip(ui, &ui::host_of(&j.url));
                    }
                    if matches!(j.state, State::Queued | State::Running(_) | State::Done) {
                        ui::chip(ui, &choice_label(&j.opts, None));
                    }
                });
            },
            // The buttons in the order they are read; the "x" that removes the card is always last.
            |ui| match &j.state {
                State::Fetching => remove_button(ui, i, actions),
                State::NoInfo(_) => {
                    if ui::pill(
                        ui,
                        (ui::Icon::Globe, "Open in browser"),
                        ui::Kind::Selected,
                        14.0,
                    )
                    .on_hover_text("Open the page and let Camallo find the video")
                    .clicked()
                    {
                        actions.push(Action::Browser(j.url.clone()));
                    }
                    if ui::button(ui, (ui::Icon::Retry, "Retry"), ui::Kind::Ghost).clicked() {
                        actions.push(Action::Retry(i));
                    }
                    remove_button(ui, i, actions);
                }
                State::Ready => {
                    format_select(ui, i, j, actions);
                    if ui::pill(
                        ui,
                        (ui::Icon::Download, "Download"),
                        ui::Kind::Primary,
                        14.0,
                    )
                    .clicked()
                    {
                        actions.push(Action::Start(i));
                    }
                    remove_button(ui, i, actions);
                }
                State::Queued | State::Running(_) => {
                    // A round "x" where the card's own "x" was: a second click on Download lands on nothing.
                    let label = "Cancel the download";
                    if ui::close(ui, label).on_hover_text(label).clicked() {
                        actions.push(Action::Cancel(i));
                    }
                }
                State::Done => {
                    if let Some(p) = &j.out {
                        if ui::button(ui, (ui::Icon::Play, "Open"), ui::Kind::Primary).clicked() {
                            actions.push(Action::Open(p.clone()));
                        }
                        if ui::button(ui, (ui::Icon::Folder, "Show"), ui::Kind::Soft)
                            .on_hover_text("Show in the folder")
                            .clicked()
                        {
                            actions.push(Action::Reveal(p.clone()));
                        }
                    }
                    remove_button(ui, i, actions);
                }
                State::Cancelled => {
                    if ui::button(ui, (ui::Icon::Retry, "Retry"), ui::Kind::Soft).clicked() {
                        actions.push(Action::Retry(i));
                    }
                    remove_button(ui, i, actions);
                }
                State::Failed(_) => {
                    if ui::button(ui, (ui::Icon::Retry, "Retry"), ui::Kind::Soft).clicked() {
                        actions.push(Action::Retry(i));
                    }
                    if ui::button(ui, (ui::Icon::Globe, "Browser"), ui::Kind::Ghost)
                        .on_hover_text("Open the page in the built-in browser")
                        .clicked()
                    {
                        actions.push(Action::Browser(j.url.clone()));
                    }
                    remove_button(ui, i, actions);
                }
            },
        );
    });
}

/// The choice of one video: best, each height that exists, or only the sound.
fn format_select(ui: &mut egui::Ui, i: usize, j: &Job, actions: &mut Vec<Action>) {
    let info = j.info.as_ref();
    let combo = egui::ComboBox::from_id_salt(("format", i))
        .selected_text(choice_label(&j.opts, info))
        .width(170.0)
        .show_ui(ui, |ui| {
            let mut pick = |ui: &mut egui::Ui, audio: bool, height: Option<u32>| {
                let o = Opts {
                    audio,
                    height,
                    ..j.opts
                };
                let on = j.opts.audio == audio && (audio || j.opts.height == height);
                if ui.selectable_label(on, choice_label(&o, info)).clicked() {
                    actions.push(Action::Choose(i, audio, height));
                }
            };
            pick(ui, false, None);
            if let Some(info) = info {
                for q in &info.qualities {
                    pick(ui, false, Some(q.height));
                }
                if info.has_audio {
                    pick(ui, true, None);
                }
            }
        });
    ui::keep_in_view(&combo.response);
}

/// yt-dlp and ffmpeg could not be had, or are being downloaded the first time: nothing can be read or downloaded
/// until they are, so it is said at the top of the list, with the way out.
fn setup_card(ui: &mut egui::Ui, setup: &Setup, status: &str, actions: &mut Vec<Action>) {
    match setup {
        Setup::Failed(why) => {
            ui::card(ui, ui::DANGER_DIM, Stroke::new(1.0, ui::DANGER), |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(
                    RichText::new("yt-dlp and ffmpeg are not ready")
                        .size(16.0)
                        .strong()
                        .color(ui::TEXT),
                );
                ui.add(egui::Label::new(RichText::new(why).size(13.0).color(ui::TEXT)).wrap());
                ui.label(muted(
                    "Camallo downloads them the first time it starts. Check the connection, then try again; \
                     what is in the list goes ahead once they are ready.",
                ));
                ui.add_space(6.0);
                if ui::button(ui, (ui::Icon::Retry, "Try again"), ui::Kind::Primary).clicked() {
                    actions.push(Action::RetrySetup);
                }
            });
            ui.add_space(4.0);
        }
        // Only while something is downloaded: the quick check at every start would make it flash.
        Setup::Working
            if ["Downloading", "Unpacking", "Looking for"]
                .iter()
                .any(|w| status.starts_with(w)) =>
        {
            ui::card(ui, ui::CARD, Stroke::new(1.0, ui::LINE), |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(18.0).color(ui::ACCENT_TEXT));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(RichText::new(status).size(15.0).strong().color(ui::TEXT));
                        ui.label(muted(
                            "Camallo gets yt-dlp and ffmpeg once, the first time it starts. Links can be added meanwhile.",
                        ));
                    });
                });
            });
            ui.add_space(4.0);
        }
        _ => {}
    }
}

fn empty_list(ui: &mut egui::Ui) {
    ui.add_space((ui.available_height() * 0.10).max(10.0));
    ui.vertical_centered(|ui| {
        ui::empty_icon(ui);
        ui.add_space(6.0);
        ui.label(
            RichText::new("Add a video or a playlist")
                .size(19.0)
                .strong(),
        );
        ui.label(muted(
            "Paste a link above and press Add. Camallo reads it with yt-dlp,",
        ));
        ui.label(muted(
            "you choose type and quality for each video, then press Download.",
        ));
        ui.add_space(4.0);
        ui.label(muted(
            "If a site is not supported, open it in the built-in browser and play the video.",
        ));
    });
}

fn history_list(ui: &mut egui::Ui, history: &[HistoryItem], actions: &mut Vec<Action>) {
    ui.add_space(6.0);
    ui.collapsing(
        RichText::new(format!("History ({})", history.len()))
            .size(15.0)
            .strong(),
        |ui| {
            if ui::pill(
                ui,
                (ui::Icon::Trash, "Clear history"),
                ui::Kind::Ghost,
                13.0,
            )
            .clicked()
            {
                actions.push(Action::AskClearHistory);
            }
            for (n, h) in history.iter().rev().take(30).enumerate() {
                let row = ui.make_persistent_id(("history", n));
                ui.horizontal(|ui| {
                    split_row(
                        ui,
                        row,
                        24.0,
                        |ui| {
                            clipped(ui, muted(&h.title)).on_hover_text(&h.url);
                        },
                        |ui| {
                            if !h.path.is_empty() {
                                if ui::pill(ui, (ui::Icon::Play, "Open"), ui::Kind::Soft, 13.0)
                                    .clicked()
                                {
                                    actions.push(Action::Open(PathBuf::from(&h.path)));
                                }
                                if ui::pill(ui, (ui::Icon::Folder, "Show"), ui::Kind::Ghost, 13.0)
                                    .clicked()
                                {
                                    actions.push(Action::Reveal(PathBuf::from(&h.path)));
                                }
                            }
                        },
                    );
                });
            }
        },
    );
}

impl App {
    fn address_bar(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            // Field, Add, browser, settings: added in the order they are read, so the field is the first stop of
            // the Tab key, and it has the focus at start, ready for a paste.
            let gap = ui.spacing().item_spacing.x;
            let add_w = ui::pill_width(ui, (ui::Icon::Plus, "Add"), 15.0);
            let field_w =
                (ui.available_width() - add_w - 2.0 * ui::ICON_BUTTON - 3.0 * gap).max(160.0);
            let r = ui.add_sized(
                [field_w, 38.0],
                egui::TextEdit::singleline(&mut self.input)
                    .hint_text("Paste the link of a video or a playlist")
                    .margin(Margin::symmetric(14, 9))
                    .align(egui::Align2::LEFT_CENTER),
            );
            ui::edit_menu(&r);
            if !self.focused_once {
                r.request_focus();
                self.focused_once = true;
            }
            if r.changed() {
                self.bad_input = false;
            }
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if enter {
                // Enter adds and leaves the field ready for the next link.
                r.request_focus();
            }
            let go = ui::pill(ui, (ui::Icon::Plus, "Add"), ui::Kind::Primary, 15.0).clicked();
            if go || enter {
                actions.push(Action::AddTyped);
            }
            let browser = "Built-in browser";
            if ui::icon_button(ui, ui::Icon::Globe, false, browser)
                .on_hover_text("Open a page and let Camallo find the video")
                .clicked()
            {
                let u = crate::job::valid_url(&self.input)
                    .unwrap_or_else(|| "https://duckduckgo.com".into());
                actions.push(Action::Browser(u));
            }
            if ui::icon_button(ui, ui::Icon::Gear, self.show_settings, "Settings")
                .on_hover_text("Settings")
                .clicked()
            {
                self.show_settings = !self.show_settings;
            }
        });
        if self.bad_input {
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "That does not look like a link: it should start with http:// or https://",
                )
                .size(13.0)
                .color(ui::DANGER),
            );
        }
    }

    fn settings_card(
        &mut self,
        ui: &mut egui::Ui,
        set: &mut crate::settings::Settings,
        ytdlp: &str,
        actions: &mut Vec<Action>,
    ) {
        ui.add_space(10.0);
        ui::card(ui, ui::CARD, Stroke::new(1.0, ui::LINE), |ui| {
            egui::Grid::new("settings")
                .num_columns(2)
                .spacing([18.0, 10.0])
                .show(ui, |ui| {
                    ui.label(muted("Save to"));
                    ui.horizontal(|ui| {
                        if ui::button(ui, (ui::Icon::Pencil, "Change"), ui::Kind::Soft).clicked() {
                            actions.push(Action::ChangeFolder);
                        }
                        if ui::button(ui, (ui::Icon::Folder, "Open folder"), ui::Kind::Soft)
                            .clicked()
                        {
                            actions.push(Action::OpenFolder);
                        }
                        clipped(ui, muted(set.dir.display().to_string()));
                    });
                    ui.end_row();
                    ui.label(muted("Subfolder"));
                    let sub = ui.add(
                        egui::TextEdit::singleline(&mut set.subdir)
                            .hint_text("optional")
                            .desired_width(180.0)
                            .margin(Margin::symmetric(10, 6)),
                    );
                    ui::edit_menu(&sub);
                    ui.end_row();
                    ui.label(muted("Downloads at once"));
                    let parallel = egui::ComboBox::from_id_salt("parallel")
                        .selected_text(set.parallel.to_string())
                        .width(64.0)
                        .show_ui(ui, |ui| {
                            for n in 1..=MAX_PARALLEL {
                                ui.selectable_value(&mut set.parallel, n, n.to_string());
                            }
                        });
                    ui::keep_in_view(&parallel.response);
                    ui.end_row();
                    ui.label(muted("Start at once"));
                    ui.checkbox(
                        &mut set.auto_start,
                        "Download a video as soon as it has been read",
                    );
                    ui.end_row();
                    ui.label(muted("yt-dlp"));
                    ui.label(muted(if ytdlp.is_empty() {
                        "starting…"
                    } else {
                        ytdlp
                    }));
                    ui.end_row();
                });
        });
    }

    /// The bottom bar, in the order it is read: folder, clear, the choices for all, what is going on, Download.
    /// Returns the height of its controls.
    fn toolbar(
        &mut self,
        ui: &mut egui::Ui,
        snap: &Snapshot,
        set: &mut crate::settings::Settings,
        actions: &mut Vec<Action>,
    ) -> f32 {
        let ready = snap
            .jobs
            .iter()
            .filter(|j| !j.hidden && j.state == State::Ready)
            .count();
        let running = snap
            .jobs
            .iter()
            .filter(|j| matches!(j.state, State::Running(_)))
            .count();
        let waiting = snap
            .jobs
            .iter()
            .filter(|j| j.state == State::Queued)
            .count();
        let reading = snap
            .jobs
            .iter()
            .filter(|j| !j.hidden && j.state == State::Fetching)
            .count();
        ui.spacing_mut().item_spacing.x = 8.0;
        let folder = "Open the download folder";
        if ui::icon_button(ui, ui::Icon::Folder, false, folder)
            .on_hover_text(folder)
            .clicked()
        {
            actions.push(Action::OpenFolder);
        }
        if ui::icon_button(ui, ui::Icon::Trash, false, "Clear finished")
            .on_hover_text("Clear finished downloads from the list")
            .clicked()
        {
            actions.push(Action::ClearFinished);
        }
        ui.add_space(6.0);
        ui.label(muted("For all:"));
        if let Some(n) = ui::segmented(ui, &["Video", "Audio (MP3)"], set.audio_only as usize) {
            set.audio_only = n == 1;
        }
        ui.add_enabled_ui(!set.audio_only, |ui| {
            let container = egui::ComboBox::from_id_salt("container")
                .selected_text(set.container.short())
                .width(66.0)
                .show_ui(ui, |ui| {
                    for c in Container::ALL {
                        ui.selectable_value(&mut set.container, c, c.label());
                    }
                });
            ui::keep_in_view(&container.response);
            let quality = egui::ComboBox::from_id_salt("quality")
                .selected_text(set.quality.label())
                .width(84.0)
                .show_ui(ui, |ui| {
                    for q in Quality::ALL {
                        ui.selectable_value(&mut set.quality, q, q.label());
                    }
                });
            ui::keep_in_view(&quality.response);
        });
        let label = if ready > 1 {
            format!("Download all ({ready})")
        } else {
            "Download".to_string()
        };
        let text = if snap.status != "Ready" {
            snap.status.clone()
        } else if running + waiting + reading > 0 {
            let mut parts = vec![];
            if reading > 0 {
                parts.push(format!("{reading} being read"));
            }
            if running + waiting > 0 {
                parts.push(format!("{running} downloading, {waiting} waiting"));
            }
            parts.join(" · ")
        } else {
            snap.ytdlp.clone()
        };
        let color = if snap.status.starts_with("Setup failed") {
            ui::DANGER
        } else {
            ui::MUTED
        };
        // The line of what is going on fills the room left, set against the button as before.
        let face = (ui::Icon::Download, label.as_str());
        let pill_w = ui::pill_width(ui, face, 16.0);
        let gap = ui.spacing().item_spacing.x;
        let room = (ui.available_width() - pill_w - gap).max(40.0);
        ui.allocate_ui_with_layout(
            egui::vec2(room, 20.0),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                clipped(ui, RichText::new(text).size(13.0).color(color));
            },
        );
        let download =
            ui.add_enabled_ui(ready > 0, |ui| ui::pill(ui, face, ui::Kind::Primary, 16.0));
        if download.inner.clicked() {
            actions.push(Action::StartAll);
        }
        download.inner.rect.height().max(ui::ICON_BUTTON)
    }

    /// "Clear history" asks first: the list of past downloads is saved, and once cleared it is gone.
    fn clear_history_modal(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if !self.confirm_clear {
            return;
        }
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::NULL.with("clear_history")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(
                RichText::new("Clear the history?")
                    .size(17.0)
                    .strong()
                    .color(ui::TEXT),
            );
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(muted(
                    "The list of past downloads is emptied for good. The downloaded files stay where they are.",
                ))
                .wrap(),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                // The safe answer leads; the one that throws the list away is red and last.
                if ui::button(ui, "Keep history", ui::Kind::Primary).clicked() {
                    answer = Some(false);
                }
                if ui::button(ui, (ui::Icon::Trash, "Clear history"), ui::Kind::Danger).clicked() {
                    answer = Some(true);
                }
            });
        });
        if answer.is_none() && modal.should_close() {
            answer = Some(false);
        }
        if let Some(clear) = answer {
            self.confirm_clear = false;
            if clear {
                actions.push(Action::ClearHistory);
            }
        }
    }

    fn list(&mut self, ui: &mut egui::Ui, snap: &Snapshot, actions: &mut Vec<Action>) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                setup_card(ui, &snap.setup, &snap.status, actions);
                if let Some(text) = &snap.notice {
                    notice_card(ui, text, actions);
                    ui.add_space(4.0);
                }
                if snap.armed && !snap.found.is_empty() {
                    detected_card(ui, &snap.found, &snap.page_title, actions);
                    ui.add_space(4.0);
                }
                // Newest address first; the videos of a playlist keep their order inside it.
                let mut order: Vec<(usize, &Job)> = snap
                    .jobs
                    .iter()
                    .enumerate()
                    .filter(|(_, j)| !j.hidden)
                    .collect();
                order.sort_by(|(ia, a), (ib, b)| b.batch.cmp(&a.batch).then(ia.cmp(ib)));
                if order.is_empty() {
                    empty_list(ui);
                }
                let mut last_batch = None;
                for &(i, j) in &order {
                    if j.is_entry && last_batch != Some(j.batch) {
                        group_header(
                            ui,
                            j.group.as_deref().unwrap_or("Playlist"),
                            j.batch,
                            &order,
                            actions,
                        );
                    }
                    last_batch = Some(j.batch);
                    video_card(ui, i, j, snap, actions);
                }
                if !snap.history.is_empty() {
                    history_list(ui, &snap.history, actions);
                }
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut actions: Vec<Action> = vec![];
        ui::track_input_mode(ui.ctx());
        let snap = self.snapshot();
        let mut set = snap.set.clone();

        egui::Panel::top("title")
            .exact_size(ui::TITLE_HEIGHT)
            .frame(egui::Frame::new().fill(ui::TITLE))
            .show_separator_line(false)
            .show(ui, ui::title_bar);

        egui::Panel::top("address")
            .frame(
                egui::Frame::new()
                    .fill(ui::PANEL)
                    .inner_margin(Margin::symmetric(16, 12)),
            )
            .show(ui, |ui| {
                self.address_bar(ui, &mut actions);
                if self.show_settings {
                    self.settings_card(ui, &mut set, &snap.ytdlp, &mut actions);
                }
            });

        // The bottom bar only keeps its room here. What it holds is added after the list, because the Tab key follows
        // the order things are added in: the address, the list, then the bar, the order they are read in.
        let bar = egui::Panel::bottom("toolbar")
            .exact_size(self.toolbar_h + 20.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(ui::PANEL))
            .show(ui, |_| {})
            .response
            .rect;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ui::BG)
                    .inner_margin(Margin::same(16)),
            )
            .show(ui, |ui| {
                self.list(ui, &snap, &mut actions);
            });

        let mut bar_ui = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("toolbar")
                .max_rect(bar.shrink2(egui::vec2(16.0, 10.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        let used = self.toolbar(&mut bar_ui, &snap, &mut set, &mut actions);
        if (used - self.toolbar_h).abs() > 0.5 {
            self.toolbar_h = used;
            ui.ctx().request_repaint();
        }
        self.clear_history_modal(ui.ctx(), &mut actions);

        // On macOS the system's frame draws the edge and does the resizing.
        if !cfg!(target_os = "macos") {
            ui::border(ui.ctx());
            ui::resize_edges(ui.ctx());
        }

        if set != snap.set {
            actions.push(Action::Settings(set));
        }
        for a in actions {
            self.handle(a);
        }
    }
}
