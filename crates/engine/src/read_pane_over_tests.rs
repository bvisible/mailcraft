// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the reading pane over the list (`Pane::Over`).
//! The pane that comes over the list when a message is selected reads as the one at the right does: selecting marks the message
//! read, a view of the list that has a pane on keeps it where it was, and the command takes it and refuses what is no pane.
use mailcraft_time::{Date, DateTime};
use serde_json::{Value, json};

use crate::session::Pane;
use crate::*;

fn now() -> i64 {
    DateTime::new(Date::new(2026, 12, 15).unwrap(), 16, 0, 0).unwrap().to_timestamp(0)
}

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.run(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A session with the pane as given, and an unread message in the list.
fn with(pane: Pane) -> (Session, mailcraft_model::Id) {
    let mut s = Session::at(sample::mailbox(now(), 0), now(), 0);
    s.view.reading_pane = pane;
    let id = s.rows().iter().map(|r| r.id).find(|id| s.mailbox.message(*id).is_some_and(|m| !m.read && !m.draft)).unwrap();
    (s, id)
}

#[test]
fn the_command_takes_over_and_says_what_it_is() {
    let (mut s, _) = with(Pane::Right);
    assert_eq!(run(&mut s, "view.readingPane", json!({"value": "over"})), json!({"value": "over"}));
    assert_eq!(s.view.reading_pane, Pane::Over);
    for value in ["right", "bottom", "off", "over"] {
        run(&mut s, "view.readingPane", json!({"value": value}));
        assert_eq!(serde_json::to_value(s.view.reading_pane).unwrap(), json!(value));
    }
    let err = s.run("view.readingPane", &json!({"value": "floating"})).unwrap_err().to_string();
    assert!(err.contains("over"), "{err}");
}

#[test]
fn over_selecting_reads_the_message_as_the_pane_at_the_right_does() {
    let mut seen = Vec::new();
    for pane in [Pane::Right, Pane::Over, Pane::Bottom, Pane::Off] {
        let (mut s, id) = with(pane);
        run(&mut s, "mail.select", json!({"id": id}));
        seen.push((s.mailbox.message(id).unwrap().read, s.shown == Some(id), s.opened == Some(id)));
    }
    // Read where a pane shows it, and the same as the one at the right does; not with the pane off.
    assert!(seen[0].0 && seen[1].0 && seen[2].0 && !seen[3].0, "{seen:?}");
    assert_eq!(seen[0], seen[1], "{seen:?}");
}

#[test]
fn turned_on_from_off_it_reads_the_message_selected() {
    let (mut s, id) = with(Pane::Off);
    run(&mut s, "mail.select", json!({"id": id}));
    assert!(!s.mailbox.message(id).unwrap().read);
    run(&mut s, "view.readingPane", json!({"value": "over"}));
    assert!(s.mailbox.message(id).unwrap().read);
}

#[test]
fn the_compact_and_single_line_views_keep_the_panel_over_the_list() {
    let (mut s, _) = with(Pane::Over);
    run(&mut s, "view.changeView", json!({"value": "single"}));
    assert_eq!(s.view.reading_pane, Pane::Over);
    assert_eq!(run(&mut s, "view.changeView", json!({}))["value"], "single");
    run(&mut s, "view.changeView", json!({"value": "compact"}));
    assert_eq!(s.view.reading_pane, Pane::Over);
    assert_eq!(run(&mut s, "view.changeView", json!({}))["value"], "compact");
    // Preview is the pane off, and out of it the pane is the right one again, as it has always been.
    run(&mut s, "view.changeView", json!({"value": "preview"}));
    assert_eq!(s.view.reading_pane, Pane::Off);
    run(&mut s, "view.changeView", json!({"value": "compact"}));
    assert_eq!(s.view.reading_pane, Pane::Right);
}
