// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the tests of the heads of the calendar and of the contacts (light_heads.rs).
use egui::vec2;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::json;

use crate::MailApp;
use mailcraft_engine::CalView;

type Window = egui_kittest::Harness<'static, MailApp>;

/// A hosting page's window with a menu of its own, `width` wide, on `module`.
fn window(module: &str, width: f32) -> Window {
    let (mut app, _, _) = crate::nora::testing::page(true);
    app.session.keeps_local = false;
    app.run(module, json!({})).unwrap();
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
    h
}

fn click(h: &mut Window, hit: &str, id: u64) {
    let at = h.state().hit.rect(hit, id).unwrap_or_else(|| panic!("no {hit}")).center();
    crate::people_view::testing::click(h, at, egui::PointerButton::Primary, 1);
    h.run_steps(3);
}

/// None of the rows over the content, nor the status bar.
fn bare(h: &Window) -> bool {
    h.query_by_label("Send/Receive").is_none() && h.state().hit.rect("searchBox", 0).is_none() && h.state().hit.rect("ribbonTab", 0).is_none()
}

#[test]
fn the_calendar_has_a_head_of_its_own_and_none_of_the_rows_over_it() {
    let mut h = window("view.calendar", 1280.0);
    assert!(bare(&h));
    let day = h.state().session.view.date;
    let go = |command: &str| crate::ribbon::hit_id(command);
    click(&mut h, "calendarGo", go("view.next"));
    assert!(h.state().session.view.date > day, "forward");
    click(&mut h, "calendarGo", go("view.previous"));
    assert_eq!(h.state().session.view.date, day);
    click(&mut h, "calendarViews", 0);
    let month = h
        .query_all_by_label_contains("Month")
        .rfind(|n| n.accesskit_node().label().is_some_and(|l| l.trim_matches(|c: char| !c.is_alphabetic()) == "Month"));
    month.expect("Month").click();
    h.run_steps(3);
    assert_eq!(h.state().session.view.calendar, CalView::Month);
    // A new appointment is written from the head.
    click(&mut h, "calendarNew", 0);
    assert_eq!(h.state().windows.new_events(), 1);
    // The months are at the right of the days, clear of the menu.
    let h = window("view.calendar", 1280.0);
    let next = h.state().hit.rect("calendarGo", go("view.next")).unwrap();
    assert!(next.min.x < 1000.0, "the head ends where the months begin: {next:?}");
}

/// Beside the side menu, the folder pane's command is the menu's: the months have their own.
#[test]
fn hiding_the_side_menu_leaves_the_months_and_the_calendars() {
    let mut h = window("view.calendar", 1280.0);
    h.state_mut().services.host_menu = None;
    h.run_steps(3);
    assert!(crate::nav::side_menu::on(h.state()));
    let shown = |h: &Window| (h.state().session.view.folder_pane, crate::calendar_view::months_shown(h.state()));
    let next = |h: &Window| h.state().hit.rect("calendarGo", crate::ribbon::hit_id("view.next")).unwrap().max.x;
    assert_eq!(shown(&h), (true, true));
    let _ = h.state_mut().run("view.folderPane", json!({}));
    h.run_steps(3);
    assert_eq!(shown(&h), (false, true), "the menu alone went");
    let beside = next(&h);
    let _ = h.state_mut().execute("ui.calendarMonths", json!({}));
    h.run_steps(3);
    assert_eq!(shown(&h), (false, false));
    assert!(next(&h) > beside + 100.0, "the days have the room of the months");
}

#[test]
fn a_narrow_calendar_keeps_its_days_and_has_the_views_in_its_menu() {
    let h = window("view.calendar", 700.0);
    assert!(h.state().hit.rect("calendarViews", 0).is_none() && h.state().hit.rect("calendarMore", 0).is_some());
}

#[test]
fn the_contacts_have_a_head_of_their_own_whose_search_takes_its_place() {
    let mut h = window("view.people", 1280.0);
    assert!(bare(&h));
    assert!(h.state().hit.rect("peopleNew", 0).is_some());
    click(&mut h, "peopleSearch", 0);
    assert!(h.state().hit.rect("searchBox", 0).is_some(), "the search, in the head");
    assert!(h.state().hit.rect("peopleNew", 0).is_none());
}

#[test]
fn the_rows_come_back_when_asked() {
    let mut h = window("view.calendar", 1280.0);
    h.state_mut().run("ui.fullChrome", json!({"value": true})).unwrap();
    h.run_steps(4);
    assert!(h.state().hit.rect("calendarNew", 0).is_none() && h.state().hit.rect("searchBox", 0).is_some());
}
