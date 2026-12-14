// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): a table pasted or reopened in a hosting page's tab, held to GHSA-f55q-xcgx-8vpx.
//! What the reading pane leaves out of a table never shows in, nor goes out with, a message written in a hosting page's tab
//! (a JMAP account, nothing kept between visits): a table pasted into the body (the browser's paste hands its HTML to
//! `edit.paste`, `apps/mailcraft-web/src/paste.rs`), the message saved as a draft and opened again, and what is then sent;
//! and a draft whose own table (`data-mailcraft-grid`) hides words, opened from Drafts and sent.
//!
//! The people and addresses are invented.

use mailcraft_model::sync::ServerMessage;
use mailcraft_model::{Address, FolderKind, Id, Message, ServerFolder};
use serde_json::{Value, json};

use crate::Session;

const ME: &str = "avery@lumen.example";

/// Tables whose word `SECRET` is only ever where the reading pane hides it, beside words it shows.
const TABLES: [&str; 4] = [
    "<table><tr><td>shown <div hidden></tbody>SECRET</div> after</td></tr></table>",
    "<table><tr><td>shown <div style=\"display:none\"></thead>SECRET</div> after</td></tr></table>",
    "<table><tr><td><div hidden></tbody><a href=\"https://example.org/SECRET\"></td>visible</a></tr></table>",
    "<table><td></tbody><a href=\"https://example.org/SECRET\"><table style=\"display:none\" role=\"presentation\"><table></table></table></tr>&nbsp;<a href=\"https://example.org/ok\">visible</a>",
];

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.run(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A hosting page's tab with a JMAP account; the account's id.
fn hosted() -> (Session, Id) {
    let mut s = Session::empty();
    s.jmap_runs = true;
    s.keeps_local = false;
    let account = run(
        &mut s,
        "account.add",
        json!({"email": ME, "displayName": "Avery Quinn", "kind": "jmap", "jmap": {"session": "https://mail.example.org/jmap/session", "bearer": true}}),
    )["id"]
        .as_u64()
        .unwrap();
    (s, account)
}

/// Whether the reading pane shows `SECRET` of `html` (and that it shows something of it).
fn pane_shows(html: &str) -> bool {
    let shown = mailcraft_html::blocks_to_text(&mailcraft_html::parse(html));
    assert!(shown.contains("shown") || shown.contains("visible"), "{html}: {shown}");
    shown.contains("SECRET")
}

/// Everything of the message being written: its text, its links, its tables, as the model holds them.
fn written(s: &Session) -> String {
    let c = s.compose.as_ref().unwrap();
    format!("{:?}", c.body)
}

/// Everything a message carries, text and HTML.
fn carried(s: &Session, id: Id) -> String {
    let body = &s.mailbox.message(id).unwrap().body;
    format!("{}\n{}", body.text, body.html.as_deref().unwrap_or(""))
}

#[test]
fn a_pasted_tables_hidden_words_never_show_nor_go_out_from_a_hosted_message() {
    for table in TABLES {
        assert!(!pane_shows(table), "{table}: the pane leaves it out");
        let (mut s, _) = hosted();
        run(&mut s, "mail.new", json!({"to": "maya@example.org", "subject": "Figures"}));
        run(&mut s, "edit.paste", json!({"html": table, "text": "visible"}));
        assert!(!written(&s).contains("SECRET"), "{table}, as it is pasted: {}", written(&s));
        // Saved as a draft, put away and opened again.
        let draft = run(&mut s, "compose.saveDraft", json!({}))["draft"].as_u64().unwrap();
        assert!(!carried(&s, draft).contains("SECRET"), "{table}, the draft: {}", carried(&s, draft));
        s.compose = None;
        run(&mut s, "mail.editDraft", json!({"id": draft}));
        assert!(!written(&s).contains("SECRET"), "{table}, the draft again: {}", written(&s));
        let sent = run(&mut s, "compose.send", json!({"confirmed": true}))["id"].as_u64().unwrap();
        assert!(!carried(&s, sent).contains("SECRET"), "{table}, as it goes: {}", carried(&s, sent));
    }
}

#[test]
fn a_drafts_own_table_hiding_words_never_shows_them_once_opened_again_nor_sends_them() {
    for table in TABLES {
        let (mut s, account) = hosted();
        let drafts = s.mailbox.folder_of_kind(account, FolderKind::Drafts).unwrap();
        s.mailbox.folder_mut(drafts).unwrap().server = Some(ServerFolder { id: "Mdr".into(), name: "Drafts".into(), ..Default::default() });
        let own = table.replace("<table", "<table data-mailcraft-grid=\"1\"");
        let html = format!("<html><body><p>Hello Maya,</p>{own}</body></html>");
        let m = Message {
            account,
            folder: drafts,
            draft: true,
            message_id: "draft-1@lumen.example".into(),
            from: Address::new("Avery Quinn", ME),
            to: vec![Address::new("Maya", "maya@example.org")],
            subject: "Figures".into(),
            date: 1_791_000_000,
            server: Some(ServerMessage { id: "D1".into(), folder: "Mdr".into(), read: Some(true), ..Default::default() }),
            body: mailcraft_model::Body { text: "Hello Maya,".into(), html: Some(html) },
            ..Default::default()
        };
        let id = s.mailbox.add_message(m).unwrap();
        run(&mut s, "mail.editDraft", json!({"id": id}));
        assert!(written(&s).contains("Hello Maya"), "{own}: {}", written(&s));
        assert!(!written(&s).contains("SECRET"), "{own}, the draft opened: {}", written(&s));
        let sent = run(&mut s, "compose.send", json!({"confirmed": true}))["id"].as_u64().unwrap();
        assert!(!carried(&s, sent).contains("SECRET"), "{own}, as it goes: {}", carried(&s, sent));
    }
}

/// A spreadsheet's table, with nothing hidden in it, is pasted with its words.
#[test]
fn a_pasted_table_with_nothing_hidden_keeps_its_words() {
    let (mut s, _) = hosted();
    run(&mut s, "mail.new", json!({"to": "maya@example.org", "subject": "Figures"}));
    run(&mut s, "edit.paste", json!({"html": "<table><tr><td>alpha</td><td>beta</td></tr><tr><td>gamma</td><td>delta</td></tr></table>"}));
    for word in ["alpha", "beta", "gamma", "delta"] {
        assert!(written(&s).contains(word), "{word}: {}", written(&s));
    }
}
