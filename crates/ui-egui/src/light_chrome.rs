// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): Mail in a hosting page's tab without the rows over the list.

//! Spark's window is a title, three icons and the mail. In a hosting page's tab the window goes without the title row, the tabs, the
//! ribbon and the status bar (2026-12-27): the list's header has the search, which takes its place while it is used, and « … »,
//! which has what those rows held and brings them back (`ui.fullChrome`, remembered); the calendar and the contacts have a head of
//! their own (light_heads.rs). What a message being written needs of the ribbon is there while it is written, and the status bar
//! while it has something the person must see. The program that keeps its mail has upstream's window.

use egui::{Context, Ui};
use mailcraft_engine::Module;
use serde_json::json;

use crate::MailApp;
use crate::theme::Tokens;

/// How long a word of the window stays, as in the status bar.
const SAID_MS: f64 = 6000.0;

/// Whether the window goes without those rows now.
pub(crate) fn on(app: &MailApp) -> bool {
    !app.session.keeps_local && !app.ui.full_chrome && !crate::host_modules::shown(app)
}

fn writing(app: &MailApp) -> bool {
    crate::windows::compose_window::pane_compose(app).is_some()
}

/// The ribbon is there all the same: a message is being written, or a file of one is looked at.
pub(crate) fn ribbon_wanted(app: &MailApp) -> bool {
    app.session.view.module == Module::Mail && (writing(app) || crate::attachment_preview::pane_target(app).is_some())
}

/// Of the ribbon's tabs, those of the message.
pub(crate) fn keep_tabs(app: &MailApp, tabs: &mut Vec<&'static str>) {
    if on(app) {
        let writing = writing(app);
        tabs.retain(|tab| !matches!(*tab, "File" | "Send / Receive" | "Folder" | "View" | "Help") && !(writing && *tab == "Home"));
    }
}

/// The status bar has something the person must see or answer: a problem, a sign-in, mail that waits, automatic replies.
pub(crate) fn status_wanted(app: &MailApp, ctx: &Context) -> bool {
    app.has_sync_problems()
        || app.offline()
        || app.signing_in()
        || app.approving()
        || app.ews_to_sign_in().is_some()
        || crate::opening::ahead_label(app).is_some()
        || crate::send_later::status_text(app, ctx).is_some()
        || !app.auto_replies_on().is_empty()
}

/// Whether the list's header is the search box: asked for, being typed in, or a search on.
pub(crate) fn searching(app: &mut MailApp, ctx: &Context) -> bool {
    // (Advanced Search opens under the box, which is drawn as it opens.)
    app.search_box_shown = true;
    // (A folder chosen left the page: the keyboard leaves the box with it.)
    if std::mem::take(&mut app.search_left) {
        app.search_focus = false;
        ctx.memory_mut(|m| m.surrender_focus(crate::chrome::search_box_id()));
    }
    let typed_in = app.search_focus || ctx.memory(|m| m.has_focus(crate::chrome::search_box_id()));
    // (In Mail it is a page, which stays until it is left: mail_view/search_page.rs.)
    if typed_in && app.session.view.module == Module::Mail {
        crate::mail_view::search_page::open(app);
    }
    typed_in
        || (app.search_page && app.session.view.module == Module::Mail)
        || app.advanced_search.is_some()
        || !app.session.view.search.is_empty()
        || !app.search_text.is_empty()
}

/// What the window says of a command, over the window's foot for a few seconds, where there is no status bar to say it.
pub(crate) fn said(app: &mut MailApp, ctx: &Context) {
    let Some((words, at)) = &app.status_msg else { return };
    if crate::now_ms() - at >= SAID_MS || words.is_empty() {
        return;
    }
    let words = crate::i18n::run_words::line_shown(words, &app.session.mailbox).to_string();
    let t = Tokens::get(ctx);
    let shown = egui::Area::new(egui::Id::unique("light_said"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -72.0))
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(t.surface)
                .stroke(egui::Stroke::new(1.0, t.border))
                .corner_radius(egui::CornerRadius::same(14))
                .inner_margin(egui::Margin::symmetric(14, 8))
                .show(ui, |ui| {
                    ui.set_max_width((ctx.content_rect().width() * 0.6).max(200.0));
                    ui.label(egui::RichText::new(words).font(crate::theme::regular(13.0)).color(t.text));
                });
        });
    app.hit.add("statusMessage", 0, shown.response.rect);
    ctx.request_repaint_after(std::time::Duration::from_millis(500));
}

/// « … » in the list's header: where a message opens, Nora's filing, and what the rows over the list held.
pub(crate) fn menu(ui: &mut Ui, app: &mut MailApp) {
    use crate::widgets::{mi, mi_check};
    ui.set_min_width(240.0);
    let mail = app.session.view.module == Module::Mail;
    if mail && app.session.view.reading_pane == mailcraft_engine::Pane::Over {
        let in_pane = app.ui.reading_in_pane;
        mi_check(ui, app, "Open Messages in the Side Panel", in_pane, "ui.readingInPane", json!({"value": !in_pane}));
        ui.separator();
    }
    if let Some((account, said)) = crate::nora::sorting_view::status_said(app).filter(|_| mail) {
        let entry = ui.button(said);
        app.hit.add("noraStatus", 0, entry.rect);
        if entry.clicked() {
            crate::nora::sorting::act(app, crate::nora::sorting::Intent::Open { account, journal: true });
            ui.close();
        }
        ui.separator();
    }
    if mail && app.services.nora.is_some() {
        ui.menu_button(tl!("Nora"), |ui| crate::nora::ribbon::menu(ui, app, crate::ribbon::Menu::Nora));
        ui.separator();
    }
    // (The one menu at the left has both.)
    let side = crate::nav::side_menu::on(app);
    if !side {
        mi(ui, app, "Send/Receive All Folders", "ui.sync", json!({}));
    }
    mi(ui, app, "Undo", "edit.undo", json!({}));
    mi(ui, app, "Redo", "edit.redo", json!({}));
    ui.separator();
    mi(ui, app, "Search commands", "ui.dialog", json!({"name": "commands"}));
    if !side {
        mi(ui, app, "Options", "ui.backstage", json!({"value": true, "page": "options"}));
    }
    let full = app.ui.full_chrome;
    mi_check(ui, app, "Show the Tabs and the Ribbon", full, "ui.fullChrome", json!({"value": !full}));
}
