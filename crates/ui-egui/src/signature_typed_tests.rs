// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent)
//! A signature typed in File › Signatures in a tab of a hosting page is saved by itself, a moment after the last key; and what the
//! page says when it can't be saved, or when its HTML is refused.

#![allow(clippy::unwrap_used)]

use egui::{Event, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use mailcraft_engine::Session;
use serde_json::json;

use crate::hosted_signatures::Standing;
use crate::{MailApp, Services};

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;

type Window = Harness<'static, MailApp>;

/// File › Signatures with the sample's "Standard" open ("Avery Quinn", …), the caret at its start and the keyboard in it.
fn page(keeps_local: bool) -> Window {
    let mut session = Session::at(mailcraft_engine::sample::mailbox(NOW, 0), NOW, 0);
    session.keeps_local = keeps_local;
    let mut app = MailApp::new(session, Services::default());
    app.autosave = false;
    app.hosted_signatures = Standing::Kept;
    app.execute("ui.dismissReminder", json!({"all": true})).unwrap();
    app.execute("ui.backstage", json!({"value": true, "page": "signatures"})).unwrap();
    app.execute("signature.open", json!({"name": "Standard"})).unwrap();
    let mut h = Harness::builder().with_accessibility_check(false).allow_missing_glyphs().with_size(vec2(1280.0, 1800.0)).build_ui_state(
        |ui, app: &mut MailApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app,
    );
    h.run_steps(3);
    let text = h.state().hit.rect("signatureBody", 0).unwrap();
    click(&mut h, text.min + vec2(1.0, 8.0));
    h
}

fn click(h: &mut Window, at: egui::Pos2) {
    h.event(Event::PointerMoved(at));
    h.step();
    for pressed in [true, false] {
        h.event(Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
        h.step();
    }
    h.run_steps(1);
}

fn send(h: &mut Window, event: Event) {
    h.event(event);
    h.run_steps(2);
}

/// The person stops for longer than a signature waits to be saved.
fn a_moment(h: &mut Window) {
    std::thread::sleep(std::time::Duration::from_millis(1_000));
    h.run_steps(2);
}

fn kept(h: &Window) -> String {
    h.state().session.mailbox.signature("Standard").unwrap().plain()
}

fn dirty(h: &Window) -> bool {
    h.state().session.signature_edit.as_ref().unwrap().dirty
}

/// The HTML box of the page, the keyboard in it.
fn html_box(h: &mut Window) {
    h.get_by_label("HTML").click();
    h.run_steps(3);
    let at = h.get_by_role(egui::accesskit::Role::MultilineTextInput).rect().min + vec2(6.0, 8.0);
    click(h, at);
}

fn html(h: &Window) -> String {
    h.state().session.signature_edit.as_ref().unwrap().signature.html().unwrap().to_string()
}

fn select_all(h: &mut Window) {
    for pressed in [true, false] {
        send(h, Event::Key { key: egui::Key::A, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::COMMAND });
    }
}

/// Red on 26.12.2026: the page around the tab has its own menu, which hides the window; File was never left, and what was typed
/// was on no server when the tab was closed.
#[test]
fn a_signature_typed_in_a_hosting_pages_tab_is_saved_by_itself() {
    let mut h = page(false);
    let before = kept(&h);
    send(&mut h, Event::Text("Dr ".into()));
    a_moment(&mut h);
    assert_eq!(kept(&h), format!("Dr {before}"));
    assert!(!dirty(&h) && !h.state().unsent_work(), "nothing is left to ask about");
    // Under the hands of who types: the caret, the keyboard and the undo are where they were.
    send(&mut h, Event::Text("h.c. ".into()));
    a_moment(&mut h);
    assert_eq!(kept(&h), format!("Dr h.c. {before}"));
    h.state_mut().execute("compose.undo", json!({})).unwrap();
    h.run_steps(2);
    a_moment(&mut h);
    assert!(kept(&h).ends_with(&before) && !kept(&h).contains("h.c."), "{}", kept(&h));
}

/// A tab behind another is not drawn: its logic alone runs, and it saves.
#[test]
fn a_tab_put_behind_another_saves_what_was_typed() {
    let mut h = page(false);
    send(&mut h, Event::Text("Dr ".into()));
    std::thread::sleep(std::time::Duration::from_millis(1_000));
    let ctx = h.ctx.clone();
    let _ = ctx.run_logic(&Default::default(), |ctx| h.state_mut().logic(ctx));
    assert!(kept(&h).starts_with("Dr "), "{}", kept(&h));
}

#[test]
fn an_html_signature_is_saved_by_itself_too() {
    let mut h = page(false);
    html_box(&mut h);
    select_all(&mut h);
    send(&mut h, Event::Paste("<p>Avery <b>Quinn</b>, Lumen</p>".into()));
    a_moment(&mut h);
    assert_eq!(h.state().session.mailbox.signature("Standard").unwrap().html(), Some("<p>Avery <b>Quinn</b>, Lumen</p>"));
}

/// Upstream's way, and its words: saved when another is chosen or File is left.
#[test]
fn a_window_that_keeps_its_mailbox_waits_for_save_or_for_the_page_to_be_left() {
    let mut h = page(true);
    let before = kept(&h);
    send(&mut h, Event::Text("Dr ".into()));
    a_moment(&mut h);
    assert!(dirty(&h) && kept(&h) == before);
    assert!(h.query_by_label_contains("saved when you choose another signature").is_some());
    h.state_mut().ui.backstage = false;
    h.run_steps(2);
    assert_eq!(kept(&h), format!("Dr {before}"));
}

/// Red on 26.12.2026: in English, and still there once the text was one a signature takes.
#[test]
fn html_that_is_refused_is_said_in_the_windows_language_until_it_is_valid() {
    let _held = crate::i18n::RestoreLanguage::hold();
    let mut h = page(false);
    html_box(&mut h);
    crate::i18n::set_current(crate::i18n::Lang::French);
    h.state_mut().execute("ui.language", json!({"language": "fr"})).unwrap();
    let before = html(&h);
    select_all(&mut h);
    send(&mut h, Event::Paste(format!("<p>{}</p>", "mot ".repeat(3_000))));
    let note = h.state().signature_note.clone().unwrap();
    assert!(note.error && !note.text.contains("a signature holds") && note.text.contains("10000"), "{note:?}");
    assert_eq!(html(&h), before, "refused whole");
    select_all(&mut h);
    send(&mut h, Event::Paste("<p>Avery</p>".into()));
    assert_eq!((html(&h).as_str(), h.state().signature_note.clone()), ("<p>Avery</p>", None));
}

/// Red on 26.12.2026: the box cut it at 64 KB, and half a signature was kept without a word.
#[test]
fn html_larger_than_a_signature_may_have_is_refused_and_not_cut() {
    let mut h = page(false);
    html_box(&mut h);
    let before = html(&h);
    select_all(&mut h);
    // (Few words: its text alone would be taken.)
    send(&mut h, Event::Paste(format!("<p style=\"{}\">Avery</p>", "color:#111111;\n".repeat(5_000))));
    assert_eq!(html(&h), before);
    let note = h.state().signature_note.clone().unwrap();
    assert!(note.error && note.text.contains("64 KB"), "{note:?}");
}

/// Red on 26.12.2026: Save was refused behind File, where nobody sees it, and the page said the change would be saved.
#[test]
fn a_text_too_long_to_be_saved_is_said_beside_save_until_it_is_shorter() {
    for keeps_local in [false, true] {
        let mut h = page(keeps_local);
        send(&mut h, Event::Paste("word ".repeat(2_100)));
        a_moment(&mut h);
        assert!(h.query_by_label_contains("a signature holds at most 10000 characters").is_some());
        assert!(h.query_by_label_contains("Changed: saved").is_none() && dirty(&h));
        assert!(h.state().unsent_work() || keeps_local, "leaving asks");
        h.state_mut().execute("compose.undo", json!({})).unwrap();
        h.run_steps(2);
        assert!(h.query_by_label_contains("holds at most").is_none());
        a_moment(&mut h);
        assert_eq!(dirty(&h), keeps_local, "saved by itself again in the tab");
    }
}

/// What the server wouldn't have is said beside Save too, which has nothing more to do and is grey.
#[test]
fn what_the_server_refused_is_said_beside_save() {
    let mut h = page(false);
    assert!(h.query_by_label_contains("could not keep this change").is_none());
    h.state_mut().hosted_signatures = Standing::Refused;
    h.run_steps(2);
    let said = h.get_by_label_contains("could not keep this change").rect();
    let save = h.get_by_label("Save").rect();
    assert!((said.center().y - save.center().y).abs() < 6.0, "{said:?} beside {save:?}");
}
