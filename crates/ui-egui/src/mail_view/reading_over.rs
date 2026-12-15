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
//! stays selected, and shows again when its row is clicked, or another message is selected. Nothing of the mailbox changes: the
//! message was read when it was selected, as it is beside the list.

use egui::{Align2, Color32, Frame, Rect, Sense, Stroke, Ui, pos2, vec2};
use mailcraft_model::Id;

use crate::MailApp;
use crate::theme::{Tokens, regular};

/// The corners of the panel's left side (the panel comes from the right and is flush with it, so its right corners stay square):
/// the other panes of the window round theirs by about this much.
const RADIUS: u8 = 10;
/// The shadow the panel throws on the list, at its left edge alone (it is docked at the right, it does not float): how far it reaches,
/// the share of the theme's window shadow it starts with, and the steps its fall is cut in.
const SHADOW_W: f32 = 22.0;
const SHADOW_SHARE: f32 = 0.55;
const SHADOW_STEPS: usize = 6;
/// The bar over the message: its height, and the cross's box.
const BAR_H: f32 = 36.0;
const CROSS: f32 = 28.0;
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

/// The message the person closed the panel on.
fn closed_id() -> egui::Id {
    egui::Id::unique("reading_over_closed")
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

/// The message the panel shows: the one selected alone, unless it was closed on.
fn shown(app: &MailApp, ui: &Ui) -> Option<Id> {
    let id = app.session.reading().filter(|_| app.session.sel.messages.len() == 1)?;
    app.session.mailbox.message(id)?;
    (ui.data(|d| d.get_temp::<Id>(closed_id())) != Some(id)).then_some(id)
}

/// After a message was dealt with from the panel (marked done): the panel shuts on whatever is selected now, and the list is back.
pub(crate) fn shut(ui: &Ui, app: &MailApp) {
    if let Some(id) = app.session.reading() {
        ui.data_mut(|d| d.insert_temp(closed_id(), id));
    }
}

/// A click on a row asks for its message again, shut on it or not.
pub(super) fn reopen(ui: &Ui) {
    ui.data_mut(|d| d.remove::<Id>(closed_id()));
}

/// The panel over `area` (the list's), when a message is selected and the person has not closed it.
pub(super) fn show(app: &mut MailApp, ui: &mut Ui, area: Rect, t: &Tokens) {
    let ctx = ui.ctx().clone();
    let Some(id) = shown(app, ui) else {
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
                let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), BAR_H), Sense::hover());
                let cross = Rect::from_center_size(pos2(bar.min.x + 8.0 + CROSS / 2.0, bar.center().y), vec2(CROSS, CROSS));
                let resp =
                    ui.interact(cross, ui.scope_id().with("reading_over_close"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                let resp = resp.on_hover_text(tl!("Close"));
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Close")));
                app.hit.add("readingOverClose", 0, cross);
                let p = ui.painter();
                if resp.hovered() {
                    p.rect_filled(cross, CROSS / 2.0, t.hover);
                }
                crate::icons::paint(p, cross.shrink(7.0), "close", t.icon, t.accent);
                p.text(pos2(bar.max.x - 12.0, bar.center().y), Align2::RIGHT_CENTER, "Esc", regular(12.0), t.text_dim);
                p.line_segment([pos2(bar.min.x, bar.max.y - 0.5), pos2(bar.max.x, bar.max.y - 0.5)], Stroke::new(1.0, t.border_faint));
                if resp.clicked() {
                    close = true;
                }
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
        ui.data_mut(|d| d.insert_temp(closed_id(), id));
    }
}
