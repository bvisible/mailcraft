// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the tests of File › Signatures in a tab of a hosting page.

#![allow(clippy::unwrap_used)]

use egui_kittest::kittest::Queryable as _;
use mailcraft_engine::Session;
use serde_json::json;

use super::Standing;
use crate::{MailApp, Services};

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;
const HOME: &str = "https://erp.example.org/app/webmail?signatures=1";
const LINK: &str = "Change them on the site";
const HOSTED: &str = "lost when this tab closes";
const KEPT: &str = "Signatures are kept on this computer";

/// File › Signatures of a window whose session keeps its mailbox or not, given where the page's site writes them.
fn page(keeps_local: bool, home: Option<&str>) -> egui_kittest::Harness<'static, MailApp> {
    let mut session = Session::at(mailcraft_engine::sample::mailbox(NOW, 0), NOW, 0);
    session.keeps_local = keeps_local;
    let services = Services { signatures_home: home.map(str::to_string), ..Services::default() };
    let mut app = MailApp::new(session, services);
    app.autosave = false;
    let mut harness =
        egui_kittest::Harness::builder().with_accessibility_check(false).allow_missing_glyphs().with_size(egui::vec2(1280.0, 800.0)).build_ui_state(
            |ui, app: &mut MailApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
    harness.state_mut().execute("ui.dismissReminder", json!({"all": true})).unwrap();
    harness.state_mut().execute("ui.backstage", json!({"value": true, "page": "signatures"})).unwrap();
    harness.run_steps(3);
    harness
}

#[test]
fn a_hosting_pages_tab_says_its_signatures_are_its_sites_and_opens_them_there_in_a_new_tab() {
    let mut harness = page(false, Some(HOME));
    assert!(harness.query_by_label_contains(HOSTED).is_some());
    assert!(harness.query_by_label_contains(KEPT).is_none(), "nothing is kept on this computer");
    harness.get_by_label(LINK).click();
    let mut asked = Vec::new();
    for _ in 0..3 {
        harness.step();
        // (egui 0.37 also says when a selection of the label's text settles: not an address to open.)
        asked.extend(harness.output().platform_output.commands.iter().filter(|c| matches!(c, egui::OutputCommand::OpenUrl(_))).cloned());
    }
    assert!(matches!(asked.as_slice(), [egui::OutputCommand::OpenUrl(open)] if open.url == HOME && open.new_tab), "{asked:?}");
}

#[test]
fn a_page_with_its_own_builder_opens_it_in_place_and_no_new_tab() {
    let opened = std::rc::Rc::new(std::cell::Cell::new(0));
    let mut harness = page(false, Some(HOME));
    let counted = opened.clone();
    harness.state_mut().services.signatures_open = Some(Box::new(move || counted.set(counted.get() + 1)));
    harness.run_steps(2);
    harness.get_by_label(LINK).click();
    let mut asked = Vec::new();
    for _ in 0..3 {
        harness.step();
        asked.extend(harness.output().platform_output.commands.iter().filter(|c| matches!(c, egui::OutputCommand::OpenUrl(_))).cloned());
    }
    assert_eq!(opened.get(), 1, "the page's builder, once");
    assert!(asked.is_empty(), "no address opened: {asked:?}");
}

#[test]
fn without_an_address_the_tab_still_says_so_and_offers_no_link() {
    let harness = page(false, None);
    assert!(harness.query_by_label_contains(HOSTED).is_some());
    assert!(harness.query_by_label(LINK).is_none());
}

#[test]
fn a_window_that_keeps_its_mailbox_keeps_its_own_words_and_no_link() {
    let harness = page(true, Some(HOME));
    assert!(harness.query_by_label_contains(KEPT).is_some());
    assert!(harness.query_by_label_contains(HOSTED).is_none());
    assert!(harness.query_by_label(LINK).is_none());
}

/// Red on 26.12.2026: the page's server keeps what is made here, and the page said it was lost.
#[test]
fn a_tab_whose_server_keeps_the_signatures_says_so_and_no_longer_that_they_are_lost() {
    let mut harness = page(false, Some(HOME));
    harness.state_mut().hosted_signatures = Standing::Kept;
    harness.run_steps(2);
    assert!(harness.query_by_label_contains("kept on the server").is_some());
    assert!(harness.query_by_label_contains(HOSTED).is_none() && harness.query_by_label_contains(KEPT).is_none());
    assert!(harness.query_by_label(LINK).is_some(), "the site's own are still the site's");
    // Too large for it: said, for the person to make them smaller before they close.
    harness.state_mut().hosted_signatures = Standing::Refused;
    harness.run_steps(2);
    assert!(harness.query_by_label_contains("could not keep your signatures").is_some() && harness.query_by_label_contains(HOSTED).is_some());
    // A window that keeps its mailbox has its own words, whatever this says.
    let mut own = page(true, None);
    own.state_mut().hosted_signatures = Standing::Kept;
    own.run_steps(2);
    assert!(own.query_by_label_contains(KEPT).is_some() && own.query_by_label_contains("kept on the server").is_none());
}

/// A signature being typed is saved once the keys stop, and now and then while they go on.
#[test]
fn a_change_waits_for_the_last_key_and_no_longer_than_a_few_seconds() {
    use super::{MOST_MS, QUIET_MS, due};
    assert_eq!(due(1_000.0, 1_000.0), 1_000.0 + QUIET_MS);
    assert_eq!(due(1_000.0, 4_000.0), 4_000.0 + QUIET_MS);
    assert_eq!(due(1_000.0, 1_000.0 + MOST_MS), 1_000.0 + MOST_MS);
}
