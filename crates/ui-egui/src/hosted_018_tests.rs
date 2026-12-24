// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): what of upstream's v0.17.0 to v0.19.0 a hosting page's tab offers, and
// //// Neoffice — what it doesn't.

//! A hosting page's tab keeps nothing between visits and its mailboxes are its server's: of what upstream's v0.17.0 to v0.19.0
//! bring, it offers no Sign nor Encrypt (#30), no delivery receipt, no saved search, no list in columns (#344) nor groups that
//! collapse (#929), no To-Do List, no sign-in applications, no default account to choose (#775), no start view (#1400) and no
//! bar over an Encrypted message it could never open; nor, of v0.19.0, a mailbox file kept encrypted, the Folders view (#2727),
//! unread messages marked by a bar (#2817), and what is a desktop's alone. Search Commands doesn't find them and the commands refuse whoever asks;
//! the program that keeps its mail offers them all.

#![allow(clippy::unwrap_used)]

use egui_kittest::Harness;
use mailcraft_engine::Session;
use mailcraft_engine::cmd::jmap_mail::apply_jmap_mail;
use mailcraft_engine::cmd::kept_here::{V018_REFUSED, V019_REFUSED};
use mailcraft_model::sync::{FolderListing, GraphFolder, GraphMessage, JmapMailResult, MessagePage, ServerMessage};
use mailcraft_model::{Address, Attachment, FolderKind, Id, Mailbox};
use serde_json::json;

use crate::{MailApp, Services};

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;
const ME: &str = "noor@lumen.example";

/// A tab with a mailbox of a hosting page (`hosted`), or the program that keeps its mail with two IMAP accounts.
fn app(hosted: bool) -> (MailApp, Id) {
    let mut session = Session::at(Mailbox::with_local_account("", ""), NOW, 0);
    let mut first = 0;
    for email in [ME, "team@lumen.example"] {
        let params = if hosted {
            json!({"email": email, "kind": "jmap", "jmap": {"session": "https://erp.example.org/jmap/session", "bearer": true}})
        } else {
            json!({"email": email, "incoming": {"host": "imap.lumen.example"}, "outgoing": {"host": "smtp.lumen.example", "port": 587, "security": "starttls"}})
        };
        let added = session.run("account.add", &params).unwrap();
        if first == 0 {
            first = added["id"].as_u64().unwrap();
        }
    }
    session.keeps_local = !hosted;
    let mut app = MailApp::new(session, Services { jmap_host_credentials: hosted, ..Services::default() });
    app.autosave = false;
    app.session.driver.set_auto_sync(false);
    (app, first)
}

fn window(app: MailApp) -> Harness<'static, MailApp> {
    let mut h = Harness::builder().with_accessibility_check(false).allow_missing_glyphs().with_size(egui::vec2(1400.0, 4000.0)).build_ui_state(
        |ui, app: &mut MailApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app,
    );
    h.run_steps(4);
    h
}

fn texts(shape: &egui::Shape, out: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(text) => out.push(text.galley.text().to_string()),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts(shape, out)),
        _ => {}
    }
}

/// The text of what the window shows now.
fn drawn(h: &Harness<'static, MailApp>) -> Vec<String> {
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        texts(&clipped.shape, &mut out);
    }
    out
}

/// Every command a tab's ribbon runs.
fn ribbon_commands(app: &MailApp, tab: &str) -> Vec<&'static str> {
    crate::ribbon::describe_tab(app, tab).items().filter_map(|item| item.command.as_ref().map(|(id, _)| *id)).collect()
}

#[test]
fn search_commands_finds_none_of_them_in_a_hosting_pages_tab() {
    for hosted in [true, false] {
        let (a, _) = app(hosted);
        let listed: Vec<String> = crate::dialogs::all_commands(&a).into_iter().map(|c| c.0).collect();
        let ids = V018_REFUSED.iter().map(|(id, _)| *id).chain(crate::host_later::V018_HOST_SIDE).chain(["compose.removeRecipients"]);
        let ids = ids.chain(V019_REFUSED.iter().map(|(id, _)| *id)).chain(crate::host_later::V019_NOT_HERE);
        for id in ids {
            assert!(crate::host_later::hidden(&a, id) == hosted, "{id} hidden (hosted: {hosted})");
            if hosted {
                assert!(!listed.iter().any(|l| l == id), "{id} listed");
            }
        }
    }
}

#[test]
fn the_engine_refuses_them_whoever_asks_in_a_hosting_pages_tab() {
    let (mut a, _) = app(true);
    for (id, why) in V018_REFUSED.iter().chain(V019_REFUSED) {
        let refused = a.session.run(id, &json!({})).unwrap_err().to_string();
        assert!(refused.contains(why), "{id}: {refused}");
    }
    assert!(a.execute("ui.startView", json!({"value": "last"})).is_err());
    // The program that keeps its mail takes them (and offers them in its ribbon).
    let (mut d, _) = app(false);
    assert!(d.execute("ui.startView", json!({"value": "last"})).is_ok());
    assert!(d.session.run("view.collapseAllGroups", &json!({})).is_ok());
}

/// Removing the program's data from this browser (v0.19.0) takes what upstream keeps there, not the copy of the mail this fork
/// keeps for a hosting page's tab: that tab doesn't offer it, and refuses it with nothing touched.
#[test]
fn removing_the_data_of_this_browser_is_not_offered_in_a_hosting_pages_tab() {
    struct Browser(std::sync::Arc<std::sync::atomic::AtomicBool>);
    impl crate::data_removal::DataWipe for Browser {
        fn erase(&self, _: Option<&std::path::Path>) -> crate::data_removal::WipeReport {
            self.0.store(true, std::sync::atomic::Ordering::SeqCst);
            crate::data_removal::WipeReport::default()
        }
        fn in_browser(&self) -> bool {
            true
        }
    }
    for hosted in [true, false] {
        let erased = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (mut a, _) = app(hosted);
        a.services.data_wipe = Some(Box::new(Browser(erased.clone())));
        a.execute("ui.backstage", json!({"value": true, "page": "info"})).unwrap();
        let mut h = window(a);
        h.run_steps(3);
        let seen = drawn(&h);
        assert_eq!(seen.iter().any(|text| text == "Data in this browser"), !hosted, "hosted: {hosted}: {seen:?}");
        if hosted {
            assert!(h.state_mut().run("ui.removeAllData", json!({"confirmed": true})).is_err());
            assert!(!erased.load(std::sync::atomic::Ordering::SeqCst), "nothing is erased");
        }
    }
}

/// Options, while a message is written: no Encrypt group, no delivery receipt; the read receipt stays.
#[test]
fn a_message_being_written_offers_no_signing_nor_delivery_receipt_in_a_hosting_pages_tab() {
    for hosted in [true, false] {
        let (mut a, account) = app(hosted);
        a.session.run("mail.new", &json!({"account": account})).unwrap();
        for tab in ["Message", "Options"] {
            let commands = ribbon_commands(&a, tab);
            for id in ["compose.sign", "compose.encrypt", "compose.deliveryReceipt"] {
                assert!(!hosted || !commands.contains(&id), "{tab}: {id}");
            }
            assert!(commands.contains(&"compose.readReceipt"), "{tab} (hosted: {hosted})");
        }
        let options = crate::ribbon::describe_tab(&a, "Options");
        assert_eq!(options.groups.iter().any(|g| g.title == "Encrypt"), !hosted, "Encrypt group (hosted: {hosted})");
        assert_eq!(ribbon_commands(&a, "Options").contains(&"compose.encrypt"), !hosted, "Encrypt (hosted: {hosted})");
    }
}

/// A message the server says is Encrypted: the page's mail run keeps no bytes to open it with, so no bar says it was
/// downloaded too early and no Check Again is offered; it shows as its server gives it.
#[test]
fn an_encrypted_message_has_no_bar_offering_what_cannot_be_done() {
    let (mut a, account) = app(true);
    let folders = vec![GraphFolder { id: "Min".into(), name: "INBOX".into(), kind: FolderKind::Inbox, ..Default::default() }];
    let listing = JmapMailResult { account, email: ME.into(), listing: Some(FolderListing { folders, complete: true }), ..Default::default() };
    apply_jmap_mail(&mut a.session, listing).unwrap();
    let mail = GraphMessage {
        server: ServerMessage { id: "E1".into(), folder: "Min".into(), read: Some(true), ..Default::default() },
        message_id: "<E1@mail.example.org>".into(),
        subject: "Sealed figures".into(),
        from: Address::new("Grace Hopper", "grace@example.org"),
        sent: NOW - 3_600,
        received: NOW - 3_600,
        ..Default::default()
    };
    let page = MessagePage { folder: "Min".into(), messages: vec![mail], afresh: true, ..Default::default() };
    apply_jmap_mail(&mut a.session, JmapMailResult { account, email: ME.into(), pages: vec![page], whole: true, ..Default::default() }).unwrap();
    let id = a.session.mailbox.messages.values().find(|m| m.subject == "Sealed figures").unwrap().id;
    let envelope = Attachment::new("smime.p7m", "application/pkcs7-mime", vec![1; 24]);
    a.session.mailbox.message_mut(id).unwrap().attachments = vec![envelope];
    a.session.run("mail.select", &json!({"id": id})).unwrap();
    assert!(matches!(a.session.decryption(id), mailcraft_engine::decrypt::Decryption::NoOriginal), "an Encrypted message with no bytes here");
    let mut h = window(a);
    h.run_steps(3);
    let seen = drawn(&h);
    assert!(seen.iter().any(|text| text.contains("Sealed figures")), "the message is on screen: {seen:?}");
    assert!(!seen.iter().any(|text| text == "Encrypted" || text == "Check Again"), "{seen:?}");
}

/// The windows v0.17.0 and v0.18.0 add or change that a hosting page's tab still opens (Senders, Message Details, Print) and the
/// ribbon of a message being written: nothing painted there names a computer, a device or Outlook.
#[test]
fn the_new_windows_name_no_computer_device_nor_outlook() {
    let (mut a, account) = app(true);
    let folders = vec![GraphFolder { id: "Min".into(), name: "INBOX".into(), kind: FolderKind::Inbox, ..Default::default() }];
    let listing = JmapMailResult { account, email: ME.into(), listing: Some(FolderListing { folders, complete: true }), ..Default::default() };
    apply_jmap_mail(&mut a.session, listing).unwrap();
    let mail = GraphMessage {
        server: ServerMessage { id: "E1".into(), folder: "Min".into(), read: Some(true), ..Default::default() },
        message_id: "<E1@mail.example.org>".into(),
        subject: "Weekly figures".into(),
        from: Address::new("Grace Hopper", "grace@example.org"),
        sent: NOW - 3_600,
        received: NOW - 3_600,
        ..Default::default()
    };
    let page = MessagePage { folder: "Min".into(), messages: vec![mail], afresh: true, ..Default::default() };
    apply_jmap_mail(&mut a.session, JmapMailResult { account, email: ME.into(), pages: vec![page], whole: true, ..Default::default() }).unwrap();
    let id = a.session.mailbox.messages.values().find(|m| m.subject == "Weekly figures").unwrap().id;
    a.session.run("mail.select", &json!({"id": id})).unwrap();
    let mut h = window(a);
    let mut found: Vec<String> = Vec::new();
    // Not fetched yet, and nothing to fetch it with here: what a command that needs it whole says of that.
    let refused = h.state_mut().run("mail.details", json!({"id": id}));
    h.run_steps(4);
    assert!(refused.is_err(), "{refused:?}");
    found.extend(drawn(&h).iter().filter(|text| names_a_computer(text)).map(|text| format!("not downloaded: {text}")));
    h.state_mut().session.mailbox.message_mut(id).unwrap().unfetched = false;
    for (at, command, params, shows) in [
        ("Senders", "ui.dialog", json!({"name": "senders"}), "grace@example.org"),
        ("Message Details", "mail.details", json!({"id": id}), "E1@mail.example.org"),
        ("Print", "ui.dialog", json!({"name": "print"}), "Weekly figures"),
    ] {
        // (`run`, as a button of the window does: it opens the window of what the command answers.)
        let opened = h.state_mut().run(command, params);
        h.run_steps(4);
        let seen = drawn(&h);
        assert!(seen.iter().any(|text| text.contains(shows)), "{at} shows {shows}: {opened:?} {seen:?}");
        found.extend(seen.iter().filter(|text| names_a_computer(text)).map(|text| format!("{at}: {text}")));
        h.state_mut().dialog = None;
        h.run_steps(2);
    }
    h.state_mut().execute("mail.new", json!({})).unwrap();
    h.run_steps(4);
    for tab in ["Message", "Insert", "Options", "Format Text", "Review"] {
        if h.state_mut().execute("ui.tab", json!({"tab": tab})).is_ok() {
            h.run_steps(4);
            found.extend(drawn(&h).iter().filter(|text| names_a_computer(text)).map(|text| format!("compose {tab}: {text}")));
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

/// The words a hosting page's tab never paints (`hosted_words_tests.rs`).
fn names_a_computer(text: &str) -> bool {
    let text = text.replace("Gmail, Outlook.com, Bluewin", "");
    ["computer", "Computer", "device", "Outlook"].iter().any(|word| text.contains(word))
}

/// v0.19.0's Highlight Unread and Folders view: the list keeps the design system's look whatever was chosen, and neither the ribbon
/// nor File names what the tab doesn't do.
#[test]
fn the_view_tab_and_file_offer_none_of_v0_19_0s_own_looks_in_a_hosting_pages_tab() {
    for hosted in [true, false] {
        let (a, _) = app(hosted);
        for id in ["view.highlightUnread", "view.folders"] {
            assert!(!hosted || !ribbon_commands(&a, "View").contains(&id), "{id}");
        }
        assert_eq!(ribbon_commands(&a, "View").contains(&"view.highlightUnread"), !hosted, "Highlight Unread (hosted: {hosted})");
    }
    let (mut a, _) = app(true);
    a.session.prefs.highlight_unread = true;
    let mut h = window(a);
    assert!(h.state().hit.rect("module", 5).is_none(), "no Folders button");
    let mut found: Vec<String> = Vec::new();
    for page in ["info", "open", "options", "about"] {
        if h.state_mut().execute("ui.backstage", json!({"value": true, "page": page})).is_ok() {
            h.run_steps(4);
            let wrong =
                |text: &&String| ["Dock", "recovery key", "Encrypt This Mailbox"].iter().any(|word| text.contains(word)) || *text == "Encryption";
            found.extend(drawn(&h).iter().filter(wrong).map(|text| format!("File, {page}: {text}")));
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}
