// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the lists the side menu gathers from every mailbox (gathered.rs), and
// //// Neoffice — upstream's All Accounts in a hosting page's tab, which that menu offers too.
//! The flagged mail of every mailbox is one list, without what is in Deleted Items or Junk Email; « Plus tard » is every mailbox's.
//! A folder picked leaves it, as does All Inboxes; Mark All as Read there takes what it lists alone; and a folder command that names
//! no folder is refused, as in All Accounts.

use mailcraft_model::{Account, AccountKind, FlagStatus, FolderKind, Id, Message};
use serde_json::json;

use crate::gathered::Gathered;
use crate::{Filter, Session};

const NOW: i64 = 1_791_993_600;

/// Two mailboxes of the person's in a hosting page's tab, with nothing in them but what a test puts there.
fn session() -> (Session, Id, Id) {
    let mut mb = mailcraft_model::Mailbox::default();
    let mut account =
        |email: &str| mb.add_account(Account { kind: AccountKind::Jmap, email: email.into(), name: email.into(), ..Default::default() });
    let (ada, team) = (account("ada@example.org"), account("team@example.org"));
    let mut s = Session::at(mb, NOW, 0);
    s.keeps_local = false;
    (s, ada, team)
}

fn folder(s: &Session, account: Id, kind: FolderKind) -> Id {
    s.mailbox.folder_of_kind(account, kind).unwrap()
}

fn put(s: &mut Session, folder: Id, subject: &str, flagged: bool) -> Id {
    let flag = if flagged { FlagStatus::Flagged } else { FlagStatus::None };
    let m = Message { folder, subject: subject.into(), date: NOW - 60, received: NOW - 60, flag, ..Default::default() };
    s.mailbox.add_message(m).unwrap()
}

fn subjects(s: &mut Session) -> Vec<String> {
    let mut out: Vec<String> = s.rows().iter().filter_map(|r| s.mailbox.message(r.id)).map(|m| m.subject.clone()).collect();
    out.sort();
    out
}

#[test]
fn the_flagged_mail_of_every_mailbox_is_one_list_without_what_was_thrown_away() {
    let (mut s, ada, team) = session();
    let places = [
        (ada, FolderKind::Inbox, "in Ada's Inbox", true),
        (ada, FolderKind::Inbox, "not flagged", false),
        (team, FolderKind::Archive, "in the team's Archive", true),
        (team, FolderKind::Deleted, "thrown away", true),
        (ada, FolderKind::Junk, "junk", true),
    ];
    for (account, kind, subject, flagged) in places {
        let f = folder(&s, account, kind);
        put(&mut s, f, subject, flagged);
    }
    crate::gathered::pins_as_flags(&mut s.mailbox);
    s.view.filter = Filter::Main;
    let answer = s.run("view.gathered", &json!({"value": "flagged"})).unwrap();
    assert_eq!(answer["messages"], json!(2));
    assert_eq!(subjects(&mut s), ["in Ada's Inbox", "in the team's Archive"]);
    assert_eq!((s.gathered(), s.view.filter), (Some(Gathered::Flagged), Filter::All));
    // The folder that stands in view is no Inbox: nothing of an Inbox's is offered over it.
    assert_ne!(s.mailbox.folder(s.view.folder).unwrap().kind, FolderKind::Inbox);
    // Under their days, not all under one heading that says the list's name again: every one of them is pinned.
    let headings: Vec<String> = s.rows().iter().filter_map(|r| r.group.clone()).collect();
    assert_eq!(headings, ["Today"]);
    // Counted again when a flag goes.
    let gone = s.rows()[0].id;
    s.run("mail.clearFlag", &json!({"ids": [gone]})).unwrap();
    assert_eq!(s.gathered_count(Gathered::Flagged), 1);
}

#[test]
fn a_folder_or_all_inboxes_leaves_a_gathered_list_even_the_folder_it_was_opened_on() {
    let (mut s, ada, _) = session();
    let inbox = folder(&s, ada, FolderKind::Inbox);
    put(&mut s, inbox, "flagged", true);
    s.run("view.gathered", &json!({"value": "flagged"})).unwrap();
    let anchor = s.view.folder;
    s.run("folder.select", &json!({"id": anchor})).unwrap();
    assert!(s.gathered().is_none() && subjects(&mut s).is_empty(), "the Archive itself, which is empty");
    s.run("view.gathered", &json!({"value": "flagged"})).unwrap();
    s.run("view.allInboxes", &json!({})).unwrap();
    assert!(s.gathered().is_none() && s.all_inboxes().is_some());
    s.run("view.gathered", &json!({"value": "flagged"})).unwrap();
    s.run("view.allAccounts", &json!({"kind": "sent"})).unwrap();
    assert!(s.gathered().is_none() && crate::unified::of(&s) == Some(FolderKind::Sent));
    s.run("view.allInboxes", &json!({})).unwrap();
    assert!(crate::unified::of(&s).is_none() && s.all_inboxes().is_some());
}

#[test]
fn mark_all_as_read_takes_what_is_listed_alone_and_a_folder_command_without_a_folder_is_refused() {
    let (mut s, ada, _) = session();
    let inbox = folder(&s, ada, FolderKind::Inbox);
    let (flagged, other) = (put(&mut s, inbox, "flagged", true), put(&mut s, inbox, "other", false));
    s.run("view.gathered", &json!({"value": "flagged"})).unwrap();
    assert_eq!(s.run("mail.markAllRead", &json!({})).unwrap()["changed"], json!(1));
    assert!(s.mailbox.message(flagged).unwrap().read && !s.mailbox.message(other).unwrap().read);
    assert!(s.run("folder.delete", &json!({})).is_err());
}

#[test]
fn put_away_is_every_mailboxs_and_nothing_where_none_keeps_it() {
    let (mut s, ada, team) = session();
    assert!(s.run("view.gathered", &json!({"value": "snoozed"})).is_err(), "no mailbox has the folder yet");
    for (account, subject) in [(ada, "Ada's"), (team, "the team's")] {
        let later = s.mailbox.add_folder(account, None, "Plus tard").unwrap();
        s.mailbox.accounts.iter_mut().find(|a| a.id == account).unwrap().snoozed_folder = Some(later);
        put(&mut s, later, subject, false);
    }
    s.run("view.gathered", &json!({"value": "snoozed"})).unwrap();
    assert_eq!(subjects(&mut s), ["Ada's", "the team's"]);
    assert_eq!(s.gathered_count(Gathered::Snoozed), 2);
}

#[test]
fn a_hosting_pages_tab_gathers_a_folder_of_a_kind_junk_included_and_the_desktop_none_of_ours() {
    let (mut s, ada, team) = session();
    for (account, subject) in [(ada, "one"), (team, "two")] {
        let f = folder(&s, account, FolderKind::Junk);
        put(&mut s, f, subject, false);
    }
    s.run("view.allAccounts", &json!({"kind": "junk"})).unwrap();
    assert_eq!(subjects(&mut s), ["one", "two"]);
    s.keeps_local = true;
    assert!(s.run("view.allAccounts", &json!({"kind": "junk"})).is_err());
    assert!(s.run("view.gathered", &json!({"value": "flagged"})).is_err());
}

/// A list of several mailboxes is read where it looks: each account's folder of the kind, and for the flagged mail the folders that
/// have some; a folder alone in view adds nothing.
#[test]
fn a_run_of_an_account_reads_its_folders_that_the_list_in_view_looks_in() {
    let (mut s, ada, team) = session();
    let (sent, archive) = (folder(&s, team, FolderKind::Sent), folder(&s, team, FolderKind::Archive));
    put(&mut s, archive, "flagged", true);
    put(&mut s, sent, "sent", false);
    let ada_sent = folder(&s, ada, FolderKind::Sent);
    s.run("folder.select", &json!({"id": ada_sent})).unwrap();
    assert!(s.folders_beside(ada).is_empty() && s.folders_beside(team).is_empty());
    s.run("view.allAccounts", &json!({"kind": "sent"})).unwrap();
    assert_eq!((s.folders_beside(ada), s.folders_beside(team)), (vec![ada_sent], vec![sent]));
    s.run("view.gathered", &json!({"value": "flagged"})).unwrap();
    assert_eq!((s.folders_beside(ada), s.folders_beside(team)), (vec![], vec![archive]));
}

/// One pin in a hosting page's tab: a message pinned is flagged, one its server says is flagged comes to the top, and the program
/// that keeps its mail has upstream's two.
#[test]
fn what_is_flagged_is_what_is_pinned_in_a_hosting_pages_tab() {
    let (mut s, ada, _) = session();
    let inbox = folder(&s, ada, FolderKind::Inbox);
    let (a, b) = (put(&mut s, inbox, "a", false), put(&mut s, inbox, "b", false));
    s.run("folder.select", &json!({"id": inbox})).unwrap();
    let state = |s: &mut Session, id: Id| s.mailbox.message(id).map(|m| (m.pinned, m.flag == FlagStatus::Flagged)).unwrap();
    s.run("mail.flag", &json!({"ids": [b]})).unwrap();
    assert_eq!((state(&mut s, a), state(&mut s, b)), ((false, false), (true, true)));
    s.run("edit.undo", &json!({})).unwrap();
    assert_eq!(state(&mut s, b), (false, false), "one step, undone whole");
    // As a server's answer leaves it: flagged there, and the next change of the mailbox pins it.
    s.mailbox.message_mut(b).unwrap().flag = FlagStatus::Flagged;
    s.run("mail.markRead", &json!({"ids": [a]})).unwrap();
    assert_eq!(state(&mut s, b), (true, true));
    assert_eq!(s.rows()[0].id, b, "on top");
    s.run("mail.pin", &json!({"ids": [a]})).unwrap();
    s.run("mail.clearFlag", &json!({"ids": [b]})).unwrap();
    assert_eq!((state(&mut s, a), state(&mut s, b)), ((true, true), (false, false)));
    s.run("mail.pin", &json!({"ids": [a]})).unwrap();
    assert_eq!(state(&mut s, a), (false, false));
    s.keeps_local = true;
    s.run("mail.pin", &json!({"ids": [a]})).unwrap();
    assert_eq!(state(&mut s, a), (true, false));
}
