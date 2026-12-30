// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the tests of the message being written without the ribbon (compose/light.rs).
use egui::{Rect, vec2};
use egui_kittest::kittest::Queryable as _;
use mailcraft_model::FolderKind;
use serde_json::{Value, json};

use crate::MailApp;

type Window = egui_kittest::Harness<'static, MailApp>;

/// A hosting page's window with a menu of its own and Nora, `width` wide, once `with` prepared it.
fn window(width: f32, with: impl Fn(&mut MailApp)) -> Window {
    let (mut app, _, _) = crate::nora::testing::page(true);
    app.session.keeps_local = false;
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
    h
}

fn writing(app: &mut MailApp) {
    app.run("mail.new", json!({"to": "maya@lumen.example", "subject": "Quarterly plan", "body": "Hi Maya"})).map(|_| ()).unwrap();
}

/// Something changed in it since.
fn changed(app: &mut MailApp) {
    app.execute("compose.set", json!({"subject": "Quarterly plan, second try"})).unwrap();
}

fn at(h: &Window, hit: &str) -> Rect {
    h.state().hit.rect(hit, 0).unwrap_or_else(|| panic!("no {hit}"))
}

fn has(h: &Window, hit: &str) -> bool {
    h.state().hit.rect(hit, 0).is_some()
}

fn click(h: &mut Window, hit: &str) {
    let to = at(h, hit).center();
    crate::people_view::testing::click(h, to, egui::PointerButton::Primary, 1);
    h.run_steps(3);
}

fn ribbon(h: &Window) -> bool {
    has(h, "ribbonBand") || h.state().hit.rect("ribbonTab", crate::ribbon::hit_id("Message")).is_some()
}

#[test]
fn a_message_is_written_with_nothing_over_it_but_the_way_back_and_its_actions_at_its_foot() {
    for width in [1280.0, 760.0] {
        let mut h = window(width, writing);
        assert!(!ribbon(&h) && h.query_by_label("Search commands").is_none(), "no ribbon at {width}");
        let (back, foot, send) = (at(&h, "composeBack"), at(&h, "composeFoot"), at(&h, "composeSend"));
        assert!(back.max.y < 60.0, "the way back is at the window's top: {back:?}");
        assert!(foot.max.y > 780.0 && foot.contains_rect(send), "the actions are at the foot: {foot:?} {send:?}");
        for hit in ["composeAttach", "composeFormat", "composeSignatures", "composeMore", "composeDiscard", "noraCorrect", "noraImprove", "noraAsk"] {
            assert!(foot.contains_rect(at(&h, hit)), "{hit} at {width}");
        }
        assert!(at(&h, "composeDiscard").min.x > at(&h, "composeMore").max.x - 0.5, "the bin is last");
        // One Send, one line that says what became of it.
        assert_eq!(h.query_all_by_label("Send").count(), 1);
        assert!(h.query_by_label("New message").is_some() && h.query_by_label("Not saved").is_none());
        changed(h.state_mut());
        h.run_steps(3);
        assert!(h.query_by_label("Not saved").is_some());
    }
}

#[test]
fn on_a_phone_everything_stays_in_the_window() {
    let microphone = |app: &mut MailApp| {
        app.nora.dictated.speaks_in_tests();
        writing(app);
    };
    // (The window's own menu takes 72 of them: a phone in a hosting page's own menu has the first, a window drawn that narrow the other.)
    for (width, format) in [(440.0, true), (390.0, false)] {
        let h = window(width, microphone);
        let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 800.0));
        let row = ["composeSend", "dictate", "composeAttach", "composeFormat", "composeMore", "composeDiscard"];
        let row: Vec<&str> = row.into_iter().filter(|hit| format || *hit != "composeFormat").collect();
        for hit in row.iter().chain(&["composeBack", "noraAsk"]) {
            assert!(screen.contains_rect(at(&h, hit)), "{hit}: {:?}", at(&h, hit));
        }
        for pair in row.windows(2) {
            assert!(at(&h, pair[0]).max.x <= at(&h, pair[1]).min.x, "{pair:?} at {width}: {:?} {:?}", at(&h, pair[0]), at(&h, pair[1]));
        }
        assert!(!has(&h, "composeLink") && !has(&h, "composeSignatures"), "the link and the signature are behind « … »");
    }
    let mut h = window(440.0, microphone);
    let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(440.0, 800.0));
    click(&mut h, "composeMore");
    let held = |word: &str| h.query_all_by_label_contains(word).count() > 0;
    assert!(held("Signature") && held("Link"), "{:?}", h.state().hit.rect("ribbonPopup", 0));
    click(&mut h, "composeMore");
    click(&mut h, "composeFormat");
    assert!(screen.contains_rect(at(&h, "composeFormatRow")));
}

#[test]
fn cc_and_bcc_come_when_they_are_asked_for_or_already_there() {
    let line = |h: &Window, key: &'static str| {
        let compose = h.state().session.compose_id().unwrap();
        h.ctx.read_response(super::super::header_id(compose, key)).is_some()
    };
    let mut h = window(1280.0, writing);
    assert!(line(&h, "to") && !line(&h, "cc") && !line(&h, "bcc"));
    click(&mut h, "composeBccLink");
    assert!(line(&h, "cc") && line(&h, "bcc") && !has(&h, "composeBccLink"));
    let copied = window(1280.0, |app| {
        app.run("mail.new", json!({"to": "maya@lumen.example", "cc": "priya@lumen.example", "subject": "Plan"})).map(|_: Value| ()).unwrap();
    });
    assert!(line(&copied, "cc") && !line(&copied, "bcc") && has(&copied, "composeBccLink"));
}

#[test]
fn the_texts_format_is_a_row_asked_for_and_acts_on_the_text() {
    let mut h = window(1280.0, writing);
    let bold = crate::ribbon::hit_id("format.bold");
    assert!(!has(&h, "composeFormatRow") && h.state().hit.rect("ribbon", bold).is_none());
    click(&mut h, "composeFormat");
    assert!(h.state().ui.compose_format);
    let row = at(&h, "composeFormatRow");
    let at_bold = h.state().hit.rect("ribbon", bold).expect("Bold in the row");
    assert!(row.contains_rect(at_bold) && row.max.y <= at(&h, "composeSend").min.y, "over the actions: {row:?}");
    h.state_mut().session.compose.as_mut().unwrap().body.select(0, 7).unwrap();
    h.run_steps(2);
    crate::people_view::testing::click(&mut h, at_bold.center(), egui::PointerButton::Primary, 1);
    h.run_steps(3);
    let look = crate::ribbon::look_now(h.state());
    assert!(look.bold, "the text is bold");
    // Asked for once, there for the next message too; and away again.
    click(&mut h, "composeFormat");
    assert!(!has(&h, "composeFormatRow"));
}

#[test]
fn the_rest_of_the_ribbon_is_behind_more_without_what_is_still_to_be_built() {
    let mut h = window(1280.0, writing);
    click(&mut h, "composeMore");
    for name in ["Insert", "Options", "Review", "Save Draft", "Search commands"] {
        assert!(h.query_all_by_label_contains(name).next().is_some(), "{name}");
    }
    let tabs = ["Insert", "Options", "Review"].map(|name| super::compose_row::groups(h.state(), name, |_| true));
    assert!(tabs.iter().all(|tab| tab.items().count() > 0 && tab.items().all(|item| !item.pending)));
    let runs = |command: &str| tabs.iter().any(|tab| tab.items().any(|i| i.command.as_ref().is_some_and(|(id, _)| *id == command)));
    assert!(runs("insert.symbol") && runs("ui.showCc") && runs("review.wordCount"));
    assert!(!runs("ui.attach") && !runs("ui.noraCorrect"), "once in the window");
}

#[test]
fn back_keeps_what_was_written_in_drafts_and_shows_the_list() {
    let mut h = window(1280.0, writing);
    let drafts = |h: &Window| {
        let s = &h.state().session;
        s.mailbox
            .messages
            .values()
            .filter(|m| m.subject.starts_with("Quarterly plan") && s.mailbox.folder(m.folder).is_some_and(|f| f.kind == FolderKind::Drafts))
            .count()
    };
    // Nothing changed in it: nothing to keep.
    click(&mut h, "composeBack");
    assert!(h.state().session.compose.is_none() && !has(&h, "composeFoot"));
    assert_eq!(drafts(&h), 0);
    // Changed: in Drafts, without a question. (And with Escape.)
    for kept in [1, 2] {
        writing(h.state_mut());
        changed(h.state_mut());
        h.run_steps(3);
        assert!(has(&h, "composeFoot"));
        if kept == 1 {
            click(&mut h, "composeBack");
        } else {
            h.state_mut().run("compose.close", json!({})).unwrap();
            h.run_steps(3);
        }
        assert!(h.state().session.compose.is_none() && h.state().dialog.is_none());
        assert_eq!(drafts(&h), kept);
    }
}

#[test]
fn it_goes_to_the_side_panel_and_back_to_the_lists_place() {
    let mut h = window(1280.0, writing);
    let page = at(&h, "readingPane");
    click(&mut h, "composePlace");
    let panel = at(&h, "readingPane");
    assert!(h.state().ui.reading_in_pane && panel.width() < page.width() - 100.0, "{page:?} {panel:?}");
    assert!(has(&h, "composeFoot") && !ribbon(&h) && panel.contains_rect(at(&h, "composeFoot")));
    // The list a folder chosen meanwhile leaves beside it: its button brings the page back all the same.
    h.state_mut().run("folder.select", json!({"kind": "drafts"})).unwrap();
    h.run_steps(3);
    click(&mut h, "composePlace");
    assert!(!h.state().ui.reading_in_pane && (at(&h, "readingPane").width() - page.width()).abs() < 1.0);
}

#[test]
fn the_program_that_keeps_its_mail_and_a_page_with_the_rows_have_the_ribbon() {
    let full = window(1280.0, |app| {
        app.ui.full_chrome = true;
        writing(app);
    });
    assert!(ribbon(&full) && !has(&full, "composeFoot") && !has(&full, "composeBack") && has(&full, "noraCorrect"));
    let own = window(1280.0, |app| {
        app.session.keeps_local = true;
        writing(app);
    });
    assert!(ribbon(&own) && !has(&own, "composeFoot") && has(&own, "composePopOut"));
}

#[test]
fn nora_offers_to_write_an_empty_message_and_to_reread_one_that_is_not() {
    let titles = |app: &MailApp| crate::nora::starters::of(app).into_iter().map(|s| s.title).collect::<Vec<_>>();
    let empty = window(1280.0, |app| app.run("mail.new", json!({})).map(|_: Value| ()).unwrap());
    assert_eq!(titles(empty.state())[0], "Write a message that proposes a meeting.");
    let written = window(1280.0, writing);
    assert_eq!(titles(written.state())[0], "Reread my message: what is missing or unclear?");
    let answer = window(1280.0, |app| {
        let id = app.session.rows()[0].id;
        app.run("mail.reply", json!({"id": id})).map(|_: Value| ()).unwrap();
    });
    assert_eq!(titles(answer.state())[1], "Answer that I agree.");
}
