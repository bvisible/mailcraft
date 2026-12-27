// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the reading pane as a panel that comes over the list (`Pane::Over`).

//! The reading pane as Spark has it: not open by default, so that no empty pane eats the list's room, and a panel that comes over the
//! rows when a message is selected and that can be closed. With `Pane::Over` the list has the whole width of the mail module, and
//! the message selected alone opens in a panel at its right, over the rows, with its own bar and a way to close it, and with all that
//! it has beside the list: its actions, and the history (the Échanges pane) at its right. No pane stands empty
//! beside the list (`Pane::Right`), and no window of its own opens (`Pane::Off`: a double click).
//!
//! The panel is shut by its cross, by Escape (nothing being typed), or by selecting nothing or several messages. A message shut
//! stays selected, and shows again when its row is clicked, or by Enter. The arrows then move in the list and open nothing, nor
//! mark anything read (`Session::pane_shut`).
//!
//! In a hosting page's tab the message opens in the list's place instead (`page`, 2026-12-27: « comme Spark »), with the same bar;
//! its last button puts it in the panel, which is remembered, and the space bar opens it there once. A message being written stands
//! where one read would.

use egui::{Color32, Frame, Rect, Sense, Stroke, Ui, pos2, vec2};
use mailcraft_engine::{Module, Pane};
use mailcraft_model::{Id, Message};
use serde_json::{Value, json};

use crate::MailApp;
use crate::theme::Tokens;

/// The corners of the panel's left side (the panel comes from the right and is flush with it, so its right corners stay square):
/// the other panes of the window round theirs by about this much.
const RADIUS: u8 = 10;
/// The shadow the panel throws on the list, at its left edge alone (it is docked at the right, it does not float): how far it reaches,
/// the share of the theme's window shadow it starts with, and the steps its fall is cut in.
const SHADOW_W: f32 = 22.0;
const SHADOW_SHARE: f32 = 0.55;
const SHADOW_STEPS: usize = 6;
/// The bar over the message: its height, and how wide it is at least to have the arrows to the messages before and after.
const BAR_H: f32 = 48.0;
const ROOMY: f32 = 520.0;
const SPACIOUS: f32 = 760.0;
/// The panel's width: this share of the room the list has, at least `MIN_W` and at most `MAX_W`; where that would leave the list
/// less than `LIST_LEFT_MIN` to be seen and clicked in, it covers the whole room.
const SHARE: f32 = 0.62;
const MIN_W: f32 = 420.0;
const MAX_W: f32 = 900.0;
const LIST_LEFT_MIN: f32 = 140.0;
/// The room the message keeps beside the history (the Échanges pane) inside the panel, and the room a window must have for the history
/// to open by itself beside it (`exchanges::follow`): the message, and the history at its own width, over the list.
pub(crate) const WITH_HISTORY_MIN: f32 = 520.0;
/// How long the panel takes to come, and how far from its place it starts (of its width).
const SLIDE_SECONDS: f32 = 0.14;
const SLIDE_FROM: f32 = 0.3;

/// The room a message in the list's place takes at most, its history apart: a line of text stays readable in a wide window.
const PAGE_MAX: f32 = 900.0;
/// And at least this much on each side of it.
const PAGE_SIDE: f32 = 16.0;

/// Whether the message is open over the list, and how.
#[derive(Default)]
pub(crate) struct Over {
    /// The person opened a message, and has not shut it. What is selected without being opened (the arrows, what a removal goes
    /// to, a right click) stays a row of the list.
    pub(crate) open: bool,
    /// This one time in the panel (the space bar), whatever `UiState::reading_in_pane` says.
    pub(crate) once: bool,
    /// The selection being made opens nothing (a right click's).
    pub(crate) peek: bool,
    /// The message being written that stands at the right of the list, a folder having been asked for meanwhile
    /// (`Session::compose_id`).
    aside: Option<u64>,
}

fn slide_id() -> egui::Id {
    egui::Id::unique("reading_over_slide")
}

/// The panel's width in a room `room` wide, and what of it is the message's, when the history (the Échanges pane, `history` wide at
/// the panel's right, none when it is shut) stands in it: the message keeps its share, and the history comes in addition.
pub(crate) fn widths(room: f32, history: f32) -> (f32, f32) {
    let message = (room * SHARE).clamp(MIN_W, MAX_W);
    let mut total = message + history;
    // A strip of the list stays to be seen and clicked in; where the message would then have less than it needs, the panel covers all.
    if room - total < LIST_LEFT_MIN {
        total = room - LIST_LEFT_MIN;
    }
    if total - history < MIN_W {
        total = room;
    }
    (total, (total - history).max(0.0))
}

/// Whether the history (the Échanges pane) stands inside the panel: the reading pane is over the list, and no message is being written.
/// With it, the pane is not drawn at the window's right (`exchanges_pane::side`).
pub(crate) fn holds_history(app: &MailApp) -> bool {
    app.session.view.module == mailcraft_engine::Module::Mail
        && app.session.view.reading_pane == mailcraft_engine::Pane::Over
        && !super::composing_in_pane(app)
}

/// How wide the history stands in the panel over a room `room` wide: at its own width, where the message keeps the room it needs
/// beside it; none (not drawn) where it doesn't, or where it is shut.
fn history_width(app: &MailApp, room: f32) -> Option<f32> {
    if !crate::exchanges::shown(app) {
        return None;
    }
    let width = if app.exchanges.width >= 240.0 { app.exchanges.width } else { crate::exchanges::WIDTH };
    (room - width >= super::READING_MIN).then_some(width)
}

/// The shadow at the panel's left edge: darkest against it, gone `SHADOW_W` away, falling off softly, and fading out towards the
/// panel's top and bottom so that it does not begin with a hard line.
fn edge_shadow(p: &egui::Painter, panel: Rect, t: &Tokens) {
    let inset = f32::from(RADIUS) * 0.6;
    let fade = (f32::from(RADIUS) * 1.6).min(panel.height() * 0.25);
    let rows = [(panel.min.y + inset, 0.0), (panel.min.y + inset + fade, 1.0), (panel.max.y - inset - fade, 1.0), (panel.max.y - inset, 0.0)];
    let start = f32::from(t.shadow_window.a()) * SHADOW_SHARE;
    let mut mesh = egui::Mesh::default();
    for k in 0..=SHADOW_STEPS {
        let along = k as f32 / SHADOW_STEPS as f32;
        let x = panel.min.x - SHADOW_W * along;
        let alpha = start * (1.0 - along) * (1.0 - along);
        for (y, share) in rows {
            mesh.colored_vertex(pos2(x, y), Color32::from_black_alpha((alpha * share).round() as u8));
        }
    }
    let width = rows.len() as u32;
    for k in 0..SHADOW_STEPS as u32 {
        for r in 0..width - 1 {
            let (a, b) = (k * width + r, k * width + r + 1);
            let (c, d) = (a + width, b + width);
            mesh.add_triangle(a, b, c);
            mesh.add_triangle(b, d, c);
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

/// Whether a message opens in the list's place, as Spark's does, and not in the panel: in a hosting page's tab, unless the person
/// chose the panel (`ui.readingInPane`) or asked for it this once.
pub(crate) fn page(app: &MailApp) -> bool {
    !app.session.keeps_local && !app.ui.reading_in_pane && !app.over.once
}

/// The message being written goes to the list's place (`page`) or to the panel, as the ones read do from now on.
pub(crate) fn write_in(app: &mut MailApp, page: bool) {
    app.over.aside = None;
    let _ = app.run("ui.readingInPane", json!({"value": !page}));
}

/// Whether a message is open over the list, or in its place.
pub(crate) fn up(app: &MailApp) -> bool {
    app.session.view.module == Module::Mail && app.session.view.reading_pane == Pane::Over && shown(app).is_some()
}

/// The message shown: the one selected alone, once opened.
fn shown(app: &MailApp) -> Option<Id> {
    if !app.over.open || app.session.sel.messages.len() != 1 {
        return None;
    }
    app.session.reading().filter(|id| app.session.mailbox.message(*id).is_some())
}

pub(crate) fn shut(app: &mut MailApp) {
    app.over.open = false;
    app.over.once = false;
    app.session.pane_shut = app.session.view.reading_pane == Pane::Over;
}

/// Before the command `id` runs: one that opens a message (a click on its row, a notification, a link) opens the pane; adding to the
/// selection doesn't, nor does what opens it in a window of its own; another folder shows its list.
pub(crate) fn before(app: &mut MailApp, id: &str, params: &Value) {
    let on = |key: &str| params.get(key).and_then(Value::as_bool) == Some(true);
    match id {
        "mail.select" if params.get("id").is_some() && !app.over.peek && !on("extend") && !on("range") && !on("open") => app.over.open = true,
        "folder.select" | "view.allInboxes" | "view.allAccounts" | "view.gathered" => {
            shut(app);
            // The folder shows beside what is being written, which stays: in the list's place it hid the folder asked for.
            app.over.aside = app.session.compose_id();
        }
        "ui.focusSearch" if page(app) => shut(app),
        _ => {}
    }
    let over = if id == "view.readingPane" {
        params.get("value").and_then(Value::as_str) == Some("over")
    } else {
        app.session.view.reading_pane == Pane::Over
    };
    app.session.pane_shut = over && !app.over.open;
}

/// « Traité » in the bar: in the list's place the next message comes, in the panel the list is back (what it goes to is then not
/// shown, nor marked read).
pub(crate) fn done(app: &mut MailApp, id: Id) {
    if !page(app) {
        shut(app);
    }
    if !super::done::mark(app, &[id]) {
        app.over.open = true;
    }
}

/// The keys that open the message selected in the list: Enter where messages open, the space bar in the panel this once.
fn keys(app: &mut MailApp, ui: &Ui) {
    if app.session.sel.messages.len() != 1 || !crate::keys::takes_commands(app) || ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    let Some(id) = app.session.reading() else { return };
    let space = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space));
    if space || crate::keys::take_enter_alone(ui.ctx(), ui.layer_id()) {
        if !space && app.session.mailbox.message(id).is_some_and(|m| m.draft) {
            let _ = app.run("mail.editDraft", json!({}));
            return;
        }
        app.over.once = space;
        let _ = app.run("mail.select", json!({"id": id}));
    }
}

/// An icon of the bar, `BUTTON` wide.
fn icon(app: &mut MailApp, ui: &mut Ui, name: &str, words: &str, hit: &'static str) -> bool {
    let resp = crate::widgets::icon_button(ui, name, words, 17.0, true);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words));
    app.hit.add(hit, 0, resp.rect);
    resp.clicked()
}

/// « ← | ✓ », one pill: back to the list, and « Traité » where it is offered. Whether it goes back.
fn back_pill(app: &mut MailApp, ui: &mut Ui, t: &Tokens, m: &Message, words: &str) -> bool {
    let done = super::done::reading_offered(app, m);
    let (side, h) = (34.0, 32.0);
    let (pill, _) = ui.allocate_exact_size(vec2(if done { 2.0 * side + 1.0 } else { side }, h), Sense::hover());
    let p = ui.painter().clone();
    p.rect(pill, egui::CornerRadius::same(16), if t.dark { t.menu } else { t.surface }, Stroke::new(1.0, t.border), egui::StrokeKind::Inside);
    let half = |ui: &Ui, app: &mut MailApp, at: Rect, name: &str, words: &str, hit: &'static str, id: u64| {
        let resp = ui.interact(at, ui.scope_id().with(hit), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(words);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words));
        app.hit.add(hit, id, at);
        if resp.hovered() {
            p.rect_filled(at.shrink(3.0), 13.0, t.hover);
        }
        crate::icons::paint(&p, Rect::from_center_size(at.center(), vec2(17.0, 17.0)), name, t.icon, t.accent);
        resp.clicked()
    };
    let left = Rect::from_min_size(pill.min, vec2(side, h));
    let back = half(ui, app, left, "back", words, "readingOverClose", 0);
    if done {
        let right = Rect::from_min_size(pos2(left.max.x + 1.0, pill.min.y), vec2(side, h));
        if half(ui, app, right, "check", tl!("Mark as done"), "readingDone", m.id) {
            self::done(app, m.id);
            return false;
        }
        ui.painter().vline(left.max.x + 0.5, egui::Rangef::new(pill.min.y + 9.0, pill.max.y - 9.0), Stroke::new(1.0, t.border_strong));
    }
    ui.add_space(6.0);
    back
}

/// The bar over the message, in one row as Spark's: back to the list and « Traité », then what is done with the message; at the
/// right, where it is in the list, the ones before and after it, and the way to the panel or to the list's place. Whether it shuts.
fn bar(app: &mut MailApp, ui: &mut Ui, t: &Tokens, m: &Message) -> bool {
    let mut close = false;
    let full = page(app);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), BAR_H), Sense::hover());
    let row = |rect: Rect, layout: egui::Layout| egui::UiBuilder::new().max_rect(rect).layout(layout);
    let mut right = r.max.x - 10.0;
    ui.scope_builder(row(r.shrink2(vec2(10.0, 0.0)), egui::Layout::right_to_left(egui::Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (name, words) = if full { ("readingOver", tl!("Open in the side panel")) } else { ("popOut", tl!("Open in full page")) };
        if icon(app, ui, name, words, "readingPlace") {
            let _ = app.run("ui.readingInPane", json!({"value": full}));
        }
        if r.width() >= ROOMY {
            if icon(app, ui, "next", tl!("Next"), "readingNext") {
                let _ = app.run("mail.next", json!({}));
            }
            if icon(app, ui, "previous", tl!("Previous"), "readingPrevious") {
                let _ = app.run("mail.previous", json!({}));
            }
        }
        // What is given to somebody else, in words, where a page takes it: a task, a conversation in Synk.
        if full && r.width() >= SPACIOUS {
            ui.add_space(6.0);
            for (offered, name, words, command) in [
                (crate::host_share::enabled(app), "shareChat", tl!("Share"), crate::host_share::COMMAND),
                (crate::host_tasks::enabled(app), "giveTask", tl!("Assign"), crate::host_tasks::COMMAND),
            ] {
                if !offered {
                    continue;
                }
                let button = crate::widgets::icon_text_button(ui, name, words, true);
                app.hit.add("readingGive", crate::ribbon::hit_id(command), button.rect);
                if button.clicked() {
                    let _ = app.run(command, json!({}));
                }
            }
        }
        right = ui.min_rect().min.x;
    });
    let left = Rect::from_min_max(pos2(r.min.x + 10.0, r.min.y), pos2(right - 8.0, r.max.y));
    ui.scope_builder(row(left, egui::Layout::left_to_right(egui::Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (name, words) = if full { ("back", tl!("Back to the list")) } else { ("close", tl!("Close")) };
        let words = format!("{words} (Esc)");
        close = if full { back_pill(app, ui, t, m, &words) } else { icon(app, ui, name, &words, "readingOverClose") };
        if !full {
            super::done::reading_button(app, ui, m);
        }
        if m.id != 0 && icon(app, ui, "delete", tl!("Delete"), "readingDelete") {
            let _ = app.run("mail.delete", json!({}));
        }
        if full && r.width() >= ROOMY {
            super::done::reading_quick(app, ui, t, m);
        }
        crate::snooze_hosted::reading_button(app, ui, m);
        crate::exchanges::button(app, ui, m);
        crate::nora::pane::button(app, ui, m);
        let more = crate::widgets::icon_button(ui, "more", tl!("More"), 17.0, true);
        more.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("More")));
        app.hit.add("readingMore", 0, more.rect);
        if full {
            crate::host_window::head(app, ui.ctx(), r, more.rect.max.x, right);
        }
        egui::Popup::menu(&more).show(|ui| {
            // All the ribbon and a right click have for it.
            super::message_menu(app, ui, m.id, m);
            ui.separator();
            crate::widgets::mi(ui, app, "Search commands", "ui.dialog", json!({"name": "commands"}));
        });
    });
    // (In the list's place nothing is drawn under it, as Spark's.)
    if !full {
        ui.painter().line_segment([pos2(r.min.x, r.max.y - 0.5), pos2(r.max.x, r.max.y - 0.5)], Stroke::new(1.0, t.border_faint));
    }
    close
}

/// The message in the list's place: its bar, the history at its right when it is open, and the message in a column.
pub(super) fn full(app: &mut MailApp, ui: &mut Ui, t: &Tokens) {
    let Some(m) = shown(app).and_then(|id| app.session.mailbox.messages.get(&id).cloned()) else { return };
    let mut close = false;
    let drawn = egui::CentralPanel::default().frame(Frame::NONE.fill(t.surface)).show(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let room = ui.max_rect();
        if let Some(history) = history_width(app, room.width()) {
            crate::exchanges_pane::within(app, ui, history);
        }
        close = bar(app, ui, t, &m);
        // The page goes up as one, its message a card in a column; a new message starts at its top.
        egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt(("reading_page", m.id)).show(ui, |ui| {
            column(ui, |ui| crate::reading::show(app, ui));
            // (Its foot can be brought over Nora's pill.)
            ui.add_space(crate::nora::ask_bar::room_below(app, room));
        });
        crate::nora::ask_bar::float(app, ui.ctx(), room);
        // What was just marked done, with « Annuler », as over the list.
        super::done::panel(app, ui);
        close |= crate::keys::take_escape(ui.ctx(), ui.layer_id());
    });
    app.hit.add("readingPane", 0, drawn.response.rect);
    if close {
        shut(app);
    }
}

/// `add` in what is left of `ui`, at most `PAGE_MAX` wide, at its middle.
fn column(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let room = ui.available_rect_before_wrap();
    let width = (room.width() - 2.0 * PAGE_SIDE).clamp(0.0, PAGE_MAX);
    let at = Rect::from_min_size(pos2(room.center().x - width / 2.0, room.min.y), vec2(width, room.height()));
    ui.scope_builder(egui::UiBuilder::new().max_rect(at), add);
}

/// The message being written, where one read would be: in the list's place, or at its right over the rows, which keep their width.
/// (Not in a layer of its own, as the panel is: the fields' keys and lists are the window's.)
pub(super) fn writing(app: &mut MailApp, ui: &mut Ui, t: &Tokens) {
    let full = page(app) && (app.over.aside.is_none() || app.over.aside != app.session.compose_id());
    let mut at = Rect::NOTHING;
    egui::CentralPanel::default().frame(Frame::NONE.fill(t.surface)).show(ui, |ui| {
        let room = ui.max_rect();
        at = room;
        if !full {
            at.min.x = room.max.x - widths(room.width(), 0.0).0;
            ui.scope_builder(egui::UiBuilder::new().max_rect(room), |ui| {
                ui.set_clip_rect(ui.clip_rect().intersect(Rect::from_min_max(room.min, pos2(at.min.x, room.max.y))));
                super::list(app, ui);
            });
            app.hit.add("mailList", 0, room);
            edge_shadow(ui.painter(), at, t);
            ui.painter().rect(
                at,
                egui::CornerRadius { nw: RADIUS, sw: RADIUS, ne: 0, se: 0 },
                t.surface,
                Stroke::new(1.0, t.border),
                egui::StrokeKind::Inside,
            );
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(at.shrink(1.0)), |ui| {
            ui.set_clip_rect(ui.clip_rect().intersect(at));
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            crate::compose::light::head(app, ui, full);
            let compose = app.session.compose_id();
            column(ui, |ui| {
                ui.push_id(("compose", compose), |ui| crate::compose::show_in(app, ui, None, true));
            });
        });
    });
    app.hit.add("readingPane", 0, at);
}

/// The panel over `area` (the list's), when a message is selected and the person has not closed it.
pub(super) fn show(app: &mut MailApp, ui: &mut Ui, area: Rect, t: &Tokens) {
    let ctx = ui.ctx().clone();
    let Some(m) = shown(app).and_then(|id| app.session.mailbox.messages.get(&id).cloned()) else {
        // (What is selected next is not opened by itself.)
        shut(app);
        keys(app, ui);
        // (Shut at once, so that it comes again with the next message.)
        ctx.animate_bool_with_time(slide_id(), false, 0.0);
        return;
    };
    let k = ctx.animate_bool_with_time(slide_id(), true, crate::motion::fade(ui, SLIDE_SECONDS));
    let history = history_width(app, area.width());
    let (width, _) = widths(area.width(), history.unwrap_or(0.0));
    let shift = (1.0 - k) * SLIDE_FROM * width;
    let panel = Rect::from_min_max(pos2(area.max.x - width + shift, area.min.y), pos2(area.max.x + shift, area.max.y));
    let mut close = false;
    let mut layer = ui.layer_id();
    egui::Area::new(egui::Id::unique("reading_over_panel")).order(egui::Order::Middle).fixed_pos(panel.min).constrain(false).show(&ctx, |ui| {
        // The shadow first, so that the panel is over it.
        edge_shadow(ui.painter(), panel, t);
        Frame::NONE
            .fill(t.surface)
            .stroke(Stroke::new(1.0, t.border))
            .corner_radius(egui::CornerRadius { nw: RADIUS, sw: RADIUS, ne: 0, se: 0 })
            .show(ui, |ui| {
                layer = ui.layer_id();
                ui.set_min_size(panel.size());
                ui.set_max_size(panel.size());
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                // The history, as beside the message when the pane is at the right: at the panel's right, over its whole height.
                if let Some(history) = history {
                    crate::exchanges_pane::within(app, ui, history);
                }
                close = bar(app, ui, t, &m);
                crate::reading::show(app, ui);
            });
    });
    // Escape, with nothing being typed: the panel is a layer of its own, which the keyboard goes to as it comes up; after a click on
    // a row it is the list's, the window's.
    if !close && (crate::keys::take_escape(&ctx, layer) || crate::keys::take_escape(&ctx, ui.layer_id())) {
        close = true;
    }
    app.hit.add("readingPane", 0, panel);
    if close {
        shut(app);
    }
}
