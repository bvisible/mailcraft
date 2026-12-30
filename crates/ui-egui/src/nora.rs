// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): Nora, the assistant of the Neoffice server, in MailCraft.

//! Nora, the assistant of the Neoffice server, in MailCraft. Under a message being read, her ready replies: short
//! replies and a draft in the person's style, with fields to fill where she could not know ([`ready`]). Reply with Nora
//! (or Reply All) opens the reply and has her write its draft; Translate shows the message being read in French, German or
//! English, with the way back to the original; and the band under the subject of a message being
//! written has her correct, improve or translate the person's own text, and learn the writing style
//! of the mailbox it goes from (My style).
//!
//! Her pane ([`assist`]) is a conversation with her, beside the window: she reads the message or the
//! conversation being read and the message being written, and writes into that message, as she does in
//! the documents of the editors (the same client core and panel, from craft-libs); nothing she writes
//! there is sent either.
//!
//! Nora lives on the server. The window reaches her only through a host that says it can
//! ([`crate::Services::nora`]): the browser build when a Neoffice page hosts it. A call names one of
//! six methods of the server ([`METHODS`], the band's) with its arguments,
//! and the host hands the answer back through a channel, a frame or more later. Nothing here opens a
//! connection.
//!
//! Nothing Nora writes is sent: a draft goes into the reply being written, above the signature and
//! the quoted original, and her version of the person's text goes over that text, each as one step
//! that Undo takes back; a translation is shown in place of the message's body, as plain text. What
//! comes back from the server is read as warily as anything from outside ([`answer`]).
//!
//! What leaves the window: for a message of a mailbox the hosting page handed over, its id on the
//! server and the name of the server's account for the mailbox ([`PageMailbox`]), never its text (the server reads it itself, and runs its guard
//! against instructions aimed at the assistant before any model does); for the sample mailbox,
//! which the server can't read, the message's sender, subject and text; and for the band, the
//! person's own text, above the signature and the quoted original ([`own_text`]).

mod answer;
// //// Neoffice — her bar over the message list, and what « Trier avec Nora » proposes above it (variant D).
pub(crate) mod ask_bar;
pub(crate) mod assist;
mod band;
mod flow;
pub(crate) mod forward;
pub(crate) mod look;
mod observe;
mod own_text;
pub(crate) mod pane;
pub(crate) mod ready;
mod recipes;
pub(crate) mod ribbon;
pub(crate) mod sorting;
pub(crate) mod sorting_view;
pub(crate) mod starters;
// //// Neoffice — (crate-wide: the tests of « Classer dans » build a hosting page with Nora's bar as hers do, stream_correct_tests.rs)
#[cfg(test)]
pub(crate) mod testing;
// //// Neoffice — « Prioritaire ».
#[cfg(test)]
mod priority_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;

use std::sync::mpsc::Receiver;

use serde_json::Value;

pub(crate) use band::{at_foot as band_at_foot, band};
pub(crate) use flow::{About, Kind, Nora, Rewrite, enabled, page_mailbox, ui_command};

use crate::MailApp;

/// The server method that drafts the reply to a message of a mailbox of the server, which it reads
/// itself by the message's id (the webmail's Reply with Nora).
pub const QUICK_REPLY: &str = "nora.api.nora_webmail.quick_reply";
/// The server method that writes an email from an instruction and the email it answers (the sample
/// mailbox, which the server can't read).
pub const GENERATE_EMAIL: &str = "nora.api.nora_webmail.generate_email";
/// The server method that translates a message, or the person's text (French, German, English).
pub const TRANSLATE: &str = "nora.api.nora_webmail.translate";
/// The server methods that correct and improve the person's text.
pub const PROOFREAD: &str = "nora.api.nora_webmail.proofread";
pub const IMPROVE: &str = "nora.api.nora_webmail.improve";
/// The server method that learns a mailbox's writing style from its sent mail, in the background.
pub const SCAN_STYLE: &str = "nora.api.nora_webmail.scan_style";
/// The server method that prepares the ready replies to a message it reads itself by its id: up to two short replies
/// and a draft in the person's style, with fields where Nora could not know ([`ready`]).
pub const READY_REPLIES: &str = "nora.api.mail_ready.ready_replies";
/// The server method of « My style »: what Nora keeps of the person's writing, and ready replies on or off ([`ready`]).
pub const MY_STYLE: &str = "nora.api.mail_ready.my_style";
/// The methods of the ready replies ([`ready`]): they go out where her conversation's do ([`Host::chat`]): the page
/// `/neomail` and Neodesk's NeoMail window (its shell lets them through since 1.3.3).
pub const READY_METHODS: [&str; 2] = [READY_REPLIES, MY_STYLE];
/// The six methods of the band. Neodesk's shell lets through the methods of its own list (`NORA_METHODS` and
/// `NORA_CHAT_METHODS`, `desktop/src/editors/mail.js`) and no other, so a new method of Nora waits for a release of
/// Neodesk.
pub const METHODS: [&str; 6] = [QUICK_REPLY, GENERATE_EMAIL, TRANSLATE, PROOFREAD, IMPROVE, SCAN_STYLE];
/// The methods of Nora's conversation, which her pane calls ([`assist`]): craft-nora's protocol, the one the
/// editors' panes speak (its paths, without `/api/method/`), with the person's answer to a card of the conversation
/// that waits for them (an appointment to put in their calendar, a mailbox to write a draft from, a letter template),
/// through the two doors that answer only the person's own cards. Neodesk's shell lets them through since 1.3.0
/// (`NORA_CHAT_METHODS`, the cards' answers checked), and says so with `window.mailcraftNoraChat`: a host that makes the
/// calls itself says whether it takes them ([`Host::chat`]).
pub const CHAT_METHODS: [&str; 7] = [
    "nora.api.chat.start_or_resume_thread",
    "nora.api.chat.post_message",
    "nora.api.chat.get_messages",
    "nora.api.chat.get_browser_actions",
    "nora.api.page_observation.receive_observation",
    "nora.api.cards.answer_in_pane",
    "nora.api.cards.confirm_template",
];

/// The server method that writes down what the person dictated in her pane ([`assist`]): craft-nora's `STT_TRANSCRIBE`, without
/// `/api/method/`. A call of its own rather than one of [`CHAT_METHODS`]: its arguments are a recording (`audio_base64`, `mime`,
/// `language`), which the host turns into the form the server takes, and only a host that says so does ([`Host::dictation`]).
pub const DICTATION: &str = "nora.api.stt.transcribe";
/// The longest recording of a dictation, as base64 (craft-nora's limit: some two minutes of the browser's audio).
pub const MAX_DICTATION: usize = craft_nora::protocol::MAX_AUDIO_BASE64;

/// The methods of « Trier avec Nora » ([`sorting`]): what the server says of a mailbox's filing (its state, what Nora read,
/// her plan, her journal, the mails of a run, her questions), what the person in charge of the box changes (the switch,
/// a plan proposed then validated, the tidying of the inbox and its stop, a run undone), and Nora's questions (the person's
/// questions of all their mailboxes, an answer by a button or in their words, the words Nora keeps confirmed, « later »).
/// They go out where her conversation's do, and through a host that makes the calls itself
/// only when it says it takes them ([`Host::sorting`]: Neodesk's shell lets its own list through, `mail.js`).
pub const SORTING_METHODS: [&str; 19] = [
    sorting::STATE,
    sorting::SURVEY,
    sorting::BEGIN,
    sorting::PLAN,
    sorting::JOURNAL,
    sorting::RUN_MAILS,
    sorting::ASKS,
    sorting::SWITCH,
    sorting::PROPOSE,
    sorting::VALIDATE,
    sorting::TIDY,
    sorting::STOP_TIDY,
    sorting::UNDO,
    sorting::MINE,
    sorting::ANSWER,
    sorting::CONFIRM,
    sorting::LATER,
    // «Prioritaire» (variant D of the list: mail_view/priority.rs).
    sorting::PRIORITY,
    sorting::PRIORITY_SET,
];

/// The longest wait for an answer, in milliseconds: above the 180 s after which Neodesk's shell
/// answers by itself that Nora could not be reached (each of the server's model calls may take a
/// minute, and a reply or a translation makes up to three), below the point where the person has
/// given up.
pub(crate) const DEADLINE_MS: f64 = 200_000.0;
/// The longest own text sent to be rewritten, in characters: the server cuts at 10 000 and sends
/// the cut text back with a mark, which would then replace the whole of the person's text.
pub(crate) const MAX_OWN_TEXT: usize = 8_000;
/// Most characters of a message of the sample mailbox sent along (the server keeps 4 000 of them
/// for a reply).
pub(crate) const CONTEXT_MAX: usize = 6_000;
/// The largest answer read, in bytes; a host's own reading of the answer stops there too.
pub const MAX_ANSWER: usize = 1 << 20;
/// The longest draft, rewrite or translation taken, in characters (a text of 10 000 characters and
/// the server's limit of 4 000 tokens give less).
pub(crate) const MAX_REPLY: usize = 20_000;
/// What the server puts after a text it cut (`_truncate_text`): a rewrite that carries it is not
/// put over the person's text.
pub(crate) const TRUNCATED: &str = "[... text truncated for processing]";

/// The languages Nora translates into: the code the server takes, and the English name the
/// interface translates.
pub(crate) const LANGUAGES: [(&str, &str); 3] = [("fr", "French"), ("de", "German"), ("en", "English")];

/// One call to the Neoffice server: one of [`METHODS`] and its arguments, a plain JSON object of the
/// server method's own keys.
#[derive(Clone, Debug, PartialEq)]
pub struct NoraCall {
    pub id: u64,
    pub method: &'static str,
    pub args: Value,
}

/// The server's answer to a call: its HTTP status, 0 when the network gave none (the body then says
/// why, in a few words), and its body.
#[derive(Clone, Debug, PartialEq)]
pub struct NoraAnswer {
    pub id: u64,
    pub status: u16,
    pub body: String,
}

/// A host that reaches Nora ([`crate::Services::nora`]).
pub struct Host {
    /// Make one call. Its answer comes through the channel, and the host wakes the window when it
    /// does: a sender dropped before an answer reads as a connection that stopped, and no answer
    /// within [`DEADLINE_MS`] as one that took too long. Called for the person's own clicks only.
    pub call: Box<dyn Fn(NoraCall) -> Receiver<NoraAnswer>>,
    /// The mailboxes the hosting page handed over: a message of one of them is named to Nora by its
    /// id on the server, and only their style can be learnt there.
    pub mailboxes: Vec<PageMailbox>,
    /// Whether the host takes the calls of Nora's conversation ([`CHAT_METHODS`]) too, and so her pane
    /// ([`assist`]) can be opened: the page `/neomail` does (its own session, its own origin), and so does Neodesk's
    /// NeoMail window (`window.mailcraftNoraChat`, since Neodesk 1.3.0).
    pub chat: bool,
    /// How the host opens a page of the person's instance (a path: `/app/…`, `/drive/f/…`) that a card or a link of
    /// her pane leads to, on the person's click: the page `/neomail` in a new tab (`window.mailcraftNoraOpen`).
    /// Without it, the pane shows a link as its words.
    pub open: Option<Box<dyn Fn(&str)>>,
    /// Whether the host takes the calls of « Trier avec Nora » ([`SORTING_METHODS`]): the page `/neomail` does (its own
    /// `fetch`), and a host that makes the calls itself says so (`window.mailcraftNoraSorting`, Neodesk's shell once its
    /// list has them). Without it nothing of it is shown.
    pub sorting: bool,
    /// Whether the host carries a dictation to the server ([`DICTATION`]: it makes the form the server takes): the page `/neomail`
    /// does (its own `fetch`), and a host that makes the calls itself says so (`window.mailcraftNoraDictation`). Without it her
    /// pane offers no microphone.
    pub dictation: bool,
}

/// A mailbox the hosting page handed over, as the server knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageMailbox {
    /// Its address, in any case: the window's account of that address is this mailbox.
    pub address: String,
    /// The name of the server's account for it, which every call names the mailbox by (its style is
    /// kept under it too): the address it was made with, which stays its name when the address changes.
    /// Empty when the page didn't say: the address is then taken for it.
    pub name: String,
    /// Whether it is a mailbox shared with the person rather than their own, as the page says (`shared`): what Nora
    /// writes into a message of it waits for the person's click on a card of her pane that names it ([`assist`]).
    pub shared: bool,
}

impl MailApp {
    /// Nora's answers that came, the reply that waits for its message, and the calls that took too
    /// long: once a frame ([`flow`]); and her conversation in her pane, open or not ([`assist`]).
    pub(crate) fn poll_nora(&mut self) {
        flow::poll(self);
        assist::poll(self);
        assist::dictated::poll(self);
        ready::poll(self);
        sorting::poll(self);
    }
}

/// One of [`LANGUAGES`], by its code (`fr`, `de`, `en`); `None` for anything else.
pub(crate) fn language(code: &str) -> Option<&'static str> {
    LANGUAGES.iter().find(|(c, _)| *c == code).map(|(c, _)| *c)
}

/// The name of a language Nora translates into, in the interface's language.
pub(crate) fn language_name(code: &str) -> &'static str {
    let english = LANGUAGES.iter().find(|(c, _)| *c == code).map_or("English", |(_, name)| *name);
    tl!(english)
}
