// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the signatures a person makes in a hosting page's window, kept on its
// //// Neoffice — server like the rules (maintenance#3596).

//! The signatures a person makes in a hosting page's window (File › Signatures), and which one each of their mailboxes starts
//! its messages with, kept on the mailboxes' server between two visits as the rules are (kept.rs, which reads and writes them;
//! here is what is told apart, put and merged, and nothing of the browser).
//!
//! **Whose they are.** A window has one list of signatures for all its mailboxes, so the list is the person's (the same in
//! every mailbox); which one a mailbox's new messages, and its replies and forwards, start with is that mailbox's
//! ([`Choice`]). A mailbox shared with a colleague gives each of them their own.
//!
//! **Not the page's.** The page hands a mailbox over with its signature (page_signature.rs: the company's, named after the
//! mailbox's address), made again at every visit: it is no work of the person's ([`Given`]) and is never written, so that the
//! next visit shows the one the company has by then. One the person changed here is theirs, under the same name, and stays as
//! they left it; taken away, the page's is back at the next visit. A mailbox that starts with what the page hands over keeps
//! no choice, for the same reason.
//!
//! **The list weighs** (its pictures go with it) and what the server keeps is read again every 45 seconds: an answer says the
//! state the signatures are at ([`Heard::state`]), and they are asked for by name only when that is not the state this window
//! knows ([`Keeper::wants_list`]). A server that says no state keeps none, and is never sent any.
//!
//! **Two windows** (the desk's tab and Neodesk's): what the other one wrote is put here unless this one changed its signatures
//! meanwhile; then the write merges them by their names ([`merge`]), this window's when both changed one.
// Outside the browser only the tests use it.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use std::collections::BTreeMap;

use mailcraft_model::{Mailbox, Signature};
use mailcraft_ui_egui::hosted_signatures::Standing;
use serde_json::{Map, Value, json};

use crate::kept::{SINGLETON, accounts_of, key, merge3, object, same};

/// The most signatures taken from the server (as a mailbox keeps: the engine's cmd/signature.rs).
pub const MAX_SIGNATURES: usize = 100;
/// The property they are asked for by.
pub const LIST: &str = "signatures";
const STATE: &str = "signaturesState";
const CHOICE: &str = "signatureChoice";

/// The signatures a mailbox's new messages, and its replies and forwards, start with: their names, empty for none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    pub new: String,
    pub reply: String,
}

/// What the server says of the signatures: the state they are at (`None`: never kept), the signatures when they were asked
/// for, and what each mailbox starts with (`None`: what its page hands over).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heard {
    pub state: Option<String>,
    pub list: Option<Vec<Signature>>,
    pub choices: BTreeMap<String, Option<Choice>>,
}

/// What an answer says of them, for the mailbox `email`: `None` from a server that doesn't keep them.
pub fn heard(answer: &Value, email: &str) -> Option<Heard> {
    let said = object(answer)?;
    let state = said.get(STATE)?.as_str().filter(|state| !state.is_empty()).map(str::to_string);
    let choice = said.get(CHOICE).and_then(Value::as_object).map(|choice| {
        let name = |which: &str| choice.get(which).and_then(Value::as_str).unwrap_or_default().trim().to_string();
        Choice { new: name("new"), reply: name("reply") }
    });
    Some(Heard { state, list: None, choices: BTreeMap::from([(key(email), choice)]) })
}

/// The signatures of an answer they were asked of by name ([`LIST`]): `None` when none were ever kept. One of a name.
pub fn list(answer: &Value) -> Option<Vec<Signature>> {
    let mut out: Vec<Signature> = Vec::new();
    for signature in object(answer)?.get(LIST)?.as_array()?.iter().take(MAX_SIGNATURES) {
        let Ok(signature) = serde_json::from_value::<Signature>(signature.clone()) else { continue };
        if !signature.name.trim().is_empty() && !out.iter().any(|s| named(s, &signature.name)) {
            out.push(signature);
        }
    }
    Some(out)
}

/// Whether `signature` is the one of this name, whatever its letter case (as [`Mailbox::signature`] finds one).
fn named(signature: &Signature, name: &str) -> bool {
    signature.name.trim().eq_ignore_ascii_case(name.trim())
}

/// The signatures the page handed its mailboxes over with, as the window had them when it started.
#[derive(Clone, Debug, Default)]
struct Given(Vec<Signature>);

impl Given {
    /// Those named after a mailbox handed over. (One the copy of the last visit brought back under such a name, for a mailbox
    /// the page hands over without a signature this time, is the page's of that visit: not the person's either.)
    fn of(mb: &Mailbox, handed: &[String]) -> Given {
        Given(mb.signatures.iter().filter(|s| handed.contains(&key(&s.name))).cloned().collect())
    }

    fn named(&self, name: &str) -> Option<&Signature> {
        self.0.iter().find(|s| named(s, name))
    }

    /// What the mailbox `email` starts with as the page hands it over.
    fn choice(&self, email: &str) -> Choice {
        let name = self.named(email).map(|s| s.name.clone()).unwrap_or_default();
        Choice { new: name.clone(), reply: name }
    }
}

/// The signatures of the window that are the person's: made here, or the page's changed here.
fn own(mb: &Mailbox, given: &Given) -> Vec<Signature> {
    mb.signatures.iter().filter(|s| given.named(&s.name) != Some(*s)).cloned().collect()
}

/// What the mailbox `email` starts with, when it is the person's choice; `None` while it is what the page hands over.
fn choice(mb: &Mailbox, given: &Given, email: &str) -> Option<Choice> {
    let account = accounts_of(mb, email).first().and_then(|id| mb.account(*id))?;
    let here = Choice { new: account.signature.clone(), reply: account.reply_signature().to_string() };
    (here != given.choice(email)).then_some(here)
}

/// Make the person's signatures in the window `kept`: each in the place of the one of its name, and those they no longer have
/// gone, or the page's again when it was the page's they had changed. Whether anything changed.
fn put(mb: &mut Mailbox, given: &Given, kept: &[Signature]) -> bool {
    let before = mb.signatures.clone();
    for gone in own(mb, given).iter().filter(|s| !kept.iter().any(|k| named(k, &s.name))) {
        match given.named(&gone.name) {
            Some(page) => mb.signatures.iter_mut().filter(|s| named(s, &gone.name)).for_each(|s| s.clone_from(page)),
            None => mb.signatures.retain(|s| !named(s, &gone.name)),
        }
    }
    for signature in kept {
        match mb.signatures.iter_mut().find(|s| named(s, &signature.name)) {
            Some(here) => here.clone_from(signature),
            None => mb.signatures.push(signature.clone()),
        }
    }
    mb.signatures != before
}

/// Make the mailbox `email` start with `chosen`, or with what the page hands over; a name no signature has here is the
/// page's too. Whether anything changed.
fn put_choice(mb: &mut Mailbox, given: &Given, email: &str, chosen: Option<&Choice>) -> bool {
    let page = given.choice(email);
    let there = |name: &str| mb.signature(name).map(|s| s.name.clone());
    let pick = |name: &str, otherwise: &str| match name {
        "" => String::new(),
        name => there(name).or_else(|| there(otherwise)).unwrap_or_default(),
    };
    let chosen = chosen.unwrap_or(&page);
    let (new, reply) = (pick(&chosen.new, &page.new), pick(&chosen.reply, &page.reply));
    let mut changed = false;
    for id in accounts_of(mb, email) {
        let Ok(account) = mb.account_mut(id) else { continue };
        if account.signature != new || account.reply_signature() != reply {
            account.signature.clone_from(&new);
            account.reply_signature = Some(reply.clone());
            changed = true;
        }
    }
    changed
}

/// [`merge3`] of the signatures, one of a name (this window's, when both windows changed it).
pub fn merge(base: &[Signature], server: &[Signature], local: &[Signature]) -> Vec<Signature> {
    let mut out: Vec<Signature> = Vec::new();
    for signature in merge3(base, server, local) {
        if !out.iter().any(|o| named(o, &signature.name)) {
            out.push(signature);
        }
    }
    out
}

/// What the window changed since what the server holds: the signatures (what it held, what the window has), and what
/// mailboxes start with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Changes {
    pub signatures: Option<(Vec<Signature>, Vec<Signature>)>,
    pub choices: BTreeMap<String, Option<Choice>>,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.signatures.is_none() && self.choices.is_empty()
    }

    /// What of it goes to the mailbox `email`: its own choice, and the signatures when it is the one the person's parts go to.
    pub fn of(&self, email: &str, person: bool) -> Changes {
        let choices = self.choices.get(email).map(|choice| BTreeMap::from([(email.to_string(), choice.clone())]));
        Changes { signatures: self.signatures.clone().filter(|_| person), choices: choices.unwrap_or_default() }
    }

    pub fn extend(&mut self, other: Changes) {
        if other.signatures.is_some() {
            self.signatures = other.signatures;
        }
        self.choices.extend(other.choices);
    }

    /// The `update` that writes this to the mailbox `email`, whose server holds the signatures `server` (`None`: it never kept
    /// any, or no longer does).
    pub fn update(&self, email: &str, server: Option<&[Signature]>) -> Value {
        let mut patch = Map::new();
        if let Some((base, here)) = &self.signatures {
            let merged = merge(base, server.unwrap_or(base), here);
            patch.insert(LIST.into(), serde_json::to_value(&merged).unwrap_or_else(|_| json!([])));
        }
        if let Some(choice) = self.choices.get(email) {
            let said = choice.as_ref().map(|c| json!({"new": c.new, "reply": c.reply}));
            patch.insert(CHOICE.into(), said.unwrap_or(Value::Null));
        }
        json!({ SINGLETON: Value::Object(patch) })
    }
}

/// What the server holds of the signatures, as far as the window knows: the state it said they are at (empty: not known, this
/// window wrote them since), and the person's as the window had them then.
#[derive(Clone, Debug, Default)]
struct Base {
    state: Option<String>,
    held: Vec<Signature>,
}

/// The signatures of a window, told from the page's, and what its server holds of them.
#[derive(Default)]
pub struct Keeper {
    given: Given,
    /// The person's as the window started: what the copy of the last visit in this browser brought back (hosted/cache.rs).
    started: Vec<Signature>,
    started_choices: BTreeMap<String, Option<Choice>>,
    /// `None` until the server was read, and for good when it keeps none.
    base: Option<Base>,
    /// What each mailbox starts with: as the server said it last, and as the window had it then.
    choices: BTreeMap<String, (Option<Choice>, Option<Choice>)>,
    /// The signatures the server would not take: not tried again as they are.
    refused: Option<Vec<Signature>>,
}

impl Keeper {
    /// The window `mb` as it starts, its mailboxes `handed` set up with their page's signatures and nothing done in it yet.
    pub fn start(mb: &Mailbox, handed: &[String]) -> Keeper {
        let given = Given::of(mb, handed);
        let started_choices = handed.iter().map(|email| (email.clone(), choice(mb, &given, email))).collect();
        Keeper { started: own(mb, &given), started_choices, given, ..Keeper::default() }
    }

    /// Whether what the person makes here is kept, for File › Signatures to say so (hosted_signatures.rs of the window).
    pub fn standing(&self, mb: &Mailbox) -> Standing {
        match (&self.base, &self.refused) {
            (None, _) => Standing::NotKept,
            (Some(_), Some(refused)) if same(refused, &own(mb, &self.given)) => Standing::Refused,
            _ => Standing::Kept,
        }
    }

    /// Whether the signatures have to be asked for, their server saying they are at `state`: not the one this window knows.
    pub fn wants_list(&self, state: Option<&str>) -> bool {
        state.is_some() && state != self.known()
    }

    /// The state this window knows the signatures at.
    pub fn known(&self) -> Option<&str> {
        self.base.as_ref().and_then(|base| base.state.as_deref())
    }

    /// Put what the server said into the window, unless the window changed it since (then the next write merges them), and take
    /// it as what the server holds. Whether anything of the window changed.
    pub fn hear(&mut self, mb: &mut Mailbox, heard: &Heard) -> bool {
        let list: Option<Vec<Signature>> =
            heard.list.as_ref().map(|list| list.iter().filter(|s| self.given.named(&s.name) != Some(*s)).cloned().collect());
        let here = own(mb, &self.given);
        let mut changed = false;
        let base = match (&self.base, &heard.state, list) {
            // Never kept: what the window has (made meanwhile, or in a visit of before the server kept them) is written.
            (None, None, _) => Some(Base::default()),
            // The first time: what was made here since the window started stays, and is written.
            (None, Some(state), Some(list)) => {
                changed = put(mb, &self.given, &merge(&self.started, &list, &here));
                Some(Base { state: Some(state.clone()), held: list })
            }
            (Some(base), Some(state), Some(list)) if base.state.as_ref() != Some(state) && same(&here, &base.held) => {
                changed = put(mb, &self.given, &list);
                Some(Base { state: Some(state.clone()), held: list })
            }
            _ => None,
        };
        if base.is_some() {
            self.base = base;
        }
        if self.base.is_none() {
            return changed;
        }
        for (email, said) in &heard.choices {
            let here = choice(mb, &self.given, email);
            let fresh = match self.choices.get(email) {
                Some((last, held)) => here == *held && (last != said || changed),
                // (A choice can be kept with no signature: the page's for new messages and none for replies, say.)
                None if heard.state.is_some() || said.is_some() => self.started_choices.get(email).is_none_or(|started| here == *started),
                None => false,
            };
            if fresh {
                changed |= put_choice(mb, &self.given, email, said.as_ref());
                self.choices.insert(email.clone(), (said.clone(), choice(mb, &self.given, email)));
            } else if !self.choices.contains_key(email) {
                self.choices.insert(email.clone(), (said.clone(), said.clone()));
            }
        }
        changed
    }

    /// What the person changed since what the server holds; nothing before it was read, nor what it refused as it is.
    pub fn changes(&self, mb: &Mailbox) -> Changes {
        let Some(base) = &self.base else { return Changes::default() };
        let here = own(mb, &self.given);
        let refused = self.refused.as_ref().is_some_and(|refused| same(refused, &here));
        let choices = self.choices.iter().filter(|(email, _)| !accounts_of(mb, email).is_empty()).filter_map(|(email, (_, held))| {
            let here = choice(mb, &self.given, email);
            (here != *held).then(|| (email.clone(), here))
        });
        Changes { choices: choices.collect(), signatures: (!refused && !same(&here, &base.held)).then(|| (base.held.clone(), here)) }
    }

    /// `sent` is on the server, with what another window wrote meanwhile: the next reading brings that.
    pub fn wrote(&mut self, sent: Changes) {
        if let Some((_, here)) = sent.signatures {
            self.base = Some(Base { state: Some(String::new()), held: here });
            self.refused = None;
        }
        for (email, choice) in sent.choices {
            self.choices.insert(email, (choice.clone(), choice));
        }
    }

    /// The server won't take `sent` as it is: the window keeps it, and says so.
    pub fn was_refused(&mut self, sent: Changes) {
        if let Some((_, here)) = sent.signatures {
            self.refused = Some(here);
        }
        for (email, choice) in sent.choices {
            let last = self.choices.get(&email).map(|(last, _)| last.clone()).unwrap_or_default();
            self.choices.insert(email, (last, choice));
        }
    }
}

#[cfg(test)]
#[path = "kept_signatures_tests.rs"]
mod tests;
