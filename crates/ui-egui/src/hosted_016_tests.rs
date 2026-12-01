// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): what of upstream's v0.16.0 a hosting page's tab offers, and what it doesn't.

//! A hosting page's tab keeps nothing between visits and its mailboxes are its server's: of what upstream's v0.16.0 brings, it
//! offers no contacts folder nor Move to Contacts Folder (#1917), no All Accounts beside « Toutes les boîtes » (#625), no spelling
//! of the one US English dictionary nor F7 (#1797), no Classic Light (#1203), no clock to choose that would not be kept (#1800),
//! no wait before sending over 30 seconds (#1799), no signature from a file (#1878), nothing of the mailbox kept in the browser
//! (GHSA-v5j8) and no UCS Labs logo (#1959). Search Commands doesn't find them and the commands refuse whoever asks; the program
//! that keeps its mail offers them all.

#![allow(clippy::unwrap_used)]

use egui_kittest::Harness;
use mailcraft_engine::Session;
use mailcraft_model::Mailbox;
use serde_json::{Value, json};

use crate::{MailApp, Services};

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;

/// A tab with two mailboxes of a hosting page (`hosted`), or the program that keeps its mail with two IMAP accounts.
fn app(hosted: bool) -> MailApp {
    let mut session = Session::at(Mailbox::with_local_account("", ""), NOW, 0);
    for email in ["noor@lumen.example", "team@lumen.example"] {
        let params = if hosted {
            json!({"email": email, "kind": "jmap", "jmap": {"session": "https://erp.example.org/jmap/session", "bearer": true}})
        } else {
            json!({"email": email, "incoming": {"host": "imap.lumen.example"}, "outgoing": {"host": "smtp.lumen.example", "port": 587, "security": "starttls"}})
        };
        session.run("account.add", &params).unwrap();
    }
    session.keeps_local = !hosted;
    let mut app = MailApp::new(session, Services { jmap_host_credentials: hosted, ..Services::default() });
    app.autosave = false;
    app.session.driver.set_auto_sync(false);
    app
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

fn run(h: &mut Harness<'static, MailApp>, command: &str, params: Value) {
    let _ = h.state_mut().execute(command, params);
    h.run_steps(4);
}

const NOT_HERE: [&str; 9] = [
    "people.moveToFolder",
    "view.peopleFolder",
    "view.allAccounts",
    "review.spelling",
    "compose.replaceSubject",
    "ui.replaceStoredMailbox",
    "ui.downloadStoredMailbox",
    "ui.signatureFile",
    "ui.spelling",
];

#[test]
fn search_commands_finds_none_of_them_in_a_hosting_pages_tab() {
    for hosted in [true, false] {
        let a = app(hosted);
        let listed: Vec<String> = crate::dialogs::all_commands(&a).into_iter().map(|c| c.0).collect();
        for id in NOT_HERE {
            assert!(crate::host_later::hidden(&a, id) == hosted, "{id} hidden (hosted: {hosted})");
            if hosted {
                assert!(!listed.iter().any(|l| l == id), "{id} listed");
            }
        }
    }
}

#[test]
fn the_engine_refuses_them_whoever_asks_in_a_hosting_pages_tab() {
    let mut a = app(true);
    for (id, params) in [
        ("people.moveToFolder", json!({"ids": [1], "folder": 0})),
        ("view.peopleFolder", json!({"value": 1})),
        ("view.allAccounts", json!({"kind": "inbox"})),
        ("review.spelling", json!({})),
    ] {
        let refused = a.session.run(id, &params).unwrap_err().to_string();
        assert!(refused.contains("This page"), "{id}: {refused}");
    }
    // A wait before sending of 30 seconds at most: a message waiting longer would stay in a closed tab.
    for seconds in [0, 5, 10, 15, 20, 30] {
        assert!(a.session.run("sync.waitBeforeSending", &json!({"seconds": seconds})).is_ok(), "{seconds}");
    }
    for seconds in [60, 120] {
        let refused = a.session.run("sync.waitBeforeSending", &json!({"seconds": seconds})).unwrap_err().to_string();
        assert!(refused.contains("30 seconds"), "{seconds}: {refused}");
    }
    assert_eq!(a.session.prefs.undo_send(), 30);
    // No Classic Light: the page's look is the page's.
    assert!(a.execute("ui.theme", json!({"value": "classicLight"})).is_err());
    assert!(a.execute("ui.theme", json!({"value": "dark"})).is_ok());
    // Nothing of a mailbox kept in the browser.
    assert!(!a.enabled("ui.replaceStoredMailbox") && !a.enabled("ui.downloadStoredMailbox"));
    // The program that keeps its mail takes them.
    let mut d = app(false);
    assert!(d.session.run("sync.waitBeforeSending", &json!({"seconds": 120})).is_ok());
    assert!(d.execute("ui.theme", json!({"value": "classicLight"})).is_ok());
    assert!(d.session.run("view.allAccounts", &json!({"kind": "inbox"})).is_ok());
}

/// File › Options and About, and the folder pane with two mailboxes, as they are drawn.
#[test]
fn options_about_and_the_folder_pane_offer_none_of_them_in_a_hosting_pages_tab() {
    for hosted in [true, false] {
        let mut h = window(app(hosted));
        let pane = drawn(&h);
        assert_eq!(pane.iter().any(|text| text == "All Accounts"), !hosted, "All Accounts (hosted: {hosted}): {pane:?}");
        run(&mut h, "ui.backstage", json!({"value": true, "page": "options"}));
        let options = drawn(&h);
        assert_eq!(options.iter().any(|text| text == "Clock"), !hosted, "Clock (hosted: {hosted})");
        assert_eq!(options.iter().any(|text| text == "Spelling"), !hosted, "Spelling (hosted: {hosted})");
        assert!(!options.iter().any(|text| text.contains("UCS Labs") && text.contains("Made by")), "{options:?}");
        run(&mut h, "ui.backstage", json!({"value": true, "page": "about"}));
        let about = drawn(&h);
        assert!(!about.iter().any(|text| text == "Made by UCS Labs"), "{about:?}");
        run(&mut h, "ui.backstage", json!({"value": false}));
        // People's ribbon: no Move to Contacts Folder there.
        run(&mut h, "view.people", json!({}));
        let tab = crate::ribbon::describe_tab(h.state(), "Home");
        let moves = tab.items().any(|item| item.command.as_ref().is_some_and(|(id, _)| *id == "people.moveToFolder"));
        assert_eq!(moves, !hosted, "Move to Contacts Folder (hosted: {hosted})");
    }
}
