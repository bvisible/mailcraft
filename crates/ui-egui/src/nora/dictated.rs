// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): dictating a message, read again beside it before any of it goes in.
//! Dictating the message being written. The person clicks « Dictate », speaks, and goes quiet or clicks again: what the server wrote
//! down stands on a card over the message's foot, to be read and corrected. Nothing of it is in the message until they choose: put
//! in as it is, or Nora's version of it, which stands beside their own words and never over them.
//!
//! What they said is never lost: a recording the server could not write down is kept to be tried again; their words stay on the card
//! once they are in the message, whatever Nora made of them; a card put aside comes back by a click, and one whose message was closed
//! comes back with it. All of it lives as long as the page: nothing is written anywhere until it is in the message.
//!
//! The microphone is the one of Nora's pane ([`Voice`]): it stops by itself, and is let go as soon as the card that says it listens
//! is no longer drawn, what was said until then written down for that card (a page out of sight drops it, as every microphone of
//! the house does, and the card says so). Nothing is sent, and nobody but the person's own clicks starts any of this.

use std::sync::mpsc::{Receiver, TryRecvError};

use craft_nora::protocol::{base64, transcribe_body};
use craft_nora_ui::{Cut, Recorded, Voice};
use mailcraft_engine::ComposeMode;
use mailcraft_model::{Id, RichText};
use serde_json::{Value, json};

use super::super::answer::{self, Task};
use super::super::flow::page_mailbox;
use super::super::{DEADLINE_MS, DICTATION, IMPROVE, MAX_DICTATION, MAX_OWN_TEXT, NoraAnswer, NoraCall, own_text};
use super::{Change, observe, spoken_language, take_back};
use crate::i18n::fmt;
use crate::{MailApp, now_ms};

#[path = "dictated_view.rs"]
mod view;
pub(crate) use view::{card, pill};

/// How long the line that says why the recording stopped stays, and how long what was just added is lit (milliseconds).
const CUT_SAID_MS: f64 = 4_000.0;
const LIT_MS: f64 = 2_000.0;
/// How many frames in a row the card that listens may be missing from (a window that lays itself out again) before it stops.
const UNSEEN: u8 = 3;
/// The most dictations kept, the oldest already in its message let go first.
const MAX_CARDS: usize = 20;

/// Every dictation of the window, and its microphone.
#[derive(Default)]
pub(crate) struct Dictated {
    voice: Voice,
    /// The card the microphone is open for.
    speaks_for: u64,
    /// That card was drawn since the last look: the person sees that it listens. And how many looks in a row it was not.
    drawn: bool,
    unseen: u8,
    /// The last one of a message is the one it shows.
    cards: Vec<Card>,
    asked: Vec<Asked>,
    last: u64,
    /// The text just put in a message: lit for a moment.
    lit: Option<Lit>,
}

/// One dictation: what the person said, and what became of it.
struct Card {
    key: u64,
    place: Place,
    /// Their words, as the server wrote them down and as they corrected them.
    said: String,
    /// Nora's version, beside them.
    nora: Option<String>,
    /// Whether their own words are shown while there is a version of Nora's.
    mine: bool,
    /// Shown whole; else one line that leads back to it.
    open: bool,
    /// The person put it aside: it holds nothing back.
    aside: bool,
    /// Dictated for a new message they closed before anything was kept of it: it stands beside the next new one, and is none of its
    /// business until they look at it.
    stray: bool,
    /// In the message: what putting it there changed.
    put: Option<Change>,
    /// What it changed before it was taken back, for the message's own Redo.
    undone: Option<Change>,
    line: Option<Line>,
    /// What was recorded and could not be written down, and its type.
    tape: Option<(String, String)>,
    /// The words added last: from which character, and when.
    added: Option<(usize, f64)>,
}

/// The message a card belongs to, and what finds it again once it was closed and is opened anew.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    compose: u64,
    closed: bool,
    draft: Option<Id>,
    mode: ComposeMode,
    source: Option<Id>,
}

/// The one line a card says something in.
#[derive(Clone, Debug, PartialEq)]
struct Line {
    text: String,
    /// What the person can do about it, more quietly.
    hint: &'static str,
    error: bool,
    /// Said for a moment only, from then.
    since: Option<f64>,
}

impl Line {
    fn error(text: impl Into<String>, hint: &'static str) -> Self {
        Line { text: text.into(), hint, error: true, since: None }
    }
}

struct Asked {
    id: u64,
    card: u64,
    what: What,
    since: f64,
    answer: Receiver<NoraAnswer>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum What {
    Write,
    Rework,
}

struct Lit {
    change: Change,
    from: usize,
    to: usize,
    since: f64,
}

/// What the person clicked.
#[derive(Clone, Debug, PartialEq)]
enum Act {
    /// Open the microphone, or stop it.
    Speak,
    Stop,
    Rework,
    StopRework,
    Insert,
    Undo,
    Review,
    Aside,
    Previous,
    Retry,
    Show {
        mine: bool,
    },
    Edit(String),
}

#[cfg(test)]
impl Dictated {
    /// For a test's window: it has a microphone.
    pub(crate) fn speaks_in_tests(&mut self) {
        self.voice.pretend_available();
    }
}

impl Card {
    fn new(key: u64, place: Place) -> Self {
        Card {
            key,
            place,
            said: String::new(),
            nora: None,
            mine: true,
            open: true,
            aside: false,
            stray: false,
            put: None,
            undone: None,
            line: None,
            tape: None,
            added: None,
        }
    }

    /// Nothing in it that could be lost.
    fn is_empty(&self) -> bool {
        self.said.trim().is_empty() && self.tape.is_none()
    }

    /// Shown whole, for the message it stands beside.
    fn unfold(&mut self) {
        (self.open, self.aside, self.stray) = (true, false, false);
    }

    /// The text it shows, which is the one that goes in.
    fn text(&self) -> &str {
        match &self.nora {
            Some(nora) if !self.mine => nora,
            _ => &self.said,
        }
    }
}

impl Place {
    /// Whether the message being written `c` is the one this was, opened again.
    fn is(&self, c: &mailcraft_engine::Compose) -> bool {
        match self.draft {
            Some(draft) => c.draft == Some(draft),
            None => c.draft.is_none() && c.mode == self.mode && c.source == self.source,
        }
    }

    /// A new message nothing was kept of: closed, nothing tells it from the next one.
    fn nameless(&self) -> bool {
        self.draft.is_none() && self.source.is_none()
    }
}

/// Whether the message shown can be dictated: a host that carries a recording to the server, and a browser that records.
pub(crate) fn offered(app: &MailApp) -> bool {
    let carried = app.services.nora.as_ref().is_some_and(|host| host.chat && host.dictation);
    carried && app.session.signature_edit.is_none() && app.nora.dictated.voice.available()
}

/// The card of the message being written.
fn shown(app: &MailApp) -> Option<&Card> {
    let compose = app.session.compose_id()?;
    app.nora.dictated.cards.iter().rev().find(|card| !card.place.closed && card.place.compose == compose)
}

fn card_mut(app: &mut MailApp, key: u64) -> Option<&mut Card> {
    app.nora.dictated.cards.iter_mut().find(|card| card.key == key)
}

fn asking(app: &MailApp, card: u64, what: What) -> bool {
    app.nora.dictated.asked.iter().any(|asked| asked.card == card && asked.what == what)
}

/// Whether the microphone is open for that card, or its recording is being written down.
fn listens(app: &MailApp, card: u64) -> bool {
    app.nora.dictated.speaks_for == card && app.nora.dictated.voice.listening()
}

fn writes(app: &MailApp, card: u64) -> bool {
    let dictated = &app.nora.dictated;
    asking(app, card, What::Write) || (dictated.speaks_for == card && dictated.voice.transcribing())
}

/// A dictation of this message that is not in it yet, and that nobody put aside: shown, or behind another one.
fn waits(app: &MailApp, card: &Card) -> bool {
    !card.aside && !card.stray && card.put.is_none() && (!card.is_empty() || listens(app, card.key) || writes(app, card.key))
}

/// Whether something the person dictated is nowhere but on a card (`unsent.rs`): one they put aside no longer counts once its
/// message is closed.
pub(crate) fn holds_text(app: &MailApp) -> bool {
    let kept = |card: &Card| !card.is_empty() || listens(app, card.key) || writes(app, card.key);
    app.nora.dictated.cards.iter().any(|card| card.put.is_none() && kept(card) && !(card.aside && card.place.closed))
}

/// Why the person's Send waits: what they dictated for the message is not in it. Its card says so, and comes to the front if it was
/// behind another one.
pub(crate) fn holds_back(app: &mut MailApp, id: &str, params: &Value) -> Option<String> {
    if !app.by_hand || !matches!(id, "compose.send" | "compose.sendLater") {
        return None;
    }
    let compose = app.session.compose_named(params)?.id;
    let of_it = |card: &&Card| !card.place.closed && card.place.compose == compose && waits(app, card);
    let key = app.nora.dictated.cards.iter().rev().find(of_it)?.key;
    // (While it is being said or written down the card has other things to say.)
    let busy = listens(app, key) || writes(app, key);
    let cards = &mut app.nora.dictated.cards;
    if let Some(at) = cards.iter().position(|card| card.key == key) {
        let card = cards.remove(at);
        cards.push(card);
    }
    let mut why = tl!("Your dictation is not in the message yet. Insert it, or put it aside, then send.");
    if let Some(card) = cards.last_mut() {
        card.unfold();
        // A recording nobody could write down has nothing to insert.
        if card.said.trim().is_empty() && !busy {
            why = tl!("What you said is not written down yet. Try again or close it, then send.");
        }
        if !busy {
            card.line = Some(Line { text: why.to_string(), hint: "", error: false, since: None });
        }
    }
    if busy || shown(app).is_none_or(|card| card.key != key) {
        app.status(why);
    }
    Some(why.to_string())
}

/// Escape while it listens stops the recording, its words kept, and nothing else.
pub(crate) fn takes_escape(app: &mut MailApp, ctx: &egui::Context) -> bool {
    let listening = shown(app).is_some_and(|card| listens(app, card.key));
    let escape = listening && crate::keys::take_escape_any(ctx, crate::keys::main_layer());
    if escape {
        app.nora.dictated.voice.stop();
    }
    escape
}

/// The text just put in the message shown: from which character to which, while it is lit.
pub(crate) fn lit(app: &MailApp) -> Option<(usize, usize)> {
    let lit = app.nora.dictated.lit.as_ref()?;
    let c = app.session.compose.as_ref().filter(|c| c.id == lit.change.compose)?;
    // (Typed into since, its characters are no longer where they were.)
    (now_ms() - lit.since < LIT_MS && *c.body.text() == lit.change.after).then_some((lit.from, lit.to))
}

/// A command ran: a message that was sent or thrown away takes its dictations with it; the others follow theirs.
pub(crate) fn after_command(app: &mut MailApp, id: &str, params: &Value) {
    if app.nora.dictated.cards.is_empty() {
        return;
    }
    let thrown_away = id == "compose.close" && params.get("discard").and_then(Value::as_bool) == Some(true);
    follow(app, thrown_away || matches!(id, "compose.send" | "compose.sendLater" | "compose.discard"));
}

/// Where each card's message is now. `gone`: one no longer open was sent or thrown away.
fn follow(app: &mut MailApp, gone: bool) {
    let busy = (!app.nora.dictated.voice.settled()).then_some(app.nora.dictated.speaks_for);
    let session = &app.session;
    let dictated = &mut app.nora.dictated;
    let (mut closed, mut nameless) = (false, false);
    dictated.cards.retain_mut(|card| {
        if card.place.closed {
            return true;
        }
        if let Some(c) = session.composing_by_id(card.place.compose) {
            card.place = Place { draft: c.draft, mode: c.mode, source: c.source, ..card.place };
            return true;
        }
        card.place.closed = true;
        // Once in its message, a dictation has nothing left to keep it for when that message is closed. One that merely stood beside
        // a message that goes does not go with it.
        let keep = (!gone || card.stray) && card.put.is_none() && (!card.is_empty() || busy == Some(card.key));
        closed |= keep && !card.aside && !card.stray;
        nameless |= card.place.nameless();
        keep
    });
    // The microphone goes with its message: what was said until then is kept for it, unless the message is gone.
    match dictated.cards.iter().find(|card| busy == Some(card.key)) {
        Some(card) if card.place.closed => dictated.voice.stop(),
        None if busy.is_some() => dictated.voice.cancel(),
        _ => {}
    }
    dictated.asked.retain(|asked| dictated.cards.iter().any(|card| card.key == asked.card));
    // One opened again finds what was dictated for it.
    for c in session.all_composing() {
        if dictated.cards.iter().any(|card| !card.place.closed && card.place.compose == c.id) {
            continue;
        }
        for card in dictated.cards.iter_mut().filter(|card| card.place.closed && card.place.is(c)) {
            if card.place.nameless() {
                (card.stray, card.open) = (true, false);
            }
            card.place = Place { compose: c.id, closed: false, draft: c.draft, mode: c.mode, source: c.source };
        }
    }
    if closed && nameless {
        app.status(tl!("Your dictation is kept: it comes back in your next new message."));
    } else if closed {
        app.status(tl!("Your dictation is kept: it comes back when you open this message again."));
    }
}

/// The message's own Undo took a card's text out of it, or its Redo put it back: the card stands as the message does.
fn settle(app: &mut MailApp) {
    let session = &app.session;
    for card in app.nora.dictated.cards.iter_mut().filter(|card| !card.place.closed) {
        let reads = |doc: &RichText| session.composing_by_id(card.place.compose).is_some_and(|c| c.body.text() == doc);
        if card.put.as_ref().is_some_and(|put| reads(&put.before)) {
            card.undone = card.put.take();
            card.unfold();
        } else if card.put.is_none() && card.undone.as_ref().is_some_and(|undone| reads(&undone.after)) {
            card.put = card.undone.take();
            (card.open, card.line) = (false, None);
        }
    }
}

/// Once a frame: the microphone, and what the server answered.
pub(crate) fn poll(app: &mut MailApp) {
    let drawn = std::mem::take(&mut app.nora.dictated.drawn);
    // (With no card left the microphone may still have something to end: it would stay taken for every message after.)
    if app.nora.dictated.cards.is_empty() && app.nora.dictated.voice.settled() {
        return;
    }
    follow(app, false);
    settle(app);
    watch(app, drawn);
    let time = app.ctx.as_ref().map_or(0.0, |ctx| ctx.input(|i| i.time));
    if let Some(recorded) = app.nora.dictated.voice.poll(time) {
        let card = app.nora.dictated.speaks_for;
        // (The card says it, in its own words.)
        let _ = app.nora.dictated.voice.take_notice();
        over(app, card, recorded);
    }
    let now = now_ms();
    let asked = std::mem::take(&mut app.nora.dictated.asked);
    let mut kept = Vec::with_capacity(asked.len());
    for call in asked {
        let answer = match call.answer.try_recv() {
            Ok(answer) if answer.id == call.id => Ok(answer),
            Err(TryRecvError::Empty) if now - call.since <= DEADLINE_MS => {
                kept.push(call);
                continue;
            }
            Err(TryRecvError::Empty) => Err(tl!("it took too long")),
            Ok(_) | Err(TryRecvError::Disconnected) => Err(tl!("the connection stopped before Nora answered")),
        };
        match call.what {
            What::Write => written_down(app, call.card, answer),
            What::Rework => reworked(app, call.card, answer),
        }
    }
    kept.append(&mut app.nora.dictated.asked);
    app.nora.dictated.asked = kept;
    if app.nora.dictated.lit.as_ref().is_some_and(|lit| now - lit.since >= LIT_MS) {
        app.nora.dictated.lit = None;
    }
    // A card with nothing in it and nothing to say is no card.
    let empty: Vec<u64> = (app.nora.dictated.cards.iter())
        .filter(|card| card.is_empty() && card.line.is_none() && !listens(app, card.key) && !writes(app, card.key))
        .map(|card| card.key)
        .collect();
    app.nora.dictated.cards.retain(|card| !empty.contains(&card.key));
}

/// Something else is shown in the card's place, or Nora's pane opened the microphone it has: the one here stops, and what was said
/// until then is written down.
fn watch(app: &mut MailApp, drawn: bool) {
    let other = app.nora.assist.panel.dictation_under_way();
    let Some(ctx) = app.ctx.clone() else { return };
    let dictated = &mut app.nora.dictated;
    dictated.unseen = if drawn { 0 } else { dictated.unseen.saturating_add(1) };
    if dictated.voice.listening() {
        if dictated.unseen > 0 {
            ctx.request_repaint();
        }
        if other || dictated.unseen >= UNSEEN {
            dictated.voice.stop();
        }
    }
    // (The recorder drops a recording nobody sees: this one is on its way to being stopped, and is kept.)
    if dictated.unseen > 0 && !dictated.voice.settled() {
        dictated.voice.drawn(&ctx);
    }
}

/// The recording is over.
fn over(app: &mut MailApp, key: u64, recorded: Recorded) {
    let refused = |text: &'static str, hint: &'static str| Some(Line::error(text, hint));
    let line = match recorded {
        Recorded::Audio { bytes, mime } => {
            let Some(card) = card_mut(app, key) else { return app.nora.dictated.voice.finished() };
            card.tape = Some((base64(&bytes), mime));
            return write_down(app, key);
        }
        Recorded::Nothing => refused(tl!("I heard nothing."), tl!("Try again, a little closer to the microphone.")),
        Recorded::Denied => refused(tl!("The microphone is refused."), tl!("Allow it for this page, then click the microphone.")),
        Recorded::Missing => refused(tl!("No microphone found on this computer."), ""),
        Recorded::Failed => refused(tl!("The microphone did not work."), tl!("Click the microphone to try again.")),
        // The page went out of sight: the microphone was let go at once, and nothing of the recording is kept.
        Recorded::Away => refused(tl!("The microphone stopped when you left this page: what you were saying was not kept."), ""),
    };
    // (Its message closed since, nobody is there to be told, and with nothing in it the card goes.)
    if let Some(card) = card_mut(app, key).filter(|card| !card.place.closed) {
        card.line = line;
    }
}

fn ask(app: &mut MailApp, card: u64, method: &'static str, args: Value, what: What) -> bool {
    let Some(host) = app.services.nora.as_ref() else { return false };
    let dictated = &mut app.nora.dictated;
    dictated.last = dictated.last.wrapping_add(1);
    let id = dictated.last;
    let answer = (host.call)(NoraCall { id, method, args });
    dictated.asked.push(Asked { id, card, what, since: now_ms(), answer });
    true
}

/// Have the server write down what the card recorded.
fn write_down(app: &mut MailApp, key: u64) {
    let Some(card) = card_mut(app, key) else { return };
    card.line = None;
    let Some((audio, mime)) = card.tape.clone() else { return };
    let fits = audio.len() <= MAX_DICTATION;
    if !fits || !ask(app, key, DICTATION, transcribe_body(&audio, &mime, spoken_language()), What::Write) {
        free(app, key);
        if let Some(card) = card_mut(app, key) {
            card.line = Some(Line::error(tl!("I could not write what you said."), ""));
        }
    }
}

/// The microphone is free again once the recording of the card it was open for is dealt with; why it stopped, if by itself.
fn free(app: &mut MailApp, key: u64) -> Option<Cut> {
    let dictated = &mut app.nora.dictated;
    if dictated.speaks_for != key {
        return None;
    }
    dictated.voice.finished();
    dictated.voice.cut()
}

/// What the server wrote down goes after what is there.
fn written_down(app: &mut MailApp, key: u64, answer: Result<NoraAnswer, &'static str>) {
    let cut = free(app, key);
    let words = answer.map_err(|why| Task::Dictation.failed(why)).and_then(|answer| answer::dictated(&answer));
    let Some(card) = card_mut(app, key) else { return };
    match words {
        Ok(Some(words)) => {
            let from = card.said.trim_end().len();
            card.said.truncate(from);
            if from > 0 {
                card.said.push(' ');
            }
            card.added = Some((card.said.chars().count(), now_ms()));
            card.said.push_str(&words);
            // The words just said are what is shown, Nora's version of the ones before beside them.
            (card.mine, card.tape) = (true, None);
            if cut == Some(Cut::Silence) {
                let text = tl!("Stopped after 3 s of silence. Click the microphone to go on.").to_string();
                card.line = Some(Line { text, hint: "", error: false, since: Some(now_ms()) });
            }
        }
        Ok(None) => (card.line, card.tape) = (Some(Line::error(tl!("I heard nothing."), "")), None),
        Err(why) => card.line = Some(Line::error(why, tl!("Your recording is kept."))),
    }
}

/// Have Nora make a message of what the card shows.
fn rework(app: &mut MailApp, key: u64) {
    if asking(app, key, What::Rework) {
        return;
    }
    let account = app.session.compose.as_ref().map(|c| c.account);
    let Some(card) = card_mut(app, key) else { return };
    let text = card.text().trim().to_string();
    if text.is_empty() {
        return;
    }
    card.line = None;
    if text.chars().nth(MAX_OWN_TEXT).is_some() {
        let why = fmt(tl!("Your text is too long for Nora: {n} characters at most."), &[("n", &MAX_OWN_TEXT.to_string())]);
        card.line = Some(Line::error(why, ""));
        return;
    }
    let mailbox = account.and_then(|account| page_mailbox(app, account)).unwrap_or_default();
    let args = json!({"html_content": own_text::as_html(&text), "account_name": mailbox});
    if !ask(app, key, IMPROVE, args, What::Rework)
        && let Some(card) = card_mut(app, key)
    {
        card.line = Some(Line::error(Task::Rewrite.failed(tl!("the connection stopped before Nora answered")), ""));
    }
}

fn reworked(app: &mut MailApp, key: u64, answer: Result<NoraAnswer, &'static str>) {
    let version = answer.map_err(|why| Task::Rewrite.failed(why)).and_then(|answer| answer::rewritten(&answer, "improved_text"));
    let Some(card) = card_mut(app, key) else { return };
    match version {
        Ok(Some(version)) => (card.nora, card.mine, card.line) = (Some(version), false, None),
        Ok(None) => {
            let text = tl!("Nora found nothing to change.").to_string();
            card.line = Some(Line { text, hint: "", error: false, since: None });
        }
        Err(why) => card.line = Some(Line::error(why, "")),
    }
}

/// Open the microphone for the message being written: after what its card says while that one is open, or for a new one when it is in
/// the message already or was put aside.
fn speak(app: &mut MailApp) {
    let (Some(ctx), Some(c)) = (app.ctx.clone(), app.session.compose.as_ref()) else { return };
    if !offered(app) || !app.nora.dictated.voice.settled() {
        return;
    }
    let place = Place { compose: c.id, closed: false, draft: c.draft, mode: c.mode, source: c.source };
    let going_on = shown(app).filter(|card| card.open && card.put.is_none() && !asking(app, card.key, What::Rework)).map(|card| card.key);
    // Her pane's microphone and this one are never open together.
    super::stop_dictation(app);
    let dictated = &mut app.nora.dictated;
    let key = going_on.unwrap_or_else(|| {
        if dictated.cards.len() >= MAX_CARDS
            && let Some(oldest) = dictated.cards.iter().position(|card| card.put.is_some())
        {
            dictated.cards.remove(oldest);
        }
        dictated.last = dictated.last.wrapping_add(1);
        dictated.cards.push(Card::new(dictated.last, place));
        dictated.last
    });
    (dictated.speaks_for, dictated.drawn, dictated.unseen) = (key, true, 0);
    dictated.voice.start(&ctx);
    if let Some(card) = card_mut(app, key) {
        card.unfold();
        card.line = None;
    }
}

/// Put what the card shows in its message, where the person left their caret, as one step Undo takes back.
fn insert(app: &mut MailApp, key: u64) -> Result<(), String> {
    let Some(card) = card_mut(app, key) else { return Ok(()) };
    let (compose, text) = (card.place.compose, observe::clean(card.text()).trim().to_string());
    if text.is_empty() {
        return Ok(());
    }
    if app.session.signature_edit.is_some() {
        return Err(tl!("A signature is open in File › Signatures: close it first.").to_string());
    }
    let Some(c) = app.session.composing_by_id(compose) else { return Err(not_put()) };
    let before = c.body.text().clone();
    // Never into the signature nor the original under the person's text, and over nothing they selected.
    let Some(room) = own_text::room(&before) else {
        return Err(tl!("The message starts with its signature: leave a line above it first.").to_string());
    };
    let at = c.body.selection().end().min(room);
    let put = set_apart(&before.text(), at, room, &text);
    app.execute("compose.select", json!({"from": at, "to": at, "compose": compose})).map_err(|_| not_put())?;
    app.execute("edit.paste", json!({"text": put, "compose": compose})).map_err(|_| not_put())?;
    let Some(after) = app.session.composing_by_id(compose).map(|c| c.body.text().clone()) else { return Err(not_put()) };
    if after == before {
        return Err(not_put());
    }
    let change = Change { compose, before, after };
    let to = at + change.after.len().saturating_sub(change.before.len());
    app.nora.dictated.lit = Some(Lit { change: change.clone(), from: at, to, since: now_ms() });
    if let Some(card) = card_mut(app, key) {
        (card.put, card.undone, card.open, card.line) = (Some(change), None, false, None);
    }
    // Typing goes on after it. Not on a touch screen, where the keyboard would come up over the text to read.
    if app.ctx.as_ref().is_some_and(|ctx| !ctx.input(egui::InputState::has_touch_screen)) {
        app.want_body_focus();
    }
    Ok(())
}

/// `text` as it goes in at `at` of a message whose own text ends at `room`: a blank line, or a space for a sentence that goes on a
/// line, between it and what is around it.
fn set_apart(whole: &str, at: usize, room: usize, text: &str) -> String {
    let near: Vec<char> = whole.chars().skip(at.saturating_sub(2)).take(at.min(2) + 2).collect();
    let (left, right) = near.split_at(at.min(2).min(near.len()));
    let (left, right) = (|n: usize| left.len().checked_sub(n).and_then(|i| left.get(i)).copied(), |n: usize| right.get(n).copied());
    let line = |c: Option<char>| c.is_none_or(|c| c == '\n');
    // On a line of its own: the lines next to it stay blank. (What comes after the person's text, a signature, the mail they answer,
    // too when they go on at the end of a line.)
    let alone = line(left(1)) && line(right(0));
    let above = if alone && left(1).is_some() && !line(left(2)) { "\n" } else { "" };
    let under = if (alone || at == room) && right(0) == Some('\n') && !line(right(1)) { "\n" } else { "" };
    let apart = if text.contains("\n\n") { "\n\n" } else { " " };
    let apart = |next: Option<char>| if next.is_some_and(|c| !c.is_whitespace()) { apart } else { "" };
    format!("{above}{}{text}{}{under}", apart(left(1)), apart(right(0)))
}

fn not_put() -> String {
    tl!("Your dictation could not be put in the message. It stays here.").to_string()
}

/// Take it out of the message again: it is back on its card.
fn undo(app: &mut MailApp, key: u64) {
    let Some(change) = card_mut(app, key).and_then(|card| card.put.take()) else { return };
    let undone = take_back(app, &change);
    app.nora.dictated.lit = None;
    let Some(card) = card_mut(app, key) else { return };
    if undone {
        card.undone = Some(change);
        card.unfold();
    } else {
        card.put = Some(change);
        app.status(tl!("The message changed since: use its own Undo."));
    }
}

/// Whether the message still is as putting the card's text in it left it.
fn can_undo(app: &MailApp, card: &Card) -> bool {
    card.put.as_ref().is_some_and(|put| app.session.composing_by_id(put.compose).is_some_and(|c| *c.body.text() == put.after))
}

fn act(app: &mut MailApp, act: Act) {
    if act == Act::Speak {
        return speak(app);
    }
    let Some((key, compose)) = shown(app).map(|card| (card.key, card.place.compose)) else { return };
    match act {
        Act::Speak => {}
        Act::Stop => app.nora.dictated.voice.stop(),
        Act::Rework => rework(app, key),
        Act::StopRework => app.nora.dictated.asked.retain(|asked| asked.card != key || asked.what != What::Rework),
        Act::Insert => {
            if let Err(why) = insert(app, key)
                && let Some(card) = card_mut(app, key)
            {
                card.line = Some(Line::error(why, ""));
            }
        }
        Act::Undo => undo(app, key),
        Act::Retry => write_down(app, key),
        // The one before it is the one shown.
        Act::Previous => {
            let cards = &mut app.nora.dictated.cards;
            if let Some(at) = cards.iter().position(|card| card.key == key)
                && let Some(first) = cards.iter().position(|card| card.place.compose == compose && !card.place.closed)
            {
                let mut card = cards.remove(at);
                card.open = false;
                cards.insert(first, card);
            }
            // (Seen again, not taken up again: one put aside still holds nothing back.)
            if let Some(key) = shown(app).map(|card| card.key)
                && let Some(card) = card_mut(app, key)
            {
                card.open = true;
            }
        }
        Act::Review | Act::Aside | Act::Show { .. } | Act::Edit(_) => {
            let Some(card) = card_mut(app, key) else { return };
            match act {
                Act::Review => card.unfold(),
                Act::Aside => (card.open, card.aside, card.line) = (false, card.put.is_none(), None),
                Act::Show { mine } => card.mine = mine,
                Act::Edit(text) => {
                    (card.added, card.undone) = (None, None);
                    match &mut card.nora {
                        Some(nora) if !card.mine => *nora = text,
                        _ => card.said = text,
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
#[path = "dictated_tests.rs"]
mod tests;
