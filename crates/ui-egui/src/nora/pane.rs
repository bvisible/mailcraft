// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): Nora in the reading pane: her button, and a message she translated.

//! Nora in the reading pane: her button beside the actions on the message (Ask Nora, which opens her
//! pane, Reply with Nora, Reply All with Nora, Translate into French, German or English, and Show the Original while her
//! translation is shown), and her translation in place of the message's body.
//!
//! A translation is shown as the message it is of, with her text for its body: laid out as any
//! plain-text body is, so nothing in it runs, an address in it is shown as a link with its real
//! destination and followed only on the owner's click (as in any message), and its text can be
//! selected and copied as the message's own can. The header, the files and a meeting the message
//! carries stay the message's own. It is shown in the reading pane and in a window of the message's
//! own; never under a reply that quotes it, nor in File › Signatures. A strip between the header and
//! the body says it is hers, with the way back to the original; while she translates, that she is.
//! A message window has no button of hers.

use std::sync::Arc;

use egui::{Margin, RichText, Sense, Ui, vec2};
use mailcraft_model::Message;
use serde_json::json;

use super::band::SAID_MS;
use super::look::{self, Mark, State};
use super::{About, LANGUAGES, language_name};
use crate::MailApp;
use crate::reading::Place;
use crate::theme::{Tokens, regular, semibold};

/// What to show of `m` at `place`: the message with Nora's translation for its body when she made
/// one and `place` is the reading pane or a window of the message's own; else `m` itself.
pub(crate) fn shown(app: &MailApp, m: &Arc<Message>, place: Place) -> Arc<Message> {
    match (place, &app.nora.translation) {
        (Place::Pane | Place::Window(_), Some(t)) if t.message == m.id => t.shown.clone(),
        _ => m.clone(),
    }
}

/// Her button in the reading pane's row of actions, when a host reaches her: her sphere and her
/// name in her colour, with what she does on the message in its menu.
pub(crate) fn button(app: &mut MailApp, ui: &mut Ui, m: &Message) {
    if app.services.nora.is_none() {
        return;
    }
    let t = Tokens::get(ui.ctx());
    // In the bar of a message shown as a page, an icon among the others: her orb alone.
    let pill = if crate::mail_view::reading_over::page(app) {
        let words = tl!("Nora, the Neoffice assistant");
        let (r, resp) = ui.allocate_exact_size(vec2(28.0, 25.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words));
        if resp.hovered() {
            ui.painter().rect_filled(r, 4.0, t.hover);
        }
        look::orb(ui.painter(), egui::Rect::from_center_size(r.center(), vec2(18.0, 18.0)), look::tone(&t).orb);
        resp.on_hover_text(words)
    } else {
        ui.add_space(6.0);
        look::pill(ui, &t, tl!("Nora"), Mark::Orb, true, State::Live).on_hover_text(tl!("Nora, the Neoffice assistant"))
    };
    app.hit.add("nora", m.id, pill.rect);
    let id = m.id;
    egui::Popup::menu(&pill).show(|ui| menu(ui, app, id));
    // The number of her questions on its corner, as on her button of the ribbon.
    super::sorting_view::badge(app, ui, pill.rect.translate(egui::vec2(6.0, -6.0)), ("nora_questions_pill", ""), "noraQuestionsPill", id);
}

/// The first entry of her menus where questions of hers wait for the person: how many, and her pane on them (`ui.noraQuestions`).
pub(crate) fn questions_entry(ui: &mut Ui, app: &mut MailApp) {
    let count = super::sorting_view::questions_count(app);
    if count == 0 {
        return;
    }
    let label = super::sorting_view::questions_label(count);
    crate::widgets::mi(ui, app, &label, "ui.noraQuestions", json!({}));
    ui.separator();
}

/// What Nora does on `message`, as a menu: her button's here, and the ribbon's.
pub(crate) fn menu(ui: &mut Ui, app: &mut MailApp, message: mailcraft_model::Id) {
    // Her questions first, where some wait for the person.
    questions_entry(ui, app);
    // Her pane first, where the hosting page reaches her conversation: a conversation about this message, and more.
    if super::assist::available(app) {
        crate::widgets::mi(ui, app, "Ask Nora", "ui.noraAssistant", json!({"open": true}));
        ui.separator();
        // What it says, three ways: she answers in her pane.
        crate::widgets::mi(ui, app, "Short Summary", "ui.noraSummarize", json!({"message": message, "as": "short"}));
        crate::widgets::mi(ui, app, "Detailed Summary", "ui.noraSummarize", json!({"message": message, "as": "detailed"}));
        crate::widgets::mi(ui, app, "Action Points", "ui.noraSummarize", json!({"message": message, "as": "actions"}));
        ui.separator();
    }
    crate::widgets::mi(ui, app, "Reply with Nora", "ui.noraReply", json!({"message": message}));
    crate::widgets::mi(ui, app, "Reply all with Nora", "ui.noraReply", json!({"message": message, "all": true}));
    ui.separator();
    ui.menu_button(tl!("Translate"), |ui| {
        for (code, name) in LANGUAGES {
            crate::widgets::mi(ui, app, name, "ui.noraTranslate", json!({"message": message, "language": code}));
        }
    });
    if app.nora.translation.as_ref().is_some_and(|t| t.message == message) {
        crate::widgets::mi(ui, app, "Show the original", "ui.noraOriginal", json!({"message": message}));
    }
}

/// The strip between a message's header and its body while Nora translates it, once she has (with
/// the way back to the original), or for a while after asking her came to nothing.
pub(crate) fn strip(app: &mut MailApp, ui: &mut Ui, m: &Message, place: Place) {
    if !matches!(place, Place::Pane | Place::Window(_)) {
        return;
    }
    let translating = app.nora.translating() == Some(m.id);
    let translated = app.nora.translation.as_ref().filter(|t| t.message == m.id).map(|t| t.language);
    let now = crate::now_ms();
    let said = app.nora.said.clone().filter(|s| s.about == About::Message(m.id) && (0.0..SAID_MS).contains(&(now - s.at)));
    if !translating && translated.is_none() && said.is_none() {
        return;
    }
    let t = Tokens::get(ui.ctx());
    let tone = look::tone(&t);
    egui::Frame::NONE.inner_margin(Margin { left: 20, right: 12, top: 6, bottom: 6 }).show(ui, |ui| {
        crate::reading::remote::notice(tone.orb, &t).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 2.0);
                let (mark, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                if translating {
                    egui::Spinner::new().size(14.0).color(tone.text).paint_at(ui, mark);
                } else {
                    look::orb(ui.painter(), mark, tone.orb);
                }
                let line = |ui: &mut Ui, text: &str, color| ui.add(egui::Label::new(RichText::new(text).font(regular(11.5)).color(color)).wrap());
                if translating {
                    line(ui, tl!("Nora is translating the message…"), t.text);
                } else if let Some(language) = translated {
                    let said = crate::i18n::fmt(tl!("Translated by Nora into {language}"), &[("language", language_name(language))]);
                    line(ui, &said, t.text);
                    let back = ui.add(egui::Link::new(RichText::new(tl!("Show the original")).font(semibold(11.5))));
                    if place == Place::Pane {
                        app.hit.add("noraOriginal", m.id, back.rect);
                    }
                    if back.clicked() {
                        let _ = app.run("ui.noraOriginal", json!({"message": m.id}));
                    }
                } else if let Some(said) = &said {
                    line(ui, &said.text, if said.error { t.red } else { t.text });
                }
            });
        });
    });
    if let Some(said) = said {
        let left = (SAID_MS - (now - said.at)).clamp(0.0, SAID_MS);
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(left as u64 + 50));
    }
}
