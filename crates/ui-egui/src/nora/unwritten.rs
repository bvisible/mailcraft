// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): what Nora had written that went into no message, kept to be read.
//! What Nora had written that went into no message (nothing being written, a signature open, a mailbox shared with the person
//! they said no for, a tab in the background): her pane keeps it, says why it isn't in a message, and offers to copy it or to
//! put it in one, in place of a refusal that only Nora reads and may put badly. The person's click alone writes it.
//!
//! And the message she opened beside the one the person is writing ([`Beside`]): the engine keeps both, the window shows one.
//! While the person types in theirs, hers waits behind it (their keys never go into a message they didn't open).

use craft_nora::{DocActionKind, WhyUnplayed};
use egui::{Margin, RichText, Stroke, Ui};
use mailcraft_model::{Id, format_list};
use serde_json::{Map, Value, json};

use super::super::{MAX_REPLY, look, observe};
use super::{COMMANDS, Place, aim, new_message, reason_of_kept, reply_to, uncover, write_in};
use crate::MailApp;
use crate::i18n::fmt;
use crate::theme::{Tokens, semibold};

/// The most texts of hers kept at once, the oldest let go first; the card shows the latest.
const MAX_KEPT: usize = 5;
/// The most characters of the line that says who a text is for.
const MAX_WHOM: usize = 200;

/// A text of Nora's that went into no message.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Unwritten {
    pub(super) text: String,
    /// Why, in the interface's language and in words of mail.
    pub(super) why: String,
    goes: Goes,
    /// The request it was written for, by its number.
    turn: u64,
    /// Refused for how she asked: she asks again by herself, in another way.
    again: bool,
}

/// Where a text of hers was meant to go.
#[derive(Clone, Debug, PartialEq)]
enum Goes {
    /// Into the reply to that message, to everyone or not.
    Reply(Id, bool),
    /// Into a new message, with the recipients and the subject she gave.
    New(Value),
    /// Into the message being written, when there was one, for a request about the message `about`.
    Open { into: Option<u64>, about: Option<Id> },
}

/// Where the card's first button puts the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    /// At the top of that message being written.
    Open(u64),
    /// In a reply to the message it was meant for, whatever is being read now.
    Reply(Id, bool),
    /// In a new message, with the recipients and the subject she gave.
    New,
}

/// What the person clicked on the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Asked {
    Put(Way),
    Copy,
    Close,
}

/// The message Nora opened, and the person's own that it was opened beside, by their ids.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Beside {
    pub(super) hers: u64,
    pub(super) theirs: u64,
}

/// The texts an action of hers was to write, each with where it was to go.
fn texts(app: &MailApp, kind: &DocActionKind) -> Vec<Unwritten> {
    let about = aim::aim(app).reading;
    let one = |text: &str, command: &str, params: &Value| {
        let text = observe::clean(text).trim().to_string();
        let goes = match (command, about) {
            ("draft.new", _) => {
                let given = |key: &&str| Some((key.to_string(), params.get(*key).filter(|v| v.is_string())?.clone()));
                Goes::New(Value::Object(["to", "cc", "subject"].iter().filter_map(given).collect::<Map<String, Value>>()))
            }
            ("draft.reply", Some(message)) => Goes::Reply(message, params.get("all").and_then(Value::as_bool) == Some(true)),
            _ => Goes::Open { into: aim::writing(app).map(|c| c.id), about },
        };
        (!text.is_empty()).then(|| Unwritten { text, why: String::new(), goes, turn: app.nora.assist.turn, again: false })
    };
    let command = |command: &str, params: &Value| {
        COMMANDS.contains(&command).then(|| params.get("text").and_then(Value::as_str)).flatten().and_then(|text| one(text, command, params))
    };
    match kind {
        DocActionKind::TypeText { text, .. } => one(text, "", &Value::Null).into_iter().collect(),
        DocActionKind::Execute { command: name, params } => command(name, params).into_iter().collect(),
        DocActionKind::Batch { commands } => commands.iter().filter_map(|call| command(&call.command, &call.params)).collect(),
        _ => Vec::new(),
    }
}

/// Who the text of an action of hers is for, as the cards say it: whom Reply would write to, else the recipients she gave.
pub(super) fn whom_of(app: &MailApp, kind: &DocActionKind) -> Option<String> {
    texts(app, kind).first().and_then(|text| whom(app, &text.goes))
}

fn whom(app: &MailApp, goes: &Goes) -> Option<String> {
    let whom = match goes {
        Goes::Reply(message, _) => format_list(&mailcraft_engine::cmd::compose::answered(&app.session, *message)),
        Goes::New(fields) => fields.get("to")?.as_str()?.to_string(),
        Goes::Open { into, .. } => app.session.composing_by_id((*into)?)?.to.clone(),
    };
    let whom: String = whom.trim().chars().map(|c| if c.is_control() { ' ' } else { c }).take(MAX_WHOM).collect();
    (!whom.is_empty()).then_some(whom)
}

/// The same words, whatever the line breaks.
fn same(a: &str, b: &str) -> bool {
    a.split_whitespace().eq(b.split_whitespace())
}

/// What `kind` was to write didn't go in, and `why`: kept for the person.
pub(super) fn keep(app: &mut MailApp, kind: &DocActionKind, why: &str) {
    keep_as(app, kind, why, false);
}

fn keep_as(app: &mut MailApp, kind: &DocActionKind, why: &str, again: bool) {
    let texts = texts(app, kind);
    let kept = &mut app.nora.assist.unwritten;
    for text in texts {
        kept.retain(|k| !same(&k.text, &text.text));
        if kept.len() >= MAX_KEPT {
            kept.remove(0);
        }
        kept.push(Unwritten { why: why.to_string(), again, ..text });
    }
}

/// The texts `kind` was to write went in: what she had tried in their place is no longer kept, in the same words or in others (she
/// often words it anew, and the card would then offer to write it twice).
pub(super) fn written(app: &mut MailApp, kind: &DocActionKind) {
    let written = texts(app, kind);
    let mut kept = std::mem::take(&mut app.nora.assist.unwritten);
    kept.retain(|k| !written.iter().any(|w| same(&w.text, &k.text) || in_its_place(app, k, w)));
    app.nora.assist.unwritten = kept;
}

/// Whether `written` stands for `kept`: it went where that one was to go, or she asked again for what she had asked the wrong way. A
/// text for somebody else stays.
fn in_its_place(app: &MailApp, kept: &Unwritten, written: &Unwritten) -> bool {
    let same_turn = kept.turn == written.turn;
    let named = |goes: &Goes| if let Goes::New(fields) = goes { fields.get("to").cloned() } else { None };
    let place = match (&kept.goes, &written.goes) {
        (Goes::Reply(a, _), Goes::Reply(b, _)) => a == b,
        (Goes::Reply(a, _), Goes::Open { into: Some(c), .. }) => app.session.composing_by_id(*c).is_some_and(|c| c.source == Some(*a)),
        (Goes::New(a), Goes::New(b)) => {
            named(&kept.goes).is_some() && a.get("to") == b.get("to") && (same_turn || a.get("subject") == b.get("subject"))
        }
        (Goes::Open { into: Some(a), .. }, Goes::Open { into: Some(b), .. }) => a == b && same_turn,
        _ => false,
    };
    let nowhere = matches!(kept.goes, Goes::Open { into: None, .. }) || (matches!(kept.goes, Goes::New(_)) && named(&kept.goes).is_none());
    place || (kept.again && same_turn && nowhere)
}

/// The texts `kind` was to write didn't go in, for the reason Nora is given: kept with it as the person reads it.
pub(super) fn refused(app: &mut MailApp, kind: &DocActionKind, why: &str) {
    let shown = for_the_person(app, why);
    keep_as(app, kind, &shown, reason_of_kept(why).is_none());
}

/// Whether `kind` writes a text of hers.
pub(super) fn has_text(app: &MailApp, kind: &DocActionKind) -> bool {
    !texts(app, kind).is_empty()
}

/// The reason as the person reads it.
fn for_the_person(app: &MailApp, why: &str) -> String {
    match plain(why) {
        Some(_) if aim::writing(app).is_none() => tl!("No message was being written for Nora to write in.").to_string(),
        Some(plain) => plain,
        None => reason_of_kept(why).unwrap_or(why).to_string(),
    }
}

/// Other words for a refusal that names Nora's own commands or their parameters, which is hers to read.
pub(super) fn plain(why: &str) -> Option<String> {
    let hers = COMMANDS.iter().any(|command| why.contains(command)) || why.contains('`');
    hers.then(|| tl!("NeoMail could not do what Nora asked.").to_string())
}

/// The writes the conversation refused before the window saw them (a tab in the background, an answer come too late).
pub(super) fn keep_unplayed(app: &mut MailApp) {
    for unplayed in app.nora.assist.session.take_unplayed() {
        let why = match unplayed.why {
            WhyUnplayed::PageAsleep => tl!("This tab was in the background: Nora could not write in it in time."),
            WhyUnplayed::TooLate => tl!("Nora's text came after her pane had stopped waiting for it."),
        };
        keep(app, &unplayed.kind, why);
    }
}

/// The text the card shows: the latest, once Nora is done (she may still put it in another way); where it can go, and who it is for.
pub(super) fn shown(app: &MailApp) -> Option<(Unwritten, Option<Way>, Option<String>)> {
    if app.nora.assist.session.is_busy() {
        return None;
    }
    let kept = app.nora.assist.unwritten.last()?;
    Some((kept.clone(), way(app, kept), whom(app, &kept.goes)))
}

/// Where the text can go now: where it was meant to, never into a message to somebody else that happens to be open. Nowhere for one
/// longer than a message takes from her.
fn way(app: &MailApp, kept: &Unwritten) -> Option<Way> {
    if app.session.signature_edit.is_some() || kept.text.chars().nth(MAX_REPLY).is_some() {
        return None;
    }
    let open = |id: u64| app.session.composing_by_id(id).map(|c| Way::Open(c.id));
    let way = match &kept.goes {
        Goes::Reply(message, all) => match aim::reply_to(app, *message) {
            Some(c) => Some(Way::Open(c.id)),
            None => app.session.mailbox.message(*message).map(|_| Way::Reply(*message, *all)),
        },
        Goes::New(_) => None,
        Goes::Open { into: Some(into), .. } => open(*into),
        Goes::Open { into: None, about } => {
            app.session.compose.as_ref().filter(|c| c.source.is_none() || c.source == *about).map(|c| Way::Open(c.id))
        }
    };
    Some(way.unwrap_or(Way::New))
}

/// The line of a card that says who a text of hers is for.
pub(super) fn whom_line(ui: &mut Ui, t: &Tokens, whom: Option<&str>) {
    if let Some(whom) = whom {
        ui.add(egui::Label::new(RichText::new(fmt(tl!("For {name}"), &[("name", whom)])).color(t.text_dim)).wrap());
    }
}

/// The card: what happened, the text to read and select, and what the person can do with it.
pub(super) fn card(ui: &mut Ui, t: &Tokens, kept: &Unwritten, way: Option<Way>, whom: Option<&str>, tallest: f32) -> Option<Asked> {
    let mut asked = None;
    frame(t).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(RichText::new(tl!("Nora's text is in no message yet")).font(semibold(12.5)).color(t.text)).wrap());
        whom_line(ui, t, whom);
        ui.add(egui::Label::new(RichText::new(&kept.why).color(t.text)).wrap());
        ui.add_space(4.0);
        egui::Frame::NONE.fill(t.panel).corner_radius(egui::CornerRadius::same(4)).inner_margin(Margin::same(8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical().id_salt("nora_unwritten").max_height(tallest).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(egui::Label::new(RichText::new(&kept.text).color(t.text)).selectable(true).wrap());
            });
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if let Some(way) = way {
                let words = match way {
                    Way::Open(_) => tl!("Put it in the open message"),
                    Way::Reply(..) => tl!("Reply with this text"),
                    Way::New => tl!("New message with this text"),
                };
                if ui.button(words).clicked() {
                    asked = Some(Asked::Put(way));
                }
            }
            if ui.button(tl!("Copy")).clicked() {
                asked = Some(Asked::Copy);
            }
            if ui.button(tl!("Close")).clicked() {
                asked = Some(Asked::Close);
            }
        });
    });
    asked
}

/// Do what the person clicked on the card.
pub(super) fn act(app: &mut MailApp, asked: Asked) {
    match asked {
        Asked::Copy => {
            if let (Some(ctx), Some(kept)) = (&app.ctx, app.nora.assist.unwritten.last()) {
                ctx.copy_text(kept.text.clone());
                app.status(tl!("Nora's text is copied."));
            }
        }
        Asked::Close => {
            app.nora.assist.unwritten.pop();
        }
        Asked::Put(way) => {
            let Some(kept) = app.nora.assist.unwritten.pop() else { return };
            let changes = app.nora.assist.changes.len();
            let put = match way {
                Way::Open(id) => write_in(app, Some(id), Place::Top, &kept.text).inspect(|_| show(app, id)),
                Way::Reply(message, all) => reply_to(app, message, &kept.text, all),
                Way::New => new_message(app, &kept.text, if let Goes::New(fields) = &kept.goes { fields } else { &Value::Null }),
            };
            // The person's own act: the message's Undo takes it back, not the pane's, which counts Nora's.
            app.nora.assist.changes.truncate(changes);
            if let Err(why) = put {
                let why = for_the_person(app, &why);
                app.status(why.clone());
                app.nora.assist.unwritten.push(Unwritten { why, ..kept });
            } else {
                uncover(app);
            }
        }
    }
}

/// Whether the person is typing in the window, somewhere else than in the pane's box.
pub(super) fn typing_elsewhere(app: &MailApp) -> bool {
    !app.nora.assist.typing && app.ctx.as_ref().is_some_and(egui::Context::egui_wants_keyboard_input)
}

/// The message she opened is current, and the person was writing `theirs`: both stay open. Theirs stays the one shown when they
/// were `typing`. What Nora is told of it goes in `answer`.
pub(super) fn opened_beside(app: &mut MailApp, theirs: Option<u64>, typing: bool, answer: &mut Value) {
    let (Some(theirs), Some(hers)) = (theirs, app.session.compose_id()) else { return };
    if hers == theirs || app.session.composing_by_id(theirs).is_none() {
        return;
    }
    if let Some(answer) = answer.as_object_mut() {
        answer.insert("beside".into(), json!("The message the person was writing is still open beside it, as they left it."));
    }
    // One in a window of its own hides neither.
    if [hers, theirs].iter().any(|c| app.windows.of_compose(*c).is_some()) {
        return;
    }
    if typing {
        show(app, theirs);
    }
    app.nora.assist.beside = Some(Beside { hers, theirs });
}

/// She wrote in the message `into`, and `shown`, the one the person went to meanwhile, is still the one shown.
pub(super) fn stand_beside(app: &mut MailApp, into: Option<u64>, shown: Option<u64>) {
    if let (Some(hers), Some(theirs)) = (into, shown.filter(|shown| Some(*shown) != into)) {
        app.nora.assist.beside = Some(Beside { hers, theirs });
    }
}

/// The message being written `compose` is the one shown.
pub(super) fn show(app: &mut MailApp, compose: u64) {
    app.session.show_compose(compose);
    crate::windows::compose_window::settle_pane(app);
}

/// The two messages, while both are open and one of them is shown: whether hers is.
pub(super) fn beside(app: &MailApp) -> Option<(Beside, bool)> {
    let beside = app.nora.assist.beside?;
    let open = |c: u64| app.session.composing_by_id(c).is_some() && app.windows.of_compose(c).is_none();
    let current = app.session.compose_id()?;
    (open(beside.hers) && open(beside.theirs) && [beside.hers, beside.theirs].contains(&current)).then_some((beside, current == beside.hers))
}

/// The card that says both are open, and shows the other one: whether it was clicked.
pub(super) fn beside_card(ui: &mut Ui, t: &Tokens, hers: bool) -> bool {
    let (said, button) = if hers {
        (tl!("Nora wrote in another message. Yours is still open, as you left it."), tl!("Back to my message"))
    } else {
        (tl!("Nora's message is ready. It is open beside yours."), tl!("See Nora's message"))
    };
    let mut clicked = false;
    frame(t).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(RichText::new(said).color(t.text)).wrap());
        ui.add_space(4.0);
        clicked = ui.button(button).clicked();
    });
    clicked
}

/// The frame of the pane's cards.
pub(super) fn frame(t: &Tokens) -> egui::Frame {
    let tone = look::tone(t);
    egui::Frame::NONE.fill(tone.fill).stroke(Stroke::new(1.0, tone.border)).corner_radius(egui::CornerRadius::same(6)).inner_margin(Margin::same(8))
}
