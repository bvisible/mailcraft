// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): what Nora's pane offers to ask, from what is open.

//! What Nora's pane says before anything is asked, as Spark's: good day, « Try asking me: » and three questions ready to be sent,
//! about what is open: the message being read, the one being written, the calendar, or the mailbox. A click asks one, as if it was
//! typed. Under them « Sort my mailbox », and « More ideas », which unfolds the recipes ([`super::recipes`]).
//!
//! The three are the same for everybody and read nothing: what Nora answers, she reads herself.

use egui::{Align2, CornerRadius, CursorIcon, FontFamily, FontId, Role, Sense, Stroke, TextStyle, Ui, WidgetInfo, pos2, vec2};
use mailcraft_engine::Module;

use super::recipes;
use super::sorting_view::Ds;
use crate::MailApp;
use crate::i18n::fmt;
use crate::theme::Tokens;

/// A question ready to be sent: what the person reads, and what Nora is asked (the same words, but for a recipe's).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Starter {
    pub(crate) title: String,
    pub(crate) request: String,
}

/// What Nora is asked of the message being read: in a few lines, in detail, or what there is to do. `None` for any other word.
pub(crate) fn request(about: &str) -> Option<&'static str> {
    match about {
        "short" => Some(tl!("Summarize this message in three lines.")),
        "detailed" => Some(tl!("Summarize this message in detail: who says what, the figures, the dates, and what is decided.")),
        "actions" => Some(tl!("List what there is to do after this message: who must do it, and by when.")),
        _ => None,
    }
}

fn plain(words: &str) -> Starter {
    Starter { title: words.to_string(), request: words.to_string() }
}

/// The three questions, from what is open.
pub(crate) fn of(app: &MailApp) -> Vec<Starter> {
    // A module of the hosting page's in view: what is behind it is not what is looked at.
    if crate::host_modules::shown(app) {
        return of_the_mailbox();
    }
    // A message with nothing in it yet: what she could write in it.
    if let Some(c) = app.session.compose.as_ref().filter(|c| super::own_text::own_text(c.body.text()).text.trim().is_empty()) {
        return match c.mode {
            mailcraft_engine::ComposeMode::Reply | mailcraft_engine::ComposeMode::ReplyAll => {
                vec![plain(tl!("Prepare my reply to this message.")), plain(tl!("Answer that I agree.")), plain(tl!("Decline politely."))]
            }
            _ => vec![
                plain(tl!("Write a message that proposes a meeting.")),
                plain(tl!("Write a polite reminder.")),
                plain(tl!("Write a thank-you message.")),
            ],
        };
    }
    if app.session.compose.is_some() {
        return vec![
            plain(tl!("Reread my message: what is missing or unclear?")),
            plain(tl!("Make my message shorter.")),
            plain(tl!("Give me three subjects for this message.")),
        ];
    }
    match app.session.view.module {
        Module::Calendar => {
            return vec![
                plain(tl!("What do I have today?")),
                plain(tl!("What does my week look like?")),
                plain(tl!("When am I free for an hour this week?")),
            ];
        }
        Module::Mail if reading(app) => {
            return vec![
                plain(tl!("Summarize this message in three lines.")),
                plain(tl!("What do I have to do after this message?")),
                plain(tl!("Prepare my reply to this message.")),
            ];
        }
        _ => {}
    }
    of_the_mailbox()
}

/// The mailbox: three of the recipes, in the person's words.
fn of_the_mailbox() -> Vec<Starter> {
    let titles = [tl!("What came in since yesterday?"), tl!("Who is waiting for my reply?"), tl!("Who hasn't answered me yet?")];
    let requests = [recipes::morning(), recipes::needs_reply(), recipes::unanswered()];
    titles.into_iter().zip(requests).map(|(title, request)| Starter { title: title.to_string(), request }).collect()
}

/// Whether a message has the window: written, or opened over the list. What can be asked is about it, and the mailbox's sorting waits
/// for the list.
pub(crate) fn on_a_message(app: &MailApp) -> bool {
    if crate::host_modules::shown(app) {
        return false;
    }
    app.session.compose.is_some() || (app.session.view.module == Module::Mail && crate::mail_view::reading_over::up(app))
}

/// Whether a message is being read: one is selected, and shown.
fn reading(app: &MailApp) -> bool {
    app.session.sel.focus().is_some() && (app.session.view.reading_pane != mailcraft_engine::Pane::Over || crate::mail_view::reading_over::up(app))
}

/// « Good day, Ada »: the first name of the person whose own mailbox is open, where its display name is one's name (its address has
/// it, or the family name); « How can I help? » elsewhere, as for a mailbox of a team.
pub(crate) fn greeting(app: &MailApp) -> String {
    match app.services.nora.as_ref().and_then(|host| host.mailboxes.iter().find(|m| !m.shared)).and_then(|own| first_name(app, &own.address)) {
        Some(name) => fmt(tl!("Good day, {name}"), &[("name", &name)]),
        None => tl!("How can I help?").to_string(),
    }
}

fn first_name(app: &MailApp, address: &str) -> Option<String> {
    let account = app.session.mailbox.accounts.iter().find(|a| a.email.eq_ignore_ascii_case(address))?;
    named_in(&account.display_name, address)
}

/// The first of the words of `shown`, when `address` has it or the last one before its `@` (accents aside).
fn named_in(shown: &str, address: &str) -> Option<String> {
    let words: Vec<&str> = shown.split_whitespace().take(5).collect();
    let (first, last) = (words.first()?, words.last()?);
    if words.len() < 2 || shown.contains('@') || first.chars().count() > 24 {
        return None;
    }
    let local = bare(address.split('@').next().unwrap_or_default());
    let has = |word: &str| {
        let word = bare(word);
        word.len() >= 3 && local.contains(&word)
    };
    (has(first) || has(last)).then(|| (*first).to_string())
}

/// `word` in small letters, without the accents of the languages the window speaks.
fn bare(word: &str) -> String {
    word.chars()
        .take(80)
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// The panel keeps its conversation's area at its end, where a reply comes: an empty one taller than the pane opened on its last
/// lines, the greeting out of sight. As it comes up, and as its questions become others (a message opened, a reply left), while its
/// height settles, the pane is brought to its top; then the person moves it as they like.
fn at_top(ui: &mut Ui, given: &[Starter]) {
    const SETTLES: u8 = 3;
    let (id, pass) = (egui::Id::unique("nora_home_top"), ui.ctx().cumulative_pass_nr());
    let these = egui::Id::unique(given.iter().map(|s| s.title.as_str()).collect::<Vec<_>>());
    let (last, left, known) = ui.data(|d| d.get_temp::<(u64, u8, egui::Id)>(id)).unwrap_or((0, 0, these));
    let left = if pass > last.saturating_add(1) || last == 0 || known != these { SETTLES } else { left };
    if left > 0 {
        let above = egui::Rect::from_min_size(ui.cursor().min - vec2(0.0, 2000.0), vec2(1.0, 1.0));
        ui.scroll_to_rect_animation(above, Some(egui::Align::TOP), egui::style::ScrollAnimation::none());
        ui.ctx().request_repaint();
    }
    ui.data_mut(|d| d.insert_temp(id, (pass, left.saturating_sub(1), these)));
}

/// Under the greeting: the hint, « Try asking me: » and the questions of `given`, what `first` draws (« Sort my mailbox »), and the
/// recipes, folded. What was clicked, to be asked.
pub(crate) fn show(
    ui: &mut Ui,
    t: &Tokens,
    hint: &str,
    waiting: &mut dyn FnMut(&mut Ui),
    given: &[Starter],
    first: &mut dyn FnMut(&mut Ui),
) -> Option<String> {
    at_top(ui, given);
    let ds = Ds::of(t.dark);
    let sized =
        |style: TextStyle, size: f32| FontId::new(size, ui.style().text_styles.get(&style).map_or(FontFamily::Proportional, |f| f.family.clone()));
    let (words, heading) = (sized(TextStyle::Body, 14.0), sized(TextStyle::Button, 13.0));
    let mut asked = None;
    ui.vertical_centered(|ui| ui.weak(hint));
    ui.add_space(12.0);
    waiting(ui);
    ui.label(egui::RichText::new(tl!("Try asking me:")).font(heading.clone()).color(ds.text_2));
    for starter in given {
        let room = ui.available_width();
        let galley = ui.painter().layout(starter.title.clone(), words.clone(), ds.text, (room - 28.0).max(40.0));
        let (rect, resp) = ui.allocate_exact_size(vec2(room, galley.size().y + 20.0), Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &starter.title));
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        if ui.is_rect_visible(rect) {
            let fill = if resp.hovered() { ds.signal_soft } else { ds.card };
            let edge = if resp.has_focus() { Stroke::new(1.5, ds.text) } else { Stroke::new(1.0, ds.border) };
            ui.painter().rect(rect, CornerRadius::same(14), fill, edge, egui::StrokeKind::Inside);
            ui.painter().galley(pos2(rect.min.x + 14.0, rect.center().y - galley.size().y / 2.0), galley, ds.text);
        }
        if resp.clicked() {
            asked = Some(starter.request.clone());
        }
    }
    ui.add_space(2.0);
    first(ui);
    // The recipes, folded: what the three don't say.
    let id = ui.make_persistent_id("nora_more_ideas");
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let label = tl!("More ideas");
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::Button, true, open, label));
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let ink = if resp.hovered() || resp.has_focus() { ds.text } else { ds.text_2 };
    let at = ui.painter().text(pos2(rect.min.x, rect.center().y), Align2::LEFT_CENTER, label, heading, ink);
    let chevron = egui::Rect::from_center_size(pos2(at.max.x + 11.0, rect.center().y), vec2(10.0, 10.0));
    crate::icons::paint(ui.painter(), chevron, if open { "expanded" } else { "collapsed" }, ink, ink);
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    if open && let Some(request) = recipes::show(ui, t) {
        asked = Some(request);
    }
    asked
}

#[cfg(test)]
#[path = "starters_tests.rs"]
mod tests;
