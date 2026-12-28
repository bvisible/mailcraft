// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent)
//! The Blocked Senders of a JMAP account sort what a run brings, and the mail that came before the lists did.

use mailcraft_model::sync::{FolderListing, GraphFolder, GraphMessage, JmapMailResult, MessagePage, ServerMessage};
use mailcraft_model::{Address, FolderKind, Id, JunkList};
use serde_json::json;

use super::jmap_mail::apply_jmap_mail;
use super::junk_hosted::{DAYS, after_lists};
use crate::Session;

const ME: &str = "ada@example.org";
const DAY: i64 = 86_400;

/// A session with one JMAP account, its Inbox and its Junk E-mail listed; the account's id.
fn session() -> (Session, Id) {
    let mut s = Session::empty();
    s.jmap_runs = true;
    let jmap = json!({"session": "https://mail.example.org/jmap/session", "bearer": true});
    let added = s.run("account.add", &json!({"email": ME, "kind": "jmap", "jmap": jmap})).unwrap();
    let account = added["id"].as_u64().unwrap();
    let folder = |id: &str, name: &str, kind| GraphFolder { id: id.into(), name: name.into(), kind, ..Default::default() };
    let folders = vec![folder("Min", "INBOX", FolderKind::Inbox), folder("Mju", "Junk", FolderKind::Junk)];
    let listing = Some(FolderListing { folders, complete: true });
    apply_jmap_mail(&mut s, JmapMailResult { account, email: ME.into(), listing, whole: true, ..Default::default() }).unwrap();
    (s, account)
}

/// A message of `from`, received `days` ago.
fn mail(s: &Session, id: &str, from: &str, days: i64, read: bool) -> GraphMessage {
    let received = s.now() - days * DAY;
    GraphMessage {
        server: ServerMessage { id: id.into(), read: Some(read), ..Default::default() },
        message_id: format!("<{id}@x>"),
        subject: id.into(),
        from: Address { name: String::new(), email: from.into() },
        sent: received,
        received,
        ..Default::default()
    }
}

fn run(s: &mut Session, account: Id, messages: Vec<GraphMessage>) {
    let pages = vec![MessagePage { folder: "Min".into(), messages, afresh: false, ..Default::default() }];
    apply_jmap_mail(s, JmapMailResult { account, email: ME.into(), pages, whole: true, ..Default::default() }).unwrap();
}

/// The subjects of what lies in the folder of this kind.
fn lying(s: &Session, account: Id, kind: FolderKind) -> Vec<String> {
    let folder = s.mailbox.folder_of_kind(account, kind).unwrap();
    let mut out: Vec<String> = s.mailbox.messages_in(folder).map(|m| m.subject.clone()).collect();
    out.sort();
    out
}

fn block(s: &mut Session, account: Id, entry: &str) {
    s.mailbox.junk_lists_mut(account).add(JunkList::Blocked, entry);
}

#[test]
fn a_blocked_domain_s_next_message_goes_to_junk_as_it_comes() {
    let (mut s, account) = session();
    block(&mut s, account, "@*.promo.example");
    let came = vec![
        mail(&s, "offer", "promo-78@mail.promo.example", 0, false),
        mail(&s, "alike", "news@mypromo.example", 0, false),
        mail(&s, "friend", "grace@example.org", 0, false),
    ];
    run(&mut s, account, came);
    assert_eq!(lying(&s, account, FolderKind::Junk), ["offer"]);
    assert_eq!(lying(&s, account, FolderKind::Inbox), ["alike", "friend"]);
    // The move waits to go up to the server, which still lists the message in the Inbox: it isn't brought back.
    let (changes, _) = super::jmap_up::message_changes(&s, account, 10);
    assert_eq!(changes.len(), 1);
    let again = vec![mail(&s, "offer", "promo-78@mail.promo.example", 0, false)];
    run(&mut s, account, again);
    assert_eq!(lying(&s, account, FolderKind::Junk), ["offer"]);
}

#[test]
fn what_was_read_or_is_old_stays_where_it_is() {
    let (mut s, account) = session();
    block(&mut s, account, "promo@promo.example");
    let came = vec![
        mail(&s, "read", "promo@promo.example", 1, true),
        mail(&s, "old", "promo@promo.example", DAYS + 1, false),
        mail(&s, "new", "Promo@Promo.example", 1, false),
    ];
    run(&mut s, account, came);
    assert_eq!(lying(&s, account, FolderKind::Junk), ["new"]);
    assert_eq!(lying(&s, account, FolderKind::Inbox), ["old", "read"]);
}

#[test]
fn a_message_that_stayed_is_not_tried_at_every_run() {
    let (mut s, account) = session();
    let first = vec![mail(&s, "offer", "promo@promo.example", 0, false)];
    run(&mut s, account, first);
    // Blocked since, its messages left there (as a server that refused the move leaves them).
    block(&mut s, account, "promo@promo.example");
    let other = vec![mail(&s, "friend", "grace@example.org", 0, false)];
    run(&mut s, account, other);
    assert_eq!(lying(&s, account, FolderKind::Inbox), ["friend", "offer"]);
    // The lists come from the server after the mail: it is sorted then.
    let now = s.now();
    assert_eq!(after_lists(&mut s.mailbox, account, now), 1);
    assert_eq!(lying(&s, account, FolderKind::Junk), ["offer"]);
}

#[test]
fn a_safe_sender_or_an_account_without_junk_is_left_alone() {
    let (mut s, account) = session();
    block(&mut s, account, "@*.promo.example");
    // On both lists: safe, as everywhere else.
    s.mailbox.junk_lists_mut(account).safe.push("ada@promo.example".into());
    let came = vec![mail(&s, "safe", "ada@promo.example", 0, false)];
    run(&mut s, account, came);
    assert_eq!(lying(&s, account, FolderKind::Inbox), ["safe"]);
    // An account that isn't there: nothing, and no panic.
    let now = s.now();
    assert_eq!(after_lists(&mut s.mailbox, 9_999, now), 0);
}
