// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the pictures of a message in one line.

//! Where the window goes without the rows over the list (light_chrome.rs), a message with pictures on the web says so in one quiet
//! line: that they are not downloaded (pointing at it says why), « Download pictures », and « … » for the choices upstream's bar
//! writes out. What is offered, and to whom, is that bar's (remote.rs `line`), which stays for everything else: a message that was
//! encrypted, pictures on their way or that failed.

use egui::{Popup, Role, WidgetInfo};

use super::*;

pub(super) fn show(app: &mut MailApp, ui: &mut Ui, m: &Message, lead: &str, why: &str, place: Place, t: &Tokens) {
    let pane = place == Place::Pane;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 2.0);
        ui.set_min_height(24.0);
        ui.add(egui::Label::new(egui::RichText::new(lead).font(regular(12.0)).color(t.text_dim)).sense(Sense::hover()).selectable(false))
            .on_hover_text(why);
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        let download = ui
            .add(egui::Link::new(egui::RichText::new(tl!("Download pictures")).font(semibold(12.0))))
            .on_hover_text(tl!("Show this message's pictures, this once. Whoever sent it can then tell that you opened it."));
        if pane {
            app.hit.add("downloadPictures", m.id, download.rect);
        }
        if download.clicked() {
            let _ = app.run("ui.downloadPictures", json!({"message": m.id}));
        }
        // Nothing more is offered for what is in Junk E-mail.
        if in_junk(app, m) {
            return;
        }
        let (at, more) = ui.allocate_exact_size(vec2(26.0, 20.0), Sense::click());
        more.widget_info(|| WidgetInfo::labeled(Role::Button, true, tl!("Pictures")));
        let more = more.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tl!("Pictures"));
        if more.hovered() || more.has_focus() {
            ui.painter().rect_filled(at, 6.0, t.hover);
        }
        icons::paint(ui.painter(), egui::Rect::from_center_size(at.center(), vec2(15.0, 15.0)), "more", t.text_dim, t.accent);
        if pane {
            app.hit.add("picturesMore", m.id, at);
        }
        Popup::menu(&more).show(|ui| choices(app, ui, m));
    });
}

/// For all mail, for this sender, for everybody at its domain.
fn choices(app: &mut MailApp, ui: &mut Ui, m: &Message) {
    let item = |ui: &mut Ui, enabled: bool, words: String| ui.add_enabled(enabled, egui::Button::new(words).min_size(vec2(190.0, 0.0)));
    if !app.ui.download_pictures {
        let tip = tl!("Download pictures in every message without asking, except in Junk E-mail. It asks first; File › Options turns it off again.");
        if item(ui, true, tl!("Download pictures in all mail").to_string()).on_hover_text(tip).clicked() {
            let _ = app.run("ui.downloadPicturesAutomatically", json!({"value": true}));
            ui.close();
        }
    }
    let Some(from) = sender(&m.from.email) else { return };
    let vouched = vouched(app.session.mailbox.account(m.account), m);
    // A sender already remembered is asked first, as the line says: nothing more to remember.
    if !vouched && (sender_remembered(&app.ui, &m.from.email) || domain_remembered(&app.ui, &m.from.email)) {
        return;
    }
    let short_from = short(&from, 60);
    let always = item(ui, vouched, crate::i18n::fmt(tl!("Always download pictures from {sender}"), &[("sender", &short_from)]));
    if !vouched {
        always.on_disabled_hover_text(crate::i18n::fmt(
            tl!(
                "Your mail server didn't confirm that this message came from {sender}, so MailCraft won't remember them: a sender's address can be faked."
            ),
            &[("sender", &short_from)],
        ));
        return;
    }
    if always.on_hover_text(tl!("Remembered in the settings; File › Options lists the senders and takes them off again.")).clicked() {
        let _ = app.run("ui.alwaysDownloadPictures", json!({"sender": from}));
        ui.close();
    }
    let Some(of_sender) = domain(&from) else { return };
    let everybody = item(ui, true, crate::i18n::fmt(tl!("Always from @{domain}"), &[("domain", &short(&of_sender, 48))]));
    let tip = tl!(
        "Always download pictures from everybody whose address ends this way. Remembered in the settings; File › Options lists the domains and takes them off again."
    );
    if everybody.on_hover_text(tip).clicked() {
        let _ = app.run("ui.alwaysDownloadPictures", json!({"domain": of_sender}));
        ui.close();
    }
}
