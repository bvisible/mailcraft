// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): dictating a message, through real frames.
//! Dictating a message, through real frames of a hosting page's tab (invented people at `example.org`): what is said stands on a card
//! and nowhere else until the person puts it in; Nora's version stands beside their words; nothing they said is lost, whatever goes
//! wrong; their Send waits for them to choose. The microphone itself is the browser's: here it is handed its recordings.

use egui::{Rect, vec2};
use egui_kittest::kittest::Queryable as _;

use super::super::super::testing::{Calls, body, page, refusal, status, typed};
use super::*;

type Window = egui_kittest::Harness<'static, MailApp>;

const SAID: &str = "bonjour maya on se voit jeudi à dix heures";
const HERS: &str = "Bonjour Maya,\n\nNous nous voyons jeudi à 10 h.";

fn window(width: f32, with: impl Fn(&mut MailApp)) -> (Window, Calls) {
    let (mut app, calls, _) = page(true);
    app.session.keeps_local = false;
    app.nora.dictated.speaks_in_tests();
    app.execute("folder.select", json!({"kind": "inbox"})).unwrap();
    app.execute("view.readingPane", json!({"value": "over"})).unwrap();
    with(&mut app);
    let mut h = egui_kittest::Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size(vec2(width, 800.0))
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
    let _ = h.state_mut().execute("ui.dismissReminder", json!({"all": true}));
    h.run_steps(3);
    (h, calls)
}

fn writing(app: &mut MailApp) {
    app.run("mail.new", json!({"to": "maya@lumen.example", "subject": "Jeudi", "body": ""})).map(|_| ()).unwrap();
}

fn has(h: &Window, hit: &str) -> bool {
    h.state().hit.rect(hit, 0).is_some()
}

fn at(h: &Window, hit: &str) -> Rect {
    h.state().hit.rect(hit, 0).unwrap_or_else(|| panic!("no {hit}"))
}

fn click(h: &mut Window, hit: &str) {
    let to = at(h, hit).center();
    crate::people_view::testing::click(h, to, egui::PointerButton::Primary, 1);
    h.run_steps(3);
}

/// The person clicks the microphone, speaks, and it stops: what it recorded is on its way to the server.
fn record(h: &mut Window) {
    click(h, "dictate");
    assert!(h.state().nora.dictated.voice.listening(), "it listens");
    h.state_mut().nora.dictated.voice.inject(Recorded::Audio { bytes: b"ABCD".to_vec(), mime: "audio/webm".into() });
    h.run_steps(2);
}

/// The calls of `method` so far.
fn asked(calls: &Calls, method: &str) -> Vec<Value> {
    calls.0.borrow().iter().filter(|(call, _)| call.method == method).map(|(call, _)| call.args.clone()).collect()
}

/// Answer the last call of `method`: whether it was still waited for. (Other parts of the window ask things of their own.)
fn reply(calls: &Calls, method: &str, status: u16, body: &Value) -> bool {
    let mut calls = calls.0.borrow_mut();
    let (call, to) = calls.iter_mut().rev().find(|(call, _)| call.method == method).expect("a call");
    to.take().unwrap().send(NoraAnswer { id: call.id, status, body: body.to_string() }).is_ok()
}

fn answer(h: &mut Window, calls: &Calls, method: &str, status: u16, body: Value) {
    assert!(reply(calls, method, status, &body), "{method} is waited for");
    h.run_steps(3);
}

fn words(text: &str) -> Value {
    json!({"message": {"success": true, "text": text}})
}

fn improved(text: &str) -> Value {
    json!({"message": {"improved_text": text}})
}

fn dictate(h: &mut Window, calls: &Calls, text: &str) {
    record(h);
    answer(h, calls, DICTATION, 200, words(text));
}

fn rework(h: &mut Window, calls: &Calls, text: &str) {
    click(h, "dictateRework");
    answer(h, calls, IMPROVE, 200, improved(text));
}

fn the_card(h: &Window) -> &Card {
    shown(h.state()).expect("a card")
}

fn line(h: &Window) -> String {
    the_card(h).line.as_ref().map(|line| line.text.clone()).unwrap_or_default()
}

#[test]
fn the_microphone_is_there_only_where_a_recording_can_go_and_be_made() {
    let (mut h, _) = window(1280.0, writing);
    assert!(has(&h, "dictate") && h.query_by_label("Dictate").is_some());
    h.state_mut().services.nora.as_mut().unwrap().dictation = false;
    h.run_steps(2);
    assert!(!has(&h, "dictate"), "a host that carries no recording");
    h.state_mut().services.nora.as_mut().unwrap().dictation = true;
    h.state_mut().nora.dictated.voice = Voice::default();
    h.run_steps(2);
    assert!(!has(&h, "dictate"), "a browser that doesn't record");
}

#[test]
fn what_is_said_stands_on_its_card_and_not_in_the_message() {
    let (mut h, calls) = window(1280.0, writing);
    record(&mut h);
    assert_eq!(asked(&calls, DICTATION), [transcribe_body("QUJDRA==", "audio/webm", spoken_language())]);
    answer(&mut h, &calls, DICTATION, 200, words(SAID));
    assert_eq!(the_card(&h).said, SAID);
    assert_eq!(body(h.state()), "", "nothing of it is in the message before the person chooses");
    for hit in ["dictation", "dictateRework", "dictateInsert", "dictateAside"] {
        assert!(has(&h, hit), "{hit}");
    }
    assert!(at(&h, "dictation").max.y <= at(&h, "composeSend").min.y, "over the actions, never on them");
    assert!(asked(&calls, IMPROVE).is_empty(), "Nora works on it only when she is asked");
}

#[test]
fn as_it_is_it_goes_where_the_caret_is_as_one_step_of_undo() {
    let (mut h, calls) = window(1280.0, writing);
    typed(h.state_mut(), "Salut !Bien à toi");
    h.state_mut().execute("compose.select", json!({"from": 7, "to": 7})).unwrap();
    dictate(&mut h, &calls, SAID);
    click(&mut h, "dictateInsert");
    let whole = format!("Salut ! {SAID} Bien à toi");
    assert_eq!(body(h.state()), whole, "a space keeps it off what is around it");
    assert_eq!(the_card(&h).said, SAID, "the dictation stays on its card");
    assert!(!the_card(&h).open && has(&h, "dictateReview"), "in one line");
    let (from, to) = lit(h.state()).expect("what just went in is lit");
    assert_eq!(whole.chars().skip(from).take(to - from).collect::<String>().trim(), SAID);
    h.state_mut().execute("compose.undo", json!({})).unwrap();
    assert_eq!(body(h.state()), "Salut !Bien à toi", "one step");
}

#[test]
fn it_never_goes_over_what_is_selected_nor_into_the_signature() {
    let (mut h, calls) = window(1280.0, |app| {
        app.execute("signature.set", json!({"name": "Office", "text": "Ada Lovelace"})).unwrap();
        writing(app);
        app.execute("compose.signature", json!({"name": "Office"})).unwrap();
        typed(app, "Salut Maya");
    });
    let signed = super::super::super::testing::signature(h.state());
    assert!(signed.is_some());
    let end = h.state().session.compose.as_ref().unwrap().body.text().len();
    for (from, to) in [(0, 5), (end, end)] {
        h.state_mut().execute("compose.select", json!({"from": from, "to": to})).unwrap();
        dictate(&mut h, &calls, "à jeudi");
        click(&mut h, "dictateInsert");
        let now = body(h.state());
        assert!(now.contains("Salut") && now.contains("Maya") && now.contains("à jeudi"), "{now:?}");
        assert_eq!(super::super::super::testing::signature(h.state()), signed, "the signature is as it was");
        h.state_mut().execute("compose.undo", json!({})).unwrap();
        h.run_steps(2);
    }
}

#[test]
fn nora_s_version_stands_beside_the_person_s_words_and_never_over_them() {
    let (mut h, calls) = window(1280.0, writing);
    dictate(&mut h, &calls, SAID);
    click(&mut h, "dictateRework");
    assert!(asked(&calls, IMPROVE)[0]["html_content"].as_str().unwrap().contains(SAID));
    assert!(!has(&h, "dictateInsert"), "nothing to choose while she works on it");
    answer(&mut h, &calls, IMPROVE, 200, improved(HERS));
    assert_eq!((the_card(&h).text(), the_card(&h).said.as_str()), (HERS, SAID));
    assert_eq!(body(h.state()), "");
    click(&mut h, "dictateMine");
    assert_eq!(the_card(&h).text(), SAID, "one click away");
    click(&mut h, "dictateNora");
    click(&mut h, "dictateInsert");
    assert_eq!(body(h.state()), HERS);
    click(&mut h, "dictateReview");
    click(&mut h, "dictateMine");
    assert_eq!(the_card(&h).text(), SAID, "what was said is there once her version is in the message");
    calls.all_fit_but(DICTATION);
}

#[test]
fn whatever_goes_wrong_with_nora_the_words_stay() {
    let (mut h, calls) = window(1280.0, writing);
    dictate(&mut h, &calls, SAID);
    for wrong in 0..3 {
        click(&mut h, "dictateRework");
        match wrong {
            0 => assert!(reply(&calls, IMPROVE, 500, &json!({"exception": "Traceback"}))),
            1 => assert!(reply(&calls, IMPROVE, 417, &refusal("Nora refused"))),
            _ => calls.0.borrow_mut().retain(|(call, _)| call.method != IMPROVE),
        }
        h.run_steps(3);
        assert!(the_card(&h).line.as_ref().is_some_and(|line| line.error), "it says so");
        assert_eq!((the_card(&h).text(), body(h.state()).as_str()), (SAID, ""));
        assert!(has(&h, "dictateInsert") && has(&h, "dictateRework"), "both choices again");
    }
    // Stopped, what she answers later changes nothing.
    click(&mut h, "dictateRework");
    click(&mut h, "dictateStopRework");
    assert!(!reply(&calls, IMPROVE, 200, &improved(HERS)));
    h.run_steps(3);
    assert!(the_card(&h).nora.is_none() && has(&h, "dictateInsert"));
}

/// Nora takes 8 000 characters at most: the card says so and sends her nothing, and all of what was dictated goes in as it is.
#[test]
fn a_dictation_too_long_for_nora_goes_in_as_it_is() {
    let (mut h, calls) = window(1280.0, writing);
    let piece = "La porte est posée. ".repeat(250).trim().to_string();
    for _ in 0..5 {
        dictate(&mut h, &calls, &piece);
    }
    let long = the_card(&h).text().to_string();
    assert!(long.chars().count() > crate::nora::MAX_REPLY, "longer than anything Nora may write either");
    click(&mut h, "dictateRework");
    assert!(asked(&calls, IMPROVE).is_empty(), "nothing is sent to her");
    assert!(line(&h).contains(&MAX_OWN_TEXT.to_string()), "{}", line(&h));
    click(&mut h, "dictateInsert");
    assert!(body(h.state()).contains(&long), "all of it is in the message");
}

#[test]
fn a_recording_nobody_could_write_down_is_kept_to_be_tried_again() {
    let (mut h, calls) = window(1280.0, writing);
    record(&mut h);
    answer(&mut h, &calls, DICTATION, 500, json!({"exception": "Traceback"}));
    assert!(line(&h).starts_with("I could not write what you said"), "{}", line(&h));
    assert!(h.state().unsent_work(), "it is nowhere else");
    click(&mut h, "dictateRetry");
    let sent = asked(&calls, DICTATION);
    assert!(sent.len() == 2 && sent[0] == sent[1], "the same recording: {sent:?}");
    answer(&mut h, &calls, DICTATION, 200, words(SAID));
    assert_eq!(the_card(&h).said, SAID);
    assert!(line(&h).is_empty() && !has(&h, "dictateRetry"));
}

#[test]
fn a_silence_a_phantom_and_a_refused_microphone_are_said() {
    for (nothing, why) in [
        (Recorded::Nothing, "I heard nothing."),
        (Recorded::Denied, "The microphone is refused."),
        (Recorded::Missing, "No microphone found on this computer."),
        (Recorded::Failed, "The microphone did not work."),
    ] {
        let (mut h, calls) = window(1280.0, writing);
        click(&mut h, "dictate");
        h.state_mut().nora.dictated.voice.inject(nothing);
        h.run_steps(2);
        assert_eq!((line(&h).as_str(), asked(&calls, DICTATION).len()), (why, 0));
        click(&mut h, "dictateAside");
        assert!(shown(h.state()).is_none(), "an empty card goes");
    }
    let (mut h, calls) = window(1280.0, writing);
    record(&mut h);
    answer(&mut h, &calls, DICTATION, 200, words("Sous-titrage Société Radio-Canada"));
    assert_eq!((line(&h).as_str(), the_card(&h).said.as_str()), ("I heard nothing.", ""));
}

#[test]
fn it_stops_by_itself_in_a_silence_and_says_why() {
    let (mut h, calls) = window(1280.0, writing);
    click(&mut h, "dictate");
    let now = h.ctx.input(|i| i.time);
    h.state_mut().nora.dictated.voice.begin_for_test(now);
    h.state_mut().nora.dictated.voice.hears_for_test(0.3);
    h.run_steps(60);
    h.state_mut().nora.dictated.voice.hears_for_test(0.0);
    h.run_steps(60);
    assert!(h.state().nora.dictated.voice.silence_left().is_some_and(|left| left < 1.0), "the ring empties");
    h.run_steps(180);
    assert!(!h.state().nora.dictated.voice.listening());
    h.state_mut().nora.dictated.voice.inject(Recorded::Audio { bytes: b"ABCD".to_vec(), mime: "audio/webm".into() });
    h.run_steps(2);
    answer(&mut h, &calls, DICTATION, 200, words(SAID));
    assert!(line(&h).starts_with("Stopped after 3 s of silence"), "{}", line(&h));
    assert_eq!((the_card(&h).said.as_str(), body(h.state()).as_str()), (SAID, ""));
}

#[test]
fn going_on_adds_to_what_was_said_and_keeps_nora_s_version() {
    let (mut h, calls) = window(1280.0, writing);
    dictate(&mut h, &calls, SAID);
    rework(&mut h, &calls, HERS);
    assert!(h.query_by_label("Continue dictating").is_some());
    dictate(&mut h, &calls, "et apporte le plan");
    assert_eq!(the_card(&h).text(), format!("{SAID} et apporte le plan"));
    assert_eq!(the_card(&h).nora.as_deref(), Some(HERS));
    assert_eq!(h.state().nora.dictated.cards.len(), 1);
}

#[test]
fn the_person_s_corrections_are_what_goes_in() {
    let (mut h, calls) = window(1280.0, writing);
    dictate(&mut h, &calls, SAID);
    let text = at(&h, "dictation").center();
    crate::people_view::testing::click(&mut h, text, egui::PointerButton::Primary, 1);
    h.run_steps(3);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::End);
    h.run_steps(2);
    h.event(egui::Event::Text(" pile".into()));
    h.run_steps(3);
    assert_eq!(the_card(&h).said, format!("{SAID} pile"));
    assert_eq!(body(h.state()), "", "the keys go to the card");
    click(&mut h, "dictateInsert");
    assert_eq!(body(h.state()), format!("{SAID} pile"));
}

#[test]
fn send_waits_until_the_dictation_is_in_the_message_or_put_aside() {
    let (mut h, calls) = window(1280.0, writing);
    typed(h.state_mut(), "Salut Maya");
    dictate(&mut h, &calls, SAID);
    click(&mut h, "composeSend");
    assert!(h.state().session.compose.is_some(), "it would have gone without what was dictated");
    assert!(line(&h).starts_with("Your dictation is not in the message yet"));
    click(&mut h, "dictateAside");
    assert!(!the_card(&h).open && the_card(&h).put.is_none());
    h.state_mut().by_hand = true;
    assert_eq!(holds_back(h.state_mut(), "compose.send", &json!({})), None, "put aside, it holds nothing back");
    // Gone, the message takes it along. (This host's window sends nothing itself: what its command does then is done here.)
    h.state_mut().session.compose = None;
    after_command(h.state_mut(), "compose.send", &json!({}));
    assert!(h.state().nora.dictated.cards.is_empty() && !holds_text(h.state()));
}

/// A second dictation put behind the one that is in: Send finds it, and the card that waits comes to the front.
#[test]
fn send_waits_for_a_dictation_that_is_behind_another() {
    for send in ["compose.send", "compose.sendLater"] {
        let (mut h, calls) = window(1280.0, writing);
        dictate(&mut h, &calls, SAID);
        click(&mut h, "dictateInsert");
        dictate(&mut h, &calls, "à bientôt");
        click(&mut h, "dictatePrevious");
        assert_eq!(the_card(&h).said, SAID, "the one that is in the message is shown");
        let app = h.state_mut();
        app.by_hand = true;
        assert!(holds_back(app, send, &json!({})).is_some(), "{send} would go without it");
        app.by_hand = false;
        h.run_steps(2);
        assert_eq!(the_card(&h).said, "à bientôt");
        assert!(the_card(&h).open && line(&h).starts_with("Your dictation is not in the message yet"));
        assert!(!status(h.state()).starts_with("Your dictation"), "said once, on its card");
    }
}

#[test]
fn a_recording_nobody_could_write_down_holds_send_back_with_its_own_words() {
    let (mut h, calls) = window(1280.0, writing);
    record(&mut h);
    answer(&mut h, &calls, DICTATION, 0, json!("no reason given"));
    click(&mut h, "composeSend");
    assert!(line(&h).starts_with("What you said is not written down yet"), "{}", line(&h));
    assert!(has(&h, "dictateRetry") && has(&h, "dictateAside") && !has(&h, "dictateInsert"));
    click(&mut h, "dictateRetry");
    answer(&mut h, &calls, DICTATION, 200, words(SAID));
    assert_eq!(the_card(&h).said, SAID);
}

#[test]
fn put_aside_it_comes_back_by_a_click() {
    let (mut h, calls) = window(1280.0, writing);
    dictate(&mut h, &calls, SAID);
    click(&mut h, "dictateAside");
    assert_eq!(body(h.state()), "");
    assert!(h.state().unsent_work(), "leaving the page would lose it");
    click(&mut h, "dictateReview");
    assert!(the_card(&h).open && has(&h, "dictateInsert"));
}

#[test]
fn a_closed_message_finds_its_dictation_again_and_another_does_not() {
    let (mut h, calls) = window(1280.0, |app| {
        app.execute("mail.reply", json!({})).unwrap();
    });
    dictate(&mut h, &calls, SAID);
    h.state_mut().execute("compose.close", json!({})).unwrap();
    h.run_steps(2);
    assert!(status(h.state()).starts_with("Your dictation is kept"), "{}", status(h.state()));
    assert!(h.state().unsent_work());
    writing(h.state_mut());
    h.run_steps(2);
    assert!(shown(h.state()).is_none(), "it was not dictated for that one");
    h.state_mut().execute("compose.close", json!({"discard": true})).unwrap();
    h.state_mut().execute("mail.reply", json!({})).unwrap();
    h.run_steps(2);
    assert_eq!(the_card(&h).said, SAID);
    // Thrown away, a message takes it along.
    h.state_mut().execute("compose.discard", json!({})).unwrap();
    h.run_steps(2);
    assert!(h.state().nora.dictated.cards.is_empty());
}

/// The person goes back while it listens: the microphone is let go, what they said until then waits for the message, and the
/// microphone is there for every other one.
#[test]
fn closed_while_it_listens_what_was_said_is_kept_and_the_microphone_is_free() {
    let (mut h, calls) = window(1280.0, |app| {
        app.execute("mail.reply", json!({})).unwrap();
    });
    click(&mut h, "dictate");
    let now = h.ctx.input(|i| i.time);
    h.state_mut().nora.dictated.voice.begin_for_test(now);
    h.run_steps(30);
    h.state_mut().execute("compose.close", json!({})).unwrap();
    h.run_steps(2);
    assert!(!h.state().nora.dictated.voice.listening(), "let go with its message");
    assert!(status(h.state()).starts_with("Your dictation is kept"), "{}", status(h.state()));
    h.state_mut().nora.dictated.voice.inject(Recorded::Audio { bytes: b"ABCD".to_vec(), mime: "audio/webm".into() });
    h.run_steps(2);
    answer(&mut h, &calls, DICTATION, 200, words(SAID));
    assert!(h.state().nora.dictated.voice.settled());
    writing(h.state_mut());
    h.run_steps(2);
    dictate(&mut h, &calls, "à bientôt");
    assert_eq!(the_card(&h).said, "à bientôt");
    h.state_mut().execute("compose.close", json!({"discard": true})).unwrap();
    h.state_mut().execute("mail.reply", json!({})).unwrap();
    h.run_steps(2);
    assert_eq!(the_card(&h).said, SAID);
}

#[test]
fn thrown_away_while_it_listens_a_message_lets_the_microphone_go() {
    let (mut h, calls) = window(1280.0, writing);
    click(&mut h, "dictate");
    h.state_mut().execute("compose.close", json!({"discard": true})).unwrap();
    h.run_steps(2);
    assert!(h.state().nora.dictated.voice.settled() && h.state().nora.dictated.cards.is_empty());
    // What was still being written down for one thrown away reaches no other.
    writing(h.state_mut());
    h.run_steps(2);
    record(&mut h);
    h.state_mut().execute("compose.close", json!({"discard": true})).unwrap();
    h.run_steps(2);
    assert!(!reply(&calls, DICTATION, 200, &words(SAID)) && h.state().nora.dictated.voice.settled());
}

/// Something else shown in the message's place, which stays open: nobody sees that it listens.
#[test]
fn where_its_card_is_no_longer_drawn_it_stops_and_keeps_what_was_said() {
    let (mut h, calls) = window(1280.0, writing);
    click(&mut h, "dictate");
    h.state_mut().execute("view.calendar", json!({})).unwrap();
    h.run_steps(4);
    assert!(!h.state().nora.dictated.voice.listening());
    h.state_mut().nora.dictated.voice.inject(Recorded::Audio { bytes: b"ABCD".to_vec(), mime: "audio/webm".into() });
    h.run_steps(2);
    answer(&mut h, &calls, DICTATION, 200, words(SAID));
    h.state_mut().execute("view.mail", json!({})).unwrap();
    h.run_steps(3);
    assert_eq!(the_card(&h).said, SAID);
}

#[test]
fn a_page_out_of_sight_drops_the_recording_and_says_so() {
    let (mut h, calls) = window(1280.0, writing);
    dictate(&mut h, &calls, SAID);
    click(&mut h, "dictate");
    h.state_mut().nora.dictated.voice.inject(Recorded::Away);
    h.run_steps(2);
    assert!(line(&h).starts_with("The microphone stopped when you left this page"), "{}", line(&h));
    assert_eq!(the_card(&h).said, SAID, "what was there stays");
}

/// Nora's pane has a microphone too: opened, it is the only one.
#[test]
fn the_pane_s_microphone_and_this_one_are_never_open_together() {
    let (mut h, calls) = window(1440.0, |app| {
        writing(app);
        app.nora.assist.panel.pretend_microphone();
        app.execute("ui.noraAssistant", json!({"open": true})).unwrap();
    });
    click(&mut h, "dictate");
    assert!(h.state().nora.dictated.voice.listening());
    h.get_by_label("Dictate").click();
    h.run_steps(3);
    assert!(h.state().nora.assist.panel.dictation_under_way() && !h.state().nora.dictated.voice.listening());
    h.state_mut().nora.dictated.voice.inject(Recorded::Audio { bytes: b"ABCD".to_vec(), mime: "audio/webm".into() });
    h.run_steps(2);
    answer(&mut h, &calls, DICTATION, 200, words(SAID));
    assert_eq!(the_card(&h).said, SAID, "what was said until then is kept");
    click(&mut h, "dictate");
    assert!(h.state().nora.dictated.voice.listening() && !h.state().nora.assist.panel.dictation_under_way(), "and the other way round");
}

/// A new message closed before anything was kept of it is nobody's: its dictation is offered beside the next one, no more.
#[test]
fn a_dictation_of_a_new_message_that_is_gone_is_only_offered_to_the_next() {
    let empty = |app: &mut MailApp| app.run("mail.new", json!({})).map(|_| ()).unwrap();
    let (mut h, calls) = window(1280.0, empty);
    dictate(&mut h, &calls, SAID);
    h.state_mut().execute("compose.close", json!({})).unwrap();
    h.run_steps(2);
    assert!(status(h.state()).ends_with("in your next new message."), "{}", status(h.state()));
    empty(h.state_mut());
    h.run_steps(2);
    assert!(!the_card(&h).open && has(&h, "dictateReview"), "in one line");
    h.state_mut().by_hand = true;
    assert_eq!(holds_back(h.state_mut(), "compose.send", &json!({})), None, "it was not dictated for this one");
    h.state_mut().by_hand = false;
    assert!(h.state().unsent_work(), "it is still nowhere else");
    // Sent or thrown away, this one doesn't take it along.
    h.state_mut().execute("compose.close", json!({"discard": true})).unwrap();
    empty(h.state_mut());
    h.run_steps(2);
    dictate(&mut h, &calls, "à bientôt");
    assert_eq!(the_card(&h).said, "à bientôt", "a dictation of its own");
    click(&mut h, "dictatePrevious");
    assert_eq!(the_card(&h).said, SAID);
}

/// Closed by its arrow, a message goes to Drafts: opened from there, it finds its dictation.
#[test]
fn a_draft_opened_again_finds_its_dictation() {
    let (mut h, calls) = window(1280.0, writing);
    typed(h.state_mut(), "Salut Maya");
    dictate(&mut h, &calls, SAID);
    crate::dialogs::leave_message(h.state_mut(), "save", "compose.close", json!({}));
    h.run_steps(2);
    let app = h.state_mut();
    assert!(app.session.compose.is_none());
    let draft = app.session.mailbox.messages.iter().find(|(_, m)| m.subject == "Jeudi").map(|(id, _)| *id).expect("a draft");
    app.execute("mail.new", json!({})).unwrap();
    h.run_steps(2);
    assert!(shown(h.state()).is_none(), "it is that draft's");
    h.state_mut().execute("compose.close", json!({"discard": true})).unwrap();
    h.state_mut().execute("mail.editDraft", json!({"id": draft})).unwrap();
    h.run_steps(2);
    assert_eq!(the_card(&h).said, SAID);
    assert!(the_card(&h).open);
}

#[test]
fn words_that_come_once_the_message_is_closed_wait_for_it() {
    let (mut h, calls) = window(1280.0, |app| {
        app.execute("mail.reply", json!({})).unwrap();
    });
    record(&mut h);
    h.state_mut().execute("compose.close", json!({})).unwrap();
    h.run_steps(2);
    answer(&mut h, &calls, DICTATION, 200, words(SAID));
    h.state_mut().execute("mail.reply", json!({})).unwrap();
    h.run_steps(2);
    assert_eq!(the_card(&h).said, SAID);
}

#[test]
fn its_undo_takes_back_only_what_it_put_in() {
    let (mut h, calls) = window(1280.0, writing);
    typed(h.state_mut(), "Salut");
    dictate(&mut h, &calls, SAID);
    click(&mut h, "dictateInsert");
    click(&mut h, "dictateUndo");
    assert_eq!(body(h.state()), "Salut");
    assert!(the_card(&h).open && the_card(&h).put.is_none(), "back on its card");
    click(&mut h, "dictateInsert");
    typed(h.state_mut(), "Ah, ");
    h.run_steps(2);
    assert!(!has(&h, "dictateUndo"), "the person's typing is theirs: the message's own Undo is there for it");
    assert!(h.state().nora.assist.changes.is_empty(), "none of it is a write of Nora's");
}

/// The message's own Undo and Redo: the card says what the message holds.
#[test]
fn the_card_follows_the_message_s_undo_and_redo() {
    let (mut h, calls) = window(1280.0, writing);
    typed(h.state_mut(), "Salut");
    dictate(&mut h, &calls, SAID);
    click(&mut h, "dictateInsert");
    h.state_mut().execute("compose.undo", json!({})).unwrap();
    h.run_steps(2);
    assert_eq!(body(h.state()), "Salut");
    assert!(the_card(&h).open && has(&h, "dictateInsert"), "back on its card");
    click(&mut h, "composeSend");
    assert!(h.state().session.compose.is_some(), "it would have gone without it");
    h.state_mut().execute("compose.redo", json!({})).unwrap();
    h.run_steps(2);
    assert!(body(h.state()).contains(SAID) && !the_card(&h).open && the_card(&h).put.is_some());
}

/// On a line of its own, what goes in keeps a blank line between it and the lines around it.
#[test]
fn a_blank_line_stays_between_it_and_the_text_around_it() {
    for (whole, at, room, as_put) in [
        ("", 0, 0, "à jeudi"),
        ("Salut.\n\n----- Original -----", 7, 7, "\nà jeudi\n"),
        ("Salut.\n\n----- Original -----", 6, 7, " à jeudi"),
        ("\nAda Lovelace", 0, 0, "à jeudi\n"),
        ("\n\nAda Lovelace", 0, 1, "à jeudi"),
        ("Salut.\nAda Lovelace", 6, 6, " à jeudi\n"),
        ("Un.\n\nDeux.", 4, 11, "\nà jeudi\n"),
        ("Un.\n\n\n\nDeux.", 5, 13, "à jeudi"),
        ("Un deux", 3, 7, "à jeudi "),
    ] {
        assert_eq!(set_apart(whole, at, room, "à jeudi"), as_put, "{whole:?} at {at}");
    }
}

/// The line that says it stopped by itself goes after a moment; what is under the pointer stays where it is.
#[test]
fn nothing_of_the_card_moves_when_its_line_goes() {
    let (mut h, calls) = window(1280.0, writing);
    dictate(&mut h, &calls, SAID);
    let key = the_card(&h).key;
    let say = |h: &mut Window, ago: f64| {
        let line = Line { text: "Stopped".into(), hint: "", error: false, since: Some(now_ms() - ago) };
        card_mut(h.state_mut(), key).unwrap().line = Some(line);
        h.run_steps(2);
        (at(h, "dictation"), at(h, "dictateAside"), at(h, "dictateInsert"))
    };
    let said = say(&mut h, 0.0);
    assert!(h.query_by_label("Stopped").is_some());
    assert_eq!(say(&mut h, CUT_SAID_MS + 1_000.0), said);
}

#[test]
fn a_new_dictation_after_one_that_is_in_leaves_the_way_back_to_it() {
    let (mut h, calls) = window(1280.0, writing);
    dictate(&mut h, &calls, SAID);
    click(&mut h, "dictateInsert");
    dictate(&mut h, &calls, "à bientôt");
    assert_eq!(the_card(&h).said, "à bientôt");
    click(&mut h, "dictatePrevious");
    assert_eq!(the_card(&h).said, SAID);
    click(&mut h, "dictatePrevious");
    assert_eq!(the_card(&h).said, "à bientôt");
}

/// A message in the ribbon's own window has it too, in Nora's row under its subject.
#[test]
fn under_the_ribbon_it_is_in_nora_s_row() {
    let (mut h, calls) = window(1280.0, |app| {
        app.session.keeps_local = true;
        writing(app);
    });
    assert!(!has(&h, "composeFoot") && has(&h, "dictate"));
    dictate(&mut h, &calls, SAID);
    assert!(at(&h, "dictation").min.y >= at(&h, "dictate").max.y, "its card under it");
    click(&mut h, "dictateInsert");
    assert_eq!(body(h.state()), SAID);
}

#[test]
fn escape_stops_the_microphone_and_not_the_message() {
    let (mut h, _calls) = window(1280.0, writing);
    click(&mut h, "dictate");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(!h.state().nora.dictated.voice.listening());
    assert!(h.state().session.compose.is_some(), "its message stays open");
}

fn press(h: &mut Window, key: egui::Key) {
    h.key_press(key);
    h.run_steps(3);
}

fn keyboard(h: &Window) -> Option<egui::Id> {
    h.ctx.memory(|m| m.focused())
}

#[test]
fn with_the_keyboard_alone_a_dictation_is_made_reworked_and_put_in() {
    let (mut h, calls) = window(1280.0, writing);
    let microphone = at(&h, "dictate");
    // (Shift and Tab from the subject go round to the buttons of the message.)
    let on_it = |h: &Window| h.ctx.memory(|m| m.focused()).and_then(|id| h.ctx.read_response(id)).is_some_and(|r| r.rect == microphone);
    h.get_by_role_and_label(egui::accesskit::Role::Button, "Dictate").focus();
    h.run_steps(2);
    assert!(on_it(&h));
    press(&mut h, egui::Key::Enter);
    assert!(h.state().nora.dictated.voice.listening());
    h.state_mut().nora.dictated.voice.inject(Recorded::Audio { bytes: b"ABCD".to_vec(), mime: "audio/webm".into() });
    h.run_steps(4);
    assert!(on_it(&h), "while the words are written, the keyboard is not the message's");
    answer(&mut h, &calls, DICTATION, 200, words(SAID));
    assert_eq!(keyboard(&h), Some(view::text_id(the_card(&h))), "in what was said");
    press(&mut h, egui::Key::Tab);
    press(&mut h, egui::Key::Tab);
    press(&mut h, egui::Key::Enter);
    let stop = at(&h, "dictateStopRework");
    let holds = keyboard(&h).and_then(|id| h.ctx.read_response(id)).expect("something has the keyboard");
    assert_eq!(holds.rect, stop, "what can be pressed while Nora works");
    answer(&mut h, &calls, IMPROVE, 200, improved(HERS));
    assert_eq!(keyboard(&h), Some(view::text_id(the_card(&h))), "in her version");
    press(&mut h, egui::Key::Tab);
    press(&mut h, egui::Key::Enter);
    assert_eq!(body(h.state()), HERS, "and nothing of the keys is in the message");
}

#[test]
fn the_space_that_puts_it_in_is_not_typed_after_it() {
    let (mut h, calls) = window(1280.0, writing);
    dictate(&mut h, &calls, SAID);
    let said = view::text_id(the_card(&h));
    h.ctx.memory_mut(|m| m.request_focus(said));
    h.run_steps(2);
    press(&mut h, egui::Key::Tab);
    h.event(egui::Event::Text(" ".to_string()));
    press(&mut h, egui::Key::Space);
    assert_eq!(body(h.state()), SAID);
}

#[test]
fn a_rework_stopped_with_the_keyboard_gives_it_back_to_the_words() {
    let (mut h, calls) = window(1280.0, writing);
    dictate(&mut h, &calls, SAID);
    let said = view::text_id(the_card(&h));
    h.ctx.memory_mut(|m| m.request_focus(said));
    h.run_steps(2);
    press(&mut h, egui::Key::Tab);
    press(&mut h, egui::Key::Tab);
    press(&mut h, egui::Key::Enter);
    press(&mut h, egui::Key::Enter);
    assert_eq!(keyboard(&h), Some(said));
    assert_eq!(the_card(&h).text(), SAID);
}

#[test]
fn asked_with_the_mouse_it_leaves_the_keyboard_where_the_person_writes() {
    let (mut h, calls) = window(1280.0, writing);
    dictate(&mut h, &calls, SAID);
    let before = keyboard(&h);
    rework(&mut h, &calls, HERS);
    assert_ne!(before, Some(view::text_id(the_card(&h))));
    assert_eq!(keyboard(&h), before);
}

#[test]
fn on_a_phone_all_of_it_is_in_the_window() {
    let (mut h, calls) = window(390.0, writing);
    let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(390.0, 800.0));
    let fits = |h: &Window, hits: &[&str]| {
        for hit in hits {
            assert!(screen.contains_rect(at(h, hit)), "{hit}: {:?}", at(h, hit));
        }
    };
    let actions = ["composeSend", "dictate", "composeAttach", "composeMore", "composeDiscard"];
    fits(&h, &actions);
    assert!(at(&h, "dictate").height() >= 48.0, "a finger's size");
    dictate(&mut h, &calls, SAID);
    fits(&h, &actions);
    fits(&h, &["dictation", "dictateInsert", "dictateRework", "dictateAside"]);
    let insert = at(&h, "dictateInsert");
    assert!(insert.height() >= 48.0 && insert.width() > 0.8 * at(&h, "dictation").width(), "{insert:?}");
    rework(&mut h, &calls, HERS);
    fits(&h, &["dictation", "dictateInsert", "dictateRework", "dictateNora", "dictateMine"]);
    click(&mut h, "dictateInsert");
    fits(&h, &["dictateReview", "dictateUndo"]);
}

/// The card in each of its states, in French, light and dark, wide and on a phone, to PNG files.
#[test]
#[ignore = "draws to PNG files: MAILCRAFT_SHOTS_DIR=<folder> cargo test -p mailcraft-ui-egui --lib -- --ignored dictated_screens"]
fn dictated_screens() {
    let Some(dir) = std::env::var_os("MAILCRAFT_SHOTS_DIR").map(std::path::PathBuf::from) else { return };
    let _language = crate::i18n::RestoreLanguage::hold();
    std::fs::create_dir_all(&dir).unwrap();
    for (width, theme) in [(1280.0, "light"), (1280.0, "dark"), (390.0, "light")] {
        let (mut h, calls) = window(width, |app| {
            app.execute("ui.language", json!({"language": "fr"})).unwrap();
            app.execute("ui.theme", json!({"value": theme})).unwrap();
            writing(app);
        });
        let shot = |h: &mut Window, name: &str| {
            h.run_steps(2);
            h.render().unwrap().save(dir.join(format!("{name}-{theme}-{width}.png"))).unwrap();
        };
        shot(&mut h, "1-ready");
        click(&mut h, "dictate");
        let now = h.ctx.input(|i| i.time);
        h.state_mut().nora.dictated.voice.begin_for_test(now);
        h.state_mut().nora.dictated.voice.hears_for_test(0.3);
        h.run_steps(90);
        shot(&mut h, "2-listening");
        h.state_mut().nora.dictated.voice.hears_for_test(0.0);
        h.run_steps(75);
        shot(&mut h, "3-silence");
        h.run_steps(180);
        h.state_mut().nora.dictated.voice.inject(Recorded::Audio { bytes: b"ABCD".to_vec(), mime: "audio/webm".into() });
        shot(&mut h, "4-writing");
        answer(&mut h, &calls, DICTATION, 200, words(SAID));
        shot(&mut h, "5-reread");
        click(&mut h, "dictateRework");
        shot(&mut h, "6-reworking");
        answer(&mut h, &calls, IMPROVE, 200, improved(HERS));
        shot(&mut h, "7-hers");
        click(&mut h, "dictateInsert");
        shot(&mut h, "8-inserted");
        record(&mut h);
        answer(&mut h, &calls, DICTATION, 500, json!({"exception": "Traceback"}));
        shot(&mut h, "9-failed");
        click(&mut h, "dictateAside");
        shot(&mut h, "10-aside");
    }
}

#[test]
fn taken_up_again_with_the_keyboard_it_has_the_keyboard_and_not_a_line_of_the_message() {
    // (A message with no recipient yet: a keyboard that nothing has is its To line's.)
    let (mut h, calls) = window(1280.0, |app| {
        app.run("mail.new", json!({})).unwrap();
    });
    for link in ["Review my dictation", "Undo"] {
        dictate(&mut h, &calls, SAID);
        click(&mut h, "dictateInsert");
        h.get_by_role_and_label(egui::accesskit::Role::Button, link).focus();
        h.run_steps(2);
        press(&mut h, egui::Key::Enter);
        assert!(the_card(&h).open);
        assert_eq!(keyboard(&h), Some(view::text_id(the_card(&h))), "{link}");
        click(&mut h, "dictateAside");
    }
}

#[test]
fn put_aside_with_the_keyboard_it_gives_it_back_to_the_text() {
    let (mut h, calls) = window(1280.0, |app| {
        app.run("mail.new", json!({})).unwrap();
    });
    dictate(&mut h, &calls, SAID);
    h.get_by_role_and_label(egui::accesskit::Role::Button, "Put aside").focus();
    h.run_steps(2);
    press(&mut h, egui::Key::Enter);
    assert!(!the_card(&h).open);
    assert!(crate::compose::editor::has_focus(&h.ctx));
    assert_eq!(body(h.state()), "", "the key is not typed in it");
}
