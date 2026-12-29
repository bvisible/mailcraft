// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): Nora writes to the person she was asked about, whatever is opened meanwhile.
//! Nora takes seconds to answer, and the person goes on reading: what she writes goes to the message the request was about, never to
//! the one on screen by then; and no message of hers is sent, or lost, by a press meant for something else. In a hosting page's tab
//! of invented people at `example.org`, through real frames (29.12.2026, what a tester found on osiris).

use egui::{Event, Modifiers, PointerButton, vec2};
use egui_kittest::kittest::Queryable as _;
use serde_json::{Value, json};

use super::super::testing::*;
use super::unwritten_tests::*;
use super::*;
use crate::MailApp;

const REPLY: &str = "Hello Grace,\n\nYes, the proof is ready.\n\nAda";

/// The hosting page's window with Nora's pane open, `E2` from somebody else than `E1`.
fn two_people() -> (Window, Calls) {
    let (mut h, calls) = hosted();
    let app = h.state_mut();
    let e2 = id_of(app, "E2");
    app.session.mailbox.message_mut(e2).unwrap().from = mailcraft_model::Address::new("Alan Turing", "alan@example.org");
    h.run_steps(2);
    (h, calls)
}

/// The person asks, and Nora starts working.
fn asked(h: &mut Window, calls: &Calls) {
    let app = h.state_mut();
    assert!(ask(app, "Answer that it is ready"));
    answer(calls, "nora.api.chat.start_or_resume_thread", json!({"thread_id": "t1", "sent_at": 100.0}));
    poll(app);
    poll(app);
}

/// Nora does `actions`, and her turn is over.
fn then(h: &mut Window, calls: &Calls, actions: Value) {
    let app = h.state_mut();
    answer(calls, "nora.api.chat.get_messages", json!({"messages": []}));
    answer(calls, "nora.api.chat.get_browser_actions", json!({"actions": actions, "timestamp": 101.0}));
    poll(app);
    over(h, "It is ready.");
}

fn read(h: &mut Window, id: &str) {
    let app = h.state_mut();
    let id = id_of(app, id);
    app.run("mail.select", json!({"id": id})).unwrap();
    h.run_steps(4);
}

/// Who the message being written is to, and the one it answers.
fn to(app: &MailApp) -> (String, Option<mailcraft_model::Id>) {
    app.session.compose.as_ref().map(|c| (c.to.clone(), c.source)).expect("a message being written")
}

fn open_with(app: &MailApp, words: &str) -> usize {
    app.session.all_composing().filter(|c| c.body.plain().contains(words)).count()
}

#[test]
fn her_reply_goes_to_the_message_it_was_asked_about_whatever_is_read_by_then() {
    let (mut h, calls) = two_people();
    asked(&mut h, &calls);
    read(&mut h, "E2");
    let app = h.state_mut();
    // What she reads is the message she was asked about too.
    let seen = play(app, &DocActionKind::Observe).unwrap();
    assert_eq!(seen["message"]["subject"], "The proof, E1", "{seen}");
    then(&mut h, &calls, write_action("draft.reply", json!({"text": REPLY})));
    let (whom, source) = to(h.state());
    assert!(whom.contains("grace@example.org") && !whom.contains("alan@example.org"), "{whom}");
    assert_eq!(source, Some(id_of(h.state(), "E1")));
    assert!(body(h.state()).starts_with("Hello Grace"));
}

/// The person answers somebody else while she works: hers opens beside theirs, never in it.
#[test]
fn her_reply_never_goes_into_a_reply_to_somebody_else() {
    let (mut h, calls) = two_people();
    asked(&mut h, &calls);
    read(&mut h, "E2");
    let app = h.state_mut();
    app.run("mail.reply", json!({})).unwrap();
    typed(app, "Hello Alan, on Friday.");
    let mine = app.session.compose_id().unwrap();
    then(&mut h, &calls, write_action("draft.reply", json!({"text": REPLY})));
    let app = h.state();
    let theirs = app.session.composing_by_id(mine).expect("theirs is still open");
    assert!(!theirs.body.plain().contains("Hello Grace"), "{:?}", theirs.body.plain());
    let hers = app.session.all_composing().find(|c| c.body.plain().contains("Hello Grace")).expect("hers is in a message");
    assert_eq!(hers.source, Some(id_of(app, "E1")));
    assert!(hers.to.contains("grace@example.org"));
}

/// Asked in a message being written, she writes in that one, though the person opened another since; the pane says where hers is.
#[test]
fn what_she_writes_goes_into_the_message_it_was_asked_in() {
    let (mut h, calls) = two_people();
    let app = h.state_mut();
    app.run("mail.reply", json!({})).unwrap();
    let first = app.session.compose_id().unwrap();
    h.run_steps(4);
    asked(&mut h, &calls);
    let app = h.state_mut();
    app.run("mail.new", json!({"to": "alan@example.org", "subject": "Mine"})).unwrap();
    typed(app, "My own words.");
    let mine = app.session.compose_id().unwrap();
    then(&mut h, &calls, write_action("draft.write", json!({"text": REPLY})));
    let app = h.state();
    assert!(app.session.composing_by_id(first).unwrap().body.plain().starts_with("Hello Grace"));
    assert!(!app.session.composing_by_id(mine).unwrap().body.plain().contains("Hello Grace"));
    assert_eq!(app.session.compose_id(), Some(mine), "theirs stays in front");
    click(&mut h, "See Nora's message");
    assert_eq!(h.state().session.compose_id(), Some(first));
}

/// The card of a shared mailbox, turned down once another message is read: the text goes to whom it was written for, whom both cards name.
#[test]
fn a_text_kept_is_put_in_a_reply_to_whom_it_was_written_for() {
    let (mut h, calls) = two_people();
    h.state_mut().services.nora.as_mut().unwrap().mailboxes[0].shared = true;
    asked(&mut h, &calls);
    let app = h.state_mut();
    answer(&calls, "nora.api.chat.get_messages", json!({"messages": []}));
    let actions = write_action("draft.reply", json!({"text": REPLY}));
    answer(&calls, "nora.api.chat.get_browser_actions", json!({"actions": actions, "timestamp": 101.0}));
    poll(app);
    h.run_steps(4);
    assert!(h.query_by_label("For Grace Hopper <grace@example.org>").is_some(), "the card that waits says for whom");
    read(&mut h, "E2");
    answer_held(h.state_mut(), false);
    over(&mut h, "Nothing was written.");
    assert!(h.query_by_label("For Grace Hopper <grace@example.org>").is_some(), "and so does the one that keeps her text");
    // A form that writes as the mailbox itself, its customer in Reply-To: the reply goes to them, and so says the card.
    let app = h.state_mut();
    let e1 = id_of(app, "E1");
    let customer = mailcraft_model::Address::new("Joan Clarke", "joan@example.org");
    app.session.mailbox.message_mut(e1).unwrap().reply_to = vec![customer];
    h.run_steps(2);
    assert!(h.query_by_label("For Joan Clarke <joan@example.org>").is_some());
    h.state_mut().session.mailbox.message_mut(e1).unwrap().reply_to = Vec::new();
    click(&mut h, "Reply with this text");
    let (whom, source) = to(h.state());
    assert!(whom.contains("grace@example.org") && !whom.contains("alan@example.org"), "{whom}");
    assert_eq!(source, Some(id_of(h.state(), "E1")));
}

/// A press on Send, then the second of a double click: the message that takes the sent one's place, hers, unread, is not sent by it.
#[test]
fn a_double_click_on_send_never_sends_her_message() {
    let (mut h, calls) = two_people();
    let app = h.state_mut();
    // (The page's window sends from the mailbox it handed over.)
    app.services.jmap = Some(Box::new(|_| std::sync::mpsc::channel().1));
    app.run("mail.new", json!({"to": "alan@example.org", "subject": "Mine"})).unwrap();
    typed(app, "My own words.");
    let mine = app.session.compose_id().unwrap();
    app.want_body_focus();
    h.run_steps(4);
    asked(&mut h, &calls);
    let hers = json!({"text": REPLY, "to": "grace@example.org", "subject": "The proof"});
    then(&mut h, &calls, write_action("draft.new", hers));
    assert_eq!(h.state().session.compose_id(), Some(mine), "theirs is in front");
    press_send(&mut h);
    assert!(h.state().session.composing_by_id(mine).is_none(), "theirs is sent: {:?}", status(h.state()));
    press_send(&mut h);
    assert_eq!(open_with(h.state(), "Hello Grace"), 1, "hers is still being written");
    // The keys as well.
    let ctrl = Modifiers::COMMAND;
    for pressed in [true, false] {
        h.input_mut().events.push(Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: ctrl });
        h.step();
    }
    assert_eq!(open_with(h.state(), "Hello Grace"), 1, "nor by the keys");
    // Read, then sent: a moment later the same press sends it.
    std::thread::sleep(std::time::Duration::from_millis(1_100));
    press_send(&mut h);
    assert_eq!(open_with(h.state(), "Hello Grace"), 0, "{:?}", status(h.state()));
}

/// Hers opens in front while the person is about to press Send in theirs: the press falls on hers, and sends nothing.
#[test]
fn a_press_that_falls_on_the_message_she_just_opened_sends_nothing() {
    let (mut h, calls) = two_people();
    let app = h.state_mut();
    app.services.jmap = Some(Box::new(|_| std::sync::mpsc::channel().1));
    app.run("mail.new", json!({"to": "alan@example.org", "subject": "Mine"})).unwrap();
    typed(app, "My own words.");
    let mine = app.session.compose_id().unwrap();
    h.run_steps(4);
    asked(&mut h, &calls);
    then(&mut h, &calls, write_action("draft.new", json!({"text": REPLY, "to": "grace@example.org", "subject": "The proof"})));
    assert!(body(h.state()).starts_with("Hello Grace"), "hers is in front");
    press_send(&mut h);
    assert_eq!(open_with(h.state(), "Hello Grace"), 1);
    assert!(h.state().session.composing_by_id(mine).is_some());
}

fn press_send(h: &mut Window) {
    let pos = h.state().hit.rect("composeSend", 0).expect("Send is there").center();
    h.input_mut().events.push(Event::PointerMoved(pos));
    h.step();
    for pressed in [true, false] {
        h.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        h.step();
    }
    h.run_steps(3);
}

/// Refused first (no message was being written), then written in a new one in other words: nothing is left to write twice.
#[test]
fn a_text_she_worded_anew_is_not_said_missing_and_one_for_somebody_else_is() {
    let (mut h, calls) = two_people();
    let write = |id: &str, command: &str, params: Value| json!({"action": "doc_execute", "callback_id": id, "command": command, "params": params});
    asked(&mut h, &calls);
    let anew = json!({"text": "Dear Grace,\n\nThe proof is ready.", "to": "grace@example.org"});
    then(&mut h, &calls, json!([write("c1", "draft.write", json!({"text": REPLY})), write("c2", "draft.new", anew.clone())]));
    assert!(body(h.state()).starts_with("Dear Grace"));
    assert!(h.query_by_label(TITLE).is_none(), "said once, in the message");
    // For somebody else, it is still the person's to use.
    let (mut h, calls) = two_people();
    asked(&mut h, &calls);
    let refused = json!({"text": "Hello Alan", "to": "alan@example.org", "subject": "x".repeat(MAX_FIELD + 1)});
    then(&mut h, &calls, json!([write("c1", "draft.new", refused), write("c2", "draft.new", anew)]));
    assert!(h.query_by_label(TITLE).is_some() && h.query_by_label("Hello Alan").is_some());
}

/// Leaving the page would lose a text of hers that is in no message, and a message put aside for another: the browser asks first.
#[test]
fn leaving_the_page_with_a_text_of_hers_is_asked_about() {
    let (mut h, calls) = two_people();
    asked(&mut h, &calls);
    assert!(!h.state().unsent_work());
    then(&mut h, &calls, write_action("draft.write", json!({"text": REPLY})));
    assert!(h.state().unsent_work(), "in her pane alone");
    click_close(&mut h);
    assert!(!h.state().unsent_work(), "let go of");
    let app = h.state_mut();
    app.run("mail.new", json!({})).unwrap();
    typed(app, "Put aside");
    app.run("mail.new", json!({})).unwrap();
    assert!(!app.session.compose.as_ref().unwrap().dirty && app.unsent_work());
}

/// The card's own Close, the first of the pane's that is under its title.
fn click_close(h: &mut Window) {
    let pane = h.state().hit.rect("noraPane", 0).expect("her pane");
    let title = h.get_by_label(TITLE).rect();
    let close = h.query_all_by_label("Close").map(|n| n.rect()).find(|r| pane.contains_rect(*r) && r.min.y > title.max.y).expect("Close");
    crate::people_view::testing::click(h, close.center(), PointerButton::Primary, 1);
    h.run_steps(4);
}

/// On a phone her pane covers the window: once her text is in a message, on the person's click, the message is what they see.
#[test]
fn on_a_phone_the_pane_leaves_its_place_to_the_message() {
    let (mut app, calls, _) = page(true);
    app.session.keeps_local = false;
    app.run("ui.noraAssistant", json!({"open": true})).unwrap();
    let mut h = window_of(app, vec2(390.0, 800.0));
    asked(&mut h, &calls);
    then(&mut h, &calls, write_action("draft.write", json!({"text": REPLY})));
    click(&mut h, "New message with this text");
    assert!(body(h.state()).starts_with("Hello Grace"));
    assert!(!h.state().nora.assist.open, "the pane is closed");
    assert!(h.state().hit.rect("composeSend", 0).is_some());
}

/// A summary asked from the menu while she works would move what she is about under her: it waits for her.
#[test]
fn another_request_waits_until_she_is_done() {
    let (mut h, calls) = two_people();
    asked(&mut h, &calls);
    let app = h.state_mut();
    let e2 = id_of(app, "E2");
    assert!(app.run("ui.noraSummarize", json!({"message": e2, "as": "short"})).is_err());
    assert_eq!(app.session.sel.focus(), Some(id_of(app, "E1")), "and nothing moved");
    then(&mut h, &calls, write_action("draft.reply", json!({"text": REPLY})));
    assert!(to(h.state()).0.contains("grace@example.org"));
    assert!(h.state_mut().run("ui.noraSummarize", json!({"message": e2, "as": "short"})).is_ok());
}
