// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent)
//! A hosting page that takes a message as a task: where the window offers it, and the one thing the page is handed.
//! Invented people at `example.org`; the window is Share in Synk's (host_share/tests.rs).

use mailcraft_model::Id;
use serde_json::json;

use super::*;
use crate::MailApp;
use crate::host_share::tests::{Handed, page, respond, select};

/// The window of a hosting page that takes messages as tasks, Ada's mailbox handed over and Bob's added by hand; with
/// `share`, it takes messages to share too.
fn desk(share: bool) -> (MailApp, Id, Handed) {
    let (mut app, ada, _, _) = page(share);
    let handed = Handed::default();
    let kept = handed.clone();
    app.services.tasks =
        Some(Tasks { mailboxes: vec!["Ada@Example.org".into()], post: Box::new(move |message| kept.borrow_mut().push(message.clone())) });
    (app, ada, handed)
}

#[test]
fn a_click_hands_the_page_the_message_s_mailbox_and_its_id_on_the_server_and_nothing_else() {
    let (mut app, _, handed) = desk(false);
    select(&mut app, "A2");
    assert!(app.enabled(COMMAND));
    assert_eq!(app.run(COMMAND, json!({})).unwrap(), json!({"handed": true}));
    // The address as the page handed it over, the id as its server gave it.
    assert_eq!(handed.borrow().as_slice(), [json!({"type": "mailcraft:task", "account": "Ada@Example.org", "email": "A2"})]);
}

#[test]
fn only_a_message_of_a_mailbox_the_page_handed_over_is_given() {
    let (mut app, _, handed) = desk(false);
    // Nothing selected.
    assert!(!app.enabled(COMMAND));
    assert!(app.run(COMMAND, json!({})).is_err());
    // A mailbox the person added by hand.
    select(&mut app, "B1");
    assert!(!app.enabled(COMMAND));
    assert_eq!(target(&app).unwrap_err(), "Only a message of a mailbox the page handed over can be given as a task.");
    assert!(handed.borrow().is_empty(), "nothing went to the page");
}

#[test]
fn of_several_messages_none_is_given() {
    let (mut app, ada, handed) = desk(false);
    app.execute("folder.select", json!({"kind": "inbox", "account": ada})).unwrap();
    select(&mut app, "A2");
    assert!(app.enabled(COMMAND));
    // The task would name the one the selection ends on, and the person means them all.
    app.execute("mail.selectAll", json!({})).unwrap();
    assert_eq!(app.session.sel.messages.len(), 2);
    assert!(!app.enabled(COMMAND));
    assert_eq!(app.run(COMMAND, json!({})).unwrap_err(), "Select a message first");
    assert!(handed.borrow().is_empty(), "nothing went to the page");
    // One of them again: it is offered again.
    select(&mut app, "A1");
    assert!(app.enabled(COMMAND));
}

#[test]
fn the_button_is_beside_the_answers_only_where_a_page_takes_tasks() {
    // A page that takes messages to share, and no tasks: Neodesk's window, or a site without them.
    let (app, _, _, _) = page(true);
    assert!(!respond(&app).contains(&COMMAND));
    assert!(!app.enabled(COMMAND));
    // Tasks without a team chat, then both: the task first.
    let (app, _, _) = desk(false);
    assert!(respond(&app).contains(&COMMAND));
    assert!(!respond(&app).contains(&crate::host_share::COMMAND));
    let (mut app, ada, _) = desk(true);
    let keys = respond(&app);
    let at = |key: &str| keys.iter().position(|k| *k == key).unwrap();
    assert_eq!(at(COMMAND), at("mail.forward") + 1, "{keys:?}");
    assert!(at(COMMAND) < at(crate::host_share::COMMAND), "{keys:?}");
    // Not in the other modules' tabs.
    app.execute("view.calendar", json!({})).unwrap();
    assert!(!respond(&app).contains(&COMMAND));
    app.execute("view.mail", json!({})).unwrap();
    app.execute("folder.select", json!({"kind": "inbox", "account": ada})).unwrap();
    assert!(respond(&app).contains(&COMMAND));
}

#[test]
fn the_button_is_drawn_with_the_tasks_own_mark_and_word() {
    let (app, _, _) = desk(false);
    let tab = crate::ribbon::describe(&app);
    let button = tab.groups.iter().flat_map(|g| &g.items).find(|i| i.key == COMMAND).unwrap();
    assert!(crate::icons::NAMES.contains(&button.icon), "{} is drawn", button.icon);
    for (language, word) in [("fr", "Confier"), ("de", "Delegieren"), ("it", "Assegnare"), ("es", "Asignar")] {
        let language = mailcraft_i18n::Lang::from_code(language).unwrap();
        assert_eq!(crate::i18n::t_in(language, button.label), word);
    }
}

/// The window on [`desk`], its message « A2 » read, in `language`, a harness of 1440 × 800.
fn shown(language: &str) -> (egui_kittest::Harness<'static, MailApp>, Id, Handed) {
    let (mut app, _, handed) = desk(true);
    select(&mut app, "A2");
    // (The button of the ribbon, which a hosted tab has when asked: light_chrome.rs.)
    app.ui.full_chrome = true;
    app.execute("ui.language", json!({"language": language})).unwrap();
    let read = app.session.sel.focus().unwrap();
    let mut h = egui_kittest::Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size(egui::vec2(1440.0, 800.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, app: &mut MailApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
    h.run_steps(5);
    (h, read, handed)
}

#[test]
fn the_ribbon_and_the_message_s_menu_hand_it_on_a_click() {
    use crate::people_view::testing::click;
    use egui_kittest::kittest::Queryable as _;
    let _language = crate::i18n::RestoreLanguage::hold();
    let (mut h, read, handed) = shown("en");
    let button = h.state().hit.rect("ribbon", crate::ribbon::hit_id(COMMAND)).expect("the button is in the ribbon");
    let forward = h.state().hit.rect("ribbon", crate::ribbon::hit_id("mail.forward")).unwrap();
    assert!(button.min.x >= forward.max.x - 0.5 && button.min.x - forward.max.x < 40.0, "right after Forward: {forward:?} {button:?}");
    click(&mut h, button.center(), egui::PointerButton::Primary, 1);
    h.run_steps(3);
    assert_eq!(handed.borrow().len(), 1);
    let row = h.state().hit.rect("message", read).unwrap();
    click(&mut h, row.center(), egui::PointerButton::Secondary, 1);
    h.run_steps(4);
    let entry = h.query_all_by_label_contains("Give as a Task").map(|n| n.rect()).find(|r| r.min.y > button.max.y).expect("in the menu");
    click(&mut h, entry.center(), egui::PointerButton::Primary, 1);
    h.run_steps(3);
    assert_eq!(handed.borrow().len(), 2);
    assert_eq!(handed.borrow()[0], handed.borrow()[1]);
}

/// The button and the message's menu in French, light and dark, to PNG files in `GIVE_TASK_SHOTS`.
#[test]
#[ignore = "draws to PNG files: GIVE_TASK_SHOTS=<folder> cargo test -p mailcraft-ui-egui --lib -- --ignored give_task_screens"]
fn give_task_screens_in_french() {
    use crate::people_view::testing::click;
    let Some(dir) = std::env::var_os("GIVE_TASK_SHOTS").map(std::path::PathBuf::from) else { return };
    let _language = crate::i18n::RestoreLanguage::hold();
    for dark in [false, true] {
        let (mut h, read, _) = shown("fr");
        let _ = h.state_mut().run("ui.theme", json!({"value": if dark { "dark" } else { "light" }}));
        h.run_steps(6);
        let theme = if dark { "dark" } else { "light" };
        h.render().expect("drawn").save(dir.join(format!("ribbon-{theme}.png"))).expect("saved");
        let row = h.state().hit.rect("message", read).unwrap();
        click(&mut h, row.center(), egui::PointerButton::Secondary, 1);
        h.run_steps(4);
        h.render().expect("drawn").save(dir.join(format!("menu-{theme}.png"))).expect("saved");
    }
}
