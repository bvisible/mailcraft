// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the message being written, as plain as the one read.

//! In a hosting page's tab without the rows over the content (light_chrome.rs) a message is written as Spark has it: nothing over
//! it but the way back and what it is; at its foot what Nora does with it, then one row: Send, the microphone (nora/dictated.rs), the
//! attachment, the text's format (« Aa », a row of its own when asked for, `ui.composeFormat`), the signature, a link, a picture, as
//! many of them as the row has room for; at its right « … », which has
//! all the ribbon's tabs held (ribbon/compose_row.rs), and the bin. A window of its own keeps upstream's ribbon, as does the
//! program that keeps its mail.

use egui::{Align, CornerRadius, Layout, Rect, Response, RichText, Sense, Ui, UiBuilder, WidgetInfo, pos2, vec2};
use mailcraft_engine::{ComposeMode, Pane};
use serde_json::json;

use super::Shown;
use crate::MailApp;
use crate::ribbon::{Menu, compose_row, menu_contents};
use crate::theme::{Tokens, medium, regular, semibold};

/// The row over the message, as the one over a message read.
const HEAD_H: f32 = 48.0;
/// The row of its actions, and the one of its text's format.
const FOOT_H: f32 = 48.0;
const FORMAT_H: f32 = 40.0;
/// Send.
const SEND_H: f32 = 32.0;
/// An icon of the foot.
const ICON: f32 = 18.0;
/// The narrowest foot that has the link and the picture beside the rest (they are behind « … » in a narrower one, a phone's, whose
/// microphone is a finger wide), the narrowest that has the signature, and the narrowest that has the text's format.
const ROOMY: f32 = 460.0;
const SIGNED: f32 = 360.0;
const TIGHT: f32 = 290.0;

/// Whether the message being written is shown so: in the window's own pane (`window` is `None`).
pub(super) fn on(app: &MailApp, window: Option<u64>) -> bool {
    window.is_none() && crate::light_chrome::on(app)
}

/// Whether the message being laid out is: in the main window, and shown so.
pub(crate) fn here(app: &MailApp) -> bool {
    app.hit.window() == 0 && on(app, None)
}

fn icon(app: &mut MailApp, ui: &mut Ui, name: &str, words: &str, hit: &'static str) -> Response {
    let resp = crate::widgets::icon_button(ui, name, words, ICON, true);
    resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, words));
    app.hit.add(hit, 0, resp.rect);
    resp
}

fn row(rect: Rect, layout: Layout) -> UiBuilder {
    UiBuilder::new().max_rect(rect).layout(layout)
}

/// What the message is, and what became of it: kept in Drafts, not yet, or to be sent later.
fn words(app: &MailApp, c: &Shown) -> (&'static str, String) {
    let title = match c.mode {
        ComposeMode::New => tl!("New message"),
        ComposeMode::Reply => tl!("Reply"),
        ComposeMode::ReplyAll => tl!("Reply all"),
        ComposeMode::Forward => tl!("Forward"),
        ComposeMode::Draft => tl!("Draft"),
    };
    let kept = if c.dirty {
        tl!("Not saved")
    } else if c.draft {
        tl!("Saved to Drafts")
    } else {
        ""
    };
    let later = c
        .send_at
        .filter(|at| *at > app.session.now())
        .map(|at| crate::i18n::fmt(tl!("Delayed until {when}"), &[("when", &crate::send_later::label(app, at))]));
    let state: Vec<&str> = [Some(kept), later.as_deref()].into_iter().flatten().filter(|s| !s.is_empty()).collect();
    (title, state.join(" · "))
}

/// The row over it: back to the list (what was written is kept in Drafts), what it is; at the right, the way to the side panel or
/// to the list's place, and to a window of its own. `full`: it is in the list's place. Nothing where the ribbon is there.
pub(crate) fn head(app: &mut MailApp, ui: &mut Ui, full: bool) {
    if !on(app, None) {
        return;
    }
    let Some(c) = Shown::of(app) else { return };
    let t = Tokens::get(ui.ctx());
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEAD_H), Sense::hover());
    let over = app.session.view.reading_pane == Pane::Over;
    let mut right = r.max.x - 10.0;
    ui.scope_builder(row(r.shrink2(vec2(10.0, 0.0)), Layout::right_to_left(Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if full || !over {
            let pop = icon(app, ui, "popOut", tl!("Pop Out"), "composePopOut");
            if pop.clicked() {
                let _ = app.run("compose.popOut", json!({}));
            }
        }
        if over {
            let (name, said) = if full { ("readingOver", tl!("Open in the side panel")) } else { ("popOut", tl!("Open in full page")) };
            if icon(app, ui, name, said, "composePlace").clicked() {
                crate::mail_view::reading_over::write_in(app, !full);
            }
        }
        right = ui.min_rect().min.x;
    });
    let left = Rect::from_min_max(pos2(r.min.x + 10.0, r.min.y), pos2((right - 8.0).max(r.min.x + 10.0), r.max.y));
    ui.scope_builder(row(left, Layout::left_to_right(Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (name, said) = if full { ("back", tl!("Back to the list")) } else { ("close", tl!("Close")) };
        let back = icon(app, ui, name, &format!("{said} (Esc)"), "composeBack");
        if back.clicked() {
            let _ = app.run("compose.close", json!({}));
        }
        let (title, state) = words(app, &c);
        let title = ui.add(egui::Label::new(RichText::new(title).font(semibold(15.0)).color(t.text)).truncate());
        let state = ui.add(egui::Label::new(RichText::new(&state).font(regular(12.0)).color(t.text_dim)).truncate()).on_hover_text(&state);
        app.hit.add("composeState", 0, state.rect);
        if full {
            crate::host_window::head(app, ui.ctx(), r, title.rect.max.x.max(state.rect.max.x), right);
        }
    });
}

/// Send, as round as the window's other main button.
fn send(app: &mut MailApp, ui: &mut Ui, t: &Tokens) {
    let label = tl!("Send");
    let galley = ui.painter().layout_no_wrap(label.to_string(), medium(13.5), t.on_accent);
    let (r, resp) = ui.allocate_exact_size(vec2(galley.size().x + 36.0, SEND_H), Sense::click());
    app.hit.add("composeSend", 0, r);
    let fill = if resp.hovered() || resp.has_focus() { t.accent_text } else { t.accent };
    ui.painter().rect_filled(r, CornerRadius::same(16), fill);
    ui.painter().galley(r.center() - galley.size() / 2.0, galley, t.on_accent);
    let keys = crate::widgets::shortcut_text(app, "compose.send");
    let resp = resp.on_hover_text(format!("{label} ({keys})"));
    resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, label));
    if resp.clicked() {
        let _ = app.run("compose.send", json!({}));
    }
}

/// The foot of the message: Nora's row, the text's format when it is asked for, and the actions. Laid out before the lines of the
/// message, which take what is left over it.
pub(super) fn foot(app: &mut MailApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let compose = app.session.compose_id().unwrap_or_default();
    let shown = egui::Panel::bottom(egui::Id::unique(("light_compose_foot", compose)))
        .resizable(false)
        .show_separator_line(false)
        .frame(egui::Frame::NONE.fill(t.surface).inner_margin(egui::Margin { left: 16, right: 12, top: 4, bottom: 4 }))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_min_width(ui.available_width());
            if app.services.nora.is_some() {
                let narrow = ui.available_width() < ROOMY;
                crate::nora::assist::dictated::card(app, ui, narrow);
                crate::nora::band_at_foot(app, ui);
            }
            if app.ui.compose_format {
                let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), FORMAT_H), Sense::hover());
                app.hit.add("composeFormatRow", 0, area);
                compose_row::formatting(app, ui, area.shrink2(vec2(0.0, 5.0)));
            }
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), FOOT_H), Sense::hover());
            actions(app, ui, &t, r);
        });
    // (Recorded: a click in it leaves the field being written in, and its selection, in place.)
    app.hit.add("composeFoot", 0, shown.response.rect);
}

fn actions(app: &mut MailApp, ui: &mut Ui, t: &Tokens, r: Rect) {
    ui.scope_builder(row(r, Layout::left_to_right(Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        send(app, ui, t);
        crate::send_later::arrow(ui, app);
        ui.add_space(4.0);
        crate::nora::assist::dictated::pill(app, ui, r.width() < ROOMY);
        ui.add_space(6.0);
        if icon(app, ui, "attach", tl!("Attach"), "composeAttach").clicked() {
            let _ = app.run("ui.attach", json!({}));
        }
        if app.services.recent_attachments.is_some() {
            crate::recent_attachments::arrow(ui, app);
        }
        if r.width() >= TIGHT {
            let format = icon(app, ui, "font", tl!("Format Text"), "composeFormat");
            if app.ui.compose_format {
                // (On: the signal's line under it, as the window's other marks.)
                let line = Rect::from_center_size(pos2(format.rect.center().x, format.rect.max.y + 2.0), vec2(16.0, 2.0));
                ui.painter().rect_filled(line, 1.0, t.selection_edge);
            }
            if format.clicked() {
                let _ = app.run("ui.composeFormat", json!({}));
            }
        }
        if r.width() >= SIGNED {
            let signature = icon(app, ui, "signature", tl!("Signature"), "composeSignatures");
            compose_row::popup(app, &signature, |ui, app| {
                ui.set_min_width(200.0);
                menu_contents(ui, app, Menu::Signature);
            });
        }
        if r.width() >= ROOMY {
            for (name, said, command, hit) in
                [("insertLink", tl!("Link"), "compose.link", "composeLink"), ("picture", tl!("Insert Picture"), "insert.picture", "composePicture")]
            {
                if icon(app, ui, name, said, hit).clicked() {
                    let _ = app.run(command, json!({}));
                }
            }
        }
    });
    ui.scope_builder(row(r, Layout::right_to_left(Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if icon(app, ui, "discard", tl!("Discard"), "composeDiscard").clicked() {
            let _ = app.run("compose.discard", json!({}));
        }
        let more = icon(app, ui, "more", tl!("More"), "composeMore");
        let foot = r.width();
        compose_row::popup(app, &more, |ui, app| {
            if foot < TIGHT && ui.button(tl!("Format Text")).clicked() {
                let _ = app.run("ui.composeFormat", json!({}));
                ui.close();
            }
            compose_row::more(ui, app, foot >= ROOMY, foot >= SIGNED);
        });
    });
}

#[cfg(test)]
#[path = "light_tests.rs"]
mod tests;
