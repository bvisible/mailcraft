// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): « Trier avec Nora » on screen: the switch and the flow in her pane, the
// activation card (what she proposes over the list is the bar's: ask_bar.rs).

//! « Trier avec Nora » on screen, after the planche « NeoMail avec Nora » (13.11) and what the server can do ([`super::sorting`]):
//! - over the Inbox's list of a mailbox the hosting page handed over, what she proposes, her tidying under way, or what her last
//!   run filed today, on one line above Nora's bar (`super::ask_bar`), whose button opens the flow or the journal in her pane;
//! - in her pane, under its greeting: « Trier ma boîte » above the recipes and the switch « Nora range mon courrier » with
//!   its rhythm and next reading ([`home_chip`], [`home_switch`]);
//! - the flow in her pane, drawn where the panel draws an empty conversation ([`flow`]): what she read, « Comment voulez-vous
//!   que je range ? » with the ways the server knows (`state.modes`), « Voici ce que je ferais » with its folders and counts,
//!   « Ranger maintenant » / « Modifier », the tidying as it goes, « C'est rangé » with « Annuler ce rangement », « Ensuite, je
//!   continue toute seule ? », « Nora vous demande » and the journal;
//! - the activation card, a modal window ([`card`]);
//! - Nora's questions to the person ([`questions`]), one section in her pane's home (all of them) and under the flow's result
//!   (those of its mailbox), and their number on her button of the ribbon ([`ribbon_badge`]).
//!
//! What the server can't do isn't drawn: no « Par projet » (the ways are the server's), no switch « Séparer les
//! notifications » (the Inbox's tabs are the site's: `state.streams`), no question of a family's folder. The look is the
//! Neoffice design system's, as her pane has it (craft-nora-ui): the paper, ink for every action, Nora's replies on white
//! cards, the signal as a tint and on a switch that is on only, never a button; Karla for the words, Forum for a title.

use std::collections::BTreeMap;

use egui::{
    Align, Align2, Button, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Label, Layout, Margin, Response, RichText, Role, Sense,
    Stroke, TextEdit, TextStyle, Ui, WidgetInfo, pos2, vec2,
};
use mailcraft_time::Date;
use serde_json::json;

use super::sorting::{self, BoxState, Flow, Intent, Plan, Questions, Run, Stage, every};
use crate::MailApp;
use crate::i18n::fmt;
use crate::theme::{Tokens, semibold};

/// The Neoffice design system's colours, as her pane has them (craft-nora-ui `look.rs`, each value the token named).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ds {
    /// `--color-bg` (paper), dark `--surface-subtle`.
    pub(crate) paper: Color32,
    /// `--surface-card`.
    pub(crate) card: Color32,
    /// `--border-subtle`, `--border-default`.
    pub(crate) border: Color32,
    pub(crate) border_strong: Color32,
    /// `--text-primary`, `--text-secondary`, a weak word (`--sand-500`, dark `--sand-400`).
    pub(crate) text: Color32,
    pub(crate) text_2: Color32,
    pub(crate) weak: Color32,
    /// The primary action, ink (dark: bright paper), and what is drawn on it.
    pub(crate) primary: Color32,
    pub(crate) primary_fg: Color32,
    /// The signal (`--signal-400`), as a field (`--color-accent-soft` and its border) and as text on paper (`--signal-600`).
    pub(crate) signal: Color32,
    pub(crate) signal_soft: Color32,
    pub(crate) signal_border: Color32,
    pub(crate) signal_text: Color32,
    /// `--amber-*`, `--red-*`.
    pub(crate) warn_fill: Color32,
    pub(crate) warn_text: Color32,
    pub(crate) error_fill: Color32,
    pub(crate) error_text: Color32,
    /// The orb: `--clay-600`, dark `--clay-400`.
    pub(crate) orb: Color32,
}

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

impl Ds {
    pub(crate) fn of(dark: bool) -> Ds {
        if dark {
            Ds {
                paper: rgb(0x161413),
                card: rgb(0x221C16),
                border: Color32::from_rgba_unmultiplied(0xFF, 0xFB, 0xF5, 20),
                border_strong: Color32::from_rgba_unmultiplied(0xFF, 0xFB, 0xF5, 61),
                text: rgb(0xFFFDF8),
                text_2: rgb(0xBFB5A4),
                weak: rgb(0x968C7C),
                primary: rgb(0xFFFDF8),
                primary_fg: rgb(0x141414),
                signal: rgb(0xF55D1A),
                signal_soft: Color32::from_rgba_unmultiplied(0xF5, 0x5D, 0x1A, 41),
                signal_border: Color32::from_rgba_unmultiplied(0xF5, 0x5D, 0x1A, 77),
                signal_text: rgb(0xFFB599),
                warn_fill: Color32::from_rgba_unmultiplied(0xE0, 0x98, 0x0F, 36),
                warn_text: rgb(0xF8E2B4),
                error_fill: Color32::from_rgba_unmultiplied(0xDC, 0x4A, 0x3D, 41),
                error_text: rgb(0xF6D2C9),
                orb: rgb(0xD68A59),
            }
        } else {
            Ds {
                paper: rgb(0xFAF3EA),
                card: rgb(0xFFFFFF),
                border: rgb(0xECE7DE),
                border_strong: rgb(0xDCD4C7),
                text: rgb(0x141414),
                text_2: rgb(0x524B41),
                weak: rgb(0x6F665A),
                primary: rgb(0x141414),
                primary_fg: rgb(0xFFFDF8),
                signal: rgb(0xF55D1A),
                signal_soft: rgb(0xFFEAE2),
                signal_border: rgb(0xFFD1C1),
                signal_text: rgb(0xAA3700),
                warn_fill: rgb(0xFCF2DD),
                warn_text: rgb(0x92610C),
                error_fill: rgb(0xFBEBE7),
                error_text: rgb(0x9C2920),
                orb: rgb(0xA15A2E),
            }
        }
    }
}

/// The families her pane installs (craft-nora-ui: Karla in three weights, Forum), by their names there.
const SANS: &str = "nora-sans";
const MEDIUM: &str = "nora-medium";
const TITLE: &str = "nora-title";

/// The family `name` where her pane installed it, the window's own where it didn't (yet): egui stops on a family it
/// doesn't know.
fn family(ctx: &egui::Context, name: &'static str) -> FontFamily {
    let wanted = FontFamily::Name(name.into());
    if ctx.fonts(|fonts| fonts.definitions().families.contains_key(&wanted)) { wanted } else { FontFamily::Proportional }
}

/// A font of her pane, by its family's name, at `size`.
fn pane_font(ctx: &egui::Context, name: &'static str, size: f32) -> FontId {
    FontId::new(size, family(ctx, name))
}

/// A font of the `Ui` her panel hands over: the family it set for that kind of text (Karla, Forum), at `size`.
fn face(ui: &Ui, style: TextStyle, size: f32) -> FontId {
    FontId::new(size, ui.style().text_styles.get(&style).map_or(FontFamily::Proportional, |f| f.family.clone()))
}

/// What the flow needs of the window besides the flow itself.
pub(crate) struct FlowCx {
    pub(crate) today: Date,
    /// The frame's clock, in seconds (the sphere turns with it).
    pub(crate) now: f64,
    /// The address of the mailbox, as the server says it.
    pub(crate) address: String,
    /// A call that changes something is in flight: its buttons wait.
    pub(crate) changing: bool,
    /// The person has more than one mailbox here: each question says which it is about.
    pub(crate) show_box: bool,
}

// ---- the parts ----

/// A reply of Nora's: a white card on the paper, at the left.
fn hers<R>(ui: &mut Ui, ds: &Ds, add: impl FnOnce(&mut Ui) -> R) -> R {
    let width = (ui.available_width() * 0.94 - 28.0).max(80.0);
    Frame::new()
        .fill(ds.card)
        .stroke(Stroke::new(1.0, ds.border))
        .corner_radius(CornerRadius { nw: 14, ne: 14, sw: 4, se: 14 })
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 6.0;
            add(ui)
        })
        .inner
}

/// The person's words, in ink at the right.
fn mine(ui: &mut Ui, ds: &Ds, words: &str) {
    let most = ui.available_width() * 0.82;
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 0.0), Layout::top_down(Align::Max), |ui| {
        Frame::new().fill(ds.primary).corner_radius(CornerRadius { nw: 14, ne: 14, sw: 14, se: 4 }).inner_margin(Margin::symmetric(14, 10)).show(
            ui,
            |ui| {
                ui.set_max_width(most);
                ui.add(Label::new(RichText::new(words).font(face(ui, TextStyle::Body, 14.0)).color(ds.primary_fg)).wrap());
            },
        );
    });
}

/// French typography as the window draws it: a guillemet never alone at the start or the end of a line, nor « ? », « ! », « : »
/// or « ; » at the start of one. The space the server (or a translation) put inside « … » and before them becomes a no-break
/// space (U+00A0, the one egui never breaks at); a text without such spaces is left as it is.
pub(crate) fn tied(words: &str) -> String {
    let chars: Vec<char> = words.chars().collect();
    chars
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let before = i.checked_sub(1).and_then(|j| chars.get(j)).copied();
            let after = chars.get(i + 1).copied();
            let tie = *c == ' ' && (before == Some('«') || matches!(after, Some('»' | '?' | '!' | ':' | ';')));
            if tie { '\u{a0}' } else { *c }
        })
        .collect()
}

/// Words of a reply.
fn said(ui: &mut Ui, ds: &Ds, words: &str) {
    ui.add(Label::new(RichText::new(tied(words)).font(face(ui, TextStyle::Body, 14.0)).color(ds.text)).wrap());
}

/// Weak words under a reply.
fn note(ui: &mut Ui, ds: &Ds, words: &str) {
    ui.add(Label::new(RichText::new(tied(words)).font(face(ui, TextStyle::Small, 12.0)).color(ds.weak)).wrap());
}

/// A choice offered: a white pill, its border ink when it is the one chosen.
fn chip(ui: &mut Ui, ds: &Ds, label: &str, chosen: bool, enabled: bool) -> Response {
    let text = RichText::new(label).font(face(ui, TextStyle::Button, 13.0)).color(if chosen { ds.text } else { ds.text_2 });
    let stroke = Stroke::new(1.0, if chosen { ds.text } else { ds.border_strong });
    ui.add_enabled(enabled, Button::new(text).fill(ds.card).stroke(stroke).corner_radius(CornerRadius::same(255)).min_size(vec2(0.0, 30.0)))
        .on_hover_cursor(CursorIcon::PointingHand)
}

/// The action: ink, its words on it in paper.
fn primary(ui: &mut Ui, ds: &Ds, label: &str, enabled: bool) -> Response {
    let text = RichText::new(label).font(face(ui, TextStyle::Button, 13.0)).color(ds.primary_fg);
    ui.add_enabled(enabled, Button::new(text).fill(ds.primary).corner_radius(CornerRadius::same(10)).min_size(vec2(0.0, 36.0)))
        .on_hover_cursor(CursorIcon::PointingHand)
}

/// A second action: white, an ink border.
fn secondary(ui: &mut Ui, ds: &Ds, label: &str, enabled: bool) -> Response {
    let text = RichText::new(label).font(face(ui, TextStyle::Button, 13.0)).color(ds.text);
    ui.add_enabled(
        enabled,
        Button::new(text).fill(ds.card).stroke(Stroke::new(1.0, ds.text)).corner_radius(CornerRadius::same(10)).min_size(vec2(0.0, 36.0)),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
}

/// [`secondary`] whose words go on more lines than one where the room is narrower than they are on one, each line clear of its
/// border (as one line is in a button 36 high): never cut short, never against its edge.
fn secondary_wrapping(ui: &mut Ui, ds: &Ds, label: &str, enabled: bool) -> Response {
    let text = RichText::new(label).font(face(ui, TextStyle::Button, 13.0)).color(ds.text);
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = vec2(WRAP_PAD.x, WRAP_PAD.y);
        ui.add_enabled(
            enabled,
            Button::new(text).wrap().fill(ds.card).stroke(Stroke::new(1.0, ds.text)).corner_radius(CornerRadius::same(10)).min_size(vec2(0.0, 36.0)),
        )
    })
    .inner
    .on_hover_cursor(CursorIcon::PointingHand)
}

/// The room round the words of a button whose words may go on more lines than one ([`secondary_wrapping`]).
const WRAP_PAD: egui::Vec2 = egui::vec2(12.0, 8.0);

/// How wide a button of [`secondary`]'s saying `label` is on one line (`padding`: the room at each side of its words).
fn button_width(ui: &Ui, label: &str, padding: f32) -> f32 {
    let galley = ui.painter().layout_no_wrap(label.to_string(), face(ui, TextStyle::Button, 13.0), Color32::WHITE);
    galley.size().x + 2.0 * padding + 2.0
}

/// A link of her pane, in the family the panel set for that kind of text.
fn pane_link(ui: &mut Ui, ds: &Ds, label: &str, style: TextStyle, size: f32) -> Response {
    let font = face(ui, style, size);
    link(ui, ds, label, font)
}

/// A link: the signal as text on paper.
fn link(ui: &mut Ui, ds: &Ds, label: &str, font: FontId) -> Response {
    let response = ui.add(Label::new(RichText::new(label).font(font).color(ds.signal_text)).sense(Sense::click()).selectable(false));
    response.widget_info(|| WidgetInfo::labeled(Role::Link, true, label));
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// A line of a list: its words at the left, its count at the right, a hairline under it.
fn line(ui: &mut Ui, ds: &Ds, label: &str, count: Option<u64>) {
    let font = face(ui, TextStyle::Body, 13.0);
    let strong = face(ui, TextStyle::Button, 13.0);
    let width = ui.available_width();
    let figure = count.map(|n| ui.painter().layout_no_wrap(n.to_string(), strong.clone(), ds.text));
    let room = width - figure.as_ref().map_or(0.0, |g| g.size().x + 12.0);
    let words = ui.painter().layout(label.to_string(), font, ds.text, room.max(40.0));
    let height = words.size().y.max(18.0) + 10.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, label));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.galley(pos2(rect.min.x, rect.center().y - words.size().y / 2.0), words, ds.text);
        if let Some(figure) = figure {
            painter.galley(pos2(rect.max.x - figure.size().x, rect.center().y - figure.size().y / 2.0), figure, ds.text);
        }
        painter.hline(rect.x_range(), rect.max.y - 0.5, Stroke::new(1.0, ds.border));
    }
}

/// A word of the pane itself: the warning's colours, or the error's.
fn notice(ui: &mut Ui, ds: &Ds, words: &str, error: bool) {
    let (fill, ink) = if error { (ds.error_fill, ds.error_text) } else { (ds.warn_fill, ds.warn_text) };
    Frame::new().fill(fill).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(12, 9)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(Label::new(RichText::new(tied(words)).font(face(ui, TextStyle::Body, 13.0)).color(ink)).wrap());
    });
}

/// What Nora is doing: her sphere turning, in a pill of the signal's tint, and how long it has taken.
fn working(ui: &mut Ui, ds: &Ds, words: &str, seconds: Option<u64>, now: f64, turning: bool) {
    Frame::new()
        .fill(ds.signal_soft)
        .stroke(Stroke::new(1.0, ds.signal_border))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin { left: 6, right: 14, top: 6, bottom: 6 })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (mark, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                craft_nora_ui::orb::paint(ui.painter(), mark, ds.orb, turning.then_some(now as f32));
                let mut words = words.to_string();
                if let Some(s) = seconds.filter(|s| *s >= 1) {
                    words = format!("{words} · {s} s");
                }
                ui.add(Label::new(RichText::new(words).font(face(ui, TextStyle::Button, 13.0)).color(ds.text)).selectable(false));
            });
        });
    if turning {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
    }
}

/// A switch: the signal with an ink knob when it is on, the stone border with a white knob when it is off.
fn switch(ui: &mut Ui, ds: &Ds, on: bool, enabled: bool, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(42.0, 24.0), if enabled { Sense::click() } else { Sense::hover() });
    response.widget_info(|| WidgetInfo::selected(Role::Switch, enabled, on, label));
    if ui.is_rect_visible(rect) {
        let fade = |c: Color32| if enabled { c } else { c.gamma_multiply(0.5) };
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(255), fade(if on { ds.signal } else { ds.border_strong }));
        let x = if on { rect.max.x - 12.0 } else { rect.min.x + 12.0 };
        painter.circle_filled(pos2(x, rect.center().y), 9.0, fade(if on { ds.text } else { ds.card }));
        if response.has_focus() {
            painter.rect_stroke(rect.expand(2.0), CornerRadius::same(255), Stroke::new(1.5, ds.text), egui::StrokeKind::Outside);
        }
    }
    response.on_hover_cursor(if enabled { CursorIcon::PointingHand } else { CursorIcon::NotAllowed })
}

/// The three lines of « Trier » (Lucide's `list-filter`), in `rect`.
fn sort_mark(painter: &egui::Painter, rect: egui::Rect, ink: Color32) {
    let stroke = Stroke::new(1.75, ink);
    let p = |x: f32, y: f32| pos2(rect.min.x + x / 24.0 * rect.width(), rect.min.y + y / 24.0 * rect.height());
    for (from, to, y) in [(3.0, 21.0, 6.0), (7.0, 17.0, 12.0), (10.0, 14.0, 18.0)] {
        painter.line_segment([p(from, y), p(to, y)], stroke);
    }
}

// ---- words ----

/// « 2026-11-13 10:30:05 » as the server writes a time: its day and « 10:30 ».
fn at(said: &str) -> Option<(Date, String)> {
    let (day, time) = said.trim().split_once(' ')?;
    let mut parts = day.split('-');
    let date = Date::new(parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?)?;
    let hm: String = time.chars().take(5).collect();
    let ok = hm.len() == 5 && hm.chars().enumerate().all(|(i, c)| if i == 2 { c == ':' } else { c.is_ascii_digit() });
    ok.then_some((date, hm))
}

/// Whether a run started (`started`, as the server says it) on `today`.
pub(crate) fn ran_on(started: &str, today: Date) -> bool {
    at(started).is_some_and(|(date, _)| date == today)
}

/// A day and month, as the interface writes them (« 13.11 »).
fn day_month(date: Date) -> String {
    fmt(tl!("{month}/{day}"), &[("month", &format!("{:02}", date.month)), ("day", &format!("{:02}", date.day))])
}

/// When a run started: « Aujourd'hui à 10:30 », « Le 12.11 à 10:30 ».
pub(crate) fn when(started: &str, today: Date) -> String {
    match at(started) {
        Some((date, time)) if date == today => fmt(tl!("Today at {time}"), &[("time", &time)]),
        Some((date, time)) => fmt(tl!("On {date} at {time}"), &[("date", &day_month(date)), ("time", &time)]),
        None => String::new(),
    }
}

/// When a run started, short: « 10:30 » today, « 12.11 10:30 » another day.
fn when_short(started: &str, today: Date) -> String {
    match at(started) {
        Some((date, time)) if date == today => time,
        Some((date, time)) => format!("{} {time}", day_month(date)),
        None => String::new(),
    }
}

/// What a run filed, by kind: « 18 notifications, 6 newsletters et 5 messages de clients ».
pub(crate) fn kinds_said(kinds: &BTreeMap<String, u64>) -> String {
    let n = |k: &str| kinds.get(k).copied().unwrap_or(0);
    let other: u64 = kinds
        .iter()
        .filter(|(k, _)| {
            !matches!(k.as_str(), "notifications" | "newsletters" | "clients" | "suppliers" | "leads" | "employees" | "invoices" | "inbox")
        })
        .map(|(_, n)| n)
        .sum();
    let parts: Vec<String> = [
        (n("notifications"), tln!(n("notifications"), "{n} notification", "{n} notifications")),
        (n("newsletters"), tln!(n("newsletters"), "{n} newsletter", "{n} newsletters")),
        (n("clients"), tln!(n("clients"), "{n} message from clients", "{n} messages from clients")),
        (n("suppliers"), tln!(n("suppliers"), "{n} message from suppliers", "{n} messages from suppliers")),
        (n("leads"), tln!(n("leads"), "{n} message from leads", "{n} messages from leads")),
        (n("employees"), tln!(n("employees"), "{n} message from employees", "{n} messages from employees")),
        (n("invoices"), tln!(n("invoices"), "{n} invoice", "{n} invoices")),
        (n("inbox"), tln!(n("inbox"), "{n} message back in the inbox", "{n} messages back in the inbox")),
        (other, tln!(other, "{n} other message", "{n} other messages")),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(_, said)| said)
    .collect();
    match parts.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => fmt(tl!("{list} and {last}"), &[("list", &rest.join(", ")), ("last", last)]),
    }
}

/// The banner's words for the last run: « Aujourd'hui à 10:30 : Nora a rangé 18 notifications, 6 newsletters et 5 messages de clients. »
pub(crate) fn run_summary(run: &Run, today: Date) -> String {
    let what = kinds_said(&run.kinds);
    let what = if what.is_empty() { tln!(run.filed, "{n} message", "{n} messages") } else { what };
    let when = when(&run.started_at, today);
    if when.is_empty() {
        fmt(tl!("{what} filed."), &[("what", &what)])
    } else {
        fmt(tl!("{when}: {what} filed."), &[("when", &when), ("what", &what)])
    }
}

/// The rhythm and the next reading under the switch: « Toutes les 15 minutes · prochain passage 10:45 ».
fn rhythm(state: &BoxState) -> String {
    if !state.on {
        return tl!("Off: Nora files nothing by herself.").to_string();
    }
    let rhythm = every(if state.interval > 0 { state.interval } else { 15 });
    if state.next_said.is_empty() { rhythm } else { fmt(tl!("{every} · next run at {time}"), &[("every", &rhythm), ("time", &state.next_said)]) }
}

// ---- above the Inbox's list ----
//
// In the list of variant D, the bar over the list says what « Trier avec Nora » has to say of the Inbox in view (ask_bar.rs),
// in place of the button and the banner that were above it.

// ---- in her pane, while the conversation is empty ----

/// What her pane's home shows of « Trier avec Nora », for the mailbox in view: `None` where Nora doesn't file it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Home {
    pub(crate) account: String,
    pub(crate) on: bool,
    pub(crate) may_set: bool,
    pub(crate) rhythm: String,
}

pub(crate) fn home_of(app: &MailApp) -> Option<Home> {
    let account = sorting::box_in_view(app, false)?;
    let state = app.nora.sorting.available(&account)?;
    Some(Home { account: account.clone(), on: state.on, may_set: state.may_set, rhythm: rhythm(state) })
}

// ---- the window's status bar ----

// //// Neoffice — nothing on screen said Nora was filing, so a box she filed looked broken (neoffice-maintenance#4120).
/// What the status bar says of Nora's filing, and the mailbox it speaks of: the box in view where she files it, else one
/// she is known to file (« Toutes les boîtes », another box). `None` where she files none.
pub(crate) fn status_said(app: &MailApp) -> Option<(String, String)> {
    if app.session.view.module != mailcraft_engine::Module::Mail || !sorting::offered(app) {
        return None;
    }
    let filing = |account: &str| app.nora.sorting.available(account).filter(|s| s.on || s.tidying());
    let account = sorting::box_in_view(app, false)
        .filter(|a| filing(a).is_some())
        .or_else(|| app.nora.sorting.boxes.keys().find(|a| filing(a).is_some()).cloned())?;
    let state = filing(&account)?;
    let address = if state.address.is_empty() { account.as_str() } else { state.address.as_str() };
    let named = |words: &str| fmt(words, &[("box", address)]);
    let mut said = if let Some(tidy) = state.tidy.as_ref().filter(|t| t.running()) {
        match tidy.reading.as_ref().filter(|_| tidy.as_she_reads()).and_then(|r| r.progress()) {
            Some((read, total)) => fmt(
                tl!("Nora is reading {box}: {read} of {total} messages"),
                &[("box", address), ("read", &read.to_string()), ("total", &total.to_string())],
            ),
            None => named(&tln!(tidy.filed, "Nora is filing {box}: {n} message so far", "Nora is filing {box}: {n} messages so far")),
        }
    } else if state.last_run.as_ref().is_some_and(|r| r.status == "running") {
        named(tl!("Nora is filing {box}…"))
    } else {
        let today = app.session.today();
        match state.last_run.as_ref().map(|r| (when_short(&r.started_at, today), r.filed)).filter(|(time, filed)| !time.is_empty() && *filed > 0) {
            Some((time, filed)) => fmt(
                &tln!(filed, "{box}: Nora filed {n} message at {time}", "{box}: Nora filed {n} messages at {time}"),
                &[("box", address), ("time", &time)],
            ),
            None => named(tl!("Nora files {box}")),
        }
    };
    if state.on && !state.next_said.is_empty() {
        said = format!("{said} · {}", fmt(tl!("next run at {time}"), &[("time", &state.next_said)]));
    }
    Some((account, said))
}

/// « Trier ma boîte », first of what her pane offers, above the recipes.
pub(crate) fn home_chip(ui: &mut Ui, home: &Home) -> Option<Intent> {
    let ds = Ds::of(ui.visuals().dark_mode);
    let label = tl!("Sort my mailbox");
    let font = face(ui, TextStyle::Button, 14.0);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let fill = if response.hovered() { ds.signal_soft } else { ds.card };
        painter.rect(rect, CornerRadius::same(255), fill, Stroke::new(1.0, ds.text), egui::StrokeKind::Inside);
        sort_mark(painter, egui::Rect::from_min_size(pos2(rect.min.x + 14.0, rect.center().y - 9.0), vec2(18.0, 18.0)), ds.text);
        painter.text(pos2(rect.min.x + 42.0, rect.center().y), Align2::LEFT_CENTER, label, font, ds.text);
        if response.has_focus() {
            painter.rect_stroke(rect.expand(2.0), CornerRadius::same(255), Stroke::new(1.5, ds.text), egui::StrokeKind::Outside);
        }
    }
    response.clicked().then(|| Intent::Open { account: home.account.clone(), journal: false })
}

/// How many of her questions wait, over what the person can ask her: whether it was clicked (her questions show).
pub(crate) fn waiting(ui: &mut Ui, count: usize) -> bool {
    let ds = Ds::of(ui.visuals().dark_mode);
    let label = questions_label(count);
    let font = face(ui, TextStyle::Button, 14.0);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let edge = if response.has_focus() { Stroke::new(1.5, ds.text) } else { Stroke::new(1.0, ds.border) };
        painter.rect(rect, CornerRadius::same(14), ds.signal_soft, edge, egui::StrokeKind::Inside);
        crate::theme::paint_clipped(painter, pos2(rect.min.x + 14.0, rect.center().y), (rect.width() - 44.0).max(0.0), &label, font, ds.text);
        let chevron = egui::Rect::from_center_size(pos2(rect.max.x - 18.0, rect.center().y), vec2(10.0, 10.0));
        crate::icons::paint(painter, chevron, "collapsed", ds.text, ds.text);
    }
    ui.add_space(8.0);
    response.clicked()
}

/// « Nora range mon courrier », its rhythm and next reading, and the switch (only the person in charge of the box turns it).
pub(crate) fn home_switch(ui: &mut Ui, home: &Home) -> Option<Intent> {
    let ds = Ds::of(ui.visuals().dark_mode);
    let mut intent = None;
    Frame::new()
        .fill(ds.card)
        .stroke(Stroke::new(1.0, ds.border))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let label = tl!("Nora files my mail");
                let words = ui.available_width() - 54.0;
                ui.allocate_ui_with_layout(vec2(words.max(80.0), 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.add(Label::new(RichText::new(label).font(face(ui, TextStyle::Button, 14.0)).color(ds.text)).selectable(false));
                    note(ui, &ds, &home.rhythm);
                    if !home.may_set {
                        note(ui, &ds, tl!("Only the person in charge of this mailbox can change this."));
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if switch(ui, &ds, home.on, home.may_set, label).clicked() {
                        intent = Some(Intent::Switch { account: home.account.clone(), on: !home.on });
                    }
                });
            });
        });
    intent
}

// ---- the flow ----

/// The flow of « Trier avec Nora », where her panel draws an empty conversation. What the person asked, if anything.
pub(crate) fn flow(ui: &mut Ui, flow: &mut Flow, state: Option<&BoxState>, asked: &mut Questions, cx: &FlowCx) -> Option<Intent> {
    let ds = Ds::of(ui.visuals().dark_mode);
    let mut intent = None;
    let flow_top = ui.cursor().min.y;
    let may_set = state.is_some_and(|s| s.may_set);
    let enabled = may_set && !cx.changing;
    ui.spacing_mut().item_spacing.y = 10.0;
    if pane_link(ui, &ds, tl!("‹ Back to the conversation"), TextStyle::Small, 12.5).clicked() {
        intent = Some(Intent::Back);
    }
    if let Some(state) = state.filter(|s| !s.available) {
        let why = if state.unavailable == "plan" {
            tl!("Nora's background assistants are not part of this site's plan.")
        } else {
            tl!("Nora does not file the mail on this site.")
        };
        notice(ui, &ds, why, false);
        return intent;
    }
    // //// Neoffice — the journal opened from the status bar or « Voir le journal » led nowhere: the plan is one press away
    // (neoffice-maintenance#4120).
    if flow.journal_first && state.is_some() && pane_link(ui, &ds, tl!("See the plan"), TextStyle::Button, 13.0).clicked() {
        intent = Some(Intent::Open { account: flow.account.clone(), journal: false });
    }
    if !flow.journal_first {
        mine(ui, &ds, tl!("Sort my mailbox"));
        let reading = flow.reading(cx.now);
        let choosing = matches!(flow.stage, Stage::Choose | Stage::Explain);
        match &flow.survey {
            // Still reading a mailbox she has read nothing of yet (her first time on it): never « 0 messages »; the way to
            // file may be chosen meanwhile.
            Some(survey) if reading && survey.mails == 0 => {
                working(ui, &ds, &reading_said(survey), None, cx.now, true);
                if choosing {
                    hers(ui, &ds, |ui| said(ui, &ds, tl!("How do you want me to file?")));
                }
            }
            Some(survey) => {
                hers(ui, &ds, |ui| {
                    said(ui, &ds, &survey_said(survey, &cx.address));
                    if reading {
                        note(ui, &ds, &reading_said(survey));
                    }
                    if choosing {
                        said(ui, &ds, tl!("How do you want me to file?"));
                    }
                });
            }
            None if flow.unstarted => {
                hers(ui, &ds, |ui| said(ui, &ds, tl!("Only the person in charge of this mailbox can start the filing.")));
            }
            None if flow.error.is_none() && flow.stage == Stage::Loading => {
                working(ui, &ds, tl!("Nora is reading your mailbox…"), None, cx.now, true);
            }
            None => {}
        }
    }
    if !may_set && state.is_some() && !flow.journal_first && !flow.unstarted {
        note(ui, &ds, tl!("You read this mailbox: only the person in charge of it changes how Nora files it."));
    }
    match flow.stage {
        Stage::Choose if may_set => {
            if let Some(modes) = state.map(|s| &s.modes) {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    for mode in modes {
                        let chosen = flow.chosen.as_ref().is_some_and(|c| c.code == mode.code);
                        if chip(ui, &ds, &mode.label, chosen, enabled).clicked() {
                            intent = Some(Intent::Choose(mode.clone()));
                        }
                    }
                    if modes.iter().any(|m| m.code == "activity") && chip(ui, &ds, tl!("Let me explain"), false, enabled).clicked() {
                        intent = Some(Intent::Explain);
                    }
                });
            }
            if flow.plan.as_ref().is_some_and(|p| !p.status.is_empty()) && chip(ui, &ds, tl!("Keep my plan"), false, enabled).clicked() {
                intent = Some(Intent::KeepPlan);
            }
        }
        Stage::Parties if may_set => {
            if let Some(chosen) = &flow.chosen {
                mine(ui, &ds, &chosen.label);
            }
            if let Some(asked) = parties_question(ui, &ds, flow, state, enabled) {
                intent = Some(asked);
            }
        }
        Stage::Explain if may_set => {
            hers(ui, &ds, |ui| {
                said(ui, &ds, tl!("Tell me how you file your mail: by activity, by kind of document, what goes where."));
                ui.add(
                    TextEdit::multiline(&mut flow.wishes)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY)
                        .char_limit(600)
                        .font(face(ui, TextStyle::Body, 14.0))
                        .hint_text(tl!("By activity, by supplier, the invoices apart…")),
                );
                if primary(ui, &ds, tl!("Propose a plan"), enabled).clicked() {
                    intent = Some(Intent::ProposeWishes);
                }
            });
        }
        _ => {}
    }
    if let Some(chosen) = &flow.chosen
        && !matches!(flow.stage, Stage::Choose | Stage::Explain | Stage::Parties)
    {
        mine(ui, &ds, &chosen.label);
        // A plan by party: the person's answer to her question, as theirs.
        if chosen.code == "parties"
            && let Some(per_entity) = flow.per_entity
        {
            mine(ui, &ds, depth_words(per_entity));
        }
    }
    if flow.stage == Stage::Proposing {
        let seconds = ((crate::now_ms() - flow.since) / 1000.0).max(0.0) as u64;
        working(ui, &ds, tl!("Nora is preparing the plan…"), Some(seconds), cx.now, true);
        if flow.plan.as_ref().is_some_and(|p| p.waiting == "reading") {
            hers(ui, &ds, |ui| {
                said(ui, &ds, tl!("I need to read a little more of your mailbox for a plan by activity: I make it as soon as I have."));
            });
        }
    }
    let plan = flow.plan.clone();
    let plan_top = ui.cursor().min.y;
    if matches!(flow.stage, Stage::Plan | Stage::Tidying | Stage::Done)
        && !flow.journal_first
        && let Some(plan) = plan.as_ref()
    {
        let act = flow.stage == Stage::Plan && enabled;
        if let Some(asked) = plan_bubble(ui, &ds, flow, plan, act) {
            intent = Some(asked);
        }
    }
    if flow.stage == Stage::Tidying {
        let seconds = ((crate::now_ms() - flow.since) / 1000.0).max(0.0) as u64;
        let tidy = state.and_then(|s| s.tidy.as_ref());
        let filed = tidy.map_or(0, |t| t.filed);
        match tidy.filter(|t| t.as_she_reads()) {
            // All she has sorted is filed, and she reads the rest of those days: she files as she reads.
            Some(tidy) => {
                working(ui, &ds, tl!("Nora files as she reads"), Some(seconds), cx.now, true);
                let mut words = tonight(progress_said(tidy.reading.as_ref()), tidy.reading.as_ref());
                if filed > 0 {
                    words = joined(words, &tln!(filed, "{n} message filed so far", "{n} messages filed so far"));
                }
                note(ui, &ds, &words);
            }
            None => {
                let words = tln!(filed, "Nora is filing your mailbox: {n} message so far", "Nora is filing your mailbox: {n} messages so far");
                working(ui, &ds, &words, Some(seconds), cx.now, true);
            }
        }
        if may_set && pane_link(ui, &ds, tl!("Stop filing"), TextStyle::Button, 13.0).clicked() {
            intent = Some(Intent::StopTidy);
        }
    }
    if flow.stage == Stage::Done
        && let Some(asked) = result(ui, &ds, flow, state, cx, enabled)
    {
        intent = Some(asked);
    }
    if let Some(words) = &flow.said {
        hers(ui, &ds, |ui| said(ui, &ds, words));
    }
    if let Some(error) = &flow.error {
        notice(ui, &ds, error, true);
        if secondary(ui, &ds, tl!("Try again"), !cx.changing).clicked() {
            intent = Some(Intent::Retry);
        }
    }
    if matches!(flow.stage, Stage::Done | Stage::Plan) || flow.journal_first {
        // Her questions about this mailbox: the section of her pane's home, for this mailbox only.
        if let Some(answered) = questions(ui, asked, Some(&cx.address), cx.show_box, may_set && !cx.changing, true) {
            intent = Some(answered);
        }
        if let Some(asked) = journal(ui, &ds, flow, cx, enabled) {
            intent = Some(asked);
        }
    }
    // //// Neoffice — the pane keeps to its end, so a mailbox with a long journal opened on the end of it, the plan and its
    // questions out of sight above: put it once on what it was opened for, the plan (« Trier ma boîte ») or the newest runs of
    // the journal, when they are there (neoffice-maintenance#4120).
    let there = flow.journal.is_some() && (flow.journal_first || (matches!(flow.stage, Stage::Plan | Stage::Done) && flow.plan.is_some()));
    if !flow.placed && there {
        flow.placed = true;
        let y = if flow.journal_first { flow_top } else { plan_top };
        let top = egui::Rect::from_min_size(pos2(ui.max_rect().left(), y), vec2(1.0, 1.0));
        ui.scroll_to_rect_animation(top, Some(Align::TOP), egui::style::ScrollAnimation::none());
    }
    intent
}

/// « J'ai lu les 30 derniers jours de … : 1'248 messages. 22 clients de Neoffice lui ont écrit, 31 messages sont des
/// notifications… »
pub(crate) fn survey_said(survey: &sorting::Survey, address: &str) -> String {
    if survey.mails == 0 {
        return fmt(
            tl!("I have not read any message of {address} yet: I read the new mail as it comes, then propose a plan."),
            &[("address", address)],
        );
    }
    let mut said = vec![fmt(
        tl!("I read the last {days} days of {address}: {mails} messages."),
        &[("days", &survey.days.to_string()), ("address", address), ("mails", &survey.mails.to_string())],
    )];
    if survey.clients > 0 {
        said.push(tln!(survey.clients, "{n} client of Neoffice wrote to it.", "{n} clients of Neoffice wrote to it."));
    }
    let notifications = survey.kind("notification");
    if notifications > 0 {
        said.push(tln!(notifications, "{n} message is a notification from a tool.", "{n} messages are notifications from tools."));
    }
    let newsletters = survey.kind("newsletter");
    if newsletters > 0 {
        said.push(tln!(newsletters, "{n} message is a newsletter.", "{n} messages are newsletters."));
    }
    let invoices = survey.kind("invoice");
    if invoices > 0 {
        said.push(tln!(invoices, "{n} message is an invoice.", "{n} messages are invoices."));
    }
    said.join(" ")
}

/// While Nora reads the mailbox: « Je lis votre boîte… », with how far she is when the server says it; or, once she has
/// read some, that the numbers will grow.
pub(crate) fn reading_said(survey: &sorting::Survey) -> String {
    let said = match survey.reading.as_ref().and_then(sorting::Reading::progress) {
        Some(_) => progress_said(survey.reading.as_ref()),
        None if survey.mails > 0 => tl!("I'm still reading your mailbox: these numbers will grow.").to_string(),
        None => tl!("I'm reading your mailbox…").to_string(),
    };
    tonight(said, survey.reading.as_ref())
}

/// « Je lis votre boîte… 120 messages sur 1 248 », or without its numbers while she counts what there is.
fn progress_said(reading: Option<&sorting::Reading>) -> String {
    match reading.and_then(sorting::Reading::progress) {
        Some((read, total)) => {
            fmt(tl!("I'm reading your mailbox… {read} of {total} messages"), &[("read", &read.to_string()), ("total", &total.to_string())])
        }
        None => tl!("I'm reading your mailbox…").to_string(),
    }
}

/// What she says of her reading, and that she carries on tonight when she doesn't read now (the rest of a long history
/// waits for the site's night).
fn tonight(said: String, reading: Option<&sorting::Reading>) -> String {
    if reading.is_some_and(|r| r.going() && !r.now) { joined(said, tl!("I carry on tonight.")) } else { said }
}

/// Two things said on one line: after a sentence, the next; after words that end no sentence, a dot between.
fn joined(said: String, then: &str) -> String {
    if said.ends_with('.') { format!("{said} {then}") } else { format!("{said} · {then}") }
}

/// The person's answer to « a folder for each party, or for its kind only? ».
fn depth_words(per_entity: bool) -> &'static str {
    if per_entity { tl!("A subfolder for each client, supplier…") } else { tl!("Only a folder for each kind") }
}

/// Nora's question before a plan by party: whom she found among the correspondents (`survey.parties`), the kinds to keep
/// (ticked as the server ticks them, each with how many wrote), and how deep; then the plan is asked.
fn parties_question(ui: &mut Ui, ds: &Ds, flow: &Flow, state: Option<&BoxState>, enabled: bool) -> Option<Intent> {
    let mut intent = None;
    let found = flow.survey.as_ref().map(|s| s.parties.iter().filter(|p| p.entities > 0).collect::<Vec<_>>()).unwrap_or_default();
    hers(ui, ds, |ui| {
        if !found.is_empty() {
            let named: Vec<String> = found.iter().map(|p| format!("{} {}", p.label, p.entities)).collect();
            let list = match named.split_last() {
                Some((last, [])) => last.clone(),
                Some((last, rest)) => fmt(tl!("{list} and {last}"), &[("list", &rest.join(", ")), ("last", last)]),
                None => String::new(),
            };
            said(ui, ds, &fmt(tl!("Among your correspondents I found: {list}."), &[("list", &list)]));
        }
        said(
            ui,
            ds,
            tl!(
                "Shall I make a folder for each kind of party (Clients, Suppliers…) with a subfolder for each of them, or only a folder for each kind?"
            ),
        );
        note(ui, ds, tl!("A supplier's invoice goes to the invoices received; a notification a client sends goes to the client's folder."));
    });
    if let Some(kinds) = state.map(|s| &s.party_types) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for kind in kinds {
                let wrote = found.iter().find(|p| p.code == kind.code).map(|p| p.entities);
                let words = match wrote {
                    Some(n) => format!("{} · {n}", kind.label),
                    None => kind.label.clone(),
                };
                let ticked = flow.party_types.contains(&kind.code);
                if chip(ui, ds, &words, ticked, enabled).clicked() {
                    intent = Some(Intent::PartyType(kind.code.clone()));
                }
            }
        });
    }
    let any = !flow.party_types.is_empty();
    // Side by side where both fit on one line, else one under the other, each on as many lines as its words need: never cut
    // (the pane is 240 wide at its narrowest).
    let both = button_width(ui, depth_words(true), WRAP_PAD.x) + button_width(ui, depth_words(false), WRAP_PAD.x) + 6.0;
    let layout = if both <= ui.available_width() { Layout::left_to_right(Align::Center) } else { Layout::top_down(Align::Min) };
    ui.with_layout(layout, |ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for per_entity in [true, false] {
            if secondary_wrapping(ui, ds, depth_words(per_entity), enabled && any).clicked() {
                intent = Some(Intent::PerEntity(per_entity));
            }
        }
    });
    if pane_link(ui, ds, tl!("Another way to file"), TextStyle::Button, 13.0).clicked() {
        intent = Some(Intent::NewPlan);
    }
    intent
}

/// A kind of party's folder in the plan: « Clients › 22 entités  187 » (a subfolder each; its kind only: « Clients · 22
/// entités »), and some of them by name.
fn party_folder(ui: &mut Ui, ds: &Ds, plan: &Plan, folder: &sorting::PlanFolder) {
    let entities = tln!(folder.entities, "{n} entity", "{n} entities");
    let words = if plan.per_entity { format!("{} › {entities}", folder.folder) } else { format!("{} · {entities}", folder.folder) };
    line(ui, ds, &words, Some(folder.count));
    let Some(parties) = plan.parties_of(&folder.takes).filter(|c| !c.shown.is_empty()) else { return };
    let mut named: Vec<String> = parties.shown.iter().map(|(name, _)| name.clone()).collect();
    if parties.more > 0 {
        named.push(tln!(parties.more, "{n} other", "{n} others"));
    }
    let list = match named.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => fmt(tl!("{list} and {last}"), &[("list", &rest.join(", ")), ("last", last)]),
        None => return,
    };
    note(ui, ds, &list);
}

/// « Voici ce que je ferais : » and the plan's folders, with « Ranger maintenant » and « Modifier » while it may be acted on.
fn plan_bubble(ui: &mut Ui, ds: &Ds, flow: &mut Flow, plan: &Plan, act: bool) -> Option<Intent> {
    let mut intent = None;
    hers(ui, ds, |ui| {
        let heading = if plan.status == "validated" {
            if plan.since_said.is_empty() {
                tl!("Your plan:").to_string()
            } else {
                fmt(tl!("Your plan, validated on {date}:"), &[("date", &plan.since_said)])
            }
        } else {
            tl!("Here is what I would do:").to_string()
        };
        said(ui, ds, &heading);
        if plan.folders.is_empty() {
            note(ui, ds, tl!("I have no folder to propose yet: I need to read more of this mailbox first."));
            return;
        }
        match flow.editing.as_mut().filter(|_| act) {
            Some(rows) => {
                for (i, row) in rows.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        let width = ui.available_width() - 34.0;
                        ui.add_enabled(
                            row.kept,
                            TextEdit::singleline(&mut row.folder).desired_width(width.max(60.0)).char_limit(140).font(face(
                                ui,
                                TextStyle::Body,
                                13.0,
                            )),
                        );
                        let mark = if row.kept { "×" } else { "↺" };
                        let tip = if row.kept { tl!("Leave this folder out") } else { tl!("Keep this folder") };
                        let response = ui.add(Button::new(RichText::new(mark).color(ds.text)).frame(false)).on_hover_text(tip);
                        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{tip} {}", i + 1)));
                        if response.clicked() {
                            row.kept = !row.kept;
                        }
                    });
                }
            }
            None => {
                for folder in &plan.folders {
                    // A kind of party's folder: how many parties, how many messages, some of them by name.
                    if folder.entities > 0 {
                        party_folder(ui, ds, plan, folder);
                        continue;
                    }
                    match plan.clients.as_ref().filter(|c| folder.takes == "clients" && !c.shown.is_empty()) {
                        Some(clients) => {
                            for (name, count) in &clients.shown {
                                line(ui, ds, &format!("{} › {name}", folder.folder), Some(*count));
                            }
                            if clients.more > 0 {
                                let others = tln!(clients.more, "{n} other client", "{n} other clients");
                                line(ui, ds, &format!("{} › {others}", folder.folder), Some(clients.more_count));
                            }
                        }
                        None => line(ui, ds, &folder.folder, Some(folder.count)),
                    }
                }
            }
        }
        // Counts of what she has read so far, while she reads: said so, never shown as final.
        if plan.counting || flow.reading(crate::now_ms()) {
            note(ui, ds, tl!("Provisional counts: I'm still reading your mailbox."));
        }
        // The invoices: one folder for all, or one per supplier; the delay: what stays in the inbox. Asked here, then filed.
        let invoices = plan.folders.iter().find(|f| [sorting::INVOICES, sorting::INVOICES_BY_SUPPLIER].contains(&f.takes.as_str()));
        if let Some(folder) = invoices.filter(|_| act && plan.keep_days.is_some()) {
            let per_supplier = flow.per_supplier.unwrap_or(folder.takes == sorting::INVOICES_BY_SUPPLIER);
            note(ui, ds, tl!("Invoices:"));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                if chip(ui, ds, tl!("One folder"), !per_supplier, true).clicked() {
                    intent = Some(Intent::PerSupplier(false));
                }
                if chip(ui, ds, tl!("A folder per supplier"), per_supplier, true).clicked() {
                    intent = Some(Intent::PerSupplier(true));
                }
            });
        }
        let days = plan.keep_days.map(|d| flow.keep_days.unwrap_or(d));
        if let Some(days) = days.filter(|_| act) {
            note(ui, ds, tl!("Keep in the inbox the mail of the last:"));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for (value, label) in [(1, tl!("1 day")), (7, tl!("1 week")), (30, tl!("1 month")), (0, tl!("File all at once"))] {
                    if chip(ui, ds, label, days == value, true).clicked() {
                        intent = Some(Intent::KeepDays(value));
                    }
                }
            });
        }
        let kept = if let Some(days) = days.filter(|d| *d > 0) {
            tln!(
                days,
                "I delete nothing. Mail younger than {n} day stays in the inbox and is filed later.",
                "I delete nothing. Mail younger than {n} days stays in the inbox and is filed later."
            )
        } else if plan.keep_unread_hours > 0 && plan.keep_days.is_none() {
            fmt(tl!("I delete nothing. Unread messages younger than {hours} h stay in the inbox."), &[("hours", &plan.keep_unread_hours.to_string())])
        } else {
            tl!("I delete nothing.").to_string()
        };
        note(ui, ds, &kept);
        if act {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if primary(ui, ds, tl!("File now"), true).clicked() {
                    intent = Some(Intent::FileNow);
                }
                if flow.editing.is_some() {
                    if secondary(ui, ds, tl!("Keep Nora's plan"), true).clicked() {
                        intent = Some(Intent::KeepPlan);
                    }
                } else if secondary(ui, ds, tl!("Change this plan"), true).clicked() {
                    intent = Some(Intent::Edit);
                }
            });
            // //// Neoffice (maintenance#4120): a plan only proposed offers another way too, else a way chosen by mistake
            // can be left only by filing with it.
            let another = if plan.status == "validated" { tl!("Make a new plan") } else { tl!("Another way to file") };
            if flow.editing.is_none() && pane_link(ui, ds, another, TextStyle::Button, 13.0).clicked() {
                intent = Some(Intent::NewPlan);
            }
        }
    });
    intent
}

/// The run of the tidying this flow follows, else the newest of the journal.
fn result_run(flow: &Flow) -> Option<&Run> {
    let runs = &flow.journal.as_ref()?.runs;
    runs.iter().find(|r| !flow.tidy_run.is_empty() && r.run == flow.tidy_run).or_else(|| if flow.tidy_run.is_empty() { None } else { runs.first() })
}

/// « C'est rangé », what changed folder, « Annuler ce rangement »; then « Ensuite, je continue toute seule ? ».
fn result(ui: &mut Ui, ds: &Ds, flow: &Flow, state: Option<&BoxState>, cx: &FlowCx, enabled: bool) -> Option<Intent> {
    let mut intent = None;
    // « Ranger maintenant » while Nora still reads the mailbox (her first time on it), or a tidying that waits for her
    // reading: she files as she reads, never « 0 messages » as if it were over.
    let waits = state.and_then(|s| s.tidy.as_ref()).is_some_and(sorting::Tidy::as_she_reads);
    let as_she_reads = flow.filing && !flow.journal_first && (flow.reading(cx.now) || waits);
    let run = result_run(flow);
    if as_she_reads {
        working(ui, ds, tl!("Nora files as she reads"), None, cx.now, true);
        if run.is_none_or(|r| r.filed == 0) {
            hers(ui, ds, |ui| said(ui, ds, tl!("I'm still reading your mailbox: I file the messages as I read them.")));
        }
    }
    if let Some(run) = run.filter(|r| !as_she_reads || r.filed > 0) {
        let seconds = run.seconds.round() as u64;
        if !as_she_reads {
            working(ui, ds, tl!("Nora filed your mailbox"), Some(seconds), cx.now, false);
        }
        hers(ui, ds, |ui| {
            if run.filed == 0 {
                said(ui, ds, tl!("Nothing needed filing: your inbox stays as it was."));
                return;
            }
            let changed = tln!(run.filed, "{n} message changed folder; nothing is deleted.", "{n} messages changed folder; nothing is deleted.");
            said(ui, ds, &format!("{} {changed}", tl!("It's filed.")));
            if as_she_reads {
                note(ui, ds, tl!("I'm still reading your mailbox: I file the rest as I read it."));
            }
            folders(ui, ds, run);
            match run.status.as_str() {
                "undone" => note(ui, ds, tl!("This filing was undone.")),
                "partly_undone" => note(ui, ds, tl!("This filing was partly undone.")),
                _ => {}
            }
            if run.can_undo && secondary(ui, ds, tl!("Undo this filing"), enabled).clicked() {
                intent = Some(Intent::Undo(run.run.clone()));
            }
        });
    }
    let on = state.is_some_and(|s| s.on);
    if !flow.journal_first && !flow.on_intent && !flow.continued && !on && enabled && (result_run(flow).is_some() || as_she_reads) {
        hers(ui, ds, |ui| said(ui, ds, tl!("Next, shall I carry on by myself?")));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            let intervals: Vec<u64> = state.map(|s| s.intervals.clone()).unwrap_or_default();
            for minutes in intervals {
                if chip(ui, ds, &every(minutes), false, enabled).clicked() {
                    intent = Some(Intent::Continue(Some(minutes)));
                }
            }
            if chip(ui, ds, tl!("No, when I ask"), false, enabled).clicked() {
                intent = Some(Intent::Continue(None));
            }
        });
    }
    intent
}

/// The folders a run filed into, the busiest first, six at most and the rest in one line.
fn folders(ui: &mut Ui, ds: &Ds, run: &Run) {
    let mut listed: Vec<_> = run.folders.iter().collect();
    listed.sort_by_key(|f| std::cmp::Reverse(f.count));
    for folder in listed.iter().take(6) {
        line(ui, ds, &folder.said(), Some(folder.count));
    }
    let rest: Vec<_> = listed.iter().skip(6).collect();
    if !rest.is_empty() {
        let count: u64 = rest.iter().map(|f| f.count).sum();
        line(ui, ds, &tln!(rest.len(), "{n} other folder", "{n} other folders"), Some(count));
    }
}

/// « Nora vous demande »: her questions, each with the answers she offers, a field to answer in one's own words and « Plus
/// tard »; what she would keep of those words, to confirm or say otherwise; what she noted of the last answer. The same
/// section in her pane's home (all the person's questions) and under the flow's result (those of its mailbox, `mailbox`).
/// Under the head of her questions' pane, which already says « Nora vous demande », a card names only its mailbox
/// (`titled` false).
pub(crate) fn questions(ui: &mut Ui, asked: &mut Questions, mailbox: Option<&str>, show_box: bool, enabled: bool, titled: bool) -> Option<Intent> {
    let ds = Ds::of(ui.visuals().dark_mode);
    let mut intent = None;
    // Which mailbox each is about, where they are about more than one or the person has several.
    let mut boxes: Vec<String> = asked.list.iter().map(|a| a.mailbox.to_lowercase()).collect();
    boxes.sort();
    boxes.dedup();
    let show_box = show_box || boxes.len() > 1;
    let shown: Vec<sorting::Ask> =
        asked.list.iter().filter(|a| mailbox.is_none_or(|m| a.mailbox.is_empty() || a.mailbox.eq_ignore_ascii_case(m))).cloned().collect();
    for ask in shown {
        let name = ask.name.clone();
        hers(ui, &ds, |ui| {
            let boxed = show_box && !ask.mailbox.is_empty();
            if titled || boxed {
                ui.horizontal_wrapped(|ui| {
                    if titled {
                        ui.add(
                            Label::new(RichText::new(tl!("Nora asks you")).font(face(ui, TextStyle::Button, 14.0)).color(ds.text)).selectable(false),
                        );
                    }
                    if boxed {
                        ui.add(Label::new(RichText::new(&ask.mailbox).font(face(ui, TextStyle::Small, 11.5)).color(ds.weak)).selectable(false));
                    }
                });
            }
            said(ui, &ds, &ask.title);
            if !ask.context.is_empty() {
                note(ui, &ds, &ask.context);
            }
            match asked.confirming.get_mut(&name) {
                // What Nora would keep of the person's words: theirs to change, then to confirm.
                Some(confirming) => {
                    note(ui, &ds, tl!("Nora would keep:"));
                    ui.add(TextEdit::multiline(&mut confirming.retained).desired_rows(2).desired_width(f32::INFINITY).char_limit(500).font(face(
                        ui,
                        TextStyle::Body,
                        13.0,
                    )));
                    let ready = enabled && !confirming.retained.trim().is_empty();
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        if primary(ui, &ds, tl!("That's it"), ready).clicked() {
                            intent = Some(Intent::ConfirmAnswer(name.clone()));
                        }
                        if enabled && pane_link(ui, &ds, tl!("Say it otherwise"), TextStyle::Button, 13.0).clicked() {
                            intent = Some(Intent::Rephrase(name.clone()));
                        }
                    });
                }
                None => {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                        for (code, label) in &ask.choices {
                            if chip(ui, &ds, label, false, enabled).clicked() {
                                intent = Some(Intent::Answer(name.clone(), code.clone()));
                            }
                        }
                    });
                    let draft = asked.drafts.entry(name.clone()).or_default();
                    if answer_field(ui, &ds, draft, enabled) {
                        intent = Some(Intent::SayAnswer(name.clone()));
                    }
                    if enabled && pane_link(ui, &ds, tl!("Later"), TextStyle::Button, 13.0).clicked() {
                        intent = Some(Intent::Later(name.clone()));
                    }
                }
            }
        });
    }
    if let Some(noted) = &asked.noted {
        hers(ui, &ds, |ui| {
            if !noted.words.is_empty() {
                said(ui, &ds, &noted.words);
            }
            // The correction the answer made (what Nora had filed of the family, moved where the answer says): undone here.
            if !noted.run.is_empty() && secondary(ui, &ds, tl!("Undo"), enabled).clicked() {
                intent = Some(Intent::UndoNoted);
            }
        });
    }
    if let Some(error) = &asked.error {
        notice(ui, &ds, error, true);
    }
    intent
}

/// The field of an answer in one's own words and its « Répondre », the button at the right of the field where both fit on a
/// line beside each other (the field 120 wide at the least), else under it: never wider than the card (the pane would widen
/// with it, frame after frame). Whether what is typed is sent: the button, or Enter in the field, as the button does (a field
/// of one line gives up the keyboard on Enter: there is no new line to make).
fn answer_field(ui: &mut Ui, ds: &Ds, draft: &mut String, enabled: bool) -> bool {
    let words = tl!("Send my answer");
    let button = button_width(ui, words, ui.spacing().button_padding.x);
    let gap = ui.spacing().item_spacing.x;
    let beside = ui.available_width() - button - gap >= 120.0;
    let typed = !draft.trim().is_empty();
    let mut sent = false;
    let mut field = |ui: &mut Ui, width: f32| {
        let edit = TextEdit::singleline(draft).hint_text(tl!("Answer Nora…")).desired_width(width.max(0.0)).char_limit(1000);
        let typing = ui.add_enabled(enabled, edit.font(face(ui, TextStyle::Body, 13.0)));
        typing.widget_info(|| WidgetInfo::labeled(Role::TextInput, enabled, tl!("Answer Nora…")));
        typing.lost_focus() && crate::keys::enter(ui.ctx(), ui.layer_id())
    };
    let entered = if beside {
        let mut entered = false;
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 36.0), Layout::right_to_left(Align::Center), |ui| {
            sent = secondary(ui, ds, words, enabled && typed).clicked();
            entered = field(ui, ui.available_width());
        });
        entered
    } else {
        let entered = field(ui, ui.available_width());
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 36.0), Layout::right_to_left(Align::Center), |ui| {
            sent = secondary(ui, ds, words, enabled && typed).clicked();
        });
        entered
    };
    let typed = !draft.trim().is_empty();
    enabled && typed && (sent || entered)
}

/// The number on her button for `count` questions: 1 to 9, then « 9+ ».
pub(crate) fn badge_words(count: usize) -> String {
    if count > 9 { "9+".to_string() } else { count.to_string() }
}

/// The number of Nora's questions to the person on her buttons of the ribbon (« Nora » of Mail's Home tab, « Ask Nora » of a
/// message being written), as they were drawn this frame: an ink disc with its number in paper (paper and ink in the dark),
/// 1 to 9, then « 9+ ». Nothing without a question.
pub(crate) fn ribbon_badge(app: &mut MailApp, ui: &Ui) {
    if questions_count(app) == 0 {
        return;
    }
    for key in ["nora", "ui.noraAssistant"] {
        let Some(button) = app.hit.rect("ribbon", crate::ribbon::hit_id(key)) else { continue };
        badge(app, ui, button, ("nora_questions_badge", key), "noraQuestions", u64::from(key == "nora"));
    }
}

/// How many of Nora's questions wait for the person, where her sorting is offered (none elsewhere).
pub(crate) fn questions_count(app: &MailApp) -> usize {
    if sorting::offered(app) { app.nora.sorting.questions.list.len() } else { 0 }
}

/// What the first entry of her menus, and her badge, say: « 3 questions de Nora ».
pub(crate) fn questions_label(count: usize) -> String {
    tln!(count, "{n} question from Nora", "{n} questions from Nora")
}

/// The number of her questions on the top right corner of `button` (her button of the ribbon, her pill in the reading pane): a
/// click opens her pane on them (`ui.noraQuestions`). `hit` and `n` name it in the window's map.
pub(crate) fn badge(app: &mut MailApp, ui: &Ui, button: egui::Rect, salt: (&str, &str), hit: &'static str, n: u64) {
    let count = questions_count(app);
    if count == 0 {
        return;
    }
    let ds = Ds::of(Tokens::get(ui.ctx()).dark);
    let words = badge_words(count);
    let label = questions_label(count);
    let galley = ui.painter().layout_no_wrap(words, semibold(10.5), ds.primary_fg);
    let width = (galley.size().x + 8.0).max(16.0);
    let disc = egui::Rect::from_center_size(pos2(button.max.x - width / 2.0 - 1.0, button.min.y + 8.0), vec2(width, 16.0));
    let response = ui.interact(disc, ui.scope_id().with(salt), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
    let response = response.on_hover_text(&label);
    let painter = ui.painter();
    painter.rect(disc, CornerRadius::same(255), ds.primary, Stroke::new(1.5, ds.paper), egui::StrokeKind::Outside);
    painter.galley(pos2(disc.center().x - galley.size().x / 2.0, disc.center().y - galley.size().y / 2.0), galley, ds.primary_fg);
    app.hit.add(hit, n, response.rect);
    if response.clicked() {
        let _ = app.run("ui.noraQuestions", json!({}));
    }
}

/// What the person did in her pane while it shows her questions (`questions_pane`).
#[derive(Default)]
pub(crate) struct QuestionsDone {
    pub(crate) asked: Option<Intent>,
    /// « ← »: her conversation again.
    pub(crate) back: bool,
    /// Her pane's ✕.
    pub(crate) close: bool,
    /// « Nouvelle conversation »: her questions, « Trier avec Nora » and her conversation left for a new one, empty.
    pub(crate) new: bool,
}

/// Her pane while it shows her questions in place of her conversation (`Assist::questions`): at its top a head « ← », « Nora vous
/// demande (3) », « Nouvelle conversation » and ✕ (as her conversation's head has them); under it the questions from the first, each answered there; once none is left, that she has none (the pane
/// goes back to her conversation a moment later: assist.rs).
pub(crate) fn questions_pane(ui: &mut Ui, asked: &mut Questions, show_box: bool, enabled: bool) -> QuestionsDone {
    let ds = Ds::of(ui.visuals().dark_mode);
    let mut done = QuestionsDone::default();
    let room = ui.max_rect();
    ui.painter().rect_filled(room, 0.0, ds.paper);
    let count = asked.list.len();
    // The head: back, the title with how many, close.
    let (head, _) = ui.allocate_exact_size(vec2(room.width(), 48.0), Sense::hover());
    let back = egui::Rect::from_center_size(pos2(head.min.x + 24.0, head.center().y), vec2(32.0, 32.0));
    let close = egui::Rect::from_center_size(pos2(head.max.x - 24.0, head.center().y), vec2(32.0, 32.0));
    let fresh = close.translate(vec2(-34.0, 0.0));
    let back_words = tl!("Back to the conversation");
    let back_resp = ui
        .interact(back, ui.scope_id().with("nora_questions_back"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(back_words);
    back_resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, back_words));
    let close_words = tl!("Close");
    let close_resp = ui
        .interact(close, ui.scope_id().with("nora_questions_close"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(close_words);
    close_resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, close_words));
    let fresh_words = tl!("New conversation");
    let fresh_resp = ui
        .interact(fresh, ui.scope_id().with("nora_questions_new"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(fresh_words);
    fresh_resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, fresh_words));
    let painter = ui.painter();
    for (resp, at) in [(&back_resp, back), (&fresh_resp, fresh), (&close_resp, close)] {
        if resp.hovered() {
            painter.rect_filled(at, CornerRadius::same(8), ds.card);
        }
    }
    let line = Stroke::new(1.7, ds.text);
    let c = back.center();
    painter.line_segment([c + vec2(6.0, 0.0), c + vec2(-6.0, 0.0)], line);
    painter.line(vec![c + vec2(-1.0, -5.0), c + vec2(-6.0, 0.0), c + vec2(-1.0, 5.0)], line);
    let c = close.center();
    for (a, b) in [(vec2(-5.0, -5.0), vec2(5.0, 5.0)), (vec2(-5.0, 5.0), vec2(5.0, -5.0))] {
        painter.line_segment([c + a, c + b], line);
    }
    // (The mark of her conversation's own: craft-nora-ui's.)
    let ink = if fresh_resp.hovered() { ds.text } else { ds.text_2 };
    craft_nora_ui::paint_icon(painter, craft_nora_ui::Icon::NewChat, egui::Rect::from_center_size(fresh.center(), vec2(18.0, 18.0)), ink, false);
    let title = if count > 0 { fmt(tl!("Nora asks you ({count})"), &[("count", &count.to_string())]) } else { tl!("Nora asks you").to_string() };
    let x = back.max.x + 8.0;
    crate::theme::paint_clipped(painter, pos2(x, head.center().y), (fresh.min.x - 8.0 - x).max(0.0), &title, semibold(16.0), ds.text);
    let said = ui.interact(
        egui::Rect::from_min_max(pos2(x, head.min.y), pos2(fresh.min.x, head.max.y)),
        ui.scope_id().with("nora_questions_title"),
        Sense::hover(),
    );
    said.widget_info(|| WidgetInfo::labeled(Role::Label, true, &title));
    painter.line_segment([pos2(head.min.x, head.max.y - 0.5), pos2(head.max.x, head.max.y - 0.5)], Stroke::new(1.0, ds.border));
    done.back = back_resp.clicked();
    done.close = close_resp.clicked();
    done.new = fresh_resp.clicked();
    // The questions, from the first.
    egui::ScrollArea::vertical().id_salt("nora_questions_list").auto_shrink([false, false]).show(ui, |ui| {
        Frame::new().inner_margin(Margin::symmetric(14, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 10.0;
            if asked.list.is_empty() {
                note(ui, &ds, tl!("Nora has no more questions for you."));
            }
            // (Also with none left: what she noted of the last answer, its « Annuler », an error.)
            done.asked = questions(ui, asked, None, show_box, enabled, false);
        });
    });
    done
}

/// « Journal »: her runs, each with « Annuler » while it can be undone, and what she learnt from the mail people moved.
fn journal(ui: &mut Ui, ds: &Ds, flow: &Flow, cx: &FlowCx, enabled: bool) -> Option<Intent> {
    let journal = flow.journal.as_ref()?;
    let mut intent = None;
    ui.add_space(4.0);
    ui.add(Label::new(RichText::new(tl!("Journal").to_uppercase()).font(face(ui, TextStyle::Small, 11.0)).color(ds.weak)).selectable(false));
    Frame::new().fill(ds.card).stroke(Stroke::new(1.0, ds.border)).corner_radius(CornerRadius::same(14)).inner_margin(Margin::symmetric(14, 4)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            // A run that filed nothing (a tidying while she was still reading the mailbox) is no line of it: no « 0 messages ».
            // //// Neoffice — all the runs the server sends, not eight: this is where what she did is looked for (#4120).
            let runs: Vec<&Run> = journal.runs.iter().filter(|r| r.filed > 0 || r.status == "running").collect();
            // //// Neoffice — and all of it put back at once, after a yes.
            if enabled && journal.undo_all {
                if flow.confirm_undo_all {
                    ui.add_space(6.0);
                    let words = tl!("Put back everything Nora filed in this mailbox?");
                    ui.add(Label::new(RichText::new(words).font(face(ui, TextStyle::Body, 13.0)).color(ds.text)).wrap().selectable(false));
                }
                ui.horizontal(|ui| {
                    ui.set_min_height(30.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if pane_link(ui, ds, tl!("Undo all"), TextStyle::Button, 13.0).clicked() {
                            intent = Some(Intent::UndoAll { sure: flow.confirm_undo_all });
                        }
                        if flow.confirm_undo_all && pane_link(ui, ds, tl!("Cancel"), TextStyle::Button, 13.0).clicked() {
                            intent = Some(Intent::KeepFiled);
                        }
                    });
                });
            }
            if runs.is_empty() && journal.learned.is_empty() {
                ui.add_space(6.0);
                note(ui, ds, tl!("Nothing filed yet."));
                ui.add_space(6.0);
            }
            for run in runs {
                let filed = tln!(run.filed, "{n} message filed", "{n} messages filed");
                let mut words = if run.kind == "correction" {
                    let what =
                        if run.about.is_empty() { tl!("Correction").to_string() } else { fmt(tl!("Correction: {about}"), &[("about", &run.about)]) };
                    format!("{} · {what} · {filed}", when_short(&run.started_at, cx.today))
                } else {
                    format!("{} · {filed}", when_short(&run.started_at, cx.today))
                };
                match run.status.as_str() {
                    "undone" => words = format!("{words} · {}", tl!("undone")),
                    "partly_undone" => words = format!("{words} · {}", tl!("partly undone")),
                    "running" => words = format!("{words} · {}", tl!("in progress")),
                    _ => {}
                }
                ui.horizontal(|ui| {
                    ui.set_min_height(30.0);
                    let width = ui.available_width() - if run.can_undo && enabled { 70.0 } else { 0.0 };
                    let label = Label::new(RichText::new(tied(&words)).font(face(ui, TextStyle::Body, 13.0)).color(ds.text)).wrap().selectable(false);
                    ui.scope(|ui| {
                        ui.set_max_width(width.max(80.0));
                        ui.add(label);
                    });
                    if run.can_undo && enabled {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if pane_link(ui, ds, tl!("Undo"), TextStyle::Button, 13.0).clicked() {
                                intent = Some(Intent::Undo(run.run.clone()));
                            }
                        });
                    }
                });
                // //// Neoffice — where that run put the mail (#4120).
                if !run.folders.is_empty() {
                    let words = run.folders.iter().map(|f| format!("{} {}", f.said(), f.count)).collect::<Vec<_>>().join(" · ");
                    ui.add(Label::new(RichText::new(tied(&words)).font(face(ui, TextStyle::Small, 12.0)).color(ds.text_2)).wrap().selectable(false));
                    ui.add_space(4.0);
                }
            }
            for learned in &journal.learned {
                ui.horizontal(|ui| {
                    ui.set_min_height(30.0);
                    let words = fmt(tl!("You moved “{folder}”: I remember this folder."), &[("folder", &learned.leaf)]);
                    ui.add(Label::new(RichText::new(tied(&words)).font(face(ui, TextStyle::Body, 13.0)).color(ds.text_2)).wrap().selectable(false));
                });
            }
        },
    );
    intent
}

// ---- the activation card ----

/// The activation card (planche 5), a modal window over the whole window, while it is up: « Ranger dans des dossiers » in the
/// ways the server knows, « Préparer le travail », the reading's rhythm; « Activer et voir le plan », « Plus tard ».
pub(crate) fn card(app: &mut MailApp, ctx: &egui::Context) {
    let Some(card) = app.nora.sorting.card.clone() else { return };
    let Some(state) = app.nora.sorting.available(&card.account).cloned() else {
        app.nora.sorting.card = None;
        return;
    };
    let ds = Ds::of(Tokens::get(ctx).dark);
    let sans = |size: f32| pane_font(ctx, SANS, size);
    let medium = |size: f32| pane_font(ctx, MEDIUM, size);
    let title = |size: f32| pane_font(ctx, TITLE, size);
    let mut intent = None;
    let mut edited = card.clone();
    let modal = egui::Modal::new(egui::Id::unique("nora_sorting_card"))
        .backdrop_color(Color32::from_rgba_unmultiplied(24, 20, 16, 140))
        .frame(Frame::new().fill(ds.paper).corner_radius(CornerRadius::same(18)).inner_margin(Margin { left: 34, right: 34, top: 30, bottom: 24 }))
        .show(ctx, |ui| {
            ui.set_width(640.0_f32.min(ctx.content_rect().width() - 120.0).max(280.0));
            ui.spacing_mut().item_spacing.y = 14.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                let (mark, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                craft_nora_ui::orb::paint(ui.painter(), mark, ds.orb, None);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let over = format!("NeoMail · {}", state.address);
                    ui.add(Label::new(RichText::new(over.to_uppercase()).font(sans(11.0)).color(ds.weak)).selectable(false));
                    ui.add(Label::new(RichText::new(tl!("Nora files your mail")).font(title(30.0)).color(ds.text)).selectable(false));
                });
            });
            let about = tl!(
                "Nora reads the mailbox with your rights, files it by a plan you validate once, and asks you when she hesitates. She deletes nothing and sends nothing."
            );
            ui.add(Label::new(RichText::new(about).font(sans(15.0)).color(ds.text_2)).wrap());
            option(ui, &ds, |ui| {
                ui.add(Label::new(RichText::new(tl!("File into folders")).font(medium(15.0)).color(ds.text)).selectable(false));
                let detail = tl!("Nora proposes the folders from what she read: you see the plan before anything moves.");
                ui.add(Label::new(RichText::new(detail).font(sans(13.0)).color(ds.weak)).wrap());
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    for mode in &state.modes {
                        if seg(ui, &ds, &mode.label, edited.mode == mode.code, sans(13.0)).clicked() {
                            edited.mode = mode.code.clone();
                        }
                    }
                });
            });
            option(ui, &ds, |ui| {
                ui.horizontal(|ui| {
                    let label = tl!("Prepare the work");
                    if switch(ui, &ds, edited.prepare, !edited.busy, label).clicked() {
                        edited.prepare = !edited.prepare;
                    }
                    ui.vertical(|ui| {
                        ui.add(Label::new(RichText::new(label).font(medium(15.0)).color(ds.text)).selectable(false));
                        let detail = tl!(
                            "A draft reply in Drafts, a received invoice read and ready to validate, a task when you are asked something. Nothing is validated or sent without you."
                        );
                        ui.add(Label::new(RichText::new(detail).font(sans(13.0)).color(ds.weak)).wrap());
                    });
                });
            });
            option(ui, &ds, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    ui.add(Label::new(RichText::new(tl!("Read the mailbox")).font(medium(15.0)).color(ds.text)).selectable(false));
                    for minutes in &state.intervals {
                        if seg(ui, &ds, &every(*minutes), edited.interval == *minutes, sans(13.0)).clicked() {
                            edited.interval = *minutes;
                        }
                    }
                });
            });
            if let Some(error) = &edited.error {
                notice(ui, &ds, error, true);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                if link(ui, &ds, tl!("Later"), medium(14.0)).clicked() {
                    intent = Some(Intent::CloseCard);
                }
                ui.add(Label::new(RichText::new(tl!("Each filing can be undone from Nora's journal.")).font(sans(12.0)).color(ds.weak)).wrap());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let text = RichText::new(tl!("Turn on and see the plan")).font(medium(14.0)).color(ds.primary_fg);
                    let button = Button::new(text).fill(ds.primary).corner_radius(CornerRadius::same(10)).min_size(vec2(0.0, 40.0));
                    if ui.add_enabled(!edited.busy && !edited.mode.is_empty(), button).clicked() {
                        intent = Some(Intent::Activate);
                    }
                });
            });
        });
    if modal.should_close() && intent.is_none() && !edited.busy {
        intent = Some(Intent::CloseCard);
    }
    if edited != card
        && let Some(kept) = app.nora.sorting.card.as_mut()
    {
        *kept = edited;
    }
    if let Some(intent) = intent {
        sorting::act(app, intent);
    }
}

/// An option of the card: a white card of its own.
fn option(ui: &mut Ui, ds: &Ds, add: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(ds.card)
        .stroke(Stroke::new(1.0, ds.border))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            add(ui);
        });
}

/// One of a set of choices of the card: its border ink when chosen.
fn seg(ui: &mut Ui, ds: &Ds, label: &str, chosen: bool, font: FontId) -> Response {
    let text = RichText::new(label).font(font).color(if chosen { ds.text } else { ds.text_2 });
    let stroke = Stroke::new(1.0, if chosen { ds.text } else { ds.border_strong });
    let response = ui
        .add(Button::new(text).fill(ds.card).stroke(stroke).corner_radius(CornerRadius::same(255)).min_size(vec2(0.0, 30.0)))
        .on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, chosen, label));
    response
}

/// The mode of `code` among the server's, for a test.
#[cfg(test)]
pub(crate) fn mode(state: &BoxState, code: &str) -> Option<sorting::Mode> {
    state.modes.iter().find(|m| m.code == code).cloned()
}

#[cfg(test)]
#[path = "sorting_view_tests.rs"]
mod tests;
