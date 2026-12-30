// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): what a message being written keeps of the ribbon where there is none.

//! In a hosting page's tab without the rows over the content (light_chrome.rs) the message being written has its actions at its
//! foot (compose/light.rs): the text's font and paragraphs as one row, asked for, and all the rest behind « … », under the names
//! of the ribbon's tabs. Both are made of the ribbon's own tabs, so that a control added there is here too.

use egui::{Rect, Ui};
use serde_json::json;

use super::{Item, Menu, Tab, describe_tab, entry, format_text, group_entries, menu_contents, ribbon_popup, simplified};
use crate::MailApp;
use crate::theme::Tokens;

/// What the foot has of its own, or the message's head: not behind « … » too.
const SHOWN: [&str; 6] = ["ui.attach", "compose.link", "insert.picture", "compose.send", "compose.discard", "compose.close"];

/// The font and the paragraphs of the text, in one row in `area`, with « … » for what doesn't fit.
pub(crate) fn formatting(app: &mut MailApp, ui: &mut Ui, area: Rect) {
    let t = Tokens::get(ui.ctx());
    let mut tab = format_text(app);
    tab.groups.retain(|group| matches!(group.title, "Font" | "Paragraph"));
    for group in &mut tab.groups {
        group.items.retain(|item| !item.pending && item.key != "ui.showFormattingMarks");
    }
    simplified(app, ui, &t, &tab, area, true);
}

/// The groups of the ribbon's tab `name`, as they stand, that `keep` lets by: without what is still to be built, what the foot has
/// and Nora's (her row is over it).
pub(crate) fn groups(app: &MailApp, name: &str, keep: impl Fn(&str) -> bool) -> Tab {
    let mut tab = describe_tab(app, name);
    let shown = |item: &Item| {
        !item.pending
            && item.menu != Some(Menu::Signature)
            && item.command.as_ref().is_none_or(|(command, _)| !SHOWN.contains(command) && !command.starts_with("ui.nora"))
    };
    tab.groups.retain(|group| group.title != "Nora" && keep(group.title));
    for group in &mut tab.groups {
        group.items.retain(shown);
    }
    tab.groups.retain(|group| !group.items.is_empty());
    tab
}

/// The menu of « … »; `roomy`: the foot has the link and the picture itself; `signed`: and the signature.
pub(crate) fn more(ui: &mut Ui, app: &mut MailApp, roomy: bool, signed: bool) {
    ui.set_min_width(220.0);
    if !signed {
        ui.menu_button(tl!("Signature"), |ui| {
            ui.set_min_width(200.0);
            menu_contents(ui, app, Menu::Signature);
            app.hit.add("ribbonPopup", 0, ui.min_rect());
        });
    }
    if !roomy {
        crate::widgets::mi(ui, app, "Link", "compose.link", json!({}));
        crate::widgets::mi(ui, app, "Insert Picture", "insert.picture", json!({}));
        ui.separator();
    }
    for (name, message) in
        [("Insert", &[][..]), ("Options", &["Tags", "Format"][..]), ("Review", &["Names", "Editing"][..])] as [(&'static str, &[&str]); 3]
    {
        let mut tab = groups(app, name, |_| true);
        // What the tab Message has of that kind, once.
        let known: Vec<&'static str> = tab.items().map(|item| item.key).collect();
        let mut own = groups(app, "Message", |title| message.contains(&title));
        for group in &mut own.groups {
            group.items.retain(|item| !known.contains(&item.key));
        }
        tab.groups.extend(own.groups.into_iter().filter(|group| !group.items.is_empty()));
        if tab.groups.is_empty() {
            continue;
        }
        ui.menu_button(tl!(name), |ui| {
            for (n, group) in tab.groups.iter().enumerate() {
                if n > 0 {
                    ui.separator();
                }
                group_entries(ui, app, group);
            }
            // (Recorded, so that a click in it leaves a header field's selection in place.)
            app.hit.add("ribbonPopup", 0, ui.min_rect());
        });
    }
    ui.separator();
    for item in groups(app, "Message", |title| matches!(title, "Draft" | "Window")).items() {
        entry(ui, app, item);
    }
    ui.separator();
    crate::widgets::mi(ui, app, "Search commands", "ui.dialog", json!({"name": "commands"}));
}

/// The menu `contents` of the button that answered `resp`, recorded as the ribbon's are.
pub(crate) fn popup(app: &mut MailApp, resp: &egui::Response, contents: impl FnOnce(&mut Ui, &mut MailApp)) {
    ribbon_popup(app, egui::Popup::menu(resp), contents);
}
