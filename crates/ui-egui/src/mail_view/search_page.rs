// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the page of a search, in the list's place, before anything is looked for.

//! Spark's search is a page: the way back and a wide field at its head, then, while nothing is typed, the last searches and what can
//! be typed. The search of a window without the rows over its list ([`crate::light_chrome`]) is that page: `ui.focusSearch` opens it,
//! every mailbox is looked in unless another place is chosen in the field, and a folder chosen, « ← » or Escape leaves it. A last
//! search is a click; a tip writes its keyword in the field, to go on from. Where Nora can be asked, she is offered first, for what
//! no keyword says.

use egui::{Align2, CornerRadius, CursorIcon, Rect, Role, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};
use mailcraft_engine::Module;
use serde_json::json;

use crate::MailApp;
use crate::nora::sorting_view::Ds;
use crate::theme::{Tokens, paint_clipped, regular};

/// What can be typed: the keyword a click writes, and what it finds.
const TIPS: [(&str, &str); 8] = [
    ("from:", tl_later!("Mail from someone")),
    ("to:", tl_later!("Mail sent to someone")),
    ("subject:", tl_later!("A word of the subject")),
    ("has:attachment", tl_later!("Mail with an attachment")),
    ("is:unread", tl_later!("Unread mail")),
    ("is:flagged", tl_later!("Flagged mail")),
    ("after:", tl_later!("Since a day (2026-01-31)")),
    ("before:", tl_later!("Before a day (2026-01-31)")),
];

/// The last searches shown.
const RECENT: usize = 8;
const CHIP_H: f32 = 30.0;
const TIP_H: f32 = 34.0;
/// Two tips side by side from this width.
const TWO: f32 = 560.0;

/// The page opens: every mailbox is looked in, or the mailbox where there is one.
pub(crate) fn open(app: &mut MailApp) {
    if app.search_page {
        return;
    }
    app.search_page = true;
    if app.session.view.search.trim().is_empty() {
        use mailcraft_engine::Scope;
        app.session.view.scope = if app.session.mailbox.accounts.len() > 1 { Scope::Everywhere } else { Scope::Mailbox };
    }
}

/// Before a command: a folder or a list chosen, or the search cleared, leaves the page.
pub(crate) fn before(app: &mut MailApp, id: &str) {
    if app.search_page && matches!(id, "folder.select" | "view.allInboxes" | "view.allAccounts" | "view.gathered" | "view.clearSearch") {
        app.search_page = false;
        app.search_left = true;
        app.search_text.clear();
    }
}

/// « ← »: the list as it was.
pub(super) fn leave(app: &mut MailApp, ctx: &egui::Context) {
    app.search_text.clear();
    app.search_focus = false;
    ctx.memory_mut(|m| m.surrender_focus(crate::chrome::search_box_id()));
    let _ = app.run("view.clearSearch", json!({}));
}

/// Whether the page is in the list's place now: open, and nothing typed that finds anything (a keyword alone finds nothing yet).
pub(super) fn shown(app: &MailApp) -> bool {
    app.search_page
        && crate::light_chrome::on(app)
        && app.session.view.module == Module::Mail
        && mailcraft_model::search::Query::parse(&app.session.view.search).is_empty()
}

/// Search `query`, or write it to be gone on from, the keyboard in the field after it.
fn take(app: &mut MailApp, ctx: &egui::Context, query: &str) {
    app.search_text = query.to_string();
    crate::chrome::caret_at_end(ctx, query);
    app.search_focus = true;
    let _ = app.run("view.search", json!({"query": query}));
}

fn heading(ui: &mut Ui, ds: &Ds, words: &str) -> Rect {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Heading, true, words));
    ui.painter().text(pos2(r.min.x, r.center().y), Align2::LEFT_CENTER, words, regular(super::D_GROUP_TEXT), ds.text_2);
    r
}

/// The page, in what is left of the list under its head.
pub(super) fn show(app: &mut MailApp, ui: &mut Ui) {
    let ds = Ds::of(Tokens::get(ui.ctx()).dark);
    let whole = ui.available_rect_before_wrap();
    let side = super::side_room(whole.width()) + if whole.width() >= 480.0 { super::done::D_LEAD } else { 16.0 };
    let room = Rect::from_min_max(pos2(whole.min.x + side, whole.min.y + 6.0), pos2((whole.max.x - side).max(whole.min.x + side), whole.max.y));
    ui.expand_to_include_rect(whole);
    let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(room));
    egui::ScrollArea::vertical().id_salt("search_page").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        nora(app, ui, &ds);
        recent(app, ui, &ds);
        tips(app, ui, &ds);
    });
}

/// Nora, for what no keyword says: her pane opens, ready to be written in.
fn nora(app: &mut MailApp, ui: &mut Ui, ds: &Ds) {
    if !crate::nora::assist::available(app) {
        return;
    }
    let words = tl!("Describe the message to Nora: she looks for it");
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, words));
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    app.hit.add("searchNora", 0, r);
    let edge = if resp.has_focus() { Stroke::new(1.5, ds.text) } else { Stroke::new(1.0, ds.border) };
    ui.painter().rect(r, CornerRadius::same(14), if resp.hovered() { ds.signal_soft } else { ds.card }, edge, egui::StrokeKind::Inside);
    crate::nora::ask_bar::orb(ui, Rect::from_center_size(pos2(r.min.x + 24.0, r.center().y), vec2(20.0, 20.0)));
    paint_clipped(ui.painter(), pos2(r.min.x + 44.0, r.center().y), r.width() - 60.0, words, regular(14.0), ds.text);
    if resp.clicked() {
        let _ = app.run("ui.noraAssistant", json!({"open": true}));
    }
    ui.add_space(6.0);
}

fn recent(app: &mut MailApp, ui: &mut Ui, ds: &Ds) {
    let last: Vec<String> = app.session.prefs.recent_searches().take(RECENT).map(str::to_string).collect();
    if last.is_empty() {
        return;
    }
    let head = heading(ui, ds, tl!("Recent Searches"));
    let clear = tl!("Clear");
    let w = ui.painter().layout_no_wrap(clear.to_owned(), regular(12.5), ds.text_2).size().x;
    let at = Rect::from_min_max(pos2(head.max.x - w - 12.0, head.min.y + 2.0), pos2(head.max.x, head.max.y - 2.0));
    let resp = ui.interact(at, ui.scope_id().with("recent_clear"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, clear));
    app.hit.add("searchRecentClear", 0, at);
    let ink = if resp.hovered() || resp.has_focus() { ds.text } else { ds.text_2 };
    ui.painter().text(at.center(), Align2::CENTER_CENTER, clear, regular(12.5), ink);
    if resp.clicked() {
        let _ = app.run("view.recentSearches", json!({"clear": true}));
    }
    let mut taken = None;
    ui.horizontal_wrapped(|ui| {
        for (n, query) in last.iter().enumerate() {
            let most = (ui.max_rect().width() - 28.0).clamp(40.0, 260.0);
            let mut job = egui::text::LayoutJob::simple_singleline(query.clone(), regular(13.0), ds.text);
            job.wrap = egui::text::TextWrapping::truncate_at_width(most);
            let galley = ui.painter().layout_job(job);
            let (r, resp) = ui.allocate_exact_size(vec2(galley.size().x + 28.0, CHIP_H), Sense::click());
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, query));
            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
            app.hit.add("searchRecent", n as u64, r);
            let fill = if resp.hovered() || resp.has_focus() { ds.signal_soft } else { ds.card };
            ui.painter().rect(r, CornerRadius::same(15), fill, Stroke::new(1.0, ds.border), egui::StrokeKind::Inside);
            ui.painter().galley(pos2(r.min.x + 14.0, r.center().y - galley.size().y / 2.0), galley, ds.text);
            if resp.clicked() {
                taken = Some(query.clone());
            }
        }
    });
    if let Some(query) = taken {
        take(app, ui.ctx(), &query);
    }
    ui.add_space(6.0);
}

fn tips(app: &mut MailApp, ui: &mut Ui, ds: &Ds) {
    heading(ui, ds, tl!("What you can type"));
    let columns = if ui.available_width() >= TWO { 2 } else { 1 };
    let mut taken = None;
    let rows = TIPS.len().div_ceil(columns);
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), rows as f32 * TIP_H), Sense::hover());
    let w = area.width() / columns as f32;
    for (n, (keyword, says)) in TIPS.iter().enumerate() {
        let (column, row) = (n / rows, n % rows);
        let at = Rect::from_min_size(area.min + vec2(column as f32 * w, row as f32 * TIP_H), vec2(w - if columns > 1 { 12.0 } else { 0.0 }, TIP_H));
        let says = tl!(says);
        let resp = ui.interact(at, ui.scope_id().with(("search_tip", n)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{keyword} {says}")));
        app.hit.add("searchTip", n as u64, at);
        let lit = resp.hovered() || resp.has_focus();
        let galley = ui.painter().layout_no_wrap((*keyword).to_owned(), regular(13.0), ds.text);
        let pill = Rect::from_min_size(pos2(at.min.x, at.center().y - 12.0), vec2(galley.size().x + 16.0, 24.0));
        ui.painter().rect(
            pill,
            CornerRadius::same(8),
            if lit { ds.signal_soft } else { ds.card },
            Stroke::new(1.0, ds.border),
            egui::StrokeKind::Inside,
        );
        ui.painter().galley(pos2(pill.min.x + 8.0, pill.center().y - galley.size().y / 2.0), galley, ds.text);
        // The words in a column of their own, after the widest keyword.
        let x = at.min.x + 128.0;
        paint_clipped(ui.painter(), pos2(x, at.center().y), at.max.x - x, says, regular(13.0), if lit { ds.text } else { ds.text_2 });
        if resp.clicked() {
            taken = Some(*keyword);
        }
    }
    if let Some(keyword) = taken {
        take(app, ui.ctx(), keyword);
    }
}
