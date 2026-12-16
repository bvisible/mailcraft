// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent)
//! « Trier avec Nora » with a host that keeps every call for the test to answer: what the server's answers say, read
//! warily; where nothing of it is offered; and each turn of the flow (no plan yet, `needs_plan`, a plan made in the
//! background, the tidying followed until it is done, an undo called again while some are left, the rhythm after it), the
//! person who only reads the mailbox, a site whose plan has no background assistants, and the server's refusals (403, 417)
//! said in its own words. A hosting page's mailbox of invented people at `example.org`.

use std::sync::mpsc::Sender;

use serde_json::{Value, json};

use super::super::testing::{Calls, ME, page};
use super::super::{NoraAnswer, NoraCall, SORTING_METHODS};
use super::*;
use crate::MailApp;

/// The page's mailbox, as the server names it (the page says no other name).
const BOX: &str = ME;

/// A hosting page's tab (nothing kept here) with its Inbox in view, and the host's calls.
fn hosted() -> (MailApp, Calls) {
    let (mut app, calls, _) = page(true);
    app.session.keeps_local = false;
    app.execute("folder.select", json!({"kind": "inbox"})).unwrap();
    assert_eq!(box_in_view(&app, true).as_deref(), Some(BOX));
    (app, calls)
}

/// Answer the latest call of `method` that has no answer yet, with `body` as the server writes it.
fn reply(calls: &Calls, method: &str, code: u16, body: Value) {
    let mut kept = calls.0.borrow_mut();
    let (call, to): &mut (NoraCall, Option<Sender<NoraAnswer>>) =
        kept.iter_mut().rev().find(|(call, to)| call.method == method && to.is_some()).unwrap_or_else(|| panic!("no call of {method}"));
    to.take().unwrap().send(NoraAnswer { id: call.id, status: code, body: body.to_string() }).unwrap();
}

/// The calls of `method` so far, by their arguments.
fn made(calls: &Calls, method: &str) -> Vec<Value> {
    calls.0.borrow().iter().filter(|(call, _)| call.method == method).map(|(call, _)| call.args.clone()).collect()
}

/// Whether a call of `method` waits for an answer.
fn waiting(calls: &Calls, method: &str) -> bool {
    calls.0.borrow().iter().any(|(call, to)| call.method == method && to.is_some())
}

fn ok(message: Value) -> Value {
    json!({"message": message})
}

/// What `state` says of the box: Nora on or off, the plan's state (""/"proposed"/"validated"), whether the caller may change it.
pub(crate) fn state(on: bool, plan: &str, may_set: bool) -> Value {
    json!({
        "account": BOX, "address": BOX, "available": true, "unavailable": "", "streams": true,
        "modes": [
            {"code": "clients", "label": "One folder per client"},
            {"code": "activity", "label": "By activity"},
            {"code": "streams", "label": "Notifications and newsletters only"}
        ],
        "intervals": [5, 15, 60], "secretary": true, "may_set": may_set, "on": on,
        "reading": {"enabled": true, "listened": true, "interval": 15, "folders": 4, "last_run_at": "2026-10-14 15:45:00", "next_at": "2026-10-14 16:00:00",
                    "next_said": "16:00", "failures": 0, "prepare_documents": false, "prepare_replies": false},
        "mine": null,
        "plan": if plan.is_empty() { Value::Null } else { json!({"status": plan, "mode": "clients", "folders": 4, "keep_unread_hours": 24, "proposed_at": "", "validated_at": "", "filed": 0}) },
        "tidy": {"status": "", "since": "", "run": "", "filed": 0, "left": 0, "seconds": 0, "waiting": 12, "asked_by": "", "asked_at": "", "done_at": "", "error": "", "days": [30, 90, 365, 0], "max": 5000},
        "asks": 1,
        "last_run": null
    })
}

/// A plan by client, as `plan` (and `propose`, `validate`) says it.
pub(crate) fn plan(status: &str) -> Value {
    json!({
        "account": BOX, "address": BOX, "status": status, "on": false, "mode": "clients", "wishes": "", "keep_unread_hours": 24, "may_set": true,
        "since_said": if status == "Validated" { "14.10.2026" } else { "" }, "proposed_at": "2026-10-14 15:50:00", "validated_by": "", "validated_at": null,
        "folders": [
            {"folder": "Clients", "holds": "One folder per client", "in_box": false, "count": 47, "examples": ["Devis 118"], "takes": "clients"},
            {"folder": "Notifications", "holds": "Tools", "in_box": false, "count": 8, "examples": [], "takes": "notifications"},
            {"folder": "Bulletins d'information", "holds": "Newsletters", "in_box": false, "count": 6, "examples": [], "takes": "newsletters"},
            {"folder": "Factures reçues", "holds": "Invoices", "in_box": true, "count": 18, "examples": [], "takes": "invoices"}
        ],
        "clients": {"shown": [{"name": "Atelier Exemple", "count": 33}, {"name": "Garage Exemple", "count": 14}], "more": 3, "more_count": 9, "total": 5, "mails": 56},
        "mails": 91, "tried": 30, "left": 6, "read": 91, "needed": 20, "filed": 0
    })
}

pub(crate) fn survey() -> Value {
    json!({"days": 30, "mails": 91, "sorted": 85, "kinds": {"notification": 8, "newsletter": 6, "invoice": 18, "question": 12, "unsorted": 6},
           "clients": 2, "client_mails": 47, "in_inbox": 35, "read_since": "2026-09-01 07:00:00", "catch_up": "done", "secretary": true})
}

/// The tidying, as `state.tidy` says it.
fn tidy(status: &str, run: &str, filed: u64) -> Value {
    json!({"status": status, "since": "", "run": run, "filed": filed, "left": 0, "seconds": 4.3, "waiting": 0, "asked_by": "Ada", "asked_at": "", "done_at": "", "error": "", "days": [30, 90, 365, 0], "max": 5000})
}

/// A journal whose newest run is `run`, a tidying that filed 23 mails.
pub(crate) fn journal(run: &str) -> Value {
    json!({
        "runs": [{
            "run": run, "kind": "tidy", "status": "done", "started_at": "2026-10-14 15:55:00", "ended_at": "2026-10-14 15:55:04", "seconds": 4.3,
            "filed": 23, "left": 6, "failed": 0, "undone": 0, "still_filed": 23,
            "folders": [
                {"folder": "Factures reçues", "parent": "", "leaf": "Factures reçues", "count": 9, "takes": "invoices"},
                {"folder": "Notifications", "parent": "", "leaf": "Notifications", "count": 7, "takes": "notifications"},
                {"folder": "Clients/Atelier Exemple", "parent": "Clients", "leaf": "Atelier Exemple", "count": 5, "takes": "clients"},
                {"folder": "Bulletins d'information", "parent": "", "leaf": "Bulletins d'information", "count": 2, "takes": "newsletters"}
            ],
            "kinds": {"invoices": 9, "notifications": 7, "clients": 5, "newsletters": 2},
            "can_undo": true
        }],
        "learned": [{"mail": "M1", "folder": "Notifications", "leaf": "Notifications", "from": "Outil Exemple", "subject": "Alerte", "at": "2026-10-14 15:30:00"}],
        "may_set": true
    })
}

fn asks() -> Value {
    json!({"asks": [{"name": "ASK-0001", "kind": "Family", "topic": "Task", "title": "Payment notices from your bank: shall I make a task of each?",
                     "context": "3 this month", "choices": [{"code": "task", "label": "Yes, a task"}, {"code": "none", "label": "No, file them"}], "box": BOX}],
           "retained": 2})
}

/// Frappe's refusal (`frappe.throw`): `exc_type` and the person's sentence in `_server_messages`.
fn thrown(exc: &str, words: &str) -> Value {
    let shown = json!({"message": words}).to_string();
    json!({"exc_type": exc, "_server_messages": json!([shown]).to_string()})
}

/// The window reads its answers.
fn take(app: &mut MailApp) {
    poll(app);
}

/// The window with the state of the box in view said: Nora on or off, the plan's state, the caller's rights.
fn with_state(on: bool, plan_status: &str, may_set: bool) -> (MailApp, Calls) {
    let (mut app, calls) = hosted();
    take(&mut app);
    assert_eq!(made(&calls, STATE), vec![json!({"account": BOX})], "the state of the box in view is asked");
    reply(&calls, STATE, 200, ok(state(on, plan_status, may_set)));
    take(&mut app);
    (app, calls)
}

#[test]
fn nothing_is_asked_in_a_window_that_keeps_its_mail_nor_through_a_host_that_doesnt_carry_it() {
    // The program that keeps its mail on the computer.
    let (mut app, calls, _) = page(true);
    app.execute("folder.select", json!({"kind": "inbox"})).unwrap();
    take(&mut app);
    assert!(made(&calls, STATE).is_empty());
    assert!(!offered(&app) && box_in_view(&app, true).is_none());
    // A hosting page whose host doesn't say it carries these calls (Neodesk before its list has them).
    app.session.keeps_local = false;
    app.services.nora.as_mut().unwrap().sorting = false;
    take(&mut app);
    assert!(made(&calls, STATE).is_empty());
    // Where it does: the state, once; not again before a minute.
    app.services.nora.as_mut().unwrap().sorting = true;
    take(&mut app);
    take(&mut app);
    assert_eq!(made(&calls, STATE).len(), 1);
}

#[test]
fn the_state_is_read_field_by_field() {
    let read = read_state(&state(true, "validated", true));
    assert!(read.available && read.on && read.may_set && read.secretary && read.streams && read.validated());
    assert_eq!(read.modes.iter().map(|m| m.code.as_str()).collect::<Vec<_>>(), ["clients", "activity", "streams"]);
    assert_eq!(read.intervals, [5, 15, 60]);
    assert_eq!((read.interval, read.next_said.as_str(), read.asks), (15, "16:00", 1));
    assert_eq!(read.tidy.as_ref().map(|t| t.status.as_str()), Some(""));
    // A box without secretary: nothing more.
    let bare = read_state(&json!({"available": true, "secretary": false, "may_set": true, "on": false, "reading": null, "plan": null, "tidy": null}));
    assert!(bare.available && !bare.secretary && bare.may_set && bare.plan_status.is_empty() && bare.tidy.is_none() && bare.interval == 0);
    // What isn't what it should be is nothing: a mode that is no code, an interval out of range, numbers as text, a list too long.
    let odd = read_state(&json!({
        "available": "1", "may_set": 0, "on": "true",
        "modes": [{"code": "Par projet!", "label": "Par projet"}, {"code": "clients", "label": ""}, {"code": "streams", "label": "Streams"}, 7],
        "intervals": [0, 15, 99999, "60", -5],
        "reading": {"interval": "15", "next_said": "10:45\u{202E}"},
        "plan": {"status": "Validated"},
        "tidy": {"status": "Running", "filed": 12.0, "run": "x".repeat(500)},
        "last_run": {"run": "R1", "kind": "Tidy", "status": "Partly undone", "filed": "5"},
        "asks": -3
    }));
    assert!(odd.available && !odd.may_set && odd.on);
    assert_eq!(odd.modes, vec![Mode { code: "streams".into(), label: "Streams".into() }]);
    assert_eq!(odd.intervals, [15]);
    assert_eq!((odd.interval, odd.next_said.as_str()), (15, "10:45"), "no character that turns text round");
    assert!(odd.validated() && odd.tidying());
    assert_eq!(odd.tidy.as_ref().map(|t| (t.filed, t.run.len())), Some((12, 0)), "a name too long is no name");
    let last = odd.last_run.unwrap();
    assert_eq!((last.kind.as_str(), last.status.as_str(), last.filed), ("tidy", "partly_undone", 5));
    assert_eq!(odd.asks, 0);
}

#[test]
fn the_plan_the_survey_the_journal_and_the_questions_are_read() {
    let plan = read_plan(&plan("Proposed"));
    assert_eq!(plan.status, "proposed");
    assert_eq!(
        plan.folders.iter().map(|f| f.folder.as_str()).collect::<Vec<_>>(),
        ["Clients", "Notifications", "Bulletins d'information", "Factures reçues"]
    );
    assert_eq!(plan.folders[0].takes, "clients");
    let clients = plan.clients.unwrap();
    assert_eq!(clients.shown, vec![("Atelier Exemple".to_string(), 33), ("Garage Exemple".to_string(), 14)]);
    assert_eq!((clients.more, clients.more_count, plan.keep_unread_hours), (3, 9, 24));
    assert!(read_plan(&json!({"queued": true, "mode": "activity"})).queued);
    let survey = read_survey(&survey());
    assert_eq!((survey.mails, survey.clients, survey.kind("notification"), survey.kind("newsletter"), survey.kind("order")), (91, 2, 8, 6, 0));
    let journal = read_journal(&journal("NFR-1"));
    let run = &journal.runs[0];
    assert_eq!((run.run.as_str(), run.kind.as_str(), run.filed, run.can_undo), ("NFR-1", "tidy", 23, true));
    assert_eq!(run.folders[2].said(), "Clients › Atelier Exemple");
    assert_eq!(run.folders[0].said(), "Factures reçues");
    assert_eq!(journal.learned[0].leaf, "Notifications");
    let (asked, retained) = read_asks(&asks());
    assert_eq!(asked[0].choices, vec![("task".to_string(), "Yes, a task".to_string()), ("none".to_string(), "No, file them".to_string())]);
    assert_eq!((asked[0].mailbox.as_str(), retained), (BOX, 2));
    // A question without a name or a title, a choice without a label: left out.
    assert!(read_asks(&json!({"asks": [{"name": "", "title": "t"}, {"name": "A", "title": ""}]})).0.is_empty());
    let undone = read_undone(&json!({"undone": 500, "moved": 2, "gone": 1, "failed": 0, "remaining": 23}));
    assert_eq!(undone, Undone { undone: 500, moved: 2, gone: 1, failed: 0, remaining: 23 });
}

#[test]
fn without_a_validated_plan_the_switch_opens_the_card_and_the_card_turns_nora_on_then_asks_for_a_plan() {
    let (mut app, calls) = with_state(false, "", true);
    act(&mut app, Intent::Switch { account: BOX.into(), on: true });
    assert!(made(&calls, SWITCH).is_empty(), "nothing is turned on before the card");
    let card = app.nora.sorting.card.clone().unwrap();
    assert_eq!((card.mode.as_str(), card.interval, card.prepare), ("clients", 15, false));
    app.nora.sorting.card.as_mut().unwrap().interval = 60;
    app.nora.sorting.card.as_mut().unwrap().prepare = true;
    act(&mut app, Intent::Activate);
    assert_eq!(made(&calls, SWITCH), vec![json!({"account": BOX, "on": 1, "interval": 60, "prepare_documents": 1, "prepare_replies": 1})]);
    // The server turns the reading on and says it needs a plan: the flow opens on one, made the way the card chose.
    let mut answered = state(true, "", true);
    answered["needs_plan"] = json!(true);
    reply(&calls, SWITCH, 200, ok(answered));
    take(&mut app);
    assert!(app.nora.sorting.card.is_none());
    assert!(app.nora.assist.open, "her pane is open on the flow");
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert!(flow.on_intent);
    assert_eq!(flow.stage, Stage::Proposing);
    assert_eq!(made(&calls, PROPOSE), vec![json!({"account": BOX, "mode": "clients", "keep_unread": 1})]);
    reply(&calls, PROPOSE, 200, ok(plan("Proposed")));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Plan);
    // « Ranger maintenant »: the plan validated as proposed, the new mail filed from now on (she was turned on), the inbox tidied.
    act(&mut app, Intent::FileNow);
    assert_eq!(made(&calls, VALIDATE), vec![json!({"account": BOX, "folders": null, "file_mails": 1, "tidy_days": 0})]);
}

#[test]
fn with_a_validated_plan_the_switch_turns_nora_on_and_off_at_once() {
    let (mut app, calls) = with_state(false, "validated", true);
    act(&mut app, Intent::Switch { account: BOX.into(), on: true });
    assert!(app.nora.sorting.card.is_none());
    assert_eq!(made(&calls, SWITCH), vec![json!({"account": BOX, "on": 1})]);
    reply(&calls, SWITCH, 200, ok(state(true, "validated", true)));
    take(&mut app);
    assert!(app.nora.sorting.available(BOX).unwrap().on);
    act(&mut app, Intent::Switch { account: BOX.into(), on: false });
    assert_eq!(made(&calls, SWITCH).last(), Some(&json!({"account": BOX, "on": 0})));
    // The plan was no longer validated meanwhile: the server says so, and the card asks how to file.
    let (mut app, calls) = with_state(false, "validated", true);
    act(&mut app, Intent::Switch { account: BOX.into(), on: true });
    let mut answered = state(false, "proposed", true);
    answered["needs_plan"] = json!(true);
    reply(&calls, SWITCH, 200, ok(answered));
    take(&mut app);
    assert!(app.nora.sorting.card.is_some());
}

#[test]
fn the_flow_reads_what_nora_read_offers_the_servers_ways_and_a_plan_by_activity_is_read_again_until_proposed() {
    let (mut app, calls) = with_state(false, "", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    for method in [SURVEY, JOURNAL] {
        assert!(waiting(&calls, method), "{method}");
    }
    assert_eq!(made(&calls, SURVEY), vec![json!({"account": BOX, "days": 30})]);
    reply(&calls, STATE, 200, ok(state(false, "", true)));
    reply(&calls, SURVEY, 200, ok(survey()));
    reply(&calls, JOURNAL, 200, ok(json!({"runs": [], "learned": [], "may_set": true})));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Choose);
    assert!(made(&calls, PLAN).is_empty(), "no plan yet: none is asked");
    let activity = app.nora.sorting.available(BOX).unwrap().modes[1].clone();
    act(&mut app, Intent::Choose(activity));
    reply(&calls, PROPOSE, 200, ok(json!({"queued": true, "mode": "activity"})));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Proposing);
    // Read again a few seconds later, until the server says it is proposed.
    app.nora.sorting.flow.as_mut().unwrap().next = 0.0;
    take(&mut app);
    reply(&calls, PLAN, 200, ok(json!({"status": "", "folders": [], "may_set": true})));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Proposing);
    app.nora.sorting.flow.as_mut().unwrap().next = 0.0;
    take(&mut app);
    reply(&calls, PLAN, 200, ok(plan("Proposed")));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Plan);
    // Given up after two minutes, with why.
    act(&mut app, Intent::NewPlan);
    let mode = app.nora.sorting.available(BOX).unwrap().modes[1].clone();
    act(&mut app, Intent::Choose(mode));
    reply(&calls, PROPOSE, 200, ok(json!({"queued": true})));
    take(&mut app);
    app.nora.sorting.flow.as_mut().unwrap().since -= PLAN_GIVE_UP_MS + 1.0;
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!(flow.stage, Stage::Choose);
    assert!(flow.error.as_deref().is_some_and(|e| e.contains("too long")), "{:?}", flow.error);
}

// //// Neoffice — nothing said Nora was filing (neoffice-maintenance#4120).
#[test]
fn the_status_bar_says_what_nora_does_with_the_mail() {
    use super::super::sorting_view::status_said;
    let (mut app, calls) = with_state(true, "validated", true);
    assert_eq!(status_said(&app).unwrap().1, format!("Nora files {BOX} · next run at 16:00"));
    let today = app.session.today();
    let mut said = state(true, "validated", true);
    said["last_run"] = json!({
        "run": "R1", "kind": "reading", "status": "completed", "filed": 1, "seconds": 0.4,
        "started_at": format!("{:04}-{:02}-{:02} 08:35:00", today.year, today.month, today.day),
    });
    app.nora.sorting.boxes.get_mut(BOX).unwrap().asked_at = 0.0;
    take(&mut app);
    app.session.driver.round.last_auto = 1.0;
    reply(&calls, STATE, 200, ok(said));
    take(&mut app);
    take(&mut app);
    assert_eq!(status_said(&app), Some((BOX.to_string(), format!("{BOX}: Nora filed 1 message at 08:35 · next run at 16:00"))));
    assert_eq!(app.session.driver.round.last_auto, 0.0, "she filed: the mail is read now, not at the next interval");
    let (app, _calls) = with_state(false, "validated", true);
    assert_eq!(status_said(&app), None, "a box she doesn't file says nothing");
}

// //// Neoffice — the journal open in her pane takes the run she made since (neoffice-maintenance#4120).
#[test]
fn the_journal_in_her_pane_takes_the_run_she_made_since() {
    let (mut app, calls) = with_state(true, "validated", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: true });
    take(&mut app);
    reply(&calls, JOURNAL, 200, ok(journal("R0")));
    reply(&calls, STATE, 200, ok(state(true, "validated", true)));
    take(&mut app);
    take(&mut app);
    let whole = |calls: &Calls| made(calls, JOURNAL).iter().filter(|a| a["limit"] == JOURNAL_RUNS).count();
    assert_eq!(whole(&calls), 1, "asked once, at the opening");
    app.nora.sorting.boxes.get_mut(BOX).unwrap().asked_at = 0.0;
    take(&mut app);
    let mut said = state(true, "validated", true);
    said["last_run"] = json!({
        "run": "R1", "kind": "reading", "status": "completed", "filed": 1, "seconds": 0.4,
        "started_at": "2026-12-16 10:35:00",
    });
    reply(&calls, STATE, 200, ok(said));
    take(&mut app);
    take(&mut app);
    assert_eq!(whole(&calls), 2, "she filed since: her journal is read again");
}

// //// Neoffice — the link is drawn only when the server says it can: an older one has no « undo all » (#4120).
#[test]
fn undo_all_is_offered_only_by_a_server_that_says_it_can() {
    assert!(read_journal(&json!({"runs": [], "may_set": true, "undo_all": true})).undo_all);
    assert!(!read_journal(&json!({"runs": [], "may_set": true})).undo_all);
}

// //// Neoffice — « Undo all » puts back everything she filed, whatever the run, after a yes (neoffice-maintenance#4120).
#[test]
fn undo_all_is_asked_first_then_goes_on_until_nothing_is_left() {
    let (mut app, calls) = with_state(true, "validated", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: true });
    take(&mut app);
    act(&mut app, Intent::UndoAll { sure: false });
    assert!(made(&calls, UNDO).is_empty(), "asked first");
    assert!(app.nora.sorting.flow.as_ref().unwrap().confirm_undo_all);
    act(&mut app, Intent::KeepFiled);
    assert!(!app.nora.sorting.flow.as_ref().unwrap().confirm_undo_all);
    act(&mut app, Intent::UndoAll { sure: false });
    act(&mut app, Intent::UndoAll { sure: true });
    let every = json!({"account": BOX, "every": 1});
    assert_eq!(made(&calls, UNDO), vec![every.clone()]);
    reply(&calls, UNDO, 200, ok(json!({"undone": 500, "moved": 0, "gone": 0, "failed": 0, "remaining": 1})));
    take(&mut app);
    assert_eq!(made(&calls, UNDO), vec![every.clone(), every]);
    // What she says at the end counts every call's mails, not the last one's.
    reply(&calls, UNDO, 200, ok(json!({"undone": 12, "moved": 0, "gone": 0, "failed": 0, "remaining": 0})));
    take(&mut app);
    let said = app.nora.sorting.flow.as_ref().unwrap().said.clone().unwrap_or_default();
    assert!(said.contains("512"), "{said}");
}

#[test]
fn file_now_validates_and_follows_the_tidying_until_it_is_done_then_reads_the_journal() {
    let (mut app, calls) = with_state(false, "proposed", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(state(false, "proposed", true)));
    take(&mut app);
    reply(&calls, PLAN, 200, ok(plan("Proposed")));
    reply(&calls, SURVEY, 200, ok(survey()));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Plan);
    act(&mut app, Intent::FileNow);
    assert_eq!(made(&calls, VALIDATE), vec![json!({"account": BOX, "folders": null, "file_mails": 0, "tidy_days": 0})]);
    let mut validated = plan("Validated");
    validated["tidy"] = tidy("running", "NFR-7", 0);
    reply(&calls, VALIDATE, 200, ok(validated));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!((flow.stage, flow.tidy_run.as_str()), (Stage::Tidying, "NFR-7"));
    // Followed by the state, every two seconds, until it is done.
    let mut running = state(false, "validated", true);
    running["tidy"] = tidy("running", "NFR-7", 12);
    reply(&calls, STATE, 200, ok(running.clone()));
    take(&mut app);
    app.nora.sorting.flow.as_mut().unwrap().next = 0.0;
    take(&mut app);
    reply(&calls, STATE, 200, ok(running));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Tidying);
    assert_eq!(app.nora.sorting.available(BOX).unwrap().tidy.as_ref().unwrap().filed, 12);
    app.nora.sorting.flow.as_mut().unwrap().next = 0.0;
    take(&mut app);
    let mut done = state(false, "validated", true);
    done["tidy"] = tidy("done", "NFR-7", 23);
    reply(&calls, STATE, 200, ok(done));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Done);
    assert!(waiting(&calls, JOURNAL));
    reply(&calls, JOURNAL, 200, ok(journal("NFR-7")));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!(flow.journal.as_ref().unwrap().runs[0].run, "NFR-7");
}

// //// Neoffice (maintenance#4120): the delay and the invoices are asked before filing, and a sender's folder keeps its
// senders.
#[test]
fn the_delay_and_the_invoices_are_asked_then_filed_with_the_senders() {
    let (mut app, calls) = with_state(false, "proposed", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(state(false, "proposed", true)));
    take(&mut app);
    let mut by_sender = plan("Proposed");
    by_sender["keep_days"] = json!(7);
    by_sender["folders"] = json!([
        {"folder": "Hebergeur", "holds": "What Hebergeur writes.", "count": 62, "takes": "", "senders": ["@hebergeur.example"]},
        {"folder": "Factures reçues", "holds": "Invoices", "count": 18, "takes": "supplier_invoices", "senders": []}
    ]);
    reply(&calls, PLAN, 200, ok(by_sender));
    reply(&calls, SURVEY, 200, ok(survey()));
    take(&mut app);
    act(&mut app, Intent::KeepDays(30));
    act(&mut app, Intent::PerSupplier(false));
    act(&mut app, Intent::FileNow);
    let folders = json!([
        {"folder": "Hebergeur", "holds": "What Hebergeur writes.", "takes": "", "senders": ["@hebergeur.example"]},
        {"folder": "Factures reçues", "holds": "Invoices", "takes": "invoices"}
    ]);
    assert_eq!(made(&calls, VALIDATE), vec![json!({"account": BOX, "folders": folders, "file_mails": 0, "tidy_days": 0, "keep_days": 30})]);
}

// //// Neoffice (maintenance#4120): a plan only proposed offers another way to file, as a validated one offers a new plan:
// a way chosen by mistake is left without filing first.
#[test]
fn a_plan_offers_another_way_before_it_is_validated_and_after() {
    use egui_kittest::kittest::Queryable as _;
    for (status, answer, words) in [("proposed", "Proposed", "Another way to file"), ("validated", "Validated", "Make a new plan")] {
        let (mut app, calls) = with_state(false, status, true);
        act(&mut app, Intent::Open { account: BOX.into(), journal: false });
        reply(&calls, STATE, 200, ok(state(false, status, true)));
        take(&mut app);
        reply(&calls, PLAN, 200, ok(plan(answer)));
        reply(&calls, SURVEY, 200, ok(survey()));
        take(&mut app);
        let cx = crate::nora::sorting_view::FlowCx {
            today: mailcraft_time::Date::new(2026, 12, 16).unwrap(),
            now: 0.0,
            address: BOX.into(),
            changing: false,
            show_box: false,
        };
        let sorting = &mut app.nora.sorting;
        let mut harness = egui_kittest::Harness::new_ui(|ui| {
            let flow = sorting.flow.as_mut().unwrap();
            let state = sorting.boxes.get(&flow.account).and_then(|known| known.state.as_ref());
            crate::nora::sorting_view::flow(ui, flow, state, &mut sorting.questions, &cx);
        });
        harness.run();
        assert!(harness.query_by_label(words).is_some(), "{status}: « {words} » is offered");
    }
}

/// A flow that follows the tidying of the inbox, its state read every two seconds, at the moment it is running.
fn tidying_flow() -> (MailApp, Calls) {
    let (mut app, calls) = with_state(false, "validated", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(state(false, "validated", true)));
    take(&mut app);
    reply(&calls, PLAN, 200, ok(plan("Validated")));
    take(&mut app);
    act(&mut app, Intent::FileNow);
    reply(&calls, TIDY, 200, ok(tidy("running", "NFR-8", 0)));
    take(&mut app);
    let mut running = state(false, "validated", true);
    running["tidy"] = tidy("running", "NFR-8", 12);
    reply(&calls, STATE, 200, ok(running));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Tidying);
    assert_eq!(app.nora.sorting.available(BOX).unwrap().tidy.as_ref().unwrap().filed, 12);
    (app, calls)
}

/// The next look at the tidying, now.
fn look_now(app: &mut MailApp) {
    app.nora.sorting.flow.as_mut().unwrap().next = 0.0;
    take(app);
}

#[test]
fn a_server_that_restarts_while_the_tidying_runs_does_not_end_it_on_screen() {
    let (mut app, calls) = tidying_flow();
    // One look lands on the restart (a 502, then the connection lost): nothing of it is said, what was shown stays, and the
    // server, which went on filing, is asked again.
    for code in [502, 0] {
        look_now(&mut app);
        reply(&calls, STATE, code, if code == 0 { json!("the connection was refused") } else { json!({}) });
        take(&mut app);
        let flow = app.nora.sorting.flow.as_ref().unwrap();
        assert_eq!(flow.stage, Stage::Tidying);
        assert!(flow.error.is_none(), "code {code}: {:?}", flow.error);
        assert_eq!(app.nora.sorting.available(BOX).unwrap().tidy.as_ref().unwrap().filed, 12, "code {code}: its last state stays");
    }
    // It answers again, the tidying done: the flow ends as it should, with no error left on it.
    look_now(&mut app);
    let mut done = state(false, "validated", true);
    done["tidy"] = tidy("done", "NFR-8", 23);
    reply(&calls, STATE, 200, ok(done));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!(flow.stage, Stage::Done);
    assert!(flow.error.is_none(), "{:?}", flow.error);
    assert!(waiting(&calls, JOURNAL));
}

#[test]
fn a_tidying_that_cannot_be_reached_for_two_minutes_says_so_and_a_refusal_is_said_at_once() {
    let (mut app, calls) = tidying_flow();
    // Unreachable for longer than it is waited for: said, in words, never as « HTTP 502 ».
    look_now(&mut app);
    app.nora.sorting.boxes.get_mut(BOX).unwrap().state_down_since = Some(crate::now_ms() - STATE_GIVE_UP_MS - 1_000.0);
    reply(&calls, STATE, 502, json!({}));
    take(&mut app);
    let said = app.nora.sorting.flow.as_ref().unwrap().error.clone().unwrap_or_default();
    assert_eq!(said, "Nora couldn't do it: the server is not answering right now");
    // It answers again: what was said of the failed look goes away with it.
    look_now(&mut app);
    let mut running = state(false, "validated", true);
    running["tidy"] = tidy("running", "NFR-8", 30);
    reply(&calls, STATE, 200, ok(running));
    take(&mut app);
    assert!(app.nora.sorting.flow.as_ref().unwrap().error.is_none(), "{:?}", app.nora.sorting.flow.as_ref().unwrap().error);
    // A refusal is not waited out: a mailbox that is no longer the person's.
    look_now(&mut app);
    reply(&calls, STATE, 417, thrown("ValidationError", "Vous ne lisez pas cette boîte dans NeoMail."));
    take(&mut app);
    let said = app.nora.sorting.flow.as_ref().unwrap().error.clone().unwrap_or_default();
    assert!(said.contains("Vous ne lisez pas cette boîte"), "{said}");
}

#[test]
fn the_banners_state_stays_shown_when_a_look_at_it_lands_on_a_restart() {
    let (mut app, calls) = with_state(true, "validated", true);
    assert!(app.nora.sorting.available(BOX).is_some());
    // The minute's look at the box in view, answered by a restarting server: the banner is not blanked for the next minute.
    app.nora.sorting.boxes.get_mut(BOX).unwrap().asked_at = 0.0;
    take(&mut app);
    reply(&calls, STATE, 502, json!({}));
    take(&mut app);
    assert!(app.nora.sorting.available(BOX).is_some(), "the last state stays");
}

#[test]
fn a_validated_plan_tidies_without_validating_again_and_a_plan_changed_goes_as_the_person_left_it() {
    let (mut app, calls) = with_state(false, "validated", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(state(false, "validated", true)));
    take(&mut app);
    reply(&calls, PLAN, 200, ok(plan("Validated")));
    take(&mut app);
    act(&mut app, Intent::FileNow);
    assert!(made(&calls, VALIDATE).is_empty());
    assert_eq!(made(&calls, TIDY), vec![json!({"account": BOX, "days": 0})]);
    reply(&calls, TIDY, 200, ok(tidy("running", "NFR-8", 0)));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Tidying);
    // « Modifier »: a folder renamed, another left out.
    app.nora.sorting.flow.as_mut().unwrap().enter(Stage::Plan, 0.0);
    act(&mut app, Intent::Edit);
    let rows = app.nora.sorting.flow.as_mut().unwrap().editing.as_mut().unwrap();
    rows[1].folder = "  Alertes ".into();
    rows[2].kept = false;
    act(&mut app, Intent::FileNow);
    let sent = made(&calls, VALIDATE);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0]["folders"],
        json!([
            {"folder": "Clients", "holds": "One folder per client", "takes": "clients"},
            {"folder": "Alertes", "holds": "Tools", "takes": "notifications"},
            {"folder": "Factures reçues", "holds": "Invoices", "takes": "invoices"}
        ])
    );
}

#[test]
fn an_undo_is_called_again_while_the_server_says_some_are_left() {
    let (mut app, calls) = with_state(true, "validated", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: true });
    reply(&calls, JOURNAL, 200, ok(journal("NFR-9")));
    take(&mut app);
    act(&mut app, Intent::Undo("NFR-9".into()));
    assert_eq!(made(&calls, UNDO), vec![json!({"account": BOX, "run": "NFR-9"})]);
    reply(&calls, UNDO, 200, ok(json!({"undone": 500, "moved": 0, "gone": 0, "failed": 0, "remaining": 23})));
    take(&mut app);
    assert_eq!(made(&calls, UNDO).len(), 2, "called again at once");
    reply(&calls, UNDO, 200, ok(json!({"undone": 21, "moved": 2, "gone": 0, "failed": 0, "remaining": 0})));
    take(&mut app);
    let said = app.nora.sorting.flow.as_ref().unwrap().said.clone().unwrap();
    assert!(said.contains("21 messages are back") && said.contains("2 messages moved by someone"), "{said}");
    assert!(waiting(&calls, JOURNAL) && waiting(&calls, STATE), "the journal and the state are read again");
}

#[test]
fn the_person_who_only_reads_the_mailbox_changes_nothing() {
    let (mut app, calls) = with_state(true, "validated", false);
    act(&mut app, Intent::Switch { account: BOX.into(), on: false });
    assert!(made(&calls, SWITCH).is_empty() && app.nora.sorting.card.is_none());
    let home = super::super::sorting_view::home_of(&app).unwrap();
    assert!(!home.may_set && home.on);
}

#[test]
fn a_site_whose_plan_has_no_background_assistants_shows_nothing() {
    let (mut app, calls) = hosted();
    take(&mut app);
    let mut off = state(false, "", true);
    off["available"] = json!(false);
    off["unavailable"] = json!("plan");
    reply(&calls, STATE, 200, ok(off));
    take(&mut app);
    assert!(app.nora.sorting.available(BOX).is_none());
    assert!(super::super::sorting_view::home_of(&app).is_none());
    act(&mut app, Intent::Switch { account: BOX.into(), on: true });
    assert!(made(&calls, SWITCH).is_empty() && app.nora.sorting.card.is_none());
}

#[test]
fn a_refusal_is_said_in_the_servers_words() {
    // 403: the person doesn't read the box. Nothing of it is shown.
    let (mut app, calls) = hosted();
    take(&mut app);
    reply(&calls, STATE, 403, thrown("PermissionError", "Vous ne lisez pas cette boîte dans NeoMail."));
    take(&mut app);
    assert!(app.nora.sorting.available(BOX).is_none());
    // 417: a plan that can't be validated; the flow says why, as the server wrote it.
    let (mut app, calls) = with_state(false, "proposed", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(state(false, "proposed", true)));
    take(&mut app);
    reply(&calls, PLAN, 200, ok(plan("Proposed")));
    take(&mut app);
    act(&mut app, Intent::FileNow);
    reply(&calls, VALIDATE, 417, thrown("ValidationError", "Nora range cette boîte en ce moment : réessayez dans une minute."));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!(flow.stage, Stage::Plan);
    assert!(
        flow.error.as_deref().is_some_and(|e| e.contains("Nora range cette boîte en ce moment : réessayez dans une minute.")),
        "{:?}",
        flow.error
    );
    // 403 on a change: the server's sentence too.
    act(&mut app, Intent::Undo("NFR-1".into()));
    reply(
        &calls,
        UNDO,
        403,
        thrown("PermissionError", "Seule la personne qui a lancé la secrétaire ou le propriétaire de la boîte peut faire cela."),
    );
    take(&mut app);
    assert!(app.nora.sorting.flow.as_ref().unwrap().error.as_deref().is_some_and(|e| e.contains("Seule la personne")));
}

#[test]
fn carrying_on_validates_the_filing_then_sets_the_rhythm_and_an_answer_goes_by_button() {
    let (mut app, calls) = with_state(false, "validated", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: true });
    act(&mut app, Intent::Continue(Some(60)));
    assert_eq!(made(&calls, VALIDATE), vec![json!({"account": BOX, "file_mails": 1})]);
    reply(&calls, VALIDATE, 200, ok(plan("Validated")));
    take(&mut app);
    assert_eq!(made(&calls, SWITCH), vec![json!({"account": BOX, "interval": 60})]);
    reply(&calls, SWITCH, 200, ok(state(true, "validated", true)));
    take(&mut app);
    assert!(app.nora.sorting.flow.as_ref().unwrap().said.as_deref().is_some_and(|s| s.contains("Every hour")));
    // « Non, quand je le demande »: nothing asked of the server.
    act(&mut app, Intent::Continue(None));
    assert_eq!(made(&calls, VALIDATE).len(), 1);
}

/// Two questions of two mailboxes, as `nora.api.asks.mine` says them.
fn mine() -> Value {
    json!({"asks": [
        {"name": "ASK-0001", "kind": "Family", "topic": "Task", "title": "Payment notices from your bank: shall I make a task of each?",
         "context": "3 this month", "choices": [{"code": "task", "label": "Yes, a task"}, {"code": "none", "label": "No, file them"}], "box": BOX},
        {"name": "ASK-0002", "kind": "Sender", "topic": "Side", "title": "Is Garage Exemple a client or a supplier?",
         "context": "", "choices": [{"code": "client", "label": "A client"}, {"code": "supplier", "label": "A supplier"}], "box": "team@example.org"}
    ], "retained": 2})
}

/// The window with Nora's questions said.
fn with_questions() -> (MailApp, Calls) {
    let (mut app, calls) = hosted();
    take(&mut app);
    assert_eq!(made(&calls, MINE), vec![json!({})], "all the person's questions, of all their mailboxes");
    reply(&calls, MINE, 200, ok(mine()));
    take(&mut app);
    assert_eq!(app.nora.sorting.questions.list.len(), 2);
    (app, calls)
}

#[test]
fn nora_s_questions_are_read_when_the_window_starts_every_fifteen_minutes_and_when_her_pane_opens() {
    let (mut app, calls) = with_questions();
    take(&mut app);
    assert_eq!(made(&calls, MINE).len(), 1, "not again at once: each read shows new ones");
    // Her pane opens a minute later: read again; a moment later: not.
    app.nora.sorting.questions.asked_at -= QUESTIONS_FRESH_MS + 1.0;
    app.run("ui.noraAssistant", json!({"open": true})).unwrap();
    take(&mut app);
    assert_eq!(made(&calls, MINE).len(), 2);
    reply(&calls, MINE, 200, ok(json!({"asks": [], "retained": 2})));
    take(&mut app);
    assert!(app.nora.sorting.questions.list.is_empty());
    app.run("ui.noraAssistant", json!({"open": false})).unwrap();
    app.run("ui.noraAssistant", json!({"open": true})).unwrap();
    take(&mut app);
    assert_eq!(made(&calls, MINE).len(), 2);
    // Fifteen minutes on.
    app.nora.sorting.questions.asked_at -= QUESTIONS_EVERY_MS;
    take(&mut app);
    assert_eq!(made(&calls, MINE).len(), 3);
    // A person who has none to answer (a portal account): none shown.
    reply(&calls, MINE, 403, thrown("PermissionError", "Not permitted"));
    take(&mut app);
    assert!(app.nora.sorting.questions.list.is_empty());
}

#[test]
fn a_question_answered_by_a_button_goes_and_nora_says_what_she_noted() {
    let (mut app, calls) = with_questions();
    act(&mut app, Intent::Answer("ASK-0001".into(), "task".into()));
    assert_eq!(made(&calls, ANSWER), vec![json!({"name": "ASK-0001", "choice": "task", "channel": "button"})]);
    reply(&calls, ANSWER, 200, ok(json!({"done": true, "said": "Noted: Yes, a task", "corrected": "2 notices made into tasks.", "run": ""})));
    take(&mut app);
    let questions = &app.nora.sorting.questions;
    assert_eq!(questions.list.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["ASK-0002"]);
    let noted = questions.noted.clone().unwrap();
    assert_eq!((noted.words.as_str(), noted.run.as_str()), ("Noted: Yes, a task 2 notices made into tasks.", ""), "nothing moved: nothing to undo");
}

#[test]
fn an_answer_in_ones_own_words_is_confirmed_as_nora_would_keep_it() {
    let (mut app, calls) = with_questions();
    // Nothing typed: nothing sent.
    act(&mut app, Intent::SayAnswer("ASK-0002".into()));
    assert!(made(&calls, ANSWER).is_empty());
    app.nora.sorting.questions.drafts.insert("ASK-0002".into(), "  it repairs  our vans, a supplier ".into());
    act(&mut app, Intent::SayAnswer("ASK-0002".into()));
    assert_eq!(made(&calls, ANSWER), vec![json!({"name": "ASK-0002", "text": "it repairs our vans, a supplier", "channel": "text"})]);
    reply(&calls, ANSWER, 200, ok(json!({"confirm": {"retained": "Garage Exemple is a supplier.", "choice": "supplier", "scope": "sender"}})));
    take(&mut app);
    let confirming = app.nora.sorting.questions.confirming.get("ASK-0002").cloned().unwrap();
    assert_eq!(confirming, Confirming { retained: "Garage Exemple is a supplier.".into(), choice: "supplier".into(), scope: "sender".into() });
    // « Dire autrement » puts it aside; the person changes Nora's sentence and confirms it.
    act(&mut app, Intent::Rephrase("ASK-0002".into()));
    assert!(app.nora.sorting.questions.confirming.is_empty());
    app.nora
        .sorting
        .questions
        .confirming
        .insert("ASK-0002".into(), Confirming { retained: "Garage Exemple repairs our vans: a supplier.".into(), ..confirming });
    act(&mut app, Intent::ConfirmAnswer("ASK-0002".into()));
    assert_eq!(
        made(&calls, CONFIRM),
        vec![json!({"name": "ASK-0002", "retained": "Garage Exemple repairs our vans: a supplier.", "choice": "supplier", "scope": "sender"})]
    );
    reply(&calls, CONFIRM, 200, ok(json!({"done": true, "said": "Noted: Garage Exemple repairs our vans: a supplier.", "corrected": ""})));
    take(&mut app);
    let questions = &app.nora.sorting.questions;
    assert!(questions.list.iter().all(|a| a.name != "ASK-0002") && questions.drafts.is_empty() && questions.confirming.is_empty());
    assert_eq!(questions.noted.as_ref().map(|n| n.words.as_str()), Some("Noted: Garage Exemple repairs our vans: a supplier."));
}

#[test]
fn later_puts_a_question_off_and_a_question_that_isnt_the_persons_goes_without_a_word() {
    let (mut app, calls) = with_questions();
    act(&mut app, Intent::Later("ASK-0001".into()));
    assert_eq!(made(&calls, LATER), vec![json!({"name": "ASK-0001"})]);
    reply(&calls, LATER, 200, ok(json!({"ok": true})));
    take(&mut app);
    assert_eq!(app.nora.sorting.questions.list.len(), 1);
    // 403: not the person's to answer (the person in charge changed meanwhile): it goes, nothing said.
    act(&mut app, Intent::Answer("ASK-0002".into(), "client".into()));
    reply(&calls, ANSWER, 403, thrown("PermissionError", "Only the person in charge of this mailbox answers Nora's questions."));
    take(&mut app);
    assert!(app.nora.sorting.questions.list.is_empty() && app.nora.sorting.questions.error.is_none());
    // 417: the server's words.
    let (mut app, calls) = with_questions();
    act(&mut app, Intent::Answer("ASK-0001".into(), "maybe".into()));
    reply(&calls, ANSWER, 417, thrown("ValidationError", "Cette réponse n'est pas une de celles que Nora proposait."));
    take(&mut app);
    assert_eq!(app.nora.sorting.questions.list.len(), 2);
    assert!(app.nora.sorting.questions.error.as_deref().is_some_and(|e| e.contains("Cette réponse n'est pas une de celles que Nora proposait.")));
}

#[test]
fn the_banner_reads_the_last_run_once_and_says_it() {
    let (mut app, calls) = hosted();
    take(&mut app);
    let mut on = state(true, "validated", true);
    on["last_run"] = json!({"run": "NFR-3", "kind": "reading", "status": "done", "started_at": "2026-10-14 15:30:00", "filed": 29, "seconds": 2.0});
    reply(&calls, STATE, 200, ok(on));
    take(&mut app);
    take(&mut app);
    assert_eq!(made(&calls, JOURNAL), vec![json!({"account": BOX, "limit": 1})]);
    reply(&calls, JOURNAL, 200, ok(journal("NFR-3")));
    take(&mut app);
    take(&mut app);
    assert_eq!(made(&calls, JOURNAL).len(), 1, "read once for that run");
    let latest = app.nora.sorting.boxes.get(BOX).and_then(|k| k.latest.clone()).unwrap();
    let today = app.session.today();
    let said = super::super::sorting_view::run_summary(&latest, today);
    assert_eq!(said, "Today at 15:55: 7 notifications, 2 newsletters, 5 messages from clients and 9 invoices filed.");
    let yesterday = Run { started_at: "2026-10-13 09:05:00".into(), ..latest.clone() };
    assert!(super::super::sorting_view::run_summary(&yesterday, today).starts_with("On 10/13 at 09:05: "));
}

#[test]
fn every_call_is_one_of_the_methods_with_a_plain_object() {
    let (mut app, calls) = with_state(false, "", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    act(&mut app, Intent::Switch { account: BOX.into(), on: true });
    act(&mut app, Intent::Activate);
    for (call, _) in calls.0.borrow().iter() {
        assert!(SORTING_METHODS.contains(&call.method), "{}", call.method);
        let args = call.args.as_object().unwrap();
        assert!(!args.contains_key("cmd"));
        assert!(call.args.to_string().len() < 8 * 1024);
    }
    assert_eq!(every(5), "Every 5 minutes");
    assert_eq!(every(15), "Every 15 minutes");
    assert_eq!(every(60), "Every hour");
    assert_eq!(every(120), "Every 2 hours");
}

#[test]
fn an_answer_to_a_question_of_a_familys_folder_moves_what_was_filed_and_annuler_undoes_it() {
    let (mut app, calls) = hosted();
    take(&mut app);
    reply(
        &calls,
        MINE,
        200,
        ok(json!({"asks": [{"name": "ASK-0007", "kind": "Family", "topic": "Folder",
            "title": "« Payment notice no. 117 »: shall I put them in « Invoices received » or in « Notifications »?",
            "context": "In the last 30 days I filed 4 in « Invoices received » and 3 in « Notifications ».",
            "choices": [{"code": "folder_1", "label": "Invoices received"}, {"code": "folder_2", "label": "Notifications"}, {"code": "inbox", "label": "Leave them in the inbox"}],
            "box": BOX}], "retained": 0})),
    );
    take(&mut app);
    act(&mut app, Intent::Answer("ASK-0007".into(), "folder_2".into()));
    assert_eq!(made(&calls, ANSWER), vec![json!({"name": "ASK-0007", "choice": "folder_2", "channel": "button"})]);
    reply(
        &calls,
        ANSWER,
        200,
        ok(
            json!({"done": true, "said": "Noted: Notifications", "corrected": "4 mails of this family were moved to « Notifications ».", "run": "NFR-C1"}),
        ),
    );
    take(&mut app);
    let noted = app.nora.sorting.questions.noted.clone().unwrap();
    assert_eq!((noted.account.as_str(), noted.run.as_str()), (BOX, "NFR-C1"));
    assert!(app.nora.sorting.questions.list.is_empty());
    // « Annuler »: the correction undone in its mailbox, called again while some are left.
    act(&mut app, Intent::UndoNoted);
    assert_eq!(made(&calls, UNDO), vec![json!({"account": BOX, "run": "NFR-C1"})]);
    reply(&calls, UNDO, 200, ok(json!({"undone": 3, "moved": 0, "gone": 0, "failed": 0, "remaining": 1})));
    take(&mut app);
    assert_eq!(made(&calls, UNDO).len(), 2);
    reply(&calls, UNDO, 200, ok(json!({"undone": 1, "moved": 0, "gone": 0, "failed": 0, "remaining": 0})));
    take(&mut app);
    let noted = app.nora.sorting.questions.noted.clone().unwrap();
    assert_eq!((noted.words.as_str(), noted.run.as_str()), ("1 message is back where it was.", ""));
    // The journal's correction: what it was about.
    let journal = read_journal(&json!({"runs": [{"run": "NFR-C1", "kind": "correction", "ask": "ASK-0007", "about": "Payment notice no. 117",
        "status": "undone", "started_at": "2026-10-14 15:58:00", "filed": 4, "still_filed": 0, "folders": [], "kinds": {"notifications": 4, "inbox": 0}, "can_undo": false}]}));
    assert_eq!((journal.runs[0].kind.as_str(), journal.runs[0].about.as_str()), ("correction", "Payment notice no. 117"));
}

// ---- the first time: a mailbox Nora has never read ----

/// What `state` says of a box Nora has never read (no secretary yet): `may_set` for whoever reads it, nothing else.
pub(crate) fn unread_state(may_set: bool) -> Value {
    let mut said = state(false, "", may_set);
    for (key, value) in [("secretary", json!(false)), ("reading", Value::Null), ("tidy", Value::Null), ("asks", json!(0))] {
        said[key] = value;
    }
    said
}

/// Where her reading of the days stands, as `survey.reading` and `state.tidy.reading` say it: `status`, 120 of 1248 sorted.
pub(crate) fn reading(status: &str) -> Value {
    json!({"status": status, "since": "2026-09-14", "read": 120, "total": 1248, "counted": true, "reaches": false,
           "done": status == "done", "now": true, "error": ""})
}

/// What `survey` (and `begin`) says while Nora reads a mailbox for the first time: `mails` read so far, her reading
/// `status` ("": a server that doesn't say where it stands).
pub(crate) fn first_reading(mails: u64, status: &str) -> Value {
    json!({"days": 30, "mails": mails, "sorted": 0, "kinds": {}, "clients": 0, "client_mails": 0, "in_inbox": mails, "read_since": "",
           "catch_up": status, "secretary": true, "reading": if status.is_empty() { Value::Null } else { reading(status) }})
}

/// The flow opened on a box whose state the server says now is `said`.
fn opened_on(said: Value) -> (MailApp, Calls) {
    let (mut app, calls) = hosted();
    take(&mut app);
    reply(&calls, STATE, 200, ok(said.clone()));
    take(&mut app);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    (app, calls)
}

#[test]
fn a_mailbox_nora_has_never_read_is_started_on_first_then_read_and_the_way_to_file_is_chosen() {
    let (mut app, calls) = opened_on(unread_state(true));
    // Nothing read nor proposed of it before the server says what it is now.
    assert!(made(&calls, SURVEY).is_empty() && made(&calls, SWITCH).is_empty() && made(&calls, PROPOSE).is_empty());
    reply(&calls, STATE, 200, ok(unread_state(true)));
    take(&mut app);
    // Started on (`begin`: her secretary made, her reading of its last 30 days started), before anything is proposed.
    assert_eq!(made(&calls, BEGIN), vec![json!({"account": BOX, "days": 30})]);
    assert!(made(&calls, SWITCH).is_empty() && made(&calls, SURVEY).is_empty() && made(&calls, PROPOSE).is_empty());
    take(&mut app);
    assert_eq!(made(&calls, BEGIN).len(), 1, "started on once");
    // Its answer is what she read so far: « Je lis votre boîte… », the way to file chosen meanwhile; read again until done.
    reply(&calls, BEGIN, 200, ok(first_reading(0, "running")));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!((flow.stage, flow.error.as_deref()), (Stage::Choose, None));
    assert!(flow.reading(crate::now_ms()));
    assert!(!flow.on_intent, "started on to be read: « Ensuite, je continue toute seule ? » is still asked");
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    assert_eq!(made(&calls, SURVEY), vec![json!({"account": BOX, "days": 30})]);
    reply(&calls, SURVEY, 200, ok(survey()));
    take(&mut app);
    assert!(!app.nora.sorting.flow.as_ref().unwrap().reading(crate::now_ms()), "done: read no more");
    let mode = app.nora.sorting.available(BOX).unwrap().modes[0].clone();
    act(&mut app, Intent::Choose(mode));
    assert_eq!(made(&calls, PROPOSE), vec![json!({"account": BOX, "mode": "clients", "keep_unread": 1})]);
    // A box known to have her secretary is read at once, never started on again.
    let (mut app, calls) = with_state(false, "", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(state(false, "", true)));
    take(&mut app);
    assert_eq!(made(&calls, SURVEY).len(), 1);
    assert!(made(&calls, SWITCH).is_empty());
}

#[test]
fn the_person_who_may_not_start_nora_on_a_mailbox_is_told_so_and_nothing_is_asked() {
    let (mut app, calls) = opened_on(unread_state(false));
    reply(&calls, STATE, 200, ok(unread_state(false)));
    take(&mut app);
    for method in [SWITCH, SURVEY, PROPOSE] {
        assert!(made(&calls, method).is_empty(), "{method}");
    }
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert!(flow.unstarted && flow.error.is_none());
    // Starting her refused all the same (a 403 in the server's words): said, the flow goes no further.
    let (mut app, calls) = opened_on(unread_state(true));
    reply(&calls, STATE, 200, ok(unread_state(true)));
    take(&mut app);
    reply(
        &calls,
        BEGIN,
        403,
        thrown("PermissionError", "Seule la personne qui a lancé la secrétaire ou le propriétaire de la boîte peut faire cela."),
    );
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert!(flow.error.as_deref().is_some_and(|e| e.contains("Seule la personne")), "{:?}", flow.error);
    assert!(made(&calls, SURVEY).is_empty() && made(&calls, SWITCH).is_empty());
}

#[test]
fn a_host_whose_list_is_older_than_begin_starts_her_by_the_switch() {
    // Neodesk 1.3.6 refuses `begin` with a bare 403: she is started by the switch, which makes her secretary and starts the
    // same reading; no validated plan (`needs_plan`) is what comes next, not an error.
    let (mut app, calls) = opened_on(unread_state(true));
    reply(&calls, STATE, 200, ok(unread_state(true)));
    take(&mut app);
    reply(&calls, BEGIN, 403, json!(""));
    take(&mut app);
    assert_eq!(made(&calls, SWITCH), vec![json!({"account": BOX, "on": 1, "interval": 15})]);
    assert!(app.nora.sorting.flow.as_ref().unwrap().error.is_none());
    let mut started = state(false, "", true);
    started["needs_plan"] = json!(true);
    reply(&calls, SWITCH, 200, ok(started));
    take(&mut app);
    assert_eq!(made(&calls, SURVEY), vec![json!({"account": BOX, "days": 30})]);
    assert!(app.nora.sorting.card.is_none(), "no card: the flow goes on");
    reply(&calls, SURVEY, 200, ok(first_reading(0, "running")));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!((flow.stage, flow.error.as_deref()), (Stage::Choose, None));
}

#[test]
fn what_nora_read_is_read_again_while_she_still_reads_the_mailbox() {
    // Read field by field: her reading, how far it is (nothing while she counts what there is).
    let reading = read_survey(&first_reading(0, "Running"));
    let said = reading.reading.clone().unwrap();
    assert_eq!((said.status.as_str(), said.done, said.now, said.progress()), ("running", false, true, Some((120, 1248))));
    let counting = read_reading(&json!({"status": "running", "read": 3, "total": 0, "counted": false, "done": false, "now": true}));
    assert_eq!(counting.progress(), None, "no total, no progress");
    // Still reading: until `done` (two hours at most), and read again while she reads now; not once turned off or gone wrong.
    assert!(reading.still_reading(0.0, SURVEY_FRESH_MS + 1.0) && !reading.still_reading(0.0, SURVEY_GIVE_UP_MS + 1.0));
    assert!(reading.read_again(0.0, 1.0));
    let mut tonight = first_reading(0, "paused");
    tonight["reading"]["now"] = json!(false);
    let tonight = read_survey(&tonight);
    assert!(tonight.still_reading(0.0, 1.0) && !tonight.read_again(0.0, 1.0), "she carries on tonight: not read again every few seconds");
    assert!(!read_survey(&first_reading(0, "done")).still_reading(0.0, 1.0));
    assert!(!read_survey(&first_reading(0, "off")).still_reading(0.0, 1.0));
    let mut wrong = first_reading(0, "running");
    wrong["reading"]["error"] = json!("imap");
    assert!(!read_survey(&wrong).still_reading(0.0, 1.0));
    // A server that doesn't say where her reading stands: her catch-up; a mailbox read nothing of, a few minutes after it
    // was started on; never a mailbox she has read.
    let fresh = read_survey(&first_reading(0, ""));
    assert!(fresh.still_reading(0.0, 1.0) && !fresh.still_reading(0.0, SURVEY_FRESH_MS + 1.0));
    assert!(read_survey(&json!({"mails": 0, "catch_up": "running"})).still_reading(0.0, SURVEY_FRESH_MS + 1.0));
    assert!(!read_survey(&first_reading(40, "")).still_reading(0.0, 1.0));

    let (mut app, calls) = with_state(false, "", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(state(false, "", true)));
    reply(&calls, SURVEY, 200, ok(first_reading(0, "running")));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!(flow.stage, Stage::Choose, "the way to file may be chosen meanwhile");
    assert!(flow.reading(crate::now_ms()));
    // Not again before its time (every 10 to 15 seconds), then again.
    take(&mut app);
    assert_eq!(made(&calls, SURVEY).len(), 1);
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    assert_eq!(made(&calls, SURVEY).len(), 2);
    // A passing failure of a read again waits for the next; a refusal is said.
    reply(&calls, SURVEY, 502, json!({}));
    take(&mut app);
    assert!(app.nora.sorting.flow.as_ref().unwrap().error.is_none());
    // Chosen while she reads: a plan with no folder yet, asked again once she has read her first messages.
    let mode = app.nora.sorting.available(BOX).unwrap().modes[0].clone();
    act(&mut app, Intent::Choose(mode));
    reply(&calls, PROPOSE, 200, ok(json!({"status": "Proposed", "mode": "clients", "folders": [], "may_set": true})));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Plan);
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    reply(&calls, SURVEY, 200, ok(first_reading(40, "running")));
    take(&mut app);
    assert_eq!(made(&calls, PROPOSE).len(), 2);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Proposing);
    reply(&calls, PROPOSE, 200, ok(plan("Proposed")));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Plan);
    // Her reading done: read no more, and the plan isn't asked again (it has its folders).
    let asked = made(&calls, SURVEY).len();
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    reply(&calls, SURVEY, 200, ok(survey()));
    take(&mut app);
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    assert_eq!(made(&calls, SURVEY).len(), asked + 1);
    assert_eq!(made(&calls, PROPOSE).len(), 2);
}

#[test]
fn file_now_while_she_reads_follows_her_reading_and_reads_the_journal_again_when_it_moves() {
    let (mut app, calls) = with_state(false, "proposed", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(state(false, "proposed", true)));
    take(&mut app);
    reply(&calls, PLAN, 200, ok(plan("Proposed")));
    reply(&calls, SURVEY, 200, ok(first_reading(0, "running")));
    take(&mut app);
    act(&mut app, Intent::FileNow);
    let mut validated = plan("Validated");
    validated["tidy"] = tidy("running", "NFR-8", 0);
    reply(&calls, VALIDATE, 200, ok(validated));
    take(&mut app);
    let mut done = state(false, "validated", true);
    done["tidy"] = tidy("done", "NFR-8", 0);
    app.nora.sorting.flow.as_mut().unwrap().next = 0.0;
    take(&mut app);
    reply(&calls, STATE, 200, ok(done));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert!(flow.stage == Stage::Done && flow.filing && flow.reading(crate::now_ms()));
    reply(&calls, JOURNAL, 200, ok(journal("NFR-8")));
    take(&mut app);
    let journals = made(&calls, JOURNAL).len();
    // Her reading moves on (her first messages): the journal is read again, to show what she filed as she read.
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    reply(&calls, SURVEY, 200, ok(first_reading(40, "running")));
    take(&mut app);
    assert_eq!(made(&calls, JOURNAL).len(), journals + 1);
}

#[test]
fn a_refusal_in_the_flow_is_said_in_the_servers_words_and_never_as_a_code() {
    // A plan asked of a box with no secretary (417): the server's sentence, and back to the choice.
    let (mut app, calls) = with_state(false, "", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(state(false, "", true)));
    reply(&calls, SURVEY, 200, ok(survey()));
    take(&mut app);
    let mode = app.nora.sorting.available(BOX).unwrap().modes[0].clone();
    act(&mut app, Intent::Choose(mode.clone()));
    reply(&calls, PROPOSE, 417, thrown("ValidationError", "Cette boîte n'a pas encore de secrétaire."));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!(flow.stage, Stage::Choose);
    assert_eq!(flow.error.as_deref(), Some("Nora couldn't do it: Cette boîte n'a pas encore de secrétaire."));
    // A plan made in the background, refused when read again (417): said at once, not waited out for two minutes.
    let activity = app.nora.sorting.available(BOX).unwrap().modes[1].clone();
    act(&mut app, Intent::Choose(activity));
    reply(&calls, PROPOSE, 200, ok(json!({"queued": true, "mode": "activity"})));
    take(&mut app);
    app.nora.sorting.flow.as_mut().unwrap().next = 0.0;
    take(&mut app);
    reply(&calls, PLAN, 417, thrown("ValidationError", "Les assistants en arrière-plan de Nora ne font pas partie de votre plan."));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!(flow.stage, Stage::Choose);
    assert!(flow.error.as_deref().is_some_and(|e| e.contains("ne font pas partie de votre plan")), "{:?}", flow.error);
    // A refusal with nothing in it (no message, no exception): words, never « HTTP 417 ».
    act(&mut app, Intent::Choose(mode));
    reply(&calls, PROPOSE, 417, json!({}));
    take(&mut app);
    let said = app.nora.sorting.flow.as_ref().unwrap().error.clone().unwrap_or_default();
    assert_eq!(said, "Nora couldn't do it: the server turned it down without saying why");
    assert!(!said.contains("417"));
}

#[test]
fn a_plan_by_activity_waits_for_her_reading_and_says_why_it_could_not_be_made() {
    let (mut app, calls) = with_state(false, "", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(state(false, "", true)));
    reply(&calls, SURVEY, 200, ok(survey()));
    take(&mut app);
    let activity = app.nora.sorting.available(BOX).unwrap().modes[1].clone();
    act(&mut app, Intent::Choose(activity.clone()));
    reply(&calls, PROPOSE, 200, ok(json!({"queued": true, "mode": "activity"})));
    take(&mut app);
    // She has not read 20 sorted messages yet (`waiting` « reading »): made as soon as she has, not given up meanwhile,
    // whatever the last one's failure says.
    app.nora.sorting.flow.as_mut().unwrap().next = 0.0;
    take(&mut app);
    reply(&calls, PLAN, 200, ok(json!({"status": "", "folders": [], "waiting": "reading", "error": "too few", "may_set": true})));
    take(&mut app);
    app.nora.sorting.flow.as_mut().unwrap().since -= PLAN_GIVE_UP_MS + PLAN_ERROR_AFTER_MS;
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!((flow.stage, flow.error.as_deref()), (Stage::Proposing, None));
    app.nora.sorting.flow.as_mut().unwrap().next = 0.0;
    take(&mut app);
    reply(&calls, PLAN, 200, ok(plan("Proposed")));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Plan);
    // It could not be made: why, once its job has had the time to end (before, the failure may be the last one's).
    act(&mut app, Intent::NewPlan);
    act(&mut app, Intent::Choose(activity));
    reply(&calls, PROPOSE, 200, ok(json!({"queued": true, "mode": "activity"})));
    take(&mut app);
    let failed = json!({"status": "", "folders": [], "waiting": "", "error": "model", "may_set": true});
    app.nora.sorting.flow.as_mut().unwrap().next = 0.0;
    take(&mut app);
    reply(&calls, PLAN, 200, ok(failed.clone()));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Proposing);
    let flow = app.nora.sorting.flow.as_mut().unwrap();
    flow.since -= PLAN_ERROR_AFTER_MS;
    flow.next = 0.0;
    take(&mut app);
    reply(&calls, PLAN, 200, ok(failed));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!(flow.stage, Stage::Choose);
    assert!(flow.error.as_deref().is_some_and(|e| e.contains("could not reach her model")), "{:?}", flow.error);
    // Each failure in its words.
    assert!(plan_failed("too_few").is_some_and(|w| w.contains("fewer than 20")));
    assert!(plan_failed("empty").is_some_and(|w| w.contains("no folder")));
    assert!(plan_failed("error").is_some_and(|w| w.contains("could not make the plan")));
    assert!(plan_failed("").is_none());
}

#[test]
fn a_tidying_that_waits_for_her_reading_is_followed_at_its_pace_until_the_days_are_read() {
    let (mut app, calls) = with_state(false, "validated", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(state(false, "validated", true)));
    take(&mut app);
    reply(&calls, PLAN, 200, ok(plan("Validated")));
    reply(&calls, SURVEY, 200, ok(first_reading(0, "running")));
    take(&mut app);
    act(&mut app, Intent::FileNow);
    assert_eq!(made(&calls, TIDY), vec![json!({"account": BOX, "days": 0})]);
    reply(&calls, TIDY, 200, ok(tidy("running", "NFR-9", 0)));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Tidying);
    // All she sorted is filed, she reads the rest (`waiting_for` « reading »): the state at the reading's pace, the tidying
    // not over.
    let mut waits = state(false, "validated", true);
    waits["tidy"] = tidy("running", "NFR-9", 5);
    waits["tidy"]["waiting_for"] = json!("reading");
    waits["tidy"]["reading"] = reading("running");
    app.nora.sorting.flow.as_mut().unwrap().next = 0.0;
    take(&mut app);
    reply(&calls, STATE, 200, ok(waits));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Tidying);
    let known = app.nora.sorting.available(BOX).unwrap();
    let tidying = known.tidy.clone().unwrap();
    assert!(tidying.as_she_reads() && tidying.reading.as_ref().and_then(Reading::progress) == Some((120, 1248)));
    assert_eq!(known.tidy_every(), SURVEY_EVERY_MS);
    // What she read isn't read again meanwhile: the state says it.
    let surveys = made(&calls, SURVEY).len();
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    assert_eq!(made(&calls, SURVEY).len(), surveys);
    // Done once the days are read: the result, its journal.
    let mut done = state(false, "validated", true);
    done["tidy"] = tidy("done", "NFR-9", 23);
    app.nora.sorting.flow.as_mut().unwrap().next = 0.0;
    take(&mut app);
    reply(&calls, STATE, 200, ok(done));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Done);
    assert!(waiting(&calls, JOURNAL));
}

#[test]
fn the_plan_shown_while_she_reads_is_read_again_with_what_she_read() {
    let (mut app, calls) = with_state(false, "proposed", true);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(state(false, "proposed", true)));
    take(&mut app);
    reply(
        &calls,
        PLAN,
        200,
        ok(json!({"status": "Proposed", "mode": "streams", "may_set": true,
        "folders": [{"folder": "Notifications", "holds": "Tools", "count": 1, "takes": "notifications"}]})),
    );
    reply(&calls, SURVEY, 200, ok(first_reading(544, "running")));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Plan);
    let plans = made(&calls, PLAN).len();
    // With what she read, every twelve seconds: its counts brought up to date.
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    assert_eq!(made(&calls, PLAN).len(), plans + 1);
    reply(
        &calls,
        PLAN,
        200,
        ok(json!({"status": "Proposed", "mode": "streams", "may_set": true,
        "folders": [{"folder": "Notifications", "holds": "Tools", "count": 316, "takes": "notifications"}]})),
    );
    reply(&calls, SURVEY, 200, ok(first_reading(600, "running")));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!((flow.stage, flow.plan.as_ref().unwrap().folders[0].count), (Stage::Plan, 316));
    // A passing failure of it waits for the next read.
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    reply(&calls, PLAN, 502, json!({}));
    reply(&calls, SURVEY, 200, ok(first_reading(600, "running")));
    take(&mut app);
    assert!(app.nora.sorting.flow.as_ref().unwrap().error.is_none());
    // Not while the person changes it: their rows are theirs.
    act(&mut app, Intent::Edit);
    let plans = made(&calls, PLAN).len();
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    assert_eq!(made(&calls, PLAN).len(), plans);
    reply(&calls, SURVEY, 200, ok(survey()));
    take(&mut app);
    // Her reading done: the plan isn't read again.
    act(&mut app, Intent::KeepPlan);
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    assert_eq!(made(&calls, PLAN).len(), plans);
}

// ---- a plan by party ----

/// What `state` says where Nora files by party too: « Par tiers » first, the kinds it may keep, the server's ticked.
pub(crate) fn with_parties(mut said: Value) -> Value {
    let mut modes = vec![json!({"code": "parties", "label": "By party: clients, suppliers, leads"})];
    modes.extend(said["modes"].as_array().cloned().unwrap_or_default());
    said["modes"] = json!(modes);
    said["party_types"] = json!([
        {"code": "clients", "label": "Clients", "default": true},
        {"code": "suppliers", "label": "Suppliers", "default": true},
        {"code": "leads", "label": "Leads", "default": true},
        {"code": "employees", "label": "Employees", "default": false}
    ]);
    said
}

/// What `survey` says of the parties that wrote, her reading done.
pub(crate) fn survey_with_parties() -> Value {
    let mut said = survey();
    said["parties"] = json!([
        {"code": "clients", "label": "Clients", "default": true, "entities": 22, "mails": 187},
        {"code": "suppliers", "label": "Suppliers", "default": true, "entities": 8, "mails": 41},
        {"code": "leads", "label": "Leads", "default": true, "entities": 3, "mails": 5},
        {"code": "employees", "label": "Employees", "default": false, "entities": 0, "mails": 0}
    ]);
    said
}

/// A plan by party, a folder for each party (`per_entity`) or for its kind only, its counts final or still `counting`.
pub(crate) fn party_plan(per_entity: bool, counting: bool) -> Value {
    json!({
        "account": BOX, "address": BOX, "status": "Proposed", "mode": "parties", "may_set": true, "keep_unread_hours": 24,
        "per_entity": per_entity, "counting": counting,
        "folders": [
            {"folder": "Clients", "holds": "One folder per client", "count": 187, "takes": "clients", "entities": 22, "examples": []},
            {"folder": "Fournisseurs", "holds": "One folder per supplier", "count": 41, "takes": "suppliers", "entities": 8, "examples": []},
            {"folder": "Notifications", "holds": "Tools", "count": 316, "takes": "notifications"},
            {"folder": "Factures reçues", "holds": "Invoices", "count": 18, "takes": "invoices"}
        ],
        "parties": {
            "clients": {"shown": [{"name": "Atelier Exemple", "count": 33}, {"name": "Garage Exemple", "count": 14}], "more": 20, "more_count": 140, "total": 22, "mails": 187},
            "suppliers": {"shown": [{"name": "Grossiste Exemple", "count": 12}], "more": 7, "more_count": 29, "total": 8, "mails": 41}
        },
        "reading": reading(if counting { "running" } else { "done" })
    })
}

#[test]
fn a_plan_by_party_is_read_field_by_field() {
    let state = read_state(&with_parties(state(false, "", true)));
    assert_eq!(state.modes[0].code, "parties");
    let ticked: Vec<&str> = state.party_types.iter().filter(|p| p.default).map(|p| p.code.as_str()).collect();
    assert_eq!(ticked, ["clients", "suppliers", "leads"]);
    let survey = read_survey(&survey_with_parties());
    assert_eq!(
        survey.parties.iter().map(|p| (p.code.as_str(), p.entities, p.mails)).collect::<Vec<_>>()[..2],
        [("clients", 22, 187), ("suppliers", 8, 41)]
    );
    let by_party = read_plan(&party_plan(true, true));
    assert!(by_party.per_entity && by_party.counting);
    assert_eq!((by_party.folders[1].takes.as_str(), by_party.folders[1].entities, by_party.folders[1].count), ("suppliers", 8, 41));
    assert_eq!(by_party.parties_of("suppliers").map(|c| (c.shown.len(), c.more)), Some((1, 7)));
    // A plan by client from before: its clients still said by `clients`.
    assert!(read_plan(&plan("Proposed")).parties_of("clients").is_some_and(|c| c.shown.len() == 2));
    // A kind that is no code, and no words: none.
    let odd = read_state(&json!({"party_types": [{"code": "Fournisseurs!", "label": "x"}, {"code": "suppliers", "label": ""}, 3]}));
    assert!(odd.party_types.is_empty());
}

#[test]
fn a_plan_by_party_is_asked_after_nora_s_question_with_the_kinds_ticked_and_the_depth_chosen() {
    let (mut app, calls) = hosted();
    take(&mut app);
    reply(&calls, STATE, 200, ok(with_parties(state(false, "", true))));
    take(&mut app);
    act(&mut app, Intent::Open { account: BOX.into(), journal: false });
    reply(&calls, STATE, 200, ok(with_parties(state(false, "", true))));
    reply(&calls, SURVEY, 200, ok(survey_with_parties()));
    take(&mut app);
    let parties = app.nora.sorting.available(BOX).unwrap().modes[0].clone();
    act(&mut app, Intent::Choose(parties));
    // She asks first: nothing proposed, the server's kinds ticked.
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!((flow.stage, flow.party_types.clone()), (Stage::Parties, vec!["clients".to_string(), "suppliers".into(), "leads".into()]));
    assert!(made(&calls, PROPOSE).is_empty());
    // The person ticks the employees, unticks the leads, and wants a folder for each kind only.
    act(&mut app, Intent::PartyType("employees".into()));
    act(&mut app, Intent::PartyType("leads".into()));
    act(&mut app, Intent::PerEntity(false));
    assert_eq!(
        made(&calls, PROPOSE),
        vec![json!({"account": BOX, "mode": "parties", "types": ["clients", "suppliers", "employees"], "per_entity": 0, "keep_unread": 1})]
    );
    reply(&calls, PROPOSE, 200, ok(party_plan(false, true)));
    take(&mut app);
    let flow = app.nora.sorting.flow.as_ref().unwrap();
    assert_eq!((flow.stage, flow.per_entity), (Stage::Plan, Some(false)));
    // Its counts still growing (`counting`), it is read again with what she read, her reading of the survey done or not.
    let plans = made(&calls, PLAN).len();
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    assert_eq!(made(&calls, PLAN).len(), plans + 1);
    reply(&calls, PLAN, 200, ok(party_plan(false, false)));
    reply(&calls, SURVEY, 200, ok(survey_with_parties()));
    take(&mut app);
    app.nora.sorting.flow.as_mut().unwrap().survey_next = 0.0;
    take(&mut app);
    assert_eq!(made(&calls, PLAN).len(), plans + 1, "counted: read no more");
    // No kind ticked: nothing asked.
    act(&mut app, Intent::NewPlan);
    let parties = app.nora.sorting.available(BOX).unwrap().modes[0].clone();
    act(&mut app, Intent::Choose(parties));
    for kind in ["clients", "suppliers", "leads"] {
        act(&mut app, Intent::PartyType(kind.into()));
    }
    act(&mut app, Intent::PerEntity(true));
    assert_eq!(made(&calls, PROPOSE).len(), 1);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Parties);
}

#[test]
fn the_card_s_plan_by_party_asks_nora_s_question_first() {
    let (mut app, calls) = with_state(false, "", true);
    app.nora.sorting.boxes.get_mut(BOX).unwrap().state = Some(read_state(&with_parties(state(false, "", true))));
    act(&mut app, Intent::Switch { account: BOX.into(), on: true });
    app.nora.sorting.card.as_mut().unwrap().mode = "parties".into();
    act(&mut app, Intent::Activate);
    let mut started = with_parties(state(false, "", true));
    started["needs_plan"] = json!(true);
    reply(&calls, SWITCH, 200, ok(started));
    take(&mut app);
    assert_eq!(app.nora.sorting.flow.as_ref().unwrap().stage, Stage::Parties);
    assert!(made(&calls, PROPOSE).is_empty());
}
