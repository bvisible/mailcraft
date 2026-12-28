// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): a name chosen in the list under a recipient line puts its address in the line.
//! By Enter, Tab and the mouse, however long the button is held and wherever it is let go (list_press.rs).
use egui::{Event, Key, Modifiers, PointerButton, Pos2, pos2, vec2};
use mailcraft_engine::cmd::compose::suggest;
use mailcraft_model::{Contact, Labeled};
use serde_json::json;

use crate::MailApp;

type Window = egui_kittest::Harness<'static, MailApp>;

const LINES: [&str; 3] = ["to", "cc", "bcc"];
const PEOPLE: [(&str, &str); 6] = [
    ("Zed One", "zed@one.example"),
    ("Zed", "zed@two.example"),
    ("Zed Three", "zed@three.example"),
    ("Ample Zed SA", "zed.ample@four.example"),
    ("Zed Five", "info@five.example"),
    ("Zed Six", "zed.notes@six.example"),
];
const CARD: &str =
    r#"<table width="480"><tr><td><b>Avery Quinn</b><br>Founder</td><td><a href="tel:+41215550000">+41 21 555 00 00</a></td></tr></table>"#;

/// A hosting page's window with a message being written: another address it could be from, a first recipient, a file, a text
/// and a designed signature. The list of names lies over what is under its line.
fn window() -> Window {
    let (mut app, _, _) = crate::nora::testing::page(true);
    app.session.keeps_local = false;
    app.autosave = false;
    for (name, email) in PEOPLE {
        app.session.mailbox.add_contact(Contact { display_name: name.into(), emails: vec![Labeled::new("work", email)], ..Default::default() });
    }
    app.session.mailbox_changed();
    let second = json!({"email": "second@example.org", "kind": "jmap", "jmap": {"session": "https://mail.example/second", "bearer": true}});
    app.execute("account.add", second).unwrap();
    app.execute("folder.select", json!({"kind": "inbox"})).unwrap();
    app.execute("view.readingPane", json!({"value": "over"})).unwrap();
    app.execute("signature.set", json!({"name": "Card", "text": "Avery Quinn", "default": true})).unwrap();
    app.execute("signature.html", json!({"name": "Card", "html": CARD})).unwrap();
    app.run("mail.new", json!({"to": "front@garage.example", "body": "Hello,\n\nOne of the lists is missing.\n\nAvery"})).unwrap();
    app.execute("compose.formatHtml", json!({})).unwrap();
    let compose = app.session.compose_id().unwrap();
    app.execute("compose.attach", json!({"compose": compose, "name": "Lists.pdf", "data": "aGVsbG8="})).unwrap();
    (app.ui.show_cc, app.ui.show_bcc) = (true, true);
    let mut h = egui_kittest::Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size(vec2(1280.0, 800.0))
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
    h.run_steps(12);
    h
}

fn field(h: &Window, key: &str) -> egui::Rect {
    let compose = h.state().session.compose_id().unwrap();
    h.ctx.read_response(super::header_id(compose, key)).unwrap_or_else(|| panic!("no {key}")).rect
}

fn text(h: &Window, key: &str) -> String {
    let c = h.state().session.compose.as_ref().unwrap();
    match key {
        "to" => c.to.clone(),
        "cc" => c.cc.clone(),
        "bcc" => c.bcc.clone(),
        _ => c.subject.clone(),
    }
}

fn moved(h: &mut Window, pos: Pos2) {
    h.input_mut().events.push(Event::PointerMoved(pos));
    h.step();
}

fn button(h: &mut Window, pos: Pos2, pressed: bool) {
    h.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    h.step();
}

fn click(h: &mut Window, pos: Pos2) {
    moved(h, pos);
    button(h, pos, true);
    button(h, pos, false);
    h.run_steps(3);
}

/// "zed" typed in the line `key`, after who is there, and the list that comes under it.
fn list_under(h: &mut Window, key: &str) {
    let at = field(h, key);
    click(h, at.right_center() - vec2(60.0, 0.0));
    let typed = if text(h, key).is_empty() { "zed" } else { "; zed" };
    h.event(Event::Text(typed.into()));
    h.run_steps(4);
}

/// Where the `row`th name of the list under the line `key` is.
fn row(h: &Window, key: &str, row: usize) -> Pos2 {
    let at = field(h, key);
    pos2(at.left() + 150.0, at.bottom() + 20.0 + 26.0 * row as f32)
}

/// What the line `key` says once the `row`th name of the list is taken.
fn taken(h: &Window, key: &str, row: usize) -> String {
    let who = &suggest(&h.state().session, "zed", 6)[row];
    let before = if key == "to" { "front@garage.example; " } else { "" };
    format!("{before}{} <{}>; ", who.name, who.email)
}

#[test]
fn enter_tab_and_a_click_on_any_name_put_its_address_in_each_line() {
    for key in LINES {
        for with in [Key::Enter, Key::Tab] {
            let mut h = window();
            list_under(&mut h, key);
            h.key_press(with);
            h.run_steps(4);
            assert_eq!(text(&h, key), taken(&h, key, 0), "{key} {with:?}");
        }
        for n in 0..PEOPLE.len() {
            let mut h = window();
            list_under(&mut h, key);
            let at = row(&h, key, n);
            click(&mut h, at);
            assert_eq!(text(&h, key), taken(&h, key, n), "{key}, the name number {n}");
        }
    }
}

/// egui makes no click of a press held for 0.8 s, nor of one that slides by more than 6 points: nothing was taken then, the
/// list stayed, and the line kept the name as typed, without its address.
#[test]
fn a_name_is_taken_however_long_the_button_is_held_and_wherever_it_is_let_go() {
    for key in LINES {
        for (held, slid) in [(60, vec2(0.0, 0.0)), (2, vec2(9.0, 2.0)), (60, vec2(40.0, 30.0)), (2, vec2(0.0, 400.0))] {
            let mut h = window();
            list_under(&mut h, key);
            let at = row(&h, key, 2);
            moved(&mut h, at);
            button(&mut h, at, true);
            h.run_steps(held);
            moved(&mut h, at + slid);
            button(&mut h, at + slid, false);
            h.run_steps(3);
            assert_eq!(text(&h, key), taken(&h, key, 2), "{key}, held for {held} frames, let go {slid:?} further");
            // The keyboard is still in the line, for the next name.
            h.event(Event::Text("more".into()));
            h.run_steps(2);
            assert!(text(&h, key).ends_with(">; more"), "{key}: {:?}", text(&h, key));
        }
    }
}

/// A mailbox that changes while the button is down (mail that comes in) changes the list, not who was pressed on.
#[test]
fn the_name_pressed_on_is_taken_though_the_list_changes_before_the_button_is_let_go() {
    let mut h = window();
    list_under(&mut h, "cc");
    let (at, wanted) = (row(&h, "cc", 1), taken(&h, "cc", 1));
    moved(&mut h, at);
    button(&mut h, at, true);
    let first = Contact { display_name: "Zed".into(), emails: vec![Labeled::new("work", "a.zed@new.example")], favorite: true, ..Default::default() };
    h.state_mut().session.mailbox.add_contact(first);
    h.state_mut().session.mailbox_changed();
    h.run_steps(4);
    button(&mut h, at, false);
    h.run_steps(3);
    assert_eq!(text(&h, "cc"), wanted);
}

/// Only a press on the list is a choice: one elsewhere leaves the name as typed and moves the keyboard, and the click after
/// a choice is a click like any other.
#[test]
fn a_press_elsewhere_takes_nobody_and_the_next_click_is_an_ordinary_one() {
    let mut h = window();
    list_under(&mut h, "cc");
    let above = field(&h, "to").center();
    click(&mut h, above);
    assert_eq!(text(&h, "cc"), "zed");
    let mut h = window();
    list_under(&mut h, "cc");
    let at = row(&h, "cc", 3);
    moved(&mut h, at);
    button(&mut h, at, true);
    h.run_steps(3);
    button(&mut h, at, false);
    let subject = field(&h, "subject").center();
    click(&mut h, subject);
    h.event(Event::Text("Lists".into()));
    h.run_steps(2);
    assert_eq!((text(&h, "cc"), text(&h, "subject")), (taken(&h, "cc", 3), "Lists".to_string()));
}
