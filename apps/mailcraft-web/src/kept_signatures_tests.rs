// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the tests of the signatures a hosting page's window keeps on its server.

//! The signatures a person makes in a hosting page's window (kept_signatures.rs), from one visit to the next and between two
//! windows, through a stand-in of what the Neoffice server keeps for one person (frappe_webmail's mailcraft_settings).

use std::collections::BTreeMap;

use mailcraft_engine::Session;
use mailcraft_ui_egui::hosted_signatures::Standing;
use serde_json::{Value, json};

use super::{Changes, Heard, Keeper, heard, list, merge};
use crate::kept::key;

const ADA: &str = "ada@example.org";
const TEAM: &str = "team@example.org";
/// The signature the page hands over with Ada's mailbox: her company's.
const COMPANY: &str = "Ada Byron, Example Ltd";
/// A picture of one pixel (a PNG).
const PIXEL: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

/// What the server keeps of one person: their signatures, what each of their mailboxes starts with, and how often it was
/// written and asked for the signatures themselves.
#[derive(Default)]
struct Server {
    signatures: Option<Value>,
    choices: BTreeMap<String, Value>,
    written: u32,
    asked: u32,
    /// It takes no more than this many signatures.
    most: Option<usize>,
}

impl Server {
    fn state(&self) -> Value {
        self.signatures.as_ref().map_or(Value::Null, |s| json!(format!("{:x}", s.to_string().len() * 31 + self.written as usize)))
    }

    fn light(&self, email: &str) -> Value {
        let choice = self.choices.get(email).cloned().unwrap_or(Value::Null);
        json!({"list": [{"id": "singleton", "rules": null, "signaturesState": self.state(), "signatureChoice": choice}]})
    }

    fn whole(&mut self) -> Value {
        self.asked += 1;
        json!({"list": [{"id": "singleton", "signatures": self.signatures}]})
    }

    /// `update` as written to the mailbox `email`: whether it was taken.
    fn take(&mut self, email: &str, update: &Value) -> bool {
        let patch = update["singleton"].as_object().unwrap();
        if patch.get("signatures").and_then(Value::as_array).is_some_and(|s| self.most.is_some_and(|most| s.len() > most)) {
            return false;
        }
        self.written += 1;
        if let Some(signatures) = patch.get("signatures") {
            self.signatures = Some(signatures.clone());
        }
        if let Some(choice) = patch.get("signatureChoice") {
            self.choices.insert(email.to_string(), choice.clone());
        }
        true
    }

    fn names(&self) -> Vec<String> {
        self.signatures.iter().flat_map(|s| s.as_array().unwrap()).map(|s| s["name"].as_str().unwrap().to_string()).collect()
    }
}

/// A window of the person: its mailboxes, handed over by the page.
struct Window {
    s: Session,
    keeper: Keeper,
}

/// A window as the page opens it: Ada's mailbox with the signature `company`, and the team's, without one. `left`: the copy of
/// the last visit in this browser (hosted/cache.rs), which holds that window's signatures.
fn opens(company: &str, left: Option<Window>) -> Window {
    let mut s = left.map(|w| w.s).unwrap_or_else(|| {
        let mut s = Session::new(mailcraft_model::Mailbox::with_local_account("", ""));
        for email in [ADA, TEAM] {
            s.run("account.add", &json!({"kind": "jmap", "email": email, "jmap": {"session": "https://erp.example.org/s", "bearer": true}})).unwrap();
        }
        s
    });
    let id = account(&s, ADA);
    let page = crate::page_signature::PageSignature { text: company.into(), ..Default::default() };
    assert!(crate::page_signature::set_up(&mut s, id, ADA, &page));
    let keeper = Keeper::start(&s.mailbox, &[key(ADA), key(TEAM)]);
    Window { s, keeper }
}

fn account(s: &Session, email: &str) -> u64 {
    s.mailbox.accounts.iter().find(|a| a.email == email).unwrap().id
}

impl Window {
    /// A window that starts on another computer, and reads the server.
    fn new(server: &mut Server) -> Window {
        let mut window = opens(COMPANY, None);
        window.read(server);
        window
    }

    fn read(&mut self, server: &mut Server) -> bool {
        let mut said = heard(&server.light(ADA), ADA).unwrap();
        said.choices.extend(heard(&server.light(TEAM), TEAM).unwrap().choices);
        if self.keeper.wants_list(said.state.as_deref()) {
            said.list = list(&server.whole());
        }
        self.keeper.hear(&mut self.s.mailbox, &said)
    }

    /// Write what changed; whether something had.
    fn write(&mut self, server: &mut Server) -> bool {
        let changes = self.keeper.changes(&self.s.mailbox);
        for (email, person) in [(ADA, true), (TEAM, false)] {
            let sent = changes.of(email, person);
            if sent.is_empty() {
                continue;
            }
            let theirs = list(&server.whole());
            if server.take(email, &sent.update(email, theirs.as_deref())) { self.keeper.wrote(sent) } else { self.keeper.was_refused(sent) }
        }
        !changes.is_empty()
    }

    fn run(&mut self, command: &str, params: Value) {
        self.s.run(command, &params).unwrap();
    }

    fn sign(&mut self, name: &str, text: &str) {
        self.run("signature.set", json!({"name": name, "text": text}));
    }

    fn starts_with(&mut self, email: &str, new: &str, reply: &str) {
        let id = account(&self.s, email);
        self.run("signature.defaults", json!({"account": id, "new": new, "reply": reply}));
    }

    fn text(&self, name: &str) -> Option<String> {
        self.s.mailbox.signature(name).map(|s| s.plain())
    }

    fn starts(&self, email: &str) -> (String, String) {
        let account = self.s.mailbox.accounts.iter().find(|a| a.email == email).unwrap();
        (account.signature.clone(), account.reply_signature().to_string())
    }

    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.s.mailbox.signatures.iter().map(|s| s.name.clone()).collect();
        names.sort();
        names
    }
}

fn pair(new: &str, reply: &str) -> (String, String) {
    (new.to_string(), reply.to_string())
}

#[test]
fn a_signature_made_in_a_visit_is_there_at_the_next_one_on_another_computer() {
    let mut server = Server::default();
    let mut first = Window::new(&mut server);
    assert_eq!(first.keeper.standing(&first.s.mailbox), Standing::Kept, "nothing kept yet, and it will be");
    assert!(!first.write(&mut server), "the page's signature is no work of the person's");
    first.sign("Short", "Ada");
    first.run("signature.picture.add", json!({"name": "Short", "data": PIXEL, "file": "me.png", "alt": "Me"}));
    first.run("signature.set", json!({"name": "Company page", "text": ""}));
    first.run("signature.html", json!({"name": "Company page", "html": "<p style=\"color:#123456\">Ada <b>B</b></p>"}));
    first.starts_with(TEAM, "Short", "");
    assert!(first.write(&mut server));
    assert_eq!(server.names(), ["Short", "Company page"], "the person's alone, not the page's");
    assert_eq!(server.choices.keys().collect::<Vec<_>>(), [TEAM], "Ada's mailbox starts with what the page hands over: no choice");
    assert!(!first.write(&mut server), "written once");

    // Elsewhere: no copy of the last visit, other ids.
    let next = Window::new(&mut server);
    assert_eq!(next.names(), ["Company page", "Short", ADA]);
    for name in ["Short", "Company page"] {
        assert_eq!(next.s.mailbox.signature(name), first.s.mailbox.signature(name), "{name}: its words, its pictures and its HTML");
    }
    assert_eq!(next.starts(TEAM), pair("Short", ""));
    assert_eq!(next.starts(ADA), pair(ADA, ADA));
    assert!(next.keeper.changes(&next.s.mailbox).is_empty(), "read and put: nothing to write");
}

#[test]
fn the_companys_signature_stays_the_pages_and_the_persons_own_copy_of_it_theirs() {
    let mut server = Server::default();
    let mut first = Window::new(&mut server);
    first.sign("Short", "Ada");
    first.write(&mut server);
    // The company changes its signature: the next visit shows the new one.
    let mut next = opens("Ada Byron, Example Group", None);
    next.read(&mut server);
    assert_eq!(next.text(ADA).as_deref(), Some("Ada Byron, Example Group"));
    // Changed here, it is the person's, and stays as they left it, whatever the page hands over then.
    next.sign(ADA, "Ada, on the move");
    assert!(next.write(&mut server));
    assert_eq!(server.names(), [ADA, "Short"]);
    let mut later = opens("Ada Byron, Example Holding", None);
    later.read(&mut server);
    assert_eq!(later.text(ADA).as_deref(), Some("Ada, on the move"));
    assert_eq!(later.starts(ADA), pair(ADA, ADA));
    // Taken away: this mailbox starts with none, and the page's is back at the next visit, to be chosen again.
    later.run("signature.remove", json!({"name": ADA}));
    assert!(later.write(&mut server));
    assert_eq!(server.names(), ["Short"]);
    let after = Window::new(&mut server);
    assert_eq!((after.text(ADA).as_deref(), after.starts(ADA)), (Some(COMPANY), pair("", "")));
}

#[test]
fn two_windows_at_once_keep_what_each_one_made() {
    let mut server = Server::default();
    let (mut desk, mut other) = (Window::new(&mut server), Window::new(&mut server));
    desk.sign("Short", "Ada");
    desk.sign("Long", "Ada Byron");
    desk.write(&mut server);
    // The other one made its own before it read again: both stay.
    other.sign("Holidays", "Back on Monday");
    assert!(other.write(&mut server));
    assert_eq!(server.names(), ["Holidays", "Short", "Long"]);
    assert!(other.read(&mut server) && desk.read(&mut server));
    assert_eq!(desk.names(), other.names());
    assert_eq!(desk.names(), ["Holidays", "Long", "Short", ADA]);
    // One changed there and one taken away there are so here; what a mailbox starts with follows.
    desk.starts_with(TEAM, "Long", "Long");
    desk.write(&mut server);
    other.read(&mut server);
    assert_eq!(other.starts(TEAM), pair("Long", "Long"));
    desk.sign("Short", "A.");
    desk.run("signature.remove", json!({"name": "Long"}));
    desk.write(&mut server);
    assert!(other.read(&mut server));
    assert_eq!(other.names(), ["Holidays", "Short", ADA]);
    assert_eq!((other.text("Short").as_deref(), other.starts(TEAM)), (Some("A."), pair("", "")));
    assert!(!other.write(&mut server) && !desk.write(&mut server), "in step");
    // Both changed the same one: the last to write has its own.
    desk.sign("Short", "Ada at the desk");
    other.sign("Short", "Ada elsewhere");
    desk.write(&mut server);
    other.write(&mut server);
    desk.read(&mut server);
    assert_eq!(desk.text("Short").as_deref(), Some("Ada elsewhere"));
}

#[test]
fn the_signatures_are_asked_for_only_when_they_changed() {
    let mut server = Server::default();
    let mut first = Window::new(&mut server);
    assert_eq!(server.asked, 0, "never kept: nothing to ask for");
    first.sign("Short", "Ada");
    first.write(&mut server);
    let mut next = Window::new(&mut server);
    let asked = server.asked;
    for _ in 0..3 {
        assert!(!next.read(&mut server), "nothing new");
    }
    assert_eq!(server.asked, asked);
    first.sign("Short", "A.");
    first.write(&mut server);
    assert!(next.read(&mut server));
    assert_eq!(next.text("Short").as_deref(), Some("A."));
}

#[test]
fn what_the_last_visit_left_in_this_browser_follows_the_server() {
    // Made in a visit of before the server kept them, they were in this browser's copy alone: they go up.
    let mut server = Server::default();
    let mut before = opens(COMPANY, None);
    before.sign("Short", "Ada");
    before.sign("Long", "Ada Byron");
    let mut here = opens(COMPANY, Some(before));
    here.read(&mut server);
    assert!(here.write(&mut server));
    assert_eq!(server.names(), ["Short", "Long"]);
    // One taken away elsewhere since is gone here too, and one changed elsewhere is as it was left there.
    let mut elsewhere = Window::new(&mut server);
    elsewhere.run("signature.remove", json!({"name": "Long"}));
    elsewhere.sign("Short", "A.");
    elsewhere.write(&mut server);
    let mut back = opens(COMPANY, Some(here));
    // (Made while the server hadn't answered yet: it stays, and goes up.)
    back.sign("Quick", "a");
    back.read(&mut server);
    assert_eq!(back.names(), ["Quick", "Short", ADA]);
    assert_eq!(back.text("Short").as_deref(), Some("A."));
    assert!(back.write(&mut server));
    assert_eq!(server.names(), ["Short", "Quick"]);
}

#[test]
fn a_server_that_keeps_none_is_never_sent_any() {
    let answer = json!({"list": [{"id": "singleton", "rules": null, "categories": null, "done": []}]});
    assert_eq!(heard(&answer, ADA), None);
    let mut window = opens(COMPANY, None);
    window.sign("Short", "Ada");
    assert_eq!(window.keeper.changes(&window.s.mailbox), Changes::default());
    assert_eq!(window.keeper.standing(&window.s.mailbox), Standing::NotKept);
}

#[test]
fn signatures_the_server_refuses_stay_in_the_window_and_are_tried_again_once_changed() {
    let mut server = Server { most: Some(1), ..Server::default() };
    let mut window = Window::new(&mut server);
    window.sign("Short", "Ada");
    window.write(&mut server);
    window.sign("Long", "Ada Byron");
    window.write(&mut server);
    assert_eq!(server.names(), ["Short"]);
    assert_eq!(window.keeper.standing(&window.s.mailbox), Standing::Refused);
    let written = server.written;
    assert!(!window.write(&mut server) && server.written == written, "not tried again as they are");
    window.read(&mut server);
    assert_eq!(window.names(), ["Long", "Short", ADA], "the person's work stays in front of them");
    window.run("signature.remove", json!({"name": "Short"}));
    assert_eq!(window.keeper.standing(&window.s.mailbox), Standing::Kept, "changed: they are to go up");
    assert!(window.write(&mut server));
    assert_eq!(server.names(), ["Long"]);
    assert_eq!(window.keeper.standing(&window.s.mailbox), Standing::Kept);
}

#[test]
fn a_choice_among_the_pages_signatures_is_kept_though_the_person_made_none() {
    let mut server = Server::default();
    let mut first = Window::new(&mut server);
    first.starts_with(ADA, ADA, "");
    assert!(first.write(&mut server));
    assert_eq!((server.signatures.is_none(), server.choices.len()), (true, 1), "no signature of hers");
    let mut next = Window::new(&mut server);
    assert_eq!(next.starts(ADA), pair(ADA, ""));
    assert!(!next.write(&mut server), "nothing to write: it is as the server has it");
    // The page's for both again: no choice any more, whatever the page hands over then.
    next.starts_with(ADA, ADA, ADA);
    next.write(&mut server);
    assert_eq!(server.choices[ADA], Value::Null);
    first.read(&mut server);
    assert_eq!(first.starts(ADA), pair(ADA, ADA));
}

#[test]
fn a_choice_of_a_signature_that_is_nowhere_is_the_pages() {
    let mut server = Server { signatures: Some(json!([])), ..Server::default() };
    server.choices.insert(ADA.into(), json!({"new": "Gone", "reply": ""}));
    let mut window = Window::new(&mut server);
    assert_eq!(window.starts(ADA), pair(ADA, ""));
    assert!(!window.write(&mut server), "and nothing is written for it");
    for _ in 0..2 {
        assert!(!window.read(&mut server), "nor put again at each reading: that would forget the window's undo");
    }
}

#[test]
fn an_answer_is_read_whatever_it_holds() {
    let odd = json!({"list": [{"id": "singleton", "signaturesState": "a", "signatureChoice": {"new": 3},
        "signatures": [{"name": " "}, 7, {"name": "Work", "text": "Ada"}, {"name": "WORK", "text": "Two of a name"}]}]});
    let said = heard(&odd, " Ada@Example.org ").unwrap();
    assert_eq!(said, Heard { state: Some("a".into()), list: None, choices: BTreeMap::from([(ADA.into(), Some(Default::default()))]) });
    let read = list(&odd).unwrap();
    assert_eq!(read.iter().map(|s| (s.name.as_str(), s.plain())).collect::<Vec<_>>(), [("Work", "Ada".to_string())]);
    assert_eq!(list(&json!({"list": [{"id": "singleton", "signatures": null}]})), None);
    assert_eq!(merge(&read, &[], &read), [], "taken away elsewhere");
}
