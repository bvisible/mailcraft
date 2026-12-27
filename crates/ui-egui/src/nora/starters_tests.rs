// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the tests of what Nora's pane offers to ask (starters.rs).
use egui_kittest::kittest::Queryable as _;
use serde_json::{Value, json};

use super::super::testing::{Calls, page};
use super::{named_in, request};
use crate::MailApp;

#[test]
fn a_person_is_greeted_by_the_name_their_address_has_and_a_team_is_not() {
    let named = |shown: &str, address: &str| named_in(shown, address);
    assert_eq!(named("Ada Lovelace", "ada@example.org").as_deref(), Some("Ada"));
    assert_eq!(named("Éloïse Martin", "eloise.martin@example.org").as_deref(), Some("Éloïse"));
    assert_eq!(named("Zoé Keller", "keller@example.org").as_deref(), Some("Zoé"));
    // A box of a team, a name that is an address, one word, nothing at all.
    for (shown, address) in
        [("Atelier Nord", "info@nord.example"), ("info@nord.example", "info@nord.example"), ("Info", "info@nord.example"), ("", "")]
    {
        assert_eq!(named(shown, address), None, "{shown}");
    }
}

#[test]
fn a_message_can_be_summed_up_three_ways_and_no_other() {
    assert!(["short", "detailed", "actions"].iter().all(|about| request(about).is_some()));
    assert!(request("").is_none() && request("delete").is_none());
}

type Window = egui_kittest::Harness<'static, MailApp>;

/// A hosting page's tab with Nora's pane open, as [`page`] has it, once `with` prepared it.
fn window(with: impl Fn(&mut MailApp)) -> (Window, Calls) {
    let (mut app, calls, _) = page(true);
    app.session.keeps_local = false;
    app.execute("folder.select", json!({"kind": "inbox"})).unwrap();
    with(&mut app);
    app.run("ui.noraAssistant", json!({"open": true})).unwrap();
    let mut h = egui_kittest::Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 900.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, app: &mut MailApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
    h.run_steps(4);
    // (The sample's reminders are due, and their window would lie over the pane.)
    let _ = h.state_mut().execute("ui.dismissReminder", json!({"all": true}));
    h.run_steps(3);
    (h, calls)
}

fn asked(calls: &Calls) -> Vec<Value> {
    let kept = calls.0.borrow();
    kept.iter().filter(|(call, _)| call.method == "nora.api.chat.start_or_resume_thread").map(|(call, _)| call.args.clone()).collect()
}

#[test]
fn her_pane_offers_three_questions_about_what_is_open_and_a_click_asks_one() {
    // The mailbox, nothing being read.
    let (mut h, calls) = window(|app| {
        app.execute("view.readingPane", json!({"value": "over"})).unwrap();
    });
    for title in ["What came in since yesterday?", "Who is waiting for my reply?", "Who hasn't answered me yet?"] {
        assert!(h.query_by_label(title).is_some(), "{title}");
    }
    assert!(asked(&calls).is_empty(), "nothing is asked before a click");
    // The recipes are folded, and there once asked for.
    assert!(h.query_by_label("Morning summary").is_none());
    h.get_by_label("More ideas").click();
    h.run_steps(3);
    assert!(h.query_by_label("Morning summary").is_some());
    // A message being read.
    let (mut h, calls) = window(|app| {
        app.execute("view.readingPane", json!({"value": "right"})).unwrap();
    });
    assert!(h.state().session.sel.focus().is_some(), "a message is read");
    assert!(h.query_by_label("Prepare my reply to this message.").is_some());
    h.get_by_label("Summarize this message in three lines.").click();
    h.run_steps(4);
    let sent = asked(&calls);
    assert_eq!(sent.len(), 1, "asked once");
    assert_eq!(sent[0]["message"], "Summarize this message in three lines.");
    assert!(h.query_by_label("Try asking me:").is_none(), "the conversation has begun");
    // The calendar.
    let (h, _) = window(|app| {
        app.run("view.calendar", json!({})).unwrap();
    });
    assert!(h.query_by_label("What do I have today?").is_some() && h.query_by_label("Who is waiting for my reply?").is_none());
}
