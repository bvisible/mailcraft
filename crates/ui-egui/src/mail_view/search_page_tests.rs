// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the tests of the page of a search (search_page.rs).
use egui::vec2;
use egui_kittest::kittest::Queryable as _;
use mailcraft_engine::Scope;
use serde_json::json;

use crate::MailApp;

type Window = egui_kittest::Harness<'static, MailApp>;

fn window(width: f32) -> Window {
    let (mut app, _, _) = crate::nora::testing::page(true);
    app.session.keeps_local = false;
    app.session.view.reading_pane = mailcraft_engine::Pane::Over;
    app.run("view.mail", json!({})).unwrap();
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
    // (No message in the list's place.)
    h.state_mut().execute("mail.select", json!({"ids": []})).unwrap();
    h.run_steps(3);
    h
}

fn click(h: &mut Window, hit: &str, id: u64) {
    let at = h.state().hit.rect(hit, id).unwrap_or_else(|| panic!("no {hit}")).center();
    crate::people_view::testing::click(h, at, egui::PointerButton::Primary, 1);
    h.run_steps(3);
}

fn rows(h: &Window) -> bool {
    h.state().hit.rect("searchTip", 0).is_none()
}

/// The search is a page in the list's place: the way back, the field in every mailbox, the last searches and what can be typed.
#[test]
fn the_search_opens_as_a_page_and_its_way_back_brings_the_list() {
    let mut h = window(1280.0);
    h.state_mut().execute("view.recentSearches", json!({"remember": "engine"})).unwrap();
    assert!(rows(&h));
    click(&mut h, "listSearch", 0);
    assert!(!rows(&h) && h.query_by_label("Recent Searches").is_some());
    let several = h.state().session.mailbox.accounts.len() > 1;
    assert_eq!(h.state().session.view.scope, if several { Scope::Everywhere } else { Scope::Mailbox });
    // Two columns of tips in a wide list, and a click away from the field leaves the page there.
    let (first, last) = (h.state().hit.rect("searchTip", 0).unwrap(), h.state().hit.rect("searchTip", 7).unwrap());
    assert!(last.min.x > first.max.x);
    crate::people_view::testing::click(&mut h, last.right_bottom() + vec2(-20.0, 80.0), egui::PointerButton::Primary, 1);
    h.run_steps(3);
    assert!(!rows(&h), "it stays until it is left");
    click(&mut h, "searchBack", 0);
    assert!(rows(&h) && h.state().hit.rect("listSearch", 0).is_some());
}

/// A last search is a click away; a tip writes its keyword, to go on from; a folder chosen leaves the page.
#[test]
fn a_last_search_is_a_click_and_a_tip_writes_its_keyword() {
    let mut h = window(1280.0);
    h.state_mut().execute("view.recentSearches", json!({"remember": "engine"})).unwrap();
    click(&mut h, "listSearch", 0);
    click(&mut h, "searchRecent", 0);
    assert_eq!(h.state().session.view.search, "engine");
    assert!(rows(&h), "what was found is in the list's place");
    click(&mut h, "searchBack", 0);
    assert!(h.state().session.view.search.is_empty());
    click(&mut h, "listSearch", 0);
    click(&mut h, "searchTip", 0);
    assert_eq!(h.state().search_text, "from:");
    assert!(!rows(&h), "a keyword alone finds nothing yet");
    let inbox = h.state().session.own_inboxes()[0];
    h.state_mut().execute("folder.select", json!({"id": inbox})).unwrap();
    h.run_steps(3);
    assert!(rows(&h) && h.state().search_text.is_empty());
}

/// Escape leaves it, typed in or not; in a narrow window everything stays inside.
#[test]
fn escape_leaves_the_page_and_a_narrow_list_holds_it() {
    let mut h = window(700.0);
    click(&mut h, "listSearch", 0);
    for n in 0..8 {
        let tip = h.state().hit.rect("searchTip", n).unwrap();
        assert!(tip.max.x <= 700.0, "{tip:?}");
    }
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(rows(&h));
    click(&mut h, "listSearch", 0);
    h.key_press(egui::Key::Enter);
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(rows(&h), "with the keyboard elsewhere too");
}

/// Nora is offered first: her pane opens.
#[test]
fn nora_is_offered_for_what_no_keyword_says() {
    let mut h = window(1280.0);
    click(&mut h, "listSearch", 0);
    click(&mut h, "searchNora", 0);
    assert!(crate::nora::assist::shown(h.state()));
}
