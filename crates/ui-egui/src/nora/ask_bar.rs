// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): Nora's bar over the message list, and what « Trier avec Nora » proposes
// //// Neoffice — above it (variant D).

//! Nora at the foot of what is in view, as Spark has its assistant: a small pill that floats at the bottom right of the list, of a
//! message shown as a page, of the calendar and of the other modules, « Ask Nora… » beside her orb. A click opens her pane, ready to
//! be written in, with three questions about what is open (`super::starters`).
//!
//! Over the list, one line above the pill, only when there is something to say: the offer that follows a ⚡ or « Classer dans », and,
//! where a hosting page draws the menu, her questions and what « Trier avec Nora » has to say of the Inbox in view ([`hint`]): what she
//! can file where she files nothing yet (« Je peux ranger 24 notifications et 23 newsletters », read in what she read of the mailbox:
//! `mail_sorting.survey`) with « Voir le plan », which opens the sorting's conversation in her pane; her tidying under way; what her
//! last run filed today, with « Voir le journal ». Its ✕ hides it for that mailbox until the next day (`UiState::nora_hint_hidden`).
//! Beside the window's own menu (side_menu.rs), whose foot has the number of her questions, neither: her pane has them.
//!
//! Neither shows while her pane is open (it has her conversation and the sorting), nor where no host reaches her.

use std::collections::BTreeMap;

use egui::{CornerRadius, Id as EguiId, Rect, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;

use super::sorting::{self, Intent};
use super::sorting_view::{Ds, kinds_said, ran_on, run_summary};
use crate::MailApp;
use crate::i18n::fmt;
use crate::theme::{paint_clipped, regular, semibold};

/// The pill: its height, and how far it keeps from the right edge (clear of the scroll bar) and foot of what it is over.
const BAR_H: f32 = 40.0;
const RIGHT: f32 = 28.0;
const FOOT: f32 = 18.0;
/// The orb in it.
const ORB: f32 = 24.0;
/// The line above it: its height and the gap under it.
const HINT_H: f32 = 32.0;
const HINT_GAP: f32 = 10.0;
/// Its ✕.
const CLOSE: f32 = 22.0;
/// The room the list keeps over them.
const ABOVE: f32 = 10.0;
/// The narrowest list the bar is drawn over.
const LIST_MIN: f32 = 220.0;

// //// Neoffice — whether the line above the bar is there to carry an offer, over a list `width` wide (stream_correct.rs).
/// Whether the bar, and the line above it, are drawn over a list `width` wide.
pub(crate) fn drawn(app: &MailApp, width: f32) -> bool {
    shown(app) && width >= LIST_MIN
}

/// What the line above the bar says, and what its button does.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Hint {
    /// The mailbox, by the name of the server's account for it.
    pub(crate) account: String,
    pub(crate) words: String,
    pub(crate) button: String,
    /// Shorter ways to say its words and its button where the list is narrow, longest first (`measure`); the whole of them under
    /// the pointer.
    pub(crate) words_shorter: Vec<String>,
    pub(crate) button_shorter: Vec<String>,
    pub(crate) intent: Intent,
    /// What its ✕ does: hides it for the mailbox until the next day, or lets the offer go; none for her questions, which go once
    /// answered.
    pub(crate) close: Close,
}

/// What a line's ✕ does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Close {
    UntilTomorrow,
    Offer,
    // //// Neoffice — the offer that follows « Classer dans »: its ✕ lets it go (stream_correct.rs).
    StreamOffer,
    None,
}

/// Whether the pill is drawn: a host reaches Nora's conversation, and her pane is closed.
pub(crate) fn shown(app: &MailApp) -> bool {
    super::assist::available(app) && !super::assist::shown(app)
}

/// Whether the line of `account` was hidden today.
fn hidden(app: &MailApp, account: &str) -> bool {
    app.ui.nora_hint_hidden.get(account).is_some_and(|day| *day == app.session.today().to_days())
}

/// What the line above the bar says: first the offer that follows a ⚡ (« Toujours prioritaire pour … », a few seconds), then her
/// questions (« Nora a 3 questions · Voir », as long as some wait, in any folder), then what « Trier avec Nora » has to say of the
/// Inbox in view, unless its ✕ hid it today. `None` where there is nothing.
pub(crate) fn hint(app: &MailApp) -> Option<Hint> {
    // //// Neoffice — first the offer that follows « Classer dans »: the same for the senders' next ones (stream_correct.rs).
    if let Some(offer) = crate::stream_correct::hint(app) {
        return Some(offer);
    }
    // (Not over another mailbox than the one of the bolt.)
    if let Some(offer) = sorting::sender_offer(app).filter(|o| sorting::box_in_view(app, false).is_none_or(|a| a == o.account)) {
        let button = if offer.on { tl!("Always priority for {sender}") } else { tl!("No longer priority for {sender}") };
        let words = if offer.on { tl!("Marked as priority.") } else { tl!("Taken out of Priority.") };
        // Narrower: the sender's name cut short (three letters at the least), then without it.
        let name: Vec<char> = offer.name.trim().chars().collect();
        let mut button_shorter: Vec<String> = (3..name.len())
            .rev()
            .map(|keep| fmt(button, &[("sender", &format!("{}…", name[..keep].iter().collect::<String>().trim_end()))]))
            .collect();
        button_shorter.push(if offer.on { tl!("Always priority") } else { tl!("No longer priority") }.to_string());
        return Some(Hint {
            account: offer.account.clone(),
            words: words.to_string(),
            button: fmt(button, &[("sender", &offer.name)]),
            words_shorter: Vec::new(),
            button_shorter,
            intent: Intent::PrioritySender { account: offer.account.clone(), email: offer.email.clone(), on: offer.on },
            close: Close::Offer,
        });
    }
    // (The window's own menu has their number, and her pane the rest: nothing more over the list.)
    if crate::nav::side_menu::on(app) {
        return None;
    }
    let asked = super::sorting_view::questions_count(app);
    if asked > 0 {
        return Some(Hint {
            account: String::new(),
            words: tln!(asked, "Nora has {n} question", "Nora has {n} questions"),
            button: tl!("See").to_string(),
            words_shorter: vec![tln!(asked, "{n} question", "{n} questions")],
            button_shorter: Vec::new(),
            intent: Intent::Questions,
            close: Close::None,
        });
    }
    proposal(app)
}

/// What « Trier avec Nora » has to say of the Inbox in view: `None` where it has nothing, or its ✕ hid it today.
fn proposal(app: &MailApp) -> Option<Hint> {
    let account = sorting::box_in_view(app, true)?;
    if hidden(app, &account) {
        return None;
    }
    let state = app.nora.sorting.available(&account)?;
    let today = app.session.today();
    let journal = || Intent::Open { account: account.clone(), journal: true };
    if let Some(tidy) = state.tidy.as_ref().filter(|t| t.running()) {
        let words =
            tln!(tidy.filed, "Nora is tidying your inbox: {n} message filed so far.", "Nora is tidying your inbox: {n} messages filed so far.");
        return Some(Hint {
            account: account.clone(),
            words,
            button: tl!("See the journal").to_string(),
            words_shorter: Vec::new(),
            button_shorter: Vec::new(),
            intent: journal(),
            close: Close::UntilTomorrow,
        });
    }
    let known = app.nora.sorting.boxes.get(&account);
    if state.on {
        let run = known.and_then(|k| k.latest.as_ref()).filter(|r| r.filed > 0 && ran_on(&r.started_at, today))?;
        let words = run_summary(run, today);
        return Some(Hint {
            account: account.clone(),
            words,
            button: tl!("See the journal").to_string(),
            words_shorter: Vec::new(),
            button_shorter: Vec::new(),
            intent: journal(),
            close: Close::UntilTomorrow,
        });
    }
    let survey = known.and_then(|k| k.survey.as_ref())?;
    let kinds: BTreeMap<String, u64> =
        [("notifications".to_string(), survey.kind("notification")), ("newsletters".to_string(), survey.kind("newsletter"))].into();
    let what = kinds_said(&kinds);
    if what.is_empty() {
        return None;
    }
    let words = fmt(tl!("I can file {what}."), &[("what", &what)]);
    Some(Hint {
        account: account.clone(),
        words,
        button: tl!("See the plan").to_string(),
        words_shorter: Vec::new(),
        button_shorter: Vec::new(),
        intent: Intent::Open { account, journal: false },
        close: Close::UntilTomorrow,
    })
}

/// How much room the list keeps at its foot for the bar, the line above it and their backdrop, so that its last row can be
/// scrolled above them: none where the bar isn't drawn.
pub(crate) fn room_below(app: &MailApp, room: Rect) -> f32 {
    if !shown(app) || room.width() < LIST_MIN {
        return 0.0;
    }
    FOOT + BAR_H + if hint(app).is_some() { HINT_GAP + HINT_H } else { 0.0 } + ABOVE
}

/// The colour `over` laid on `under`, opaque: the design system's soft signal is a veil, which the rows would show through.
fn opaque(under: egui::Color32, over: egui::Color32) -> egui::Color32 {
    let [r, g, b, a] = over.to_srgba_unmultiplied();
    under.lerp_to_gamma(egui::Color32::from_rgb(r, g, b), f32::from(a) / 255.0)
}

/// Her orb in `r`, as the bar has it: the side menu shows her with it too (side_menu.rs).
pub(crate) fn orb(ui: &Ui, r: Rect) {
    craft_nora_ui::orb::paint(ui.painter(), r, Ds::of(ui.visuals().dark_mode).orb, None);
}

/// The layer the bar is drawn in, which is no window to the keys (keys.rs).
pub(crate) fn layer() -> egui::LayerId {
    egui::LayerId::new(egui::Order::Middle, EguiId::unique("nora_ask_bar"))
}

/// How wide the pill is, and its words.
fn pill_width(ui: &Ui) -> f32 {
    12.0 + ORB + 10.0 + ui.painter().layout_no_wrap(tl!("Ask Nora…").to_string(), regular(14.0), egui::Color32::WHITE).size().x + 20.0
}

/// The pill alone, at the bottom right of `room`: over a message shown as a page, the calendar, the other modules.
pub(crate) fn float(app: &mut MailApp, ctx: &egui::Context, room: Rect) {
    if !shown(app) || room.width() < LIST_MIN {
        return;
    }
    egui::Area::new(layer().id).order(egui::Order::Middle).fixed_pos(room.max).show(ctx, |ui| {
        let pill = pill_at(ui, room);
        ask(app, ui, &Ds::of(ui.visuals().dark_mode), pill);
    });
}

fn pill_at(ui: &Ui, room: Rect) -> Rect {
    let width = pill_width(ui).min(room.width() - RIGHT - 16.0);
    Rect::from_min_size(pos2(room.max.x - RIGHT - width, room.max.y - FOOT - BAR_H), vec2(width, BAR_H))
}

/// The pill and the line above it, over the list whose room is `room`, in a layer of their own above it: only they take the pointer.
pub(crate) fn show(app: &mut MailApp, ui: &mut Ui, room: Rect) {
    if !shown(app) || room.width() < LIST_MIN {
        return;
    }
    let ds = Ds::of(ui.visuals().dark_mode);
    let paper = crate::theme::Tokens::get(ui.ctx()).surface;
    let bar = pill_at(ui, room);
    // What she read of the Inbox's mailbox is asked for the proposal (sorting.rs), as long as the pill is drawn.
    if let Some(account) = sorting::box_in_view(app, true) {
        app.nora.sorting.want_proposal(&account);
    }
    let hint = hint(app);
    // (Inside the list at any width.)
    let line_at = hint.as_ref().map(|hint| measure(ui, hint, pos2(bar.max.x, bar.min.y - HINT_GAP), room.width() - RIGHT - 16.0));
    let mut intent = None;
    let mut hide = None;
    egui::Area::new(layer().id).order(egui::Order::Middle).fixed_pos(bar.min).show(ui.ctx(), |ui| {
        let _ = ui.allocate_rect(bar, Sense::hover());
        if let (Some(hint), Some(fitted)) = (&hint, &line_at) {
            let (clicked, closed) = line(app, ui, &ds, hint, fitted, paper);
            if clicked {
                intent = Some(hint.intent.clone());
            }
            if closed {
                hide = Some((hint.close, hint.account.clone()));
            }
        }
        ask(app, ui, &ds, bar);
    });
    match hide {
        Some((Close::UntilTomorrow, account)) => {
            let today = app.session.today().to_days();
            app.ui.nora_hint_hidden.retain(|_, day| *day >= today);
            app.ui.nora_hint_hidden.insert(account, today);
        }
        Some((Close::Offer, _)) => sorting::drop_sender_offer(app),
        // //// Neoffice — see `Close::StreamOffer`.
        Some((Close::StreamOffer, _)) => crate::stream_correct::drop_offer(app),
        _ => {}
    }
    // Her questions: her pane on them; the rest is « Trier avec Nora »'s.
    match intent {
        Some(Intent::Questions) => {
            let _ = app.run("ui.noraQuestions", json!({}));
        }
        Some(intent) => sorting::act(app, intent),
        None => {}
    }
}

/// The pill: her orb and « Ask Nora… »; a click opens her pane, ready to be written in.
fn ask(app: &mut MailApp, ui: &mut Ui, ds: &Ds, rect: Rect) {
    let words = tl!("Ask Nora…");
    let resp = ui
        .interact(rect, ui.scope_id().with("nora_ask"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tl!("Nora, the Neoffice assistant"));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words));
    app.hit.add("noraAsk", 0, rect);
    let p = ui.painter();
    let shade = egui::Color32::from_black_alpha(if ui.visuals().dark_mode { 115 } else { 34 });
    let round = CornerRadius::same((BAR_H / 2.0) as u8);
    p.add(egui::Shadow { offset: [0, 6], blur: 22, spread: 0, color: shade }.as_shape(rect, round));
    let edge = if resp.hovered() || resp.has_focus() { ds.signal } else { ds.border_strong };
    p.rect(rect, round, ds.card, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let orb = Rect::from_min_size(pos2(rect.min.x + 12.0, rect.center().y - ORB / 2.0), vec2(ORB, ORB));
    craft_nora_ui::orb::paint(p, orb, ds.orb, None);
    paint_clipped(p, pos2(orb.max.x + 10.0, rect.center().y), (rect.max.x - orb.max.x - 22.0).max(0.0), words, regular(14.0), ds.text_2);
    if resp.clicked() {
        let _ = app.run("ui.noraAssistant", json!({"open": true}));
    }
}

/// The line above the bar as it fits: where it is, and what its words and its button say there.
pub(crate) struct Fitted {
    pub(crate) rect: Rect,
    /// Its words, `None` where there is no room for them.
    pub(crate) words: Option<String>,
    pub(crate) button: String,
    pub(crate) button_w: f32,
}

/// The first of `ways` (longest first) at most `room` wide in `font`, and its width; where none is, the last (cut short when
/// drawn, at `room`).
fn fit(ui: &Ui, ways: &[&String], font: &egui::FontId, room: f32) -> (String, f32) {
    let wide = |way: &String| ui.painter().layout_no_wrap(way.clone(), font.clone(), egui::Color32::WHITE).size().x;
    for way in ways {
        let w = wide(way);
        if w <= room {
            return ((*way).clone(), w);
        }
    }
    let last = ways.last().map(|w| (*w).clone()).unwrap_or_default();
    (last, room.max(0.0))
}

/// Where the line above the bar is, its right end at `end` (its foot's middle), at most `widest` wide, and what it says there:
/// its button first (the shorter ways of it, then cut short), then its words in what is left (the shorter ways, then cut short,
/// or none); an offer whose words do not fit whole says only its button (they but repeat what the bolt just did).
fn measure(ui: &Ui, hint: &Hint, end: egui::Pos2, widest: f32) -> Fitted {
    let widest = widest.max(0.0);
    let close = if hint.close == Close::None { 0.0 } else { CLOSE };
    // Its padding: 12 before what it says, 4 between the button and the ✕, 6 after; 8 between the words and the button.
    let pad = 12.0 + 4.0 + close + 6.0;
    let buttons: Vec<&String> = std::iter::once(&hint.button).chain(&hint.button_shorter).collect();
    let (button, text_w) = fit(ui, &buttons, &semibold(12.0), widest - pad - 18.0);
    let button_w = text_w + 18.0;
    let room = widest - pad - button_w - 8.0;
    // //// Neoffice — (the offer that follows « Classer dans » keeps a shorter way of its words, « → Notifications »: without
    // //// Neoffice — them the line said only « Les prochains aussi », and nothing of where the message went; the screen test of 20.11)
    let words = if hint.close == Close::Offer {
        let w = ui.painter().layout_no_wrap(hint.words.clone(), regular(13.0), egui::Color32::WHITE).size().x;
        (w <= room).then(|| (hint.words.clone(), w))
    } else {
        let ways: Vec<&String> = std::iter::once(&hint.words).chain(&hint.words_shorter).collect();
        let (said, w) = fit(ui, &ways, &regular(13.0), room);
        (w >= 40.0).then_some((said, w))
    };
    let width = (pad + button_w + words.as_ref().map_or(0.0, |(_, w)| 8.0 + w)).min(widest);
    Fitted { rect: Rect::from_min_max(pos2(end.x - width, end.y - HINT_H), end), words: words.map(|(w, _)| w), button, button_w }
}

// //// Neoffice — the words a line says over a list's room `widest` wide, for the tests of « Classer dans » (stream_correct_tests.rs).
/// What of `hint`'s words the line says where it is `widest` wide.
#[cfg(test)]
pub(crate) fn words_said(ui: &Ui, hint: &Hint, widest: f32) -> Option<String> {
    measure(ui, hint, pos2(widest, 100.0), widest).words
}

/// The line above the bar in `rect`: its words, its button, its ✕. Whether the button and the ✕ were clicked.
fn line(app: &mut MailApp, ui: &mut Ui, ds: &Ds, hint: &Hint, fitted: &Fitted, paper: egui::Color32) -> (bool, bool) {
    let (rect, button_w) = (fitted.rect, fitted.button_w);
    let said = ui.interact(rect, ui.scope_id().with("nora_hint_line"), Sense::hover());
    said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &hint.words));
    // (Cut short in a narrow list: the whole of it under the pointer.)
    let _ = said.on_hover_text(&hint.words);
    app.hit.add("noraHint", 0, rect);
    let p = ui.painter();
    p.rect(rect, CornerRadius::same(16), opaque(paper, ds.signal_soft), Stroke::new(1.0, opaque(paper, ds.signal_border)), egui::StrokeKind::Inside);
    // (No ✕ for her questions: the line goes once they are answered.)
    let closable = hint.close != Close::None;
    let close = Rect::from_center_size(pos2(rect.max.x - 6.0 - CLOSE / 2.0, rect.center().y), vec2(CLOSE, CLOSE));
    let button_end = if closable { close.min.x - 4.0 } else { rect.max.x - 6.0 };
    let button = Rect::from_center_size(pos2(button_end - button_w / 2.0, rect.center().y), vec2(button_w, 22.0));
    if let Some(words) = &fitted.words {
        let room = button.min.x - 8.0 - rect.min.x - 12.0;
        paint_clipped(p, pos2(rect.min.x + 12.0, rect.center().y), room, words, regular(13.0), ds.text);
    }
    let mut b = ui.interact(button, ui.scope_id().with("nora_hint_button"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    // (Said shorter in a narrow list: the whole of it under the pointer, as its words are over the line.)
    if fitted.button != hint.button {
        b = b.on_hover_text(&hint.button);
    }
    b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &hint.button));
    app.hit.add("noraHintButton", 0, button);
    let p = ui.painter();
    p.rect_filled(button, CornerRadius::same(11), if b.hovered() { ds.primary.gamma_multiply(0.88) } else { ds.primary });
    crate::theme::paint_clipped(
        p,
        pos2(button.min.x + 9.0, button.center().y),
        (button.width() - 18.0).max(0.0),
        &fitted.button,
        semibold(12.0),
        ds.primary_fg,
    );
    if !closable {
        return (b.clicked(), false);
    }
    // //// Neoffice — (and the offer that follows « Classer dans »)
    let words = if matches!(hint.close, Close::Offer | Close::StreamOffer) { tl!("Close") } else { tl!("Hide until tomorrow") };
    let x = ui
        .interact(close, ui.scope_id().with("nora_hint_close"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(words);
    x.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words));
    app.hit.add("noraHintClose", 0, close);
    let p = ui.painter();
    if x.hovered() {
        p.circle_filled(close.center(), CLOSE / 2.0, ds.signal_border);
    }
    let c = close.center();
    for (a, b) in [(vec2(-3.5, -3.5), vec2(3.5, 3.5)), (vec2(-3.5, 3.5), vec2(3.5, -3.5))] {
        p.line_segment([c + a, c + b], Stroke::new(1.4, ds.text_2));
    }
    (b.clicked(), x.clicked())
}

#[cfg(test)]
#[path = "ask_bar_tests.rs"]
mod tests;
