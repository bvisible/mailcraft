// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): what Nora wrote is never lost, and never takes the place of the person's.
//! What Nora wrote that went into no message stays in her pane with why, to copy or to put in a message; and the message she opens
//! stands beside the one the person is writing, which stays open. In a hosting page's tab of invented people at `example.org`,
//! through real frames. (`--ignored`, with `NORA_UNWRITTEN_SHOTS=<folder>`: those cards in French, light and dark.)

use egui::{Rect, vec2};
use egui_kittest::kittest::Queryable as _;
use serde_json::{Value, json};

use super::super::NoraAnswer;
use super::super::testing::*;
use super::*;
use crate::MailApp;

pub(super) type Window = egui_kittest::Harness<'static, MailApp>;

const TEXT: &str = "Hello Grace,\n\nHere is the quote you asked for.\n\nAda";
pub(super) const TITLE: &str = "Nora's text is in no message yet";

fn window(app: MailApp) -> Window {
    window_of(app, vec2(1440.0, 900.0))
}

pub(super) fn window_of(app: MailApp, size: egui::Vec2) -> Window {
    let mut h = egui_kittest::Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size(size)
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
    h
}

/// A hosting page's window with Nora's pane open.
pub(super) fn hosted() -> (Window, Calls) {
    let (mut app, calls, _) = page(true);
    app.session.keeps_local = false;
    app.run("ui.noraAssistant", json!({"open": true})).unwrap();
    (window(app), calls)
}

pub(super) fn answer(calls: &Calls, method: &str, message: Value) {
    let mut kept = calls.0.borrow_mut();
    let (call, to) = kept.iter_mut().rev().find(|(call, to)| call.method == method && to.is_some()).expect("a call of that method");
    let body = json!({ "message": message }).to_string();
    to.take().unwrap().send(NoraAnswer { id: call.id, status: 200, body }).unwrap();
}

/// The person asks, Nora queues `actions`, then says `reply`: the turn is over.
fn turn(h: &mut Window, calls: &Calls, actions: Value, reply: &str) {
    let app = h.state_mut();
    assert!(ask(app, "Write to Grace"));
    answer(calls, "nora.api.chat.start_or_resume_thread", json!({"thread_id": "t1", "sent_at": 100.0}));
    poll(app);
    poll(app);
    answer(calls, "nora.api.chat.get_messages", json!({"messages": []}));
    answer(calls, "nora.api.chat.get_browser_actions", json!({"actions": actions, "timestamp": 101.0}));
    poll(app);
    over(h, reply);
}

/// Nora's last words, and the end of her turn.
pub(super) fn over(h: &mut Window, reply: &str) {
    let app = h.state_mut();
    let outputs = app.nora.assist.session.handle(Input::Cancel);
    perform(app, outputs);
    assert!(!app.nora.assist.session.is_busy(), "{reply}");
    h.run_steps(4);
}

pub(super) fn click(h: &mut Window, label: &str) {
    let at = h.get_by_label(label).rect().center();
    crate::people_view::testing::click(h, at, egui::PointerButton::Primary, 1);
    h.run_steps(4);
}

pub(super) fn write_action(command: &str, params: Value) -> Value {
    json!([{"action": "doc_execute", "callback_id": "c1", "command": command, "params": params}])
}

fn told(calls: &Calls) -> Value {
    let calls = calls.0.borrow();
    let seen = calls.iter().rev().find(|(call, _)| call.method == "nora.api.page_observation.receive_observation").expect("Nora was answered");
    seen.0.args["observation"].clone()
}

/// The lived case (29.12.2026): a message was open already, Nora's new one was refused, and her text was lost.
#[test]
fn a_new_message_of_hers_opens_beside_the_one_being_written_and_both_stay() {
    let (mut h, calls) = hosted();
    let app = h.state_mut();
    app.run("mail.new", json!({"to": "alan@example.org", "subject": "Mine"})).unwrap();
    typed(app, "My own words.");
    let mine = app.session.compose_id().unwrap();
    turn(&mut h, &calls, write_action("draft.new", json!({"text": TEXT, "to": "grace@example.org", "subject": "The quote"})), "It is ready.");
    assert_eq!(told(&calls)["ok"], true, "{}", told(&calls));
    let app = h.state();
    let hers = app.session.compose.as_ref().unwrap();
    assert_eq!((hers.to.as_str(), hers.subject.as_str()), ("grace@example.org", "The quote"));
    assert!(body(app).starts_with("Hello Grace"), "{:?}", body(app));
    let theirs = app.session.composing_by_id(mine).expect("the person's message is still open");
    assert_eq!(theirs.subject, "Mine");
    assert!(theirs.body.plain().starts_with("My own words."), "untouched");
    // Each is a click away from the other.
    click(&mut h, "Back to my message");
    assert_eq!(h.state().session.compose_id(), Some(mine));
    click(&mut h, "See Nora's message");
    assert!(body(h.state()).starts_with("Hello Grace"));
    // The pane's Undo takes back hers in her message, whichever is shown.
    click(&mut h, "Back to my message");
    let app = h.state_mut();
    undo(app).unwrap();
    assert!(body(app).starts_with("My own words."));
    assert!(app.session.all_composing().all(|c| !c.body.plain().contains("Hello Grace")));
}

/// The person goes on typing in theirs while Nora works: their keys never go into the message she opens.
#[test]
fn a_message_of_hers_waits_behind_the_one_the_person_is_typing_in() {
    let (mut h, calls) = hosted();
    let app = h.state_mut();
    app.run("mail.new", json!({"to": "alan@example.org", "subject": "Mine"})).unwrap();
    typed(app, "My own words");
    let mine = app.session.compose_id().unwrap();
    app.want_body_focus();
    h.run_steps(4);
    turn(&mut h, &calls, write_action("draft.new", json!({"text": TEXT})), "It is ready.");
    assert_eq!(h.state().session.compose_id(), Some(mine), "theirs stays in front");
    h.input_mut().events.push(egui::Event::Text(" and more".into()));
    h.run_steps(4);
    assert!(body(h.state()).contains("and more"), "{:?}", body(h.state()));
    click(&mut h, "See Nora's message");
    assert!(body(h.state()).starts_with("Hello Grace") && !body(h.state()).contains("and more"));
}

/// A new message the person opened and wrote nothing in is the one she writes: no second, empty one is left behind.
#[test]
fn a_new_message_with_nothing_in_it_takes_hers() {
    let (mut app, _calls, _) = page(true);
    app.run("mail.new", json!({})).unwrap();
    let mine = app.session.compose_id();
    let done = execute(&mut app, "draft.new", &json!({"text": TEXT, "to": "grace@example.org", "subject": "The quote"})).unwrap();
    assert_eq!(done["opened"], "new");
    assert_eq!((app.session.compose_id(), app.session.composing_count()), (mine, 1));
    let c = app.session.compose.as_ref().unwrap();
    assert_eq!((c.to.as_str(), c.subject.as_str()), ("grace@example.org", "The quote"));
    assert!(body(&app).starts_with("Hello Grace"));
}

/// Her reply to the message being read opens beside a new message of the person's too.
#[test]
fn her_reply_opens_beside_a_message_being_written() {
    let (mut app, _calls, _) = page(true);
    app.run("mail.new", json!({"subject": "Mine"})).unwrap();
    let mine = app.session.compose_id().unwrap();
    let done = execute(&mut app, "draft.reply", &json!({"text": "Yes, it is ready."})).unwrap();
    assert_eq!(done["opened"], "reply");
    assert!(app.session.compose.as_ref().is_some_and(|c| c.mode == ComposeMode::Reply && c.source == Some(id_of(&app, "E1"))));
    assert!(app.session.composing_by_id(mine).is_some());
}

/// What couldn't be written is shown with why, in words of mail, once her turn is over; a click puts it in a message.
#[test]
fn a_text_that_went_into_no_message_stays_in_the_pane_to_copy_or_to_put_in_one() {
    let (mut h, calls) = hosted();
    turn(&mut h, &calls, write_action("draft.write", json!({"text": TEXT})), "I could not.");
    assert_eq!(told(&calls)["ok"], false);
    // (The sentence that names her commands, alone: she writes again at once.)
    assert_eq!(told(&calls)["error"], no_draft());
    assert!(h.query_by_label_contains("could not do what Nora asked").is_none(), "the card says it, the conversation doesn't too");
    assert!(h.query_by_label(TITLE).is_some(), "the card is there");
    assert!(h.query_by_label("No message was being written for Nora to write in.").is_some(), "with why");
    assert!(h.query_by_label(TEXT).is_some(), "and her text, whole");
    assert!(h.query_by_label_contains("draft.").is_none(), "the sentence she was refused with is hers, not the person's");
    // Copied as it is, and still there.
    click(&mut h, "Copy");
    assert_eq!(status(h.state()), "Nora's text is copied.");
    assert!(h.query_by_label(TITLE).is_some());
    click(&mut h, "New message with this text");
    assert!(body(h.state()).starts_with("Hello Grace"));
    assert!(h.query_by_label(TITLE).is_none(), "it is in a message now");
    assert!(h.state().nora.assist.changes.is_empty(), "the person's own act, not one the pane's Undo takes back");
}

/// While she still works she may put it in another way: nothing flashes, and what went in after all is not said missing.
#[test]
fn a_text_she_put_in_another_way_is_not_said_missing() {
    let (mut h, calls) = hosted();
    let both = json!([
        {"action": "doc_execute", "callback_id": "c1", "command": "draft.write", "params": {"text": TEXT}},
        {"action": "doc_execute", "callback_id": "c2", "command": "draft.new", "params": {"text": TEXT.replace("\n\n", "\n")}},
    ]);
    turn(&mut h, &calls, both, "It is ready.");
    assert!(body(h.state()).starts_with("Hello Grace"));
    assert!(h.query_by_label(TITLE).is_none());
}

/// The card's way in is where her text was meant to go, whatever the window shows since: the reply to that message, or a new one with
/// her recipients.
#[test]
fn the_card_puts_her_text_where_it_was_meant_to_go() {
    let (mut app, _calls, _) = page(true);
    let reply = DocActionKind::Execute { command: "draft.reply".into(), params: json!({"text": TEXT, "all": true}) };
    let new = DocActionKind::Execute { command: "draft.new".into(), params: json!({"text": "Bye", "to": "alan@example.org", "subject": "S"}) };
    unwritten::keep(&mut app, &new, "why");
    unwritten::keep(&mut app, &reply, "why");
    let e1 = id_of(&app, "E1");
    let way = |app: &MailApp| unwritten::shown(app).unwrap().1;
    assert_eq!(way(&app), Some(unwritten::Way::Reply(e1, true)));
    // Another message is read since: her reply is still for the one it was written for, until that one is gone.
    app.execute("mail.select", json!({"id": id_of(&app, "E2")})).unwrap();
    assert_eq!(way(&app), Some(unwritten::Way::Reply(e1, true)));
    app.run("mail.reply", json!({"id": e1})).unwrap();
    assert_eq!(way(&app), app.session.compose_id().map(unwritten::Way::Open));
    app.execute("compose.discard", json!({})).unwrap();
    unwritten::act(&mut app, unwritten::Asked::Close);
    assert_eq!(way(&app), Some(unwritten::Way::New));
    unwritten::act(&mut app, unwritten::Asked::Put(unwritten::Way::New));
    let c = app.session.compose.as_ref().unwrap();
    assert_eq!((c.to.as_str(), c.subject.as_str()), ("alan@example.org", "S"));
    // With that message open, neither goes into it: it is to somebody else.
    unwritten::keep(&mut app, &new, "why");
    assert_eq!(way(&app), Some(unwritten::Way::New));
    // A new conversation starts with none.
    on_actions(&mut app, vec![PanelAction::NewConversation]);
    assert!(unwritten::shown(&app).is_none());
}

/// More than Nora may write in one go: she is refused, and told why; the person's own click puts all of it in the reply.
#[test]
fn a_text_too_long_for_her_goes_in_by_the_persons_click() {
    let (mut h, calls) = hosted();
    let app = h.state_mut();
    let e1 = id_of(app, "E1");
    app.execute("mail.select", json!({"id": e1})).unwrap();
    let long = format!("Hello Grace,\n\n{}the end.", "A line of it.\n".repeat(MAX_REPLY / 10));
    for (command, params) in [("draft.reply", json!({"text": long})), ("draft.new", json!({"text": long, "to": "grace@example.org"}))] {
        let app = h.state_mut();
        let kind = DocActionKind::Execute { command: command.into(), params: params.clone() };
        let why = execute(app, command, &params).unwrap_err();
        assert!(why.contains("too long to write in one go"), "{command}: {why}");
        assert!(app.session.compose.is_none(), "{command}: nothing written");
        unwritten::refused(app, &kind, &why);
        h.run_steps(4);
        assert!(h.query_by_label(&why).is_some(), "{command}: the card says so");
        click(&mut h, if command == "draft.reply" { "Reply with this text" } else { "New message with this text" });
        assert!(h.query_by_label(TITLE).is_none(), "{command}: it is in a message");
        assert!(body(h.state()).starts_with(&long), "{command}: whole");
        h.state_mut().execute("compose.discard", json!({})).unwrap();
        h.run_steps(4);
    }
    drop(calls);
}

/// Enter does not send while Nora works; while she waits for the person's click on the card, the pane says that it is their turn.
#[test]
fn a_message_sent_while_the_card_waits_says_to_answer_it_first() {
    let (mut h, calls) = hosted();
    let app = h.state_mut();
    assert!(ask(app, "Write to Grace"));
    app.nora.assist.panel.set_draft("And to Alan");
    app.nora.assist.panel.focus_input();
    h.run_steps(4);
    let (works, asks) = (held_words().working, held_words().asks);
    assert!(h.query_by_label(&works).is_none() && h.query_by_label(&asks).is_none());
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
    assert!(h.query_by_label(&works).is_some() && h.query_by_label(&asks).is_none(), "she works");
    let app = h.state_mut();
    let reply = DocActionKind::Execute { command: "draft.reply".into(), params: json!({"text": TEXT}) };
    app.nora.assist.held = Some(Held { id: 1, kind: reply, mailbox: ME.into(), whom: None, target: None, since: now_ms() });
    h.run_steps(4);
    assert!(h.query_by_label(&asks).is_some() && h.query_by_label(&works).is_none(), "she waits for them");
    assert_eq!(h.state().nora.assist.panel.draft(), "And to Alan");
    drop(calls);
}

/// The person's no on the card of a shared mailbox, or no answer to it: her text, which that card doesn't show, is not lost.
#[test]
fn a_text_not_let_into_a_shared_mailbox_is_kept() {
    let (mut h, calls) = hosted();
    h.state_mut().services.nora.as_mut().unwrap().mailboxes[0].shared = true;
    let app = h.state_mut();
    let reply = DocActionKind::Execute { command: "draft.reply".into(), params: json!({"text": TEXT}) };
    app.nora.assist.held = Some(Held { id: 1, kind: reply, mailbox: ME.into(), whom: None, target: None, since: now_ms() });
    answer_held(app, false);
    h.run_steps(4);
    assert!(h.query_by_label(TITLE).is_some() && h.query_by_label(TEXT).is_some());
    assert!(h.state().session.compose.is_none(), "nothing written");
    drop(calls);
}

/// A refusal that names Nora's commands is hers: the person never reads one.
#[test]
fn the_person_never_reads_the_names_of_her_commands() {
    let (mut app, _calls, _) = page(true);
    for (command, params) in [
        ("draft.write", json!({"text": TEXT})),
        ("draft.write", json!({"text": TEXT, "at": "bottom"})),
        ("draft.new", json!({"text": TEXT, "to": 3})),
        ("draft.new", json!({"text": TEXT, "subject": "x".repeat(MAX_FIELD + 1)})),
    ] {
        let kind = DocActionKind::Execute { command: command.into(), params };
        let result = play(&mut app, &kind);
        assert!(settle(&mut app, &kind, result).is_err());
        let why = unwritten::shown(&app).unwrap().0.why;
        assert!(!why.contains("draft.") && !why.contains('`') && !why.is_empty(), "{why}");
    }
    let two = DocActionKind::Batch { commands: vec![craft_nora::CommandCall { command: "draft.new".into(), params: json!({"text": "One"}) }] };
    let result = play(&mut app, &two);
    assert!(settle(&mut app, &two, result).is_err());
    assert_eq!(unwritten::shown(&app).unwrap().0.text, "One");
}

/// A refusal with no text of hers to keep is in the conversation, in words for the person.
#[test]
fn a_refusal_with_no_text_is_said_in_plain_words() {
    let (mut h, calls) = hosted();
    turn(&mut h, &calls, write_action("draft.address", json!({"to": "grace@example.org"})), "I could not.");
    assert!(told(&calls)["error"].as_str().unwrap().contains("draft.reply"), "Nora has her own sentence: {}", told(&calls));
    assert!(h.query_by_label("NeoMail could not do what Nora asked.").is_some());
    assert!(h.query_by_label_contains("draft.").is_none() && h.query_by_label(TITLE).is_none());
}

/// A tab in the background: her write is too old to be played when the window comes back, and its text is there all the same.
#[test]
fn a_text_that_came_while_the_tab_was_in_the_background_is_kept() {
    let (mut h, calls) = hosted();
    let app = h.state_mut();
    assert!(ask(app, "Write to Grace"));
    answer(&calls, "nora.api.chat.start_or_resume_thread", json!({"thread_id": "t1", "sent_at": 100.0}));
    poll(app);
    poll(app);
    answer(&calls, "nora.api.chat.get_messages", json!({"messages": []}));
    let actions = write_action("draft.new", json!({"to": "grace@example.org", "text": TEXT}));
    let late = json!({"actions": actions, "timestamp": 101.0, "queued_at": [101.0], "now": 900.0});
    answer(&calls, "nora.api.chat.get_browser_actions", late);
    poll(app);
    over(&mut h, "It is done.");
    assert!(h.state().session.compose.is_none(), "not played so late");
    assert!(h.query_by_label("This tab was in the background: Nora could not write in it in time.").is_some());
    assert!(h.query_by_label(TEXT).is_some());
    click(&mut h, "New message with this text");
    assert_eq!(h.state().session.compose.as_ref().unwrap().to, "grace@example.org");
}

/// The card leaves the conversation and its box their room, whatever the length of her text, at the narrowest the pane goes.
#[test]
fn a_long_text_leaves_the_conversation_its_room() {
    let (mut h, _calls) = hosted();
    let kind = DocActionKind::TypeText { text: "A long line of hers that goes on.\n".repeat(200), paragraphs: true };
    unwritten::keep(h.state_mut(), &kind, "Why it is not in a message.");
    h.run_steps(4);
    let pane = h.state().hit.rect("noraPane", 0).expect("her pane");
    let close = h.query_all_by_label("Close").map(|node| node.rect()).filter(|r| pane.contains_rect(*r)).fold(Rect::NOTHING, Rect::union);
    assert!(close.max.y < pane.min.y + pane.height() * 0.6, "the card's buttons are in view, over the conversation: {close:?} in {pane:?}");
}

/// Every text of the cards is in every language of the fork.
#[test]
fn the_cards_are_translated_in_every_language_of_the_fork() {
    let source = include_str!("unwritten.rs");
    let kept = kept_in_the_pane();
    let refusals = refusals_with_the_text_kept();
    let words: Vec<&str> = literals(source).chain([kept]).chain(refusals.iter().copied()).collect();
    assert!(words.len() >= 24, "{words:?}");
    use mailcraft_i18n::Lang;
    for lang in [Lang::French, Lang::German, Lang::Spanish, Lang::Italian, Lang::Dutch] {
        let catalogue = mailcraft_i18n::catalogue(lang).expect("the language is compiled in");
        let missing: Vec<&&str> = words.iter().filter(|text| catalogue.get(text).is_none()).collect();
        assert!(missing.is_empty(), "{lang:?} has no word for {missing:?}: add them to crates/i18n/po/neoffice/");
        // The reason is read without that ending ([`reason_of_kept`]): it is the same words in each of them.
        let ending = catalogue.get(kept).unwrap_or_default();
        let other: Vec<&&str> = refusals.iter().filter(|text| !catalogue.get(text).is_some_and(|words| words.ends_with(ending))).collect();
        assert!(other.is_empty(), "{lang:?} ends {other:?} otherwise than « {ending} »");
    }
}

/// The interface's strings of a source file.
fn literals(source: &str) -> impl Iterator<Item = &str> {
    source.split("tl!(").skip(1).filter_map(|rest| rest.trim_start().strip_prefix('"')?.split_once('"').map(|(text, _)| text))
}

/// The refusals that say her text is in the pane, as `assist.rs` holds them, each once.
fn refusals_with_the_text_kept() -> std::collections::BTreeSet<&'static str> {
    literals(include_str!("assist.rs")).filter(|text| reason_of_kept(text).is_some_and(|reason| !reason.is_empty())).collect()
}

/// The server collects these sentences from the source, by the shapes it knows (`neoffice_theme/editor_sentences.py`): in an `Err`, in
/// `drop_held`, or alone in a function. One written another way would be read by its guard as a document's words, and Nora would speak
/// of a blocking.
#[test]
fn each_refusal_is_written_where_the_server_finds_it() {
    let flat = |text: &str| text.split_whitespace().collect::<String>();
    let source = flat(include_str!("assist.rs"));
    for text in refusals_with_the_text_kept().into_iter().filter(|text| !text.contains('{')) {
        let sentence = format!("tl!(\"{}\"", flat(text));
        let whole = format!("->String{{{sentence}).to_string()}}");
        let found = [format!("Err({sentence}"), format!("drop_held(app,{sentence}"), whole].iter().any(|shape| source.contains(shape));
        assert!(found, "{text}");
    }
}

/// A refusal the person settles is one sentence of this window's, with its reason and where the text is: the server hands Nora such a
/// sentence without its guard, and would read two of them put together as anyone's words. The person reads the reason alone.
#[test]
fn a_refusal_the_person_settles_is_one_sentence_that_says_where_the_text_is() {
    let (mut app, _calls, _) = page(true);
    let refusals = refusals_with_the_text_kept();
    assert_eq!(refusals.len(), 10, "{refusals:?}");
    let write = DocActionKind::Execute { command: "draft.new".into(), params: json!({"text": TEXT}) };
    let refused = |app: &MailApp, why: &str| {
        assert!(refusals.contains(&why), "{why}");
        assert_eq!(refusal_words(why), None, "the card says it");
        let shown = unwritten::shown(app).unwrap().0;
        assert_eq!((shown.text.as_str(), Some(shown.why.as_str())), (TEXT, reason_of_kept(why)));
    };
    // A signature open: nothing goes in it, and an action that has no text of hers says nothing of one.
    app.execute("signature.set", json!({"name": "Office", "text": "Grace"})).unwrap();
    app.execute("signature.open", json!({"name": "Office"})).unwrap();
    let result = play(&mut app, &write);
    let why = settle(&mut app, &write, result).unwrap_err();
    refused(&app, &why);
    let other = play(&mut app, &DocActionKind::Undo).unwrap_err();
    assert!(other.contains("signature is open") && reason_of_kept(&other).is_none(), "{other}");
    app.execute("signature.close", json!({})).unwrap();
    // No message to answer.
    let answer = DocActionKind::Execute { command: "draft.reply".into(), params: json!({"text": TEXT}) };
    app.session.sel = Default::default();
    let result = play(&mut app, &answer);
    let why = settle(&mut app, &answer, result).unwrap_err();
    refused(&app, &why);
    // The one that names the mailbox ends the same way, and its reason is read alone too.
    app.nora.assist.held = Some(Held { id: 1, kind: write, mailbox: ME.into(), whom: None, target: None, since: now_ms() });
    answer_held(&mut app, false);
    assert_eq!(unwritten::shown(&app).unwrap().0.why, format!("You didn't let Nora write in {ME}: nothing was written."));
}

/// The cards in French, light and dark, to PNG files in `NORA_UNWRITTEN_SHOTS`: her text that is in no message (none open, then one
/// open), the two messages side by side, hers in front, then behind the one being typed in, and a shared mailbox's two cards.
#[test]
#[ignore = "draws to PNG files: NORA_UNWRITTEN_SHOTS=<folder> cargo test -p mailcraft-ui-egui --lib -- --ignored unwritten_screens"]
fn unwritten_screens_in_french() {
    let Some(dir) = std::env::var_os("NORA_UNWRITTEN_SHOTS").map(std::path::PathBuf::from) else { return };
    let _language = crate::i18n::RestoreLanguage::hold();
    let text = "Bonjour Grace,\n\nVoici le devis demand\u{e9} pour les deux fen\u{ea}tres de l\u{2019}atelier. Il est valable trente jours.\n\nDites-moi si la date du 14 janvier vous convient pour la pose.";
    for dark in [false, true] {
        let tone = if dark { "sombre" } else { "clair" };
        let french = |h: &mut Window| {
            h.state_mut().execute("ui.language", json!({"language": "fr"})).unwrap();
            let _ = h.state_mut().run("ui.theme", json!({"value": if dark { "dark" } else { "light" }}));
            h.run_steps(6);
        };
        let shot = |h: &mut Window, name: &str| {
            h.run_steps(6);
            h.render().expect("drawn").save(dir.join(format!("{name}-{tone}.png"))).expect("saved");
        };
        let mine = |h: &mut Window| {
            let app = h.state_mut();
            app.run("mail.new", json!({"to": "alan@example.org", "subject": "Livraison de jeudi"})).unwrap();
            typed(app, "Bonjour Alan,\n\nPour jeudi, merci de passer par la cour.");
            app.session.compose_id().unwrap()
        };
        let (mut h, calls) = hosted();
        french(&mut h);
        turn(&mut h, &calls, write_action("draft.write", json!({"text": text})), "");
        shot(&mut h, "1-texte-garde");
        mine(&mut h);
        shot(&mut h, "2-texte-garde-message-ouvert");
        // A mailbox shared with the person: the card that waits for them, then their no; both say who her text is for.
        let (mut h, calls) = hosted();
        french(&mut h);
        h.state_mut().services.nora.as_mut().unwrap().mailboxes[0].shared = true;
        assert!(ask(h.state_mut(), "R\u{e9}ponds que c\u{2019}est pr\u{ea}t"));
        answer(&calls, "nora.api.chat.start_or_resume_thread", json!({"thread_id": "t1", "sent_at": 100.0}));
        poll(h.state_mut());
        poll(h.state_mut());
        answer(&calls, "nora.api.chat.get_messages", json!({"messages": []}));
        let actions = write_action("draft.reply", json!({"text": text}));
        answer(&calls, "nora.api.chat.get_browser_actions", json!({"actions": actions, "timestamp": 101.0}));
        poll(h.state_mut());
        shot(&mut h, "5-boite-partagee");
        answer_held(h.state_mut(), false);
        over(&mut h, "");
        shot(&mut h, "6-refus-pour-qui");
        for typing in [false, true] {
            let (mut h, calls) = hosted();
            french(&mut h);
            mine(&mut h);
            if typing {
                h.state_mut().want_body_focus();
                h.run_steps(4);
            }
            let hers = json!({"text": text, "to": "grace@example.org", "subject": "Votre devis"});
            turn(&mut h, &calls, write_action("draft.new", hers), "");
            shot(&mut h, if typing { "4-le-sien-derriere" } else { "3-le-sien-devant" });
        }
    }
}
