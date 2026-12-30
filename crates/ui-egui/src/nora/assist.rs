// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): Nora's pane, a conversation with her beside the window.

//! Nora's pane: a conversation with Neoffice's assistant at the right of the window, the one the editors
//! of Neoffice show beside a document (the same client core, `craft-nora`, and the same panel,
//! `craft-nora-ui`). The person asks her about the message being read (« résume ce fil », « qu'est-ce
//! qu'on me demande ? », « qui est ce client ? ») or to write (« réponds-lui que… », « traduis ma réponse
//! en allemand »).
//!
//! Nora (the agent, her memory and her tools) lives on the server. The pane keeps her conversation
//! ([`NoraSession`]) and hands its calls to the host that reaches her ([`super::Host`], the page
//! `/neomail` with its own session), one of [`CHAT_METHODS`] each, and only when the host takes them
//! ([`super::Host::chat`]). Her conversation stays open from one message to the next until New
//! conversation: she remembers what was said in it.
//!
//! What she asks of the window is played here, and nothing else:
//! - she reads it ([`super::observe`]): the message being read and its conversation, the message being
//!   written, its selection; all of it written by other people but the person's own text, so data, which
//!   the server reads through its guard against instructions aimed at her before any model does;
//! - she writes into the message being written, and only there: at the caret (`doc_type_text`), at its
//!   top, after the person's text or over it (`draft.write`), into the reply she opens to the message
//!   being read (`draft.reply`) or into a new message she opens (`draft.new`); she selects in it
//!   (`doc_select_text`). Each write is one step that the composer's Undo takes back, and the pane's
//!   Undo takes back only hers, while the message is still as she left it;
//! - nothing else: she sends nothing (Send stays the person's click), deletes, moves, files or flags
//!   nothing, saves nothing, touches no account, setting or file, opens no dialog. Any other command is
//!   refused, by the conversation's policy for the window's own families and by the pane for the rest.
//!
//! A message of a mailbox shared with the person (the hosting page says which, [`super::PageMailbox::shared`]) is
//! written into only after their click on a card of the pane that names the mailbox: what she writes there is kept in
//! that mailbox's drafts (a draft being written goes up to its server by itself), never in silence. Their yes holds
//! for that mailbox until the conversation is new; their no tells her nothing was written.
//!
//! What she wrote that could go into no message is never lost ([`unwritten`]): the pane shows it with why, to copy or to put in
//! a message. A message the person is writing stays open beside the one she opens.
//!
//! The cards of her conversation (an appointment to put in their calendar, a mailbox to write a draft from) wait
//! for the person's answer in the pane, and a card's Open or a link of a reply opens a page of the instance through
//! the hosting page ([`super::Host::open`]). What she is refused is said in the interface's language.
//!
//! While she works, the panel's Ask button is a Stop button; a failure of the connection to her is said
//! in the interface's language.
//!
//! The person may dictate, where the host carries a recording to her server ([`super::Host::dictation`]) and the browser records:
//! what the server writes down goes into the pane's text box for them to read and send. The microphone stays open only while the
//! pane shows her conversation ([`stop_dictation`]).

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use craft_nora::{
    AppKind, CommandPolicy, DocActionKind, DocumentInfo, HttpRequest, HttpResponse, Input, NoraError, NoraSession, Output, PageContext, SessionConfig,
};
use craft_nora_ui::{ActivityWords, CorrectionWords, HeldWords, NoraLabels, NoraPanel, PaneWords, PanelAction, ResumeWords, VoiceWords};
use egui::{Margin, RichText, Stroke, Ui};
use mailcraft_engine::{Compose, ComposeMode};
use mailcraft_model::Id;
use mailcraft_model::RichText as MailText;
use serde_json::{Value, json};

use super::{CHAT_METHODS, DEADLINE_MS, DICTATION, MAX_REPLY, NoraAnswer, NoraCall, look, observe, own_text, sorting, sorting_view};
use crate::i18n::fmt;
use crate::theme::{Tokens, semibold};
use crate::{MailApp, now_ms};

/// The commands of hers the pane plays (`doc_execute`): they write into a message being written, and
/// only there. Everything else is refused.
pub const COMMANDS: [&str; 3] = ["draft.reply", "draft.new", "draft.write"];

/// The window's own command families, refused by the conversation before an action reaches the pane
/// (besides the default policy's `file.` and `app.`): Nora plays the pane's [`COMMANDS`], never the
/// window's commands, which send, delete, move, file, flag or change settings.
const REFUSED_FAMILIES: &[&str] = &[
    "ui.",
    "mail.",
    "compose.",
    "edit.",
    "folder.",
    "account.",
    "calendar.",
    "people.",
    "tasks.",
    "notes.",
    "sync.",
    "signature.",
    "rules.",
    "format.",
    "view.",
    "options.",
    "categories.",
    // The lists of categories of an account (`category.set`, `category.addToOutlook`, which writes to a Microsoft server), the Safe and
    // Blocked Senders (rules of a kind), the keys, and the rest of the window's families: the pane refuses them too, this says it first.
    "category.",
    "junk.",
    "keys.",
    "help.",
    "insert.",
    "journal.",
    "pstNotes.",
    "review.",
    "test.",
    "search.",
    "engine.",
];

/// The longest recipient line and subject taken from Nora for a new message.
const MAX_FIELD: usize = 1_000;
/// The longest text Nora may ask to select (the search costs the message's length times it).
const MAX_SELECT: usize = 2_000;
/// The longest server's sentence shown in the pane.
const MAX_SAID: usize = 300;
/// The most writes of hers the pane's Undo can take back, the oldest forgotten first (the composer keeps 100 steps).
const MAX_CHANGES: usize = 50;
/// How long a write into a message of a shared mailbox waits for the person's click, in milliseconds: less than the ten
/// minutes the server keeps her action's ticket (neoffice_theme.editor_actions, from when it was queued), after which
/// her answer is refused and she might write it again.
const HELD_MS: f64 = 540_000.0;

/// What the pane keeps while the window runs: whether it is open, the conversation, the panel that draws
/// it, the calls in flight, and what Nora changed. Nothing of it is kept between runs.
pub(crate) struct Assist {
    pub(crate) open: bool,
    /// Whether the pane's text box had the keyboard when it was last drawn: the window's shortcuts are then
    /// left alone ([`has_keys`]).
    typing: bool,
    session: NoraSession,
    /// The conversation the panel is drawn with while « Trier avec Nora » is in the pane: always empty, never sent anything.
    blank: NoraSession,
    panel: NoraPanel,
    calls: Vec<Call>,
    /// Nora's writes that the pane's Undo can take back, the newest last.
    changes: Vec<Change>,
    /// Her write into a message of a mailbox shared with the person, waiting for their click on the pane's card.
    held: Option<Held>,
    /// The shared mailboxes the person let her write in, in this conversation (their addresses).
    trusted: Vec<String>,
    /// The message being written where the person let her write, and she did: her own words, said while she waited, still say she
    /// hasn't. Until what they do next in the pane.
    let_in: Option<u64>,
    /// What she wrote that went into no message, the latest last, until it does or the person closes its card.
    unwritten: Vec<unwritten::Unwritten>,
    /// The message she opened beside the one the person is writing.
    beside: Option<unwritten::Beside>,
    /// What the last request is about, and how many were made.
    aim: Option<aim::Aim>,
    turn: u64,
    /// The pane leaves a message being written next to no room (a phone).
    covers: bool,
    /// The pane's width as the person left it (330 at first): a narrow window narrows the pane under another id, and
    /// this width comes back once there is room again.
    width: f32,
    /// The pane shows Nora's questions (`ui.noraQuestions`: her badge, the first entry of her menus) in place of her
    /// conversation, which stays as it was: « ← » brings it back.
    pub(crate) questions: bool,
    /// When the last of her questions went while the pane showed them (milliseconds): it says so a moment, then her
    /// conversation comes back ([`QUESTIONS_DONE_MS`]).
    questions_done_at: Option<f64>,
    /// The pane stands in the place of the message being read, this frame (`mail_view::pane_in_message_place`): worked out where
    /// the pane is laid out, before the mail ([`side`]), and read by the mail's layout ([`in_message_place`]).
    in_place: bool,
    /// The last frame drew her conversation: read at the next one ([`poll`]), a pane that no longer shows it lets go of the microphone.
    conversation_drawn: bool,
}

/// How long her pane says she has no more questions before her conversation comes back, in milliseconds.
pub(crate) const QUESTIONS_DONE_MS: f64 = 3_000.0;
/// The pane's width until the person sets one.
pub(crate) const WIDTH: f32 = 380.0;
/// The room round it, on the mail's own ground: it floats at the window's right, its corners round, as Spark's.
const INSET: Margin = Margin { left: 4, right: 12, top: 12, bottom: 12 };
const CORNER: u8 = 16;

/// A write of Nora's into a message of a mailbox shared with the person, held until they answer the card that names
/// the mailbox: the conversation's action, the mailbox's address, who the text is for, where the write was to go when she
/// asked, and since when it waits.
struct Held {
    id: u64,
    kind: DocActionKind,
    mailbox: String,
    whom: Option<String>,
    target: Option<(Id, Spot)>,
    since: f64,
}

/// What a write of Nora's goes into: the message being written (its id), the message being read that a
/// reply opens from, or the folder in view that a new message opens from.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    Writing(u64),
    Reading(Id),
    Folder(Id),
}

/// A call the host is answering.
struct Call {
    id: u64,
    since: f64,
    answer: Receiver<NoraAnswer>,
}

/// One write of Nora's: the message being written it went into, by its id, and its text, formatting included, before and once
/// written.
#[derive(Clone, Debug, PartialEq)]
struct Change {
    compose: u64,
    before: MailText,
    after: MailText,
}

impl Default for Assist {
    fn default() -> Self {
        let config = SessionConfig { policy: policy(), ..SessionConfig::default() };
        Assist {
            open: false,
            typing: false,
            session: NoraSession::new(config, PageContext::editor(AppKind::Mail, DocumentInfo::named(""))),
            blank: NoraSession::new(SessionConfig::default(), PageContext::editor(AppKind::Mail, DocumentInfo::named(""))),
            panel: panel(),
            calls: Vec::new(),
            changes: Vec::new(),
            held: None,
            trusted: Vec::new(),
            let_in: None,
            unwritten: Vec::new(),
            beside: None,
            aim: None,
            turn: 0,
            covers: false,
            width: WIDTH,
            questions: false,
            questions_done_at: None,
            in_place: false,
            conversation_drawn: false,
        }
    }
}

impl Assist {
    /// Whether Nora is working on the last message.
    pub(crate) fn busy(&self) -> bool {
        self.session.is_busy()
    }
}

/// What « Trier avec Nora » needs of the window while the pane is drawn.
struct Home {
    today: mailcraft_time::Date,
    changing: bool,
    shown: Option<sorting_view::Home>,
    /// The person has more than one mailbox here: each of Nora's questions says which it is about.
    show_box: bool,
}

/// The panel that draws her conversation: its own head (her sphere and her name, New conversation, and the close button the
/// pane has no other of: [`side`]), in the interface's language. No microphone until [`side`] finds a host that carries a dictation.
fn panel() -> NoraPanel {
    let mut panel = NoraPanel::new().with_error_words(error_words).with_refusal_words(refusal_words);
    panel.closable = true;
    panel.dictation = false;
    panel
}

/// What the conversation refuses before an action reaches the pane.
fn policy() -> CommandPolicy {
    REFUSED_FAMILIES.iter().fold(CommandPolicy::default(), |policy, family| policy.deny_prefix(*family))
}

/// Whether the pane can be opened: a host reaches Nora and takes the calls of her conversation.
pub(crate) fn available(app: &MailApp) -> bool {
    app.services.nora.as_ref().is_some_and(|host| host.chat)
}

/// Whether the pane is at the right of the window now (the mail beside it makes room: `mail_view::message_room`).
pub(crate) fn shown(app: &MailApp) -> bool {
    app.nora.assist.open && available(app)
}

/// Whether the pane stands in the place of the message being read now (`mail_view::Beside::Pane`): the window is too narrow for
/// the list at its width, the pane and a readable message side by side, as Spark has it.
pub(crate) fn in_message_place(app: &MailApp) -> bool {
    shown(app) && app.nora.assist.in_place
}

/// Whether the pane holds a text of Nora's that is in no message: leaving the page would lose it.
pub(crate) fn holds_text(app: &MailApp) -> bool {
    !app.nora.assist.unwritten.is_empty() || dictated::holds_text(app)
}

/// Whether what is typed goes into the pane's text box: the window's shortcuts don't run from it (Ctrl+Enter
/// would send the message being written, Escape close it).
pub(crate) fn has_keys(app: &MailApp) -> bool {
    app.nora.assist.open && app.nora.assist.typing
}

/// `ui.noraAssistant {"open"?: bool}`: open or close the pane (without `open`, the other way round).
pub(crate) fn toggle(app: &mut MailApp, p: &Value) -> Result<Value, String> {
    if !available(app) {
        return Err(tl!("Nora's pane needs a hosting page that reaches her conversation (NeoMail in Neoffice).").to_string());
    }
    let open = match p.get("open") {
        None | Some(Value::Null) => !app.nora.assist.open,
        Some(open) => open.as_bool().ok_or_else(|| "`open` is true or false".to_string())?,
    };
    if open && !app.nora.assist.open {
        app.nora.assist.panel.focus_input();
        // Nora's questions, read again unless they were a moment ago.
        sorting::fresh_questions(app);
        // The Échanges pane stands where hers does: the two never stand together.
        app.exchanges.open = false;
    }
    if !open {
        close(app);
    }
    // « Demander à Nora » shows her conversation, also from her questions (`show_questions` puts them back after).
    if open {
        leave_questions(app);
    }
    app.nora.assist.open = open;
    Ok(json!({"open": open}))
}

/// Ask Nora `text` from the bar over the list (`super::ask_bar`): her pane opens, and the question goes as if it was typed there.
/// `false` where there is no pane, or nothing to ask.
pub(crate) fn ask(app: &mut MailApp, text: &str) -> bool {
    let text = text.trim();
    if text.is_empty() || !available(app) {
        return false;
    }
    if !app.nora.assist.open && toggle(app, &json!({"open": true})).is_err() {
        return false;
    }
    // What is asked shows in her conversation, also where her questions stood in its place.
    leave_questions(app);
    let outputs = on_actions(app, vec![PanelAction::Send(text.to_string())]);
    perform(app, outputs);
    true
}

/// `ui.noraQuestions`: her pane opens on her questions, in place of her conversation (which stays, a click away), wherever it was.
pub(crate) fn show_questions(app: &mut MailApp) -> Result<Value, String> {
    // (Her questions are read only where her sorting is offered: elsewhere there would be none to show.)
    if !sorting::offered(app) {
        return Err(tl!("Nora works on the mailboxes of your Neoffice account only.").to_string());
    }
    toggle(app, &json!({"open": true}))?;
    app.nora.assist.questions = true;
    app.nora.assist.questions_done_at = None;
    Ok(json!({"open": true, "questions": app.nora.sorting.questions.list.len()}))
}

/// Her conversation in her pane again, in place of her questions.
fn leave_questions(app: &mut MailApp) {
    app.nora.assist.questions = false;
    app.nora.assist.questions_done_at = None;
}

/// Pretend the last of her questions went `ms` milliseconds earlier (the pane's « no more questions » then goes).
#[cfg(test)]
pub(crate) fn age_questions_done(app: &mut MailApp, ms: f64) {
    if let Some(at) = app.nora.assist.questions_done_at.as_mut() {
        *at -= ms;
    }
}

/// The microphone is let go and the dictation given up: the recording stops, and what was on its way to the server is forgotten, so
/// that no words of it wait in the box. For a pane that closes or no longer shows her conversation (drawn no more, the panel would
/// leave the microphone open, and nothing would ever end the recording).
fn stop_dictation(app: &mut MailApp) {
    let assist = &mut app.nora.assist;
    assist.panel.cancel_dictation();
    assist.session.handle(Input::CancelDictation);
}

/// The language the person dictates in, two letters: the interface's (the server's speech engine detects none; a person reading
/// NeoMail in German is not to be heard in French, craft-nora's default).
fn spoken_language() -> &'static str {
    crate::i18n::current().code().split(['-', '_']).next().unwrap_or("fr")
}

/// The pane closes: what Nora was doing stops with it (she would go on writing into a message the person
/// no longer watches her write into), and the microphone is let go.
fn close(app: &mut MailApp) {
    app.nora.assist.open = false;
    stop_dictation(app);
    // « Trier avec Nora » in the pane goes with it, and her questions in place of her conversation.
    sorting::closed(app);
    app.nora.assist.questions = false;
    app.nora.assist.questions_done_at = None;
    app.nora.assist.typing = false;
    // A write waiting for the person's click goes with what she was doing: she is told nothing was written.
    let mut outputs = drop_held(app, tl!("You stopped Nora: nothing was written.").to_string());
    if app.nora.assist.session.is_busy() {
        outputs.extend(app.nora.assist.session.handle(Input::Cancel));
    }
    perform(app, outputs);
}

/// The pane at the right of the window, while it is open: the conversation, in the panel's own look (the Neoffice design
/// system's: the paper, ink, Karla and Forum, her sphere), under its head with her name, New conversation and the close button;
/// above it, the card of a write into a shared mailbox while it waits. What the person did in it goes to the conversation at once.
pub(crate) fn side(app: &mut MailApp, ui: &mut Ui) {
    if !app.nora.assist.open || !available(app) {
        app.nora.assist.typing = false;
        app.nora.assist.in_place = false;
        return;
    }
    let t = Tokens::get(ui.ctx());
    let mut actions = Vec::new();
    let mut closing = false;
    let mut typing = false;
    let mut answered = None;
    let held = app.nora.assist.held.as_ref().map(|held| (held.mailbox.clone(), held.whom.clone()));
    let opens = app.services.nora.as_ref().is_some_and(|host| host.open.is_some());
    let carries_dictation = app.services.nora.as_ref().is_some_and(|host| host.dictation);
    // « Trier avec Nora »: what its flow and the pane's home need of the window, and what the person asked of it.
    let show_box = app.services.nora.as_ref().is_some_and(|host| host.mailboxes.len() > 1);
    // (Beside a message, what can be asked is about that message: the mailbox's sorting is offered beside the list.)
    let shown = if super::starters::on_a_message(app) { None } else { sorting_view::home_of(app) };
    let home = Home { today: app.session.today(), changing: app.nora.sorting.changing(), shown, show_box };
    let mut sorted = None;
    let mut asks_shown = false;
    // Her questions in place of her conversation (`Assist::questions`), before « Trier avec Nora »'s flow; and the way back. Once
    // none is left, the pane says so a moment, then her conversation comes back.
    // What Nora noted of the last answer stays to be read (twice as long), and one with « Annuler » or an error stays until the
    // person goes back.
    let now = now_ms();
    if app.nora.assist.questions {
        let asked = &app.nora.sorting.questions;
        let noted = asked.noted.as_ref();
        let stays = noted.is_some_and(|n| !n.run.is_empty()) || asked.error.is_some();
        let wait = if noted.is_some_and(|n| !n.words.is_empty()) { 2.0 * QUESTIONS_DONE_MS } else { QUESTIONS_DONE_MS };
        match (asked.list.is_empty() && !stays, app.nora.assist.questions_done_at) {
            (false, _) => app.nora.assist.questions_done_at = None,
            (true, None) => {
                app.nora.assist.questions_done_at = Some(now);
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(wait as u64));
            }
            (true, Some(at)) if now - at >= wait => leave_questions(app),
            (true, Some(at)) => ui.ctx().request_repaint_after(std::time::Duration::from_millis((wait - (now - at)).max(16.0) as u64)),
        }
    }
    let asking = app.nora.assist.questions;
    let mut back = false;
    let mut shut = false;
    // « Nouvelle conversation » of her questions' head (her conversation's own is the panel's).
    let mut fresh = false;
    let in_flow = app.nora.sorting.flow.is_some();
    // Where the window is too narrow for the list at its width, the pane and a readable message, the pane takes the message's
    // place (`mail_view::pane_in_message_place`): never so wide then that the list would be narrower than its narrowest. Beside
    // the message, never so wide that the list at its narrowest and the message would have less than they keep
    // (`mail_view::message_room`): the pane narrows to 240 first, then the folder pane and the list make way. A message being
    // written stays beside the pane (Nora writes in it).
    let room = ui.available_width();
    let in_place = crate::mail_view::reading_at_right(app) && crate::mail_view::pane_in_message_place(room, app.ui.list_width, app.nora.assist.width);
    app.nora.assist.in_place = in_place;
    let keep = crate::mail_view::LIST_MIN + if in_place { 0.0 } else { crate::mail_view::READING_MIN };
    let widest = (room - keep).max(crate::mail_view::PANE_MIN);
    // Narrower than the person left it: under another id and at that width, so that theirs (and egui's memory of it) stays.
    let narrowed = app.nora.assist.width > widest + 0.5;
    let panel = if narrowed {
        egui::Panel::right("nora_assistant_narrowed").exact_size(widest).resizable(false)
    } else {
        egui::Panel::right("nora_assistant").default_size(app.nora.assist.width).size_range(240.0..=widest).resizable(true)
    };
    // No margin: the panel paints its own canvas and head; the side panel's line is the only one between it and the mail.
    let let_in = let_in(app);
    // What she wrote that is in no message, and hers beside the person's: over her conversation, not over her questions or a sorting.
    let in_conversation = !asking && !in_flow;
    let unwritten = if in_conversation { unwritten::shown(app) } else { None };
    let beside = if in_conversation { unwritten::beside(app) } else { None };
    let mut asked = None;
    let mut switched = false;
    let starters = super::starters::of(app);
    let greeting = super::starters::greeting(app);
    let drawn = panel.show_separator_line(false).frame(egui::Frame::NONE.fill(t.surface).inner_margin(INSET)).show(ui, |ui| {
        let whole = ui.max_rect();
        ui.painter().rect_filled(whole, 0.0, t.panel);
        if let Some((mailbox, whom)) = &held {
            egui::Frame::NONE.inner_margin(Margin::same(10)).show(ui, |ui| answered = shared_card(ui, &t, mailbox, whom.as_deref()));
        } else if let Some((kept, way, whom)) = &unwritten {
            // The conversation keeps most of the pane, whatever the length of the text.
            let tallest = (whole.height() * 0.3).clamp(60.0, 260.0);
            egui::Frame::NONE.inner_margin(Margin::same(10)).show(ui, |ui| asked = unwritten::card(ui, &t, kept, *way, whom.as_deref(), tallest));
        } else if let Some((_, hers)) = beside {
            egui::Frame::NONE.inner_margin(Margin::same(10)).show(ui, |ui| switched = unwritten::beside_card(ui, &t, hers));
        } else if let_in {
            egui::Frame::NONE.inner_margin(Margin::same(10)).show(ui, |ui| written_card(ui, &t));
        }
        // The panel paints over all the room it is given: under the card, a room of its own, under an id of its own (the
        // card coming and going moves neither its text box nor where its conversation was scrolled to).
        let room = ui.available_rect_before_wrap();
        ui.scope_builder(egui::UiBuilder::new().id_salt("nora_pane").max_rect(room), |ui| {
            // The panel's text box, as craft-nora-ui names it in the `Ui` it is drawn in.
            let input = ui.make_persistent_id("nora").with("input");
            let (assist, sorting) = (&mut app.nora.assist, &mut app.nora.sorting);
            assist.panel.labels = labels();
            assist.panel.pane_words = pane_words();
            assist.panel.pane_words.greeting.clone_from(&greeting);
            assist.panel.activity_words = activity_words();
            assist.panel.voice_words = voice_words();
            assist.panel.resume_words = resume_words();
            assist.panel.correction_words = correction_words();
            assist.panel.held_words = held_words();
            assist.panel.asks_person = held.is_some();
            assist.panel.closable = true;
            // The microphone over her conversation only: the panel writes the words in the box of the conversation it is given.
            assist.panel.dictation = carries_dictation && !asking && sorting.flow.is_none();
            assist.panel.open_links = opens;
            // Only a card's Open leads to a page of the instance: a link in a reply is its words, as a link Nora repeats may
            // come from a message rather than from her.
            assist.panel.links_on_cards_only = true;
            match sorting.flow.as_mut() {
                // Her questions: drawn where the panel draws an empty conversation, with a conversation of its own that stays empty;
                // hers stays as it was, for « ‹ Back to the conversation ».
                _ if asking => {
                    let done = sorting_view::questions_pane(ui, &mut sorting.questions, home.show_box, !home.changing);
                    sorted = done.asked;
                    back = done.back;
                    shut = done.close;
                    fresh = done.new;
                }
                // « Trier avec Nora »: drawn where the panel draws an empty conversation, under its head and its greeting, with
                // a conversation of its own that stays empty; what the person types goes to hers ([`side`]).
                Some(flow) => {
                    // New conversation leaves the flow, also before her conversation began (the panel draws an empty one).
                    assist.panel.new_leaves_page = true;
                    let state = sorting.boxes.get(&flow.account).and_then(|known| known.state.as_ref());
                    // //// Neoffice — the pane names the mailbox it sorts (neoffice-maintenance#4120).
                    let address = state.map(|s| s.address.clone()).filter(|a| !a.is_empty()).unwrap_or_else(|| flow.account.clone());
                    assist.panel.pane_words.greeting = fmt(tl!("Sort {box} with Nora"), &[("box", &address)]);
                    let cx = sorting_view::FlowCx {
                        today: home.today,
                        now: ui.input(|i| i.time),
                        address,
                        changing: home.changing,
                        show_box: home.show_box,
                    };
                    let questions = &mut sorting.questions;
                    let mut drawn = |ui: &mut Ui, _hint: &str| {
                        if let Some(asked) = sorting_view::flow(ui, flow, state, questions, &cx) {
                            sorted = Some(asked);
                        }
                        None
                    };
                    actions = assist.panel.show_with(ui, &assist.blank, Some(&mut drawn));
                }
                // The recipes, while there is nothing yet to read in the conversation: under the panel's header and in place
                // of its hint (which they carry), a click asks what the person would have typed; « Trier ma boîte » first, and
                // the switch « Nora range mon courrier » after them, where Nora files the mailbox in view.
                None => {
                    assist.conversation_drawn = true;
                    assist.panel.new_leaves_page = false;
                    let shown = home.shown.clone();
                    let questions = &mut sorting.questions;
                    let mut noted = None;
                    let mut empty = |ui: &mut Ui, hint: &str| {
                        let mut first = |ui: &mut Ui| {
                            if let Some(asked) = shown.as_ref().and_then(|home| sorting_view::home_chip(ui, home)) {
                                sorted = Some(asked);
                            }
                        };
                        // « Nora vous demande »: how many questions of hers wait, over what the person can ask; a click shows them, as
                        // her badge does. What she noted of the last one answered is said here once none is left.
                        let mut waiting = |ui: &mut Ui| {
                            if questions.list.is_empty() {
                                noted = sorting_view::questions(ui, questions, None, home.show_box, !home.changing, true);
                            } else if sorting_view::waiting(ui, questions.list.len()) {
                                asks_shown = true;
                            }
                        };
                        let asked = super::starters::show(ui, &t, hint, &mut waiting, &starters, &mut first);
                        if let Some(asked) = shown.as_ref().and_then(|home| sorting_view::home_switch(ui, home)) {
                            sorted = Some(asked);
                        }
                        asked
                    };
                    actions = assist.panel.show_with(ui, &assist.session, Some(&mut empty));
                    if noted.is_some() {
                        sorted = noted;
                    }
                }
            }
            closing = assist.panel.take_close_request() || shut;
            // The keyboard is the pane's while its text box, or a field of its own (an answer to Nora, a plan's folder), has it.
            let pane = ui.max_rect();
            let focused = ui.ctx().memory(|m| m.focused());
            typing = focused.is_some_and(|id| id == input || ui.ctx().read_response(id).is_some_and(|r| pane.contains_rect(r.rect)));
        });
        // (The panel paints to its corners: rounded over it, in the colour round it.)
        round_corners(ui.painter(), whole, f32::from(CORNER), t.surface);
        ui.painter().rect_stroke(whole, egui::CornerRadius::same(CORNER), egui::Stroke::new(1.0, t.border), egui::StrokeKind::Inside);
    });
    app.hit.add("noraPane", 0, drawn.response.rect);
    if !narrowed {
        app.nora.assist.width = drawn.response.rect.width();
    }
    app.nora.assist.covers = room - drawn.response.rect.width() < crate::mail_view::LIST_MIN;
    app.nora.assist.typing = typing;
    if closing {
        close(app);
        return;
    }
    if back {
        app.nora.assist.questions = false;
        app.nora.assist.questions_done_at = None;
    }
    if asks_shown {
        let _ = app.run("ui.noraQuestions", json!({}));
        return;
    }
    if let Some(asked) = sorted {
        sorting::act(app, asked);
    }
    // In « Trier avec Nora », what the person types goes to Nora's conversation, which the pane shows again; nothing else of
    // the panel's acts on the flow's empty one but New conversation, which leaves it for a new conversation. (So in her
    // questions too.)
    let mut actions = if in_flow {
        let typed: Vec<PanelAction> = actions.into_iter().filter(|a| matches!(a, PanelAction::Send(_) | PanelAction::NewConversation)).collect();
        if !typed.is_empty() {
            sorting::act(app, sorting::Intent::Back);
        }
        typed
    } else {
        actions
    };
    // New conversation, from her conversation's head or her questions': her questions, the flow and her conversation are left,
    // and the pane shows a new one, empty (its three questions, « Trier ma boîte », hers under them).
    if fresh {
        actions.push(PanelAction::NewConversation);
    }
    if actions.contains(&PanelAction::NewConversation) {
        leave_questions(app);
        sorting::act(app, sorting::Intent::Back);
    }
    let outputs = on_actions(app, actions);
    perform(app, outputs);
    if let Some(yes) = answered {
        answer_held(app, yes);
    }
    if let Some(asked) = asked {
        unwritten::act(app, asked);
    }
    if let (true, Some((both, hers))) = (switched, beside) {
        unwritten::show(app, if hers { both.theirs } else { both.hers });
        uncover(app);
    }
}

/// The person asked to see a message being written: where the pane leaves it no room, the pane goes (unless Nora is still at work,
/// whom closing it would stop).
fn uncover(app: &mut MailApp) {
    if app.nora.assist.covers && !app.nora.assist.session.is_busy() {
        close(app);
    }
}

/// What of `r` is outside its corners rounded at `radius`, in `color`.
fn round_corners(p: &egui::Painter, r: egui::Rect, radius: f32, color: egui::Color32) {
    const STEPS: u32 = 10;
    let mut mesh = egui::Mesh::default();
    for (corner, sx, sy) in [(r.left_top(), 1.0, 1.0), (r.right_top(), -1.0, 1.0), (r.left_bottom(), 1.0, -1.0), (r.right_bottom(), -1.0, -1.0)] {
        let first = mesh.vertices.len() as u32;
        mesh.colored_vertex(corner, color);
        for k in 0..=STEPS {
            let a = std::f32::consts::FRAC_PI_2 * k as f32 / STEPS as f32;
            mesh.colored_vertex(corner + egui::vec2(sx * radius * (1.0 - a.sin()), sy * radius * (1.0 - a.cos())), color);
        }
        for k in 0..STEPS {
            mesh.add_triangle(first, first + 1 + k, first + 2 + k);
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

/// What the person did in the panel, for the conversation: what it asks next.
fn on_actions(app: &mut MailApp, actions: Vec<PanelAction>) -> Vec<Output> {
    // The conversation's clock first: a message is stamped with it.
    let now = now_ms().max(0.0) as u64;
    let mut outputs = app.nora.assist.session.handle(Input::Tick { now_ms: now });
    if !actions.is_empty() {
        app.nora.assist.let_in = None;
    }
    for action in actions {
        if matches!(action, PanelAction::Send(_)) {
            // A write that still waits for their click was for the request before, and so for another message.
            outputs.extend(drop_held(
                app,
                tl!("The window changed since Nora asked: nothing was written. Ask her again. What Nora wrote stays in her pane, to copy or to put in a message.")
                    .to_string(),
            ));
            aim::asked(app);
            // Where the person is, as of the message: told to Nora with it.
            let context = context_of(app);
            outputs.extend(app.nora.assist.session.handle(Input::SetContext(context)));
        }
        if matches!(action, PanelAction::Dictate { .. }) {
            app.nora.assist.session.set_language(spoken_language());
        }
        if action == PanelAction::NewConversation {
            app.nora.assist.changes.clear();
            app.nora.assist.trusted.clear();
            app.nora.assist.unwritten.clear();
            app.nora.assist.beside = None;
            app.nora.assist.aim = None;
        }
        // A write waiting for the person's click goes with the turn it belongs to: she is told nothing was written.
        if matches!(action, PanelAction::NewConversation | PanelAction::Stop) {
            outputs.extend(drop_held(app, tl!("You stopped Nora: nothing was written.").to_string()));
        }
        outputs.extend(app.nora.assist.session.handle(action.into_input()));
    }
    outputs
}

/// The card that waits for the person's click before Nora writes into a message of a mailbox shared with them, and
/// names it: `Some(true)` for their yes, `Some(false)` for their no, `None` while they haven't answered.
fn shared_card(ui: &mut Ui, t: &Tokens, mailbox: &str, whom: Option<&str>) -> Option<bool> {
    let tone = look::tone(t);
    let mut answer = None;
    egui::Frame::NONE
        .fill(tone.fill)
        .stroke(Stroke::new(1.0, tone.border))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(tl!("A mailbox shared with you")).font(semibold(12.5)).color(t.text)).wrap());
            unwritten::whom_line(ui, t, whom);
            let said = fmt(
                tl!("Nora wants to write in a message of {mailbox}, a mailbox shared with you: what she writes is kept in its drafts until you send it or discard it. Your yes holds for this mailbox until the conversation is new."),
                &[("mailbox", mailbox)],
            );
            ui.add(egui::Label::new(RichText::new(said).color(t.text)).wrap());
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button(fmt(tl!("Write from {mailbox}"), &[("mailbox", mailbox)])).clicked() {
                    answer = Some(true);
                }
                if ui.button(tl!("Cancel")).clicked() {
                    answer = Some(false);
                }
            });
        });
    answer
}

/// Whether the reply being written is the one she wrote in on the person's yes.
fn let_in(app: &MailApp) -> bool {
    let reply = app.session.compose.as_ref().filter(|c| aim::is_reply(c));
    reply.is_some_and(|c| app.nora.assist.let_in == Some(c.id))
}

/// Where that card was, once she wrote in the reply.
fn written_card(ui: &mut Ui, t: &Tokens) {
    unwritten::frame(t).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(RichText::new(tl!("Nora's draft is in the reply: read it before sending.")).color(t.text)).wrap());
    });
}

/// The mailbox shared with the person that what Nora asked would write into a message of, when they haven't let her
/// write in it in this conversation: its address. `None` for what writes nothing, for a message of their own mailboxes,
/// and for what the pane refuses anyway.
fn shared_mailbox_of(app: &MailApp, kind: &DocActionKind) -> Option<String> {
    let (account, _) = target_of(app, kind)?;
    let host = app.services.nora.as_ref()?;
    let email = app.session.mailbox.account(account)?.email.trim().to_string();
    let shared = !email.is_empty() && host.mailboxes.iter().any(|m| m.shared && m.address.trim().eq_ignore_ascii_case(&email));
    let trusted = app.nora.assist.trusted.iter().any(|m| m.eq_ignore_ascii_case(&email));
    (shared && !trusted).then_some(email)
}

/// Where what Nora asked would write ([`aim`]): the account of its mailbox and the message or folder it
/// goes into. `None` for what writes nothing, and for what the pane refuses anyway (a write with no message being written).
fn target_of(app: &MailApp, kind: &DocActionKind) -> Option<(Id, Spot)> {
    let into = |c: &Compose| (c.account, Spot::Writing(c.id));
    match kind {
        DocActionKind::TypeText { .. } => aim::writing(app).map(into),
        DocActionKind::Execute { command, .. } => match command.as_str() {
            "draft.write" => aim::writing(app).map(into),
            // The reply being written, or the one that opens from the mailbox of the message she answers.
            "draft.reply" => match aim::replying(app) {
                Some(c) => Some(into(c)),
                None => {
                    let message = aim::aim(app).reading?;
                    Some((app.session.mailbox.message(message)?.account, Spot::Reading(message)))
                }
            },
            // The new message with nothing in it yet, or one that opens from the mailbox of the folder in view (`mail.new`).
            "draft.new" => match app.session.compose.as_ref().filter(|c| is_blank(c)) {
                Some(c) => Some(into(c)),
                None => {
                    let folder = app.session.view.folder;
                    Some((app.session.mailbox.folder(folder)?.account, Spot::Folder(folder)))
                }
            },
            _ => None,
        },
        _ => None,
    }
}

/// Nora's write into a message of a shared mailbox waits for the person's answer on the pane's card, one at a time.
fn hold(app: &mut MailApp, id: u64, kind: DocActionKind, mailbox: String) -> Vec<Output> {
    if app.nora.assist.held.is_some() {
        let refused = Err(tl!(
            "Nora is already waiting for your answer on the card of her pane. What Nora wrote stays in her pane, to copy or to put in a message."
        )
        .to_string());
        let refused = settle(app, &kind, refused);
        return app.nora.assist.session.handle(Input::DocumentResult { id, result: refused });
    }
    let target = target_of(app, &kind);
    let whom = unwritten::whom_of(app, &kind);
    app.nora.assist.held = Some(Held { id, kind, mailbox, whom, target, since: now_ms() });
    if let Some(ctx) = &app.ctx {
        ctx.request_repaint();
    }
    Vec::new()
}

/// The person's answer on the card: their yes lets Nora write in that mailbox for the rest of the conversation, and
/// her write goes in; their no tells her nothing was written.
pub(crate) fn answer_held(app: &mut MailApp, yes: bool) {
    let Some(held) = app.nora.assist.held.take() else { return };
    let result = if !yes {
        Err(fmt(
            tl!("You didn't let Nora write in {mailbox}: nothing was written. What Nora wrote stays in her pane, to copy or to put in a message."),
            &[("mailbox", &held.mailbox)],
        ))
    } else if target_of(app, &held.kind) != held.target {
        // The card named where she was to write when she asked: another message or mailbox since is not what was let in.
        Err(tl!("The window changed since Nora asked: nothing was written. Ask her again. What Nora wrote stays in her pane, to copy or to put in a message.")
            .to_string())
    } else {
        app.nora.assist.trusted.push(held.mailbox.clone());
        let written = play(app, &held.kind);
        app.nora.assist.let_in = if written.is_ok() { aim::writing(app).map(|c| c.id) } else { None };
        written
    };
    let result = settle(app, &held.kind, result);
    let outputs = app.nora.assist.session.handle(Input::DocumentResult { id: held.id, result });
    perform(app, outputs);
}

/// A write waiting for the person's click that will not happen (they stopped her, started anew, closed the pane, or
/// let it wait too long): Nora is told `why`, and nothing is written. What the conversation asks next.
fn drop_held(app: &mut MailApp, why: String) -> Vec<Output> {
    let Some(held) = app.nora.assist.held.take() else { return Vec::new() };
    // They let it wait: what she was to write is kept. Stopping her, they did without it.
    if reason_of_kept(&why).is_some() {
        unwritten::refused(app, &held.kind, &why);
    }
    app.nora.assist.session.handle(Input::DocumentResult { id: held.id, result: Err(why) })
}

/// The panel's words, in the interface's language. Its button says Ask, not Send: in a mail program, Send
/// is the message's.
fn labels() -> NoraLabels {
    NoraLabels {
        // Her name, beside her sphere at the head of the panel: a name, the same in every language.
        title: "Nora".into(),
        new_conversation: tl!("New conversation").into(),
        undo: tl!("Undo").into(),
        undo_hint: tl!("Take back the last thing Nora wrote in your message").into(),
        placeholder: tl!("Ask Nora…").into(),
        send: tl!("Ask").into(),
        stop: tl!("Stop").into(),
        working: tl!("Nora is working…").into(),
        stopped: tl!("Stopped.").into(),
        empty: tl!("Ask Nora about the message you are reading, or to write your reply. Nothing she writes is sent: you read it and send it.").into(),
        confirm_heading: tl!("Nora wants to:").into(),
        allow: tl!("Allow").into(),
        refuse: tl!("Refuse").into(),
        open: tl!("Open").into(),
        describe,
    }
}

/// The panel's close button, its greeting on an empty conversation and the button under what Nora changed, in the interface's
/// language. No ready requests of the panel's: hers stand in their place ([`super::starters`]).
fn pane_words() -> PaneWords {
    PaneWords {
        close: tl!("Close").into(),
        undo_change: tl!("Undo this change").into(),
        greeting: tl!("How can I help?").into(),
        suggestions: Vec::new(),
    }
}

/// What the line under the conversation says of what Nora is doing, in the words of mail (the panel's own speak of a document),
/// in the interface's language.
fn activity_words() -> ActivityWords {
    ActivityWords {
        thinking: tl!("Nora is thinking…").into(),
        reading: tl!("Nora is reading your mail…").into(),
        writing: tl!("Nora is preparing the reply…").into(),
        handing: tl!("Nora is finishing up…").into(),
        // The symbol of the second, the same in every language.
        seconds: "s".into(),
    }
}

/// The microphone's words, in the interface's language.
fn voice_words() -> VoiceWords {
    VoiceWords {
        dictate: tl!("Dictate").into(),
        stop: tl!("Stop and keep what you said").into(),
        cancel: tl!("Cancel").into(),
        transcribing: tl!("Writing down what you said…").into(),
        nothing_heard: tl!("I did not hear anything. Try again, a little closer to the microphone.").into(),
        denied: tl!("The microphone is blocked. Allow it for this page, then try again.").into(),
        no_microphone: tl!("No microphone found on this computer.").into(),
        failed: tl!("The dictation did not work. Try again, or type your request.").into(),
        cut: tl!("Stopped after 3 s of silence. Click the microphone to go on.").into(),
    }
}

/// What the panel says of a message the person sends while Nora is not done with the one before, in the interface's language.
fn held_words() -> HeldWords {
    HeldWords {
        working: tl!("Nora is still working. Your message stays here: send it when she is done.").into(),
        asks: tl!("Nora is waiting for your answer on the card. Your message stays here: send it afterwards.").into(),
    }
}

/// What the panel says under a request lost to a tab in the background, and its button, in the interface's language.
fn resume_words() -> ResumeWords {
    ResumeWords { said: tl!("This tab was in the background: Nora could not act in your message.").into(), resume: tl!("Resume").into() }
}

/// What the panel says under a reply of Nora's that said done what could not run in the message in time (a tab in the
/// background), in the interface's language.
fn correction_words() -> CorrectionWords {
    CorrectionWords {
        nothing_done: tl!("Nothing was done in your message: Nora could not act in it in time. Ask again if you still need it.").into(),
        partly_done: tl!("Not all of this was done: part of it could not run in your message in time.").into(),
    }
}

/// What an action that waits for the person's yes would do (none does in the pane today: she sends and
/// saves nothing), in the interface's language.
fn describe(kind: &DocActionKind) -> String {
    match kind {
        DocActionKind::Save => tl!("Save the message").to_string(),
        _ => tl!("Change the message you are writing").to_string(),
    }
}

/// A failure of the connection to Nora, in the interface's language.
fn error_words(error: &NoraError) -> String {
    if error.is_auth() {
        return tl!("Your Neoffice session has ended: reload the page, then ask Nora again.").to_string();
    }
    match error {
        NoraError::Timeout => tl!("Nora did not answer in time: ask her again.").to_string(),
        NoraError::Unreachable(why) => super::answer::not_reached(&said(why)),
        other => fmt(tl!("Nora couldn't answer: {reason}"), &[("reason", &said(&other.to_string()))]),
    }
}

/// An action of Nora's the window refused, as the person reads it: nothing when her text is on the card (unwritten.rs), which says why.
fn refusal_words(why: &str) -> Option<String> {
    let on_the_card = reason_of_kept(why).is_some() || why == no_draft();
    (!on_the_card).then(|| unwritten::plain(why).unwrap_or_else(|| why.to_string()))
}

/// A server's sentence as the pane shows it: on one line, [`MAX_SAID`] characters at most.
fn said(text: &str) -> String {
    let flat: String = text.chars().take(MAX_SAID + 1).map(|c| if c.is_control() { ' ' } else { c }).collect();
    let flat = flat.trim();
    if flat.chars().count() > MAX_SAID { format!("{}…", flat.chars().take(MAX_SAID).collect::<String>()) } else { flat.to_string() }
}

/// Where the person is, as Nora is told with each message: in NeoMail, and nothing of the mail. A received
/// message's subject is its sender's words, and what is selected may be pasted from a mail: they reach her only
/// when she reads the window ([`observe`]), through the server's guard, never in the page context, which the
/// server hands on as it is.
fn context_of(_app: &MailApp) -> PageContext {
    PageContext::editor(AppKind::Mail, DocumentInfo::named(observe::DOCUMENT_NAME))
}

/// Once a frame, open or not: the answers that came are handed to the conversation, its clock moves on,
/// and what it asks is done.
pub(crate) fn poll(app: &mut MailApp) {
    let now = now_ms();
    // Her conversation was not drawn by the last frame (the pane is closed, or File, a module of the page or her questions stand in
    // its place): nothing would stop a recording or read its words.
    if !std::mem::take(&mut app.nora.assist.conversation_drawn) {
        stop_dictation(app);
    }
    // The clock first, then the answers: after a gap without frames (a tab in the background) the conversation knows it
    // before it reads an answer that waited in the page, whose action it then refuses rather than plays late.
    let mut outputs = app.nora.assist.session.handle(Input::Tick { now_ms: now.max(0.0) as u64 });
    outputs.extend(deliver(app, now));
    if app.nora.assist.held.as_ref().is_some_and(|held| now - held.since > HELD_MS) {
        outputs.extend(drop_held(
            app,
            tl!("Nora's request waited too long for your answer: nothing was written. What Nora wrote stays in her pane, to copy or to put in a message.")
                .to_string(),
        ));
    }
    unwritten::keep_unplayed(app);
    perform(app, outputs);
    // The host wakes the window when an answer comes; the conversation's own clock says when to read again.
    let wake = app.nora.assist.session.next_wake_ms().map(|at| at.saturating_sub(now.max(0.0) as u64));
    if let (Some(ms), Some(ctx)) = (wake, &app.ctx) {
        ctx.request_repaint_after(Duration::from_millis(ms.max(50)));
    }
}

/// The answers the host gave since the last look, as the conversation reads them; a call the host let go,
/// or that took too long, is an answer with no status and why.
fn deliver(app: &mut MailApp, now: f64) -> Vec<Output> {
    let calls = std::mem::take(&mut app.nora.assist.calls);
    let mut kept = Vec::with_capacity(calls.len());
    let mut outputs = Vec::new();
    for call in calls {
        let response = match call.answer.try_recv() {
            Ok(answer) if answer.id == call.id => {
                // No status: the host's reason, as craft-nora reads one.
                let body = if answer.status == 0 { json!({"exception": answer.body}).to_string() } else { answer.body };
                HttpResponse { id: call.id, status: answer.status, body }
            }
            Ok(_) | Err(TryRecvError::Disconnected) => no_answer(call.id, tl!("the connection stopped before Nora answered")),
            Err(TryRecvError::Empty) if now - call.since > DEADLINE_MS => no_answer(call.id, tl!("it took too long")),
            Err(TryRecvError::Empty) => {
                kept.push(call);
                continue;
            }
        };
        outputs.extend(app.nora.assist.session.handle(Input::Http(response)));
    }
    kept.append(&mut app.nora.assist.calls);
    app.nora.assist.calls = kept;
    outputs
}

fn no_answer(id: u64, why: &str) -> HttpResponse {
    HttpResponse { id, status: 0, body: json!({"exception": why}).to_string() }
}

/// Does what the conversation asks: a call goes to the host, an action is played in the window, a change
/// repaints. Results and refusals come back as inputs and may ask for more, so this goes round a few times
/// at most.
fn perform(app: &mut MailApp, outputs: Vec<Output>) {
    let mut queue = outputs;
    for _ in 0..8 {
        if queue.is_empty() {
            return;
        }
        let mut next = Vec::new();
        for output in std::mem::take(&mut queue) {
            match output {
                Output::Http(request) => next.extend(send(app, request)),
                // A write into a message of a mailbox shared with the person waits for their click on the pane's card.
                Output::Document(call) => match shared_mailbox_of(app, &call.kind) {
                    Some(mailbox) => next.extend(hold(app, call.id, call.kind, mailbox)),
                    None => {
                        let result = play(app, &call.kind);
                        let result = settle(app, &call.kind, result);
                        next.extend(app.nora.assist.session.handle(Input::DocumentResult { id: call.id, result }));
                    }
                },
                Output::Changed => {
                    if let Some(ctx) = &app.ctx {
                        ctx.request_repaint();
                    }
                }
                // A page of the instance (a card's Open, a link of a reply), on the person's click, by the hosting page.
                Output::Open(path) => {
                    if let Some(open) = app.services.nora.as_ref().and_then(|host| host.open.as_ref()) {
                        open(&path);
                    }
                }
            }
        }
        // A save always waits for the person's yes (craft-nora): it is answered at once, and refused there
        // (`play`), rather than shown as a question whose yes would change nothing.
        for waiting in app.nora.assist.session.confirmations() {
            next.extend(app.nora.assist.session.handle(Input::Confirm { id: waiting.id, accepted: true }));
        }
        queue = next;
    }
}

/// One call of the conversation, to the host: only one of [`CHAT_METHODS`], only to a host that takes them, or a dictation
/// ([`DICTATION`]), only to a host that carries one. One that can't go is answered at once, with why.
fn send(app: &mut MailApp, request: HttpRequest) -> Vec<Output> {
    let asked = request.path.strip_prefix("/api/method/");
    let dictation = asked == Some(DICTATION);
    let method = asked.and_then(|asked| CHAT_METHODS.iter().copied().find(|m| *m == asked)).or(dictation.then_some(DICTATION));
    let host = app.services.nora.as_ref().filter(|host| host.chat && (host.dictation || !dictation));
    match (method, host) {
        (Some(method), Some(host)) => {
            let answer = (host.call)(NoraCall { id: request.id, method, args: request.body });
            app.nora.assist.calls.push(Call { id: request.id, since: now_ms(), answer });
            Vec::new()
        }
        (None, _) => {
            let refused = no_answer(request.id, "that is not one of the calls of Nora's conversation");
            app.nora.assist.session.handle(Input::Http(refused))
        }
        (Some(_), None) => {
            let refused = no_answer(request.id, tl!("nothing hosting this window reaches Nora's conversation"));
            app.nora.assist.session.handle(Input::Http(refused))
        }
    }
}

/// Plays one action of Nora's in the window. One that wrote answers what it wrote and where; one that
/// changed nothing says so (`"changed": false`), and leaves nothing to undo.
fn play(app: &mut MailApp, kind: &DocActionKind) -> Result<Value, String> {
    // While a signature is open in File › Signatures, the composer's commands work in it.
    if app.session.signature_edit.is_some() && *kind != DocActionKind::Observe {
        if unwritten::has_text(app, kind) {
            return Err(signature_open());
        }
        return Err(tl!("A signature is open in File › Signatures: what Nora does would go into it. Close it first.").to_string());
    }
    match kind {
        DocActionKind::Observe => {
            aim::read(app);
            Ok(observe::observation(app))
        }
        DocActionKind::TypeText { text, .. } => write(app, Place::Caret, text),
        DocActionKind::SelectText { text, occurrence } => select(app, text, *occurrence),
        DocActionKind::Execute { command, params } => execute(app, command, params),
        DocActionKind::Batch { .. } => {
            Err(tl!("NeoMail takes one of Nora's commands at a time: draft.reply, draft.new or draft.write, each in a call of its own.").to_string())
        }
        DocActionKind::RenderPage { .. } => Err(tl!("A message has no pages to look at: Nora reads it with doc_observe.").to_string()),
        DocActionKind::Save => Err(tl!("Saving or sending the message is yours: it is ready in your window.").to_string()),
        DocActionKind::Print | DocActionKind::ExportPdf | DocActionKind::ExportFile => {
            Err(tl!("NeoMail doesn't print or export a message for Nora: you print it from the message's own window.").to_string())
        }
        DocActionKind::Undo => undo(app),
    }
}

/// One of Nora's [`COMMANDS`], with its parameters.
fn execute(app: &mut MailApp, command: &str, params: &Value) -> Result<Value, String> {
    let text = || {
        params.get("text").and_then(Value::as_str).ok_or_else(|| fmt(tl!("`{command}` takes the text to write as `text`."), &[("command", command)]))
    };
    match command {
        "draft.reply" => {
            let all = match params.get("all") {
                None | Some(Value::Null) => false,
                Some(all) => all.as_bool().ok_or_else(|| tl!("`all` is true or false.").to_string())?,
            };
            reply(app, text()?, all)
        }
        "draft.new" => new_message(app, &written(text()?)?, params),
        "draft.write" => {
            let place = match params.get("at").and_then(Value::as_str).unwrap_or("top") {
                "top" | "start" => Place::Top,
                "end" => Place::End,
                "replace" => Place::Replace,
                other => return Err(fmt(tl!("`at` is \"top\", \"end\" or \"replace\", not \"{value}\"."), &[("value", other)])),
            };
            write(app, place, text()?)
        }
        other => Err(fmt(
            tl!(
                "`{command}` is not one of Nora's commands in NeoMail: she reads the window and writes into the message being written ({commands}); sending, deleting, moving, filing and flagging are yours."
            ),
            &[("command", other), ("commands", &COMMANDS.join(", "))],
        )),
    }
}

/// Where Nora writes in the message being written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// At the caret, over the selection.
    Caret,
    /// Above everything: the person's text, the signature and the original.
    Top,
    /// After the person's own text, above the signature and the original.
    End,
    /// Over the person's own text (above the signature and the original).
    Replace,
}

impl Place {
    fn name(self) -> &'static str {
        match self {
            Place::Caret => "caret",
            Place::Top => "top",
            Place::End => "end",
            Place::Replace => "replace",
        }
    }
}

/// How the refusal of a write the person has to settle ends: her text is in the pane (unwritten.rs), so Nora doesn't repeat it. Each of
/// those refusals is one sentence of this file with its reason, whole: the server hands her those without its guard, which reads every
/// other error (`editor_sentences.py` in the theme). A refusal she settles herself ([`no_draft`]) doesn't say it: she writes again.
fn kept_in_the_pane() -> &'static str {
    tl!("What Nora wrote stays in her pane, to copy or to put in a message.")
}

/// A refusal's reason, without [`kept_in_the_pane`]; nothing when it doesn't end so.
fn reason_of_kept(why: &str) -> Option<&str> {
    why.strip_suffix(kept_in_the_pane()).map(str::trim_end)
}

/// What came of an action of hers, for the conversation.
fn settle(app: &mut MailApp, kind: &DocActionKind, result: Result<Value, String>) -> Result<Value, String> {
    match &result {
        Ok(_) => unwritten::written(app, kind),
        Err(why) => unwritten::refused(app, kind, why),
    }
    result
}

/// A write while a signature is open in File › Signatures, where the composer's commands work.
fn signature_open() -> String {
    tl!("A signature is open in File › Signatures: what Nora writes would go into it. Close it first. What Nora wrote stays in her pane, to copy or to put in a message.").to_string()
}

/// What Nora is told, and the person sees, when she writes with no message being written.
fn no_draft() -> String {
    tl!("No message is being written: Nora opens the reply with draft.reply (it writes the text too), or a new message with draft.new.").to_string()
}

/// `text` as it goes into a message: line breaks and tabs, and no other control characters.
fn tidy(text: &str) -> Result<String, String> {
    let text = observe::clean(text);
    let text = text.trim_matches('\n');
    if text.trim().is_empty() {
        return Err(tl!("Say what to write: `text` is empty.").to_string());
    }
    Ok(text.to_string())
}

/// The same for what Nora writes by herself, which is not too much either. (What the person puts in a message by their own click has
/// no such bound: they read it on its card, and could as well have copied it.)
fn written(text: &str) -> Result<String, String> {
    let text = tidy(text)?;
    if text.chars().nth(MAX_REPLY).is_some() {
        return Err(fmt(tl!("That is too long to write in one go: {count} characters at most."), &[("count", &MAX_REPLY.to_string())]));
    }
    Ok(text)
}

/// Nora's text into the message being written that the request is about, at `place`. One the person has left for another stays behind
/// it, and the pane says so.
fn write(app: &mut MailApp, place: Place, text: &str) -> Result<Value, String> {
    let text = written(text)?;
    let into = aim::writing(app).map(|c| c.id);
    write_beside(app, into, place, &text)
}

fn write_beside(app: &mut MailApp, into: Option<u64>, place: Place, text: &str) -> Result<Value, String> {
    let shown = app.session.compose_id();
    let answer = write_in(app, into, place, text)?;
    unwritten::stand_beside(app, into, shown);
    Ok(answer)
}

/// `text` into the message being written `into`, at `place`, as one step Undo takes back.
fn write_in(app: &mut MailApp, into: Option<u64>, place: Place, text: &str) -> Result<Value, String> {
    let text = tidy(text)?;
    if app.session.signature_edit.is_some() {
        return Err(signature_open());
    }
    let Some(c) = into.and_then(|id| app.session.composing_by_id(id)) else { return Err(no_draft()) };
    let compose = c.id;
    let before = c.body.text().clone();
    let kept = c.body.selection();
    let own = own_text::own_text(c.body.text());
    let first = c.body.text().paragraphs().first().map(|p| (p.signature, p.is_empty()));
    let has_own = !own.text.trim().is_empty();
    // Where it goes, and what it is put over: (from, to, the text with the blank line that keeps it apart).
    let (from, to, put) = match place {
        Place::Caret => {
            let s = c.body.selection();
            (s.start(), s.end(), text)
        }
        Place::End if has_own => (own.chars, own.chars, format!("\n\n{text}")),
        // Over a text longer than she reads of it, her version would drop what she didn't read.
        Place::Replace if own.text.chars().nth(observe::MAX_DRAFT).is_some() => {
            return Err(fmt(
                tl!("Your text is longer than Nora reads of it ({count} characters): she can't write over it whole, only above or after it."),
                &[("count", &observe::MAX_DRAFT.to_string())],
            ));
        }
        Place::Replace if has_own => (0, own.chars, text),
        // At the top (or at the end, or over, a text that isn't there): above all of it.
        _ => match first {
            // Pasted into a paragraph of the signature, its first line would be the signature's.
            Some((true, _)) => {
                return Err(tl!("The message starts with its signature: leave a line above it for Nora's text. What Nora wrote stays in her pane, to copy or to put in a message.").to_string());
            }
            Some((false, false)) => (0, 0, format!("{text}\n\n")),
            _ => (0, 0, text),
        },
    };
    app.execute("compose.select", json!({"from": from, "to": to, "compose": compose}))?;
    app.execute("edit.paste", json!({"text": put, "compose": compose}))?;
    let Some(after) = app.session.composing_by_id(compose).map(|c| c.body.text().clone()) else { return Err(no_draft()) };
    if after == before {
        return Ok(json!({"written": 0, "where": place.name(), "changed": false}));
    }
    // The person's caret stays in their text where she wrote elsewhere: past what went in when it was past
    // what it replaced, at its end when it was in it. At the caret, it is after her text, as after typing.
    if place != Place::Caret {
        let (was, now) = (before.len(), after.len());
        let moved = |at: usize| match at {
            at if at >= to => (at + now).saturating_sub(was),
            at if at >= from => (to + now).saturating_sub(was),
            at => at,
        };
        let _ = app.execute("compose.select", json!({"from": moved(kept.anchor), "to": moved(kept.head), "compose": compose}));
    }
    let changes = &mut app.nora.assist.changes;
    changes.push(Change { compose, before, after });
    if changes.len() > MAX_CHANGES {
        changes.remove(0);
    }
    let c = app.session.composing_by_id(compose);
    Ok(json!({
        "written": put.chars().count(),
        "where": place.name(),
        "message": {"mode": c.map(|c| mode_name(c.mode)), "subject": c.map(|c| c.subject.clone()), "to": c.map(|c| c.to.clone())},
        "note": "It is in the message being written, nothing is sent: the person reads it and sends it.",
    }))
}

fn mode_name(mode: ComposeMode) -> &'static str {
    match mode {
        ComposeMode::New => "new",
        ComposeMode::Reply => "reply",
        ComposeMode::ReplyAll => "replyAll",
        ComposeMode::Forward => "forward",
        ComposeMode::Draft => "draft",
    }
}

/// `draft.reply`: Nora's reply at the top of the reply to the message the request is about ([`aim`]), opened when it isn't yet
/// (Reply, or Reply All with `all`). A reply already being written takes it at its top; another message being written stays
/// open beside the reply.
fn reply(app: &mut MailApp, text: &str, all: bool) -> Result<Value, String> {
    let text = written(text)?;
    if let Some(into) = aim::replying(app).map(|c| c.id) {
        return write_beside(app, Some(into), Place::Top, &text);
    }
    let Some(message) = aim::aim(app).reading else {
        return Err(tl!("No message is open: open the message to answer first. What Nora wrote stays in her pane, to copy or to put in a message.")
            .to_string());
    };
    reply_to(app, message, &text, all)
}

// (The desk's guard knows our refusals by their shape in this file: one is written whole in its `Err`, in `drop_held`, or alone in a
// function like this one.)
/// Why a reply that did not open has no text of hers.
fn not_opened() -> String {
    tl!("The reply could not be opened. What Nora wrote stays in her pane, to copy or to put in a message.").to_string()
}

/// The reply to `message`, opened with `text` at its top.
fn reply_to(app: &mut MailApp, message: Id, text: &str, all: bool) -> Result<Value, String> {
    // (Deleted since.)
    if app.session.mailbox.message(message).is_none() {
        return Err(not_opened());
    }
    let (theirs, typing) = (app.session.compose_id(), unwritten::typing_elsewhere(app));
    let opened = app.run(if all { "mail.replyAll" } else { "mail.reply" }, json!({"id": message}))?;
    if app.session.compose.as_ref().is_some_and(|c| aim::is_reply(c) && c.source == Some(message)) {
        aim::opened(app);
        let into = app.session.compose_id();
        let mut answer = write_in(app, into, Place::Top, text)?;
        if let Some(o) = answer.as_object_mut() {
            o.insert("opened".into(), json!(if all { "replyAll" } else { "reply" }));
        }
        unwritten::opened_beside(app, theirs, typing, &mut answer);
        return Ok(answer);
    }
    match opened.get("pending").and_then(Value::as_str) {
        Some(_) => Err(tl!(
            "The message is still being downloaded: ask again in a moment. What Nora wrote stays in her pane, to copy or to put in a message."
        )
        .to_string()),
        None => Err(not_opened()),
    }
}

/// Whether a new message being written has nothing of the person's in it yet: no recipient, subject, text nor attachment.
fn is_blank(c: &Compose) -> bool {
    let fields = [&c.to, &c.cc, &c.bcc, &c.subject];
    c.mode == ComposeMode::New
        && c.attachments.is_empty()
        && fields.iter().all(|field| field.trim().is_empty())
        && own_text::own_text(c.body.text()).text.trim().is_empty()
}

/// `draft.new`: a new message, with the recipients and subject Nora gives (`to`, `cc`, `subject`), and her
/// text in it. Nothing is sent. The person's new message with nothing in it yet takes it; one they are writing in stays open
/// beside hers (the engine saves it to Drafts first).
fn new_message(app: &mut MailApp, text: &str, params: &Value) -> Result<Value, String> {
    let text = tidy(text)?;
    let mut fields = serde_json::Map::new();
    for key in ["to", "cc", "subject"] {
        match params.get(key) {
            None | Some(Value::Null) => {}
            Some(Value::String(value)) => {
                let one_line: String = value.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
                let one_line = one_line.trim();
                if one_line.chars().nth(MAX_FIELD).is_some() {
                    return Err(fmt(tl!("`{field}` is too long."), &[("field", key)]));
                }
                if !one_line.is_empty() {
                    fields.insert(key.to_string(), json!(one_line));
                }
            }
            Some(_) => return Err(fmt(tl!("`{field}` is text."), &[("field", key)])),
        }
    }
    let (theirs, typing) = (app.session.compose_id(), unwritten::typing_elsewhere(app));
    if app.session.compose.as_ref().is_some_and(is_blank) {
        if !fields.is_empty() {
            app.execute("compose.set", Value::Object(fields))?;
        }
    } else {
        app.run("mail.new", Value::Object(fields))?;
    }
    if app.session.compose.as_ref().is_none_or(|c| c.mode != ComposeMode::New) {
        return Err(tl!("The new message could not be opened. What Nora wrote stays in her pane, to copy or to put in a message.").to_string());
    }
    aim::opened(app);
    let into = app.session.compose_id();
    let mut answer = write_in(app, into, Place::Top, &text)?;
    if let Some(o) = answer.as_object_mut() {
        o.insert("opened".into(), json!("new"));
    }
    unwritten::opened_beside(app, theirs, typing, &mut answer);
    Ok(answer)
}

/// Select the `occurrence`-th time `text` is in the message being written, so that her next write goes over it.
fn select(app: &mut MailApp, text: &str, occurrence: u32) -> Result<Value, String> {
    let Some(c) = aim::writing(app) else {
        return Err(tl!("Selecting works in the message being written, and none is: Nora reads a message with doc_observe.").to_string());
    };
    let compose = c.id;
    let body: Vec<char> = c.body.plain().chars().collect();
    let wanted: Vec<char> = text.chars().take(MAX_SELECT + 1).collect();
    if wanted.is_empty() {
        return Err(tl!("Say which text to select.").to_string());
    }
    if wanted.len() > MAX_SELECT {
        return Err(fmt(tl!("Select at most {count} characters at a time."), &[("count", &MAX_SELECT.to_string())]));
    }
    let mut seen = 0;
    let mut at = None;
    for start in 0..body.len().saturating_sub(wanted.len() - 1) {
        if body.get(start..start + wanted.len()) == Some(wanted.as_slice()) {
            seen += 1;
            if seen == occurrence.max(1) {
                at = Some(start);
                break;
            }
        }
    }
    let Some(from) = at else {
        return Err(fmt(tl!("\"{text}\" is not in the message being written ({count} time(s))."), &[("text", text), ("count", &seen.to_string())]));
    };
    app.execute("compose.select", json!({"from": from, "to": from + wanted.len(), "compose": compose}))?;
    Ok(json!({"selected": text, "from": from, "changed": false}))
}

/// Take `change` out of its message, if the message still is as it left it: whether it did. Never a step that is another's.
fn take_back(app: &mut MailApp, change: &Change) -> bool {
    let body = |app: &MailApp| app.session.composing_by_id(change.compose).map(|c| c.body.text().clone());
    if body(app).as_ref() != Some(&change.after) {
        return false;
    }
    // (In the message it went in, also when the person went back to another beside it.)
    let _ = app.execute("compose.undo", json!({"compose": change.compose}));
    // The step taken back must be that one: anything else is put back as it was.
    let back = body(app);
    let undone = back.as_ref() == Some(&change.before);
    if !undone && back.as_ref() != Some(&change.after) {
        let _ = app.execute("compose.redo", json!({"compose": change.compose}));
    }
    undone
}

/// The pane's Undo: Nora's last write taken back, only while the message it went into is still as she left it
/// (the person's typing since is theirs, and the composer's own Undo is there for it).
fn undo(app: &mut MailApp) -> Result<Value, String> {
    let Some(change) = app.nora.assist.changes.pop() else { return Err(tl!("Nora has written nothing here to take back.").to_string()) };
    if !take_back(app, &change) {
        // What she wrote before lies under the person's typing too.
        app.nora.assist.changes.clear();
        return Err(tl!("The message changed since Nora wrote in it: undo your own way with the message's Undo.").to_string());
    }
    Ok(json!({"undone": true}))
}

#[path = "aim.rs"]
pub(super) mod aim;
#[path = "dictated.rs"]
pub(crate) mod dictated;
#[path = "unwritten.rs"]
mod unwritten;

#[cfg(test)]
#[path = "aim_tests.rs"]
mod aim_tests;
#[cfg(test)]
#[path = "dictation_tests.rs"]
mod dictation_tests;
#[cfg(test)]
#[path = "pane_tests.rs"]
mod pane_tests;
#[cfg(test)]
#[path = "assist_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "unwritten_tests.rs"]
mod unwritten_tests;
