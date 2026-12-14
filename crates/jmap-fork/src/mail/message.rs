// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent)
//! One email of a JMAP answer as the message the engine takes in (RFC 8621 §4).
//!
//! A server that does not parse the header for a client serves the raw fields (`headers`, §4.1.2.2) and
//! nothing of `subject`, `from` and the rest, and every server serves those, so they are what a message
//! is read from: the few fields a list needs are put in a header block of their own, one line to a field,
//! and the program's MIME reader (encoded words, address lists, dates) reads that.
//!
//! Everything here reads hostile JSON: a field of the wrong type is a field that is not there, every list
//! and string is cut to a size, and nothing is indexed or unwrapped.

use std::collections::HashSet;

use mailcraft_model::sync::{GraphMessage, MAX_CATEGORIES, ServerMessage, keyword_category};
use mailcraft_model::{Address, FlagStatus};
use mailcraft_time::Timestamp;
use serde_json::Value;

use crate::valid_id;

/// Longest preview kept, in characters (RFC 8621 §4.1.4 allows a server up to 256).
pub(super) const MAX_PREVIEW: usize = 256;
/// Longest subject and `Message-ID` kept, in characters (RFC 5322's line limit).
const MAX_TEXT: usize = 998;
/// Most addresses kept of a `To` or a `Cc`, and longest name and address.
const MAX_PEOPLE: usize = 500;
const MAX_NAME: usize = 256;
const MAX_EMAIL: usize = 320;
/// Most header fields looked at in one email (a server sends 500 at most).
const MAX_FIELDS: usize = 500;
/// Longest arrival date looked at.
const MAX_DATE: usize = 64;

/// The header fields a message list needs: the name to match, the name to write, how many bytes of it are
/// read in all (together, at most 64 KB), and whether a second field of that name adds to the first.
const FIELDS: [(&str, &str, usize, bool); 7] = [
    ("message-id", "Message-ID", 2_048, false),
    // (What a message answers: a reaction in Sent is known by it before it is fetched.)
    ("in-reply-to", "In-Reply-To", 1_024, false),
    ("subject", "Subject", 8_192, false),
    ("from", "From", 4_096, false),
    ("to", "To", 24_576, true),
    ("cc", "Cc", 24_576, true),
    ("date", "Date", 256, false),
];

/// The marks an email has among its keywords (RFC 8621 §2.3), and its categories (each a keyword of its own:
/// [`mailcraft_model::sync::keyword_category`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Marks {
    pub read: bool,
    pub flagged: bool,
    pub answered: bool,
    pub forwarded: bool,
    pub draft: bool,
    pub categories: Vec<String>,
    /// More categories than are read of one message ([`MAX_CATEGORIES`]): the rest are left out.
    pub categories_cut: bool,
}

impl Marks {
    /// `$seen`, `$flagged`, `$answered`, `$forwarded` and `$draft` among an email's keywords, in any letter
    /// case, and the categories they keep (at most `MAX_CATEGORIES`, each once); any other keyword is none of the
    /// program's business and nothing of it is kept. All of the keywords are looked at (how many there are is
    /// bounded by the size of the answer): the first 64 only would be the first 64 in the order of their names,
    /// and a server could fill that with names that sort before `$seen`.
    pub fn of(keywords: Option<&Value>) -> Marks {
        let mut marks = Marks::default();
        let Some(map) = keywords.and_then(Value::as_object) else { return marks };
        let on: Vec<&str> = map.iter().filter(|(_, on)| **on == Value::Bool(true)).map(|(name, _)| name.as_str()).collect();
        for name in &on {
            let is = |keyword: &str| name.eq_ignore_ascii_case(keyword);
            marks.read |= is("$seen");
            marks.flagged |= is("$flagged");
            marks.answered |= is("$answered");
            marks.forwarded |= is("$forwarded");
            marks.draft |= is("$draft");
        }
        marks.categories_cut = on.iter().filter(|keyword| keyword_category(keyword).is_some()).count() > MAX_CATEGORIES;
        marks.categories = mailcraft_model::sync::categories_of(on);
        marks
    }
}

/// Whether the window of `mailbox` lists an email whose `mailboxIds` are these: an email in several
/// mailboxes is listed by the window of the smallest of their ids (by their bytes) and no other, so that
/// the folders do not take it from one another run after run. Only the mailboxes of the list count
/// (`claimable`, when the list could be had): a view that is no place for mail, or a mailbox the list
/// does not have, claims nothing, or one with a small id would take every email from the one it is in.
/// An email that says nothing of where it lies (or only ids that mean nothing) belongs to the mailbox it
/// was found in.
pub(super) fn claims(mailbox: &str, mailbox_ids: Option<&Value>, claimable: Option<&HashSet<String>>) -> bool {
    home(mailbox_ids, claimable).is_none_or(|smallest| smallest == mailbox)
}

/// The mailbox whose window lists an email whose `mailboxIds` are these ([`claims`]): the smallest of their ids that
/// counts. `None` when they name none that does (or there are none to read).
pub(super) fn home<'a>(mailbox_ids: Option<&'a Value>, claimable: Option<&HashSet<String>>) -> Option<&'a str> {
    let map = mailbox_ids.and_then(Value::as_object)?;
    let counts = |id: &str| valid_id(id) && claimable.is_none_or(|all| all.contains(id));
    map.iter().filter(|(id, on)| **on == Value::Bool(true) && counts(id)).map(|(id, _)| id.as_str()).min()
}

/// What the server says of an email: its id, the mailbox it was listed in, its marks and its categories.
fn server(id: &str, mailbox: &str, marks: Marks, size: u64) -> ServerMessage {
    ServerMessage {
        id: id.to_string(),
        folder: mailbox.to_string(),
        read: Some(marks.read),
        answered: marks.answered,
        forwarded: marks.forwarded,
        flag: if marks.flagged { FlagStatus::Flagged } else { FlagStatus::None },
        categories: marks.categories,
        size,
        ..Default::default()
    }
}

/// An email this mailbox has already: its marks and nothing else (the engine takes nothing else of it).
pub(super) fn known(id: &str, mailbox: &str, marks: Marks) -> GraphMessage {
    let categories_cut = marks.categories_cut;
    GraphMessage { server: server(id, mailbox, marks, 0), categories_cut, ..Default::default() }
}

/// An email this mailbox has not: its header fields, size, arrival, preview and marks.
pub(super) fn whole(id: &str, mailbox: &str, entry: &Value, marks: Marks) -> GraphMessage {
    let fields = Fields::read(entry.get("headers"));
    let received = entry
        .get("receivedAt")
        .and_then(Value::as_str)
        .filter(|date| date.len() <= MAX_DATE)
        .and_then(|date| mailcraft_time::iso_to_timestamp(date, 0));
    // //// Neoffice — the thread it is in (RFC 8621 §4.1.1, upstream's #795): an id as opaque as the email's; anything odd is none.
    let thread = mailcraft_model::sync::thread_id(entry.get("threadId").and_then(Value::as_str).unwrap_or_default());
    let (draft, categories_cut) = (marks.draft, marks.categories_cut);
    GraphMessage {
        server: ServerMessage { thread, ..server(id, mailbox, marks, entry.get("size").and_then(Value::as_u64).unwrap_or(0)) },
        message_id: fields.message_id,
        in_reply_to: fields.in_reply_to,
        subject: fields.subject,
        from: fields.from,
        to: fields.to,
        cc: fields.cc,
        sent: fields.date.or(received).unwrap_or(0),
        received: received.or(fields.date).unwrap_or(0),
        preview: line(entry.get("preview").and_then(Value::as_str).unwrap_or_default(), MAX_PREVIEW),
        // //// Neoffice — upstream's #575: `None` when the server says nothing.
        has_attachments: entry.get("hasAttachment").and_then(Value::as_bool),
        // (An `Option` since upstream's #611, `None` being "the server didn't say": a JMAP server always does, with `$draft`.)
        draft: Some(draft),
        // What was left out of its recipients, its subject or its categories: no rule tells from it what they said (#566).
        cut: fields.cut,
        categories_cut,
        // //// Neoffice — upstream's #1783 and #1520: this run lists no delivery receipt request and reads no encrypted bodies.
        delivery_receipt: None,
        sealed_listing: Default::default(),
    }
}

/// What the header says of a message.
#[derive(Default)]
struct Fields {
    message_id: String,
    in_reply_to: String,
    subject: String,
    from: Address,
    to: Vec<Address>,
    cc: Vec<Address>,
    date: Option<Timestamp>,
    /// Some of its recipients, or the end of its subject, were left out: past what is kept, or an address that can't be.
    cut: bool,
}

impl Fields {
    fn read(headers: Option<&Value>) -> Fields {
        let (block, block_cut) = block(headers);
        if block.is_empty() {
            return Fields { cut: block_cut, ..Fields::default() };
        }
        let message = mailcraft_mime_model::parse(block.as_bytes());
        let (listed, long) = ((message.to.len(), message.cc.len()), line(&message.subject, MAX_TEXT + 2).chars().count() > MAX_TEXT);
        let (to, cc) = (people(message.to), people(message.cc));
        let cut = block_cut || message.headers_cut || long || (to.len(), cc.len()) != listed;
        Fields {
            message_id: id_text(&message.message_id),
            in_reply_to: id_text(&message.in_reply_to),
            subject: line(&message.subject, MAX_TEXT),
            from: person(message.from).unwrap_or_default(),
            to,
            cc,
            cut,
            // (0 is what the reader says of a date that is missing or makes no sense.)
            date: Some(message.date).filter(|date| *date != 0),
        }
    }
}

/// A `Message-ID` as kept: no control character and no blank, at most [`MAX_TEXT`] characters.
fn id_text(id: &str) -> String {
    id.chars().filter(|c| !c.is_control() && !c.is_whitespace()).take(MAX_TEXT).collect()
}

fn people(list: Vec<Address>) -> Vec<Address> {
    list.into_iter().take(MAX_PEOPLE).filter_map(person).collect()
}

fn person(address: Address) -> Option<Address> {
    let (name, email) = (line(&address.name, MAX_NAME), line(&address.email, MAX_EMAIL));
    (!name.is_empty() || !email.is_empty()).then_some(Address { name, email })
}

/// `text` as one line: every run of blanks and control characters a single space, trimmed, at most `most`
/// characters.
pub(super) fn line(text: &str, most: usize) -> String {
    let mut out = String::new();
    let mut count = 0usize;
    let mut blank = false;
    for c in text.chars() {
        if c == ' ' || c.is_control() {
            blank = !out.is_empty();
            continue;
        }
        // The blank that was waiting for this character comes only with it.
        let need = if blank { 2 } else { 1 };
        if count.saturating_add(need) > most {
            break;
        }
        if blank {
            out.push(' ');
            blank = false;
        }
        out.push(c);
        count = count.saturating_add(need);
    }
    out
}

/// The fields of `headers` (the raw header fields of RFC 8621 §4.1.2.2: a list of `{name, value}`, the
/// value everything after the colon with its folds) that a list needs, as a header block the MIME reader
/// takes: each on one line (a fold is a blank, so a value cannot end the block or start another field),
/// under a name of ours. The first of a field that is only once in a message; all of a `To` or a `Cc`, to
/// the room a field has. At most 500 fields are looked at, and at most 64 KB are kept; whether something of the recipients or
/// the subject may have been left out of it.
fn block(headers: Option<&Value>) -> (String, bool) {
    let mut out = String::new();
    let Some(list) = headers.and_then(Value::as_array) else { return (out, false) };
    let mut cut = list.len() > MAX_FIELDS;
    let mut used = [0usize; FIELDS.len()];
    for field in list.iter().take(MAX_FIELDS) {
        let (Some(name), Some(value)) = (field.get("name").and_then(Value::as_str), field.get("value").and_then(Value::as_str)) else {
            continue;
        };
        let Some(slot) = FIELDS.iter().position(|(wanted, ..)| name.eq_ignore_ascii_case(wanted)) else { continue };
        let (Some((_, written, room, repeats)), Some(spent)) = (FIELDS.get(slot), used.get_mut(slot)) else { continue };
        if *spent > 0 && !*repeats {
            continue;
        }
        let (text, short) = folded(value, room.saturating_sub(*spent), *repeats);
        cut |= short && matches!(*written, "To" | "Cc" | "Subject");
        if text.is_empty() {
            continue;
        }
        *spent = spent.saturating_add(text.len());
        out.push_str(written);
        out.push_str(": ");
        out.push_str(&text);
        out.push_str("\r\n");
    }
    if !out.is_empty() {
        out.push_str("\r\n");
    }
    (out, cut)
}

/// `value` on one line (a fold or any control character is one blank, a run of blanks is one) of at most
/// `room` bytes; a list of addresses that is cut loses the address it was cut in, not half of it. And whether it was cut.
fn folded(value: &str, room: usize, list: bool) -> (String, bool) {
    let mut out = String::new();
    let (mut blank, mut cut) = (false, false);
    for c in value.chars() {
        if c == ' ' || c.is_control() {
            blank = !out.is_empty();
            continue;
        }
        let gap = usize::from(blank);
        if out.len().saturating_add(gap).saturating_add(c.len_utf8()) > room {
            if list && let Some(at) = out.rfind([',', ';']) {
                out.truncate(at);
            }
            cut = true;
            break;
        }
        if blank {
            out.push(' ');
            blank = false;
        }
        out.push(c);
    }
    (out, cut)
}

#[cfg(test)]
mod tests;
