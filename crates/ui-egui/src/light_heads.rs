// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the calendar's and the contacts' heads in a window without the rows over them.

//! The heads of the calendar and of the contacts where the window goes without the title row, the tabs and the ribbon
//! (`light_chrome::on`), as Spark has them: the calendar's days, « ‹ Today › » and how many are shown, a new appointment and « … » at
//! the right; the contacts' name and number, the search, a new contact and « … ».

use egui::{Align2, CornerRadius, CursorIcon, Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};
use mailcraft_engine::CalView;
use serde_json::json;

use crate::MailApp;
use crate::theme::{Tokens, medium, paint_clipped, regular, semibold};
use crate::widgets::{mi, mi_check};

/// The height of a head: the list's (`mail_view::header`).
pub(crate) const HEIGHT: f32 = 64.0;
pub(crate) const TITLE: f32 = 18.0;
pub(crate) const BUTTON: f32 = 34.0;
const GAP: f32 = 6.0;
/// Below this width the calendar's head keeps its days and its buttons: how many days are shown is in « … ».
const ROOMY: f32 = 560.0;

/// An icon on the right of a head, a fill under the pointer.
pub(crate) fn button(app: &mut MailApp, ui: &Ui, t: &Tokens, at: Rect, hit: &'static str, words: &str, icon: &str) -> Response {
    let resp = ui.interact(at, ui.scope_id().with(hit), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).on_hover_text(words);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, words));
    app.hit.add(hit, 0, at);
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(at, 9.0, t.hover);
    }
    let ink = if resp.hovered() { t.text } else { t.text_dim };
    crate::icons::paint(p, Rect::from_center_size(at.center(), vec2(18.0, 18.0)), icon, ink, t.accent);
    if resp.has_focus() {
        p.rect_stroke(at.expand(1.0), 9.0, Stroke::new(1.5, t.focus_ring), egui::StrokeKind::Outside);
    }
    resp
}

/// The four views of the calendar, by their commands.
const VIEWS: [(CalView, &str, &str); 4] = [
    (CalView::Day, tl_later!("Day"), "view.day"),
    (CalView::WorkWeek, tl_later!("Work Week"), "view.workWeek"),
    (CalView::Week, tl_later!("Week"), "view.week"),
    (CalView::Month, tl_later!("Month"), "view.month"),
];

fn views_menu(ui: &mut Ui, app: &mut MailApp) {
    ui.set_min_width(180.0);
    let now = app.session.view.calendar;
    for (view, name, command) in VIEWS {
        mi_check(ui, app, name, view == now, command, json!({}));
    }
    ui.separator();
    mi(ui, app, "Next 7 Days", "view.next7Days", json!({}));
    mi(ui, app, "Go to Date", "view.goToDate", json!({}));
}

/// The calendar's head, `title` the days it shows once the buttons have done their work.
pub(crate) fn calendar(app: &mut MailApp, ui: &mut Ui, title: impl Fn(&MailApp) -> String) {
    let t = Tokens::get(ui.ctx());
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    let p = ui.painter().clone();
    let y = r.center().y;
    let roomy = r.width() >= ROOMY;
    // On the right, right to left: « … », a new appointment.
    let more = Rect::from_center_size(pos2(r.max.x - 14.0 - BUTTON / 2.0, y), vec2(BUTTON, BUTTON));
    let resp = button(app, ui, &t, more, "calendarMore", tl!("More"), "more");
    egui::Popup::menu(&resp).show(|ui| {
        if !roomy {
            views_menu(ui, app);
            ui.separator();
        }
        mi(ui, app, "New Meeting", "calendar.newMeeting", json!({}));
        let command = if crate::nav::side_menu::on(app) { "ui.calendarMonths" } else { "view.folderPane" };
        let pane = crate::calendar_view::months_shown(app);
        mi_check(ui, app, "Show the Months and the Calendars", pane, command, json!({}));
        ui.separator();
        crate::light_chrome::menu(ui, app);
    });
    let new = more.translate(vec2(-(BUTTON + GAP), 0.0));
    if button(app, ui, &t, new, "calendarNew", tl!("New Appointment"), "plus").clicked() {
        let _ = app.run("calendar.new", json!({}));
    }
    let mut end = new.min.x - GAP;
    // « Week ⌄ ».
    if roomy {
        let name = VIEWS.iter().find(|(view, _, _)| *view == app.session.view.calendar).map_or("Week", |(_, name, _)| *name);
        let name = tl!(name);
        let words = p.layout_no_wrap(name.to_string(), medium(13.0), t.text);
        let at = Rect::from_min_max(pos2(end - words.size().x - 38.0, y - 16.0), pos2(end, y + 16.0));
        let resp = ui
            .interact(at, ui.scope_id().with("calendar_views"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(tl!("Choose the days shown"));
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
        app.hit.add("calendarViews", 0, at);
        if resp.hovered() {
            p.rect_filled(at, 9.0, t.hover);
        }
        p.galley(pos2(at.min.x + 10.0, y - words.size().y / 2.0), words, t.text);
        chevron(&p, pos2(at.max.x - 15.0, y + 1.0), &t);
        egui::Popup::menu(&resp).show(|ui| views_menu(ui, app));
        end = at.min.x - GAP;
    }
    // « ‹ Today › », one pill.
    let today = tl!("Today");
    let words = p.layout_no_wrap(today.to_string(), medium(13.0), t.text);
    let side = 30.0;
    let pill = Rect::from_min_max(pos2(end - words.size().x - 20.0 - 2.0 * side, y - 16.0), pos2(end, y + 16.0));
    p.rect(pill, CornerRadius::same(16), if t.dark { t.menu } else { t.surface }, Stroke::new(1.0, t.border), egui::StrokeKind::Inside);
    let back = Rect::from_min_size(pill.min, vec2(side, pill.height()));
    let on = Rect::from_min_size(pos2(pill.max.x - side, pill.min.y), vec2(side, pill.height()));
    let middle = Rect::from_min_max(pos2(back.max.x, pill.min.y), pos2(on.min.x, pill.max.y));
    let date = crate::dates::long(app.session.today());
    for (at, tip, command) in [(back, tl!("Back"), "view.previous"), (on, tl!("Forward"), "view.next"), (middle, date.as_str(), "view.today")] {
        let resp = ui.interact(at, ui.scope_id().with(command), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tip);
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, if command == "view.today" { today } else { tip }));
        app.hit.add("calendarGo", crate::ribbon::hit_id(command), at);
        if resp.hovered() {
            p.rect_filled(at.shrink2(vec2(2.0, 3.0)), 13.0, t.hover);
        }
        match command {
            "view.previous" => crate::icons::paint(&p, Rect::from_center_size(at.center(), vec2(15.0, 15.0)), "previous", t.icon, t.accent),
            "view.next" => crate::icons::paint(&p, Rect::from_center_size(at.center(), vec2(15.0, 15.0)), "next", t.icon, t.accent),
            _ => {
                p.text(at.center(), Align2::CENTER_CENTER, today, medium(13.0), t.text);
            }
        }
        if resp.clicked() {
            let _ = app.run(command, json!({}));
        }
    }
    let x = r.min.x + 20.0;
    let w = paint_clipped(&p, pos2(x, y), (pill.min.x - 12.0 - x).max(0.0), &title(app), semibold(TITLE), t.text);
    crate::host_window::head(app, ui.ctx(), r, x + w, pill.min.x);
}

fn chevron(p: &egui::Painter, c: egui::Pos2, t: &Tokens) {
    p.line(vec![c + vec2(-4.0, -2.0), c + vec2(0.0, 2.0), c + vec2(4.0, -2.0)], Stroke::new(1.6, t.text));
}

/// The contacts' head: their name and `count`, or the search in its place while it is used.
pub(crate) fn people(app: &mut MailApp, ui: &mut Ui, count: &str) {
    let t = Tokens::get(ui.ctx());
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    let y = r.center().y;
    if crate::light_chrome::searching(app, ui.ctx()) {
        // (A child of its own: the box puts its widgets where they go, which would bring the next line up.)
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(r));
        crate::chrome::search_box(app, ui, Rect::from_min_max(pos2(r.min.x + 12.0, y - 17.0), pos2(r.max.x - 12.0, y + 17.0)));
        return;
    }
    let more = Rect::from_center_size(pos2(r.max.x - 8.0 - BUTTON / 2.0, y), vec2(BUTTON, BUTTON));
    let resp = button(app, ui, &t, more, "peopleMore", tl!("More"), "more");
    egui::Popup::menu(&resp).show(|ui| {
        mi(ui, app, "Import", "ui.import", json!({}));
        mi(ui, app, "Export Contacts", "file.exportContacts", json!({}));
        ui.separator();
        crate::light_chrome::menu(ui, app);
    });
    let new = more.translate(vec2(-BUTTON, 0.0));
    if button(app, ui, &t, new, "peopleNew", tl!("New Contact"), "newContact").clicked() {
        let _ = app.run("people.new", json!({}));
    }
    let search = new.translate(vec2(-BUTTON, 0.0));
    if button(app, ui, &t, search, "peopleSearch", tl!("Search"), "search").clicked() {
        let _ = app.run("ui.focusSearch", json!({}));
    }
    let x = r.min.x + 16.0;
    let room = (search.min.x - 8.0 - x).max(0.0);
    let w = paint_clipped(ui.painter(), pos2(x, y), room, tl!("People"), semibold(TITLE), t.text);
    let n = paint_clipped(ui.painter(), pos2(x + w + 8.0, y + 1.0), (room - w - 8.0).max(0.0), count, regular(12.5), t.text_dim);
    crate::host_window::head(app, ui.ctx(), r, x + w + 8.0 + n, search.min.x);
}

#[cfg(test)]
#[path = "light_heads_tests.rs"]
mod tests;
