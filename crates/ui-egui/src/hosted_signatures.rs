// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): File › Signatures in a tab of a hosting page.

//! File › Signatures in a tab of a hosting page ([`mailcraft_engine::Session::keeps_local`] false): the mailboxes it
//! handed over came with the signatures of its site, and those the person makes here are kept on the mailboxes' server, by the
//! build ([`Standing`]; the browser build's kept.rs), when that server keeps them. In place of the line that says the signatures
//! are kept on this computer, the page says which it is, and links to where its site writes its own
//! ([`crate::Services::signatures_home`]), in a new tab: the window's own tab stays where it is. A page that has its own
//! signature builder ([`crate::Services::signatures_open`]) opens it over the window instead, on the same link.

use egui::Ui;

use crate::MailApp;
use crate::theme::{Tokens, regular};

/// Whether the server of a hosting page's mailboxes keeps the signatures made in its tab: the build says it, at each frame
/// ([`MailApp::hosted_signatures`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Standing {
    /// It keeps none, or hasn't said yet.
    #[default]
    NotKept,
    /// They are kept there, or about to be.
    Kept,
    /// It wouldn't take them as they are (too large together, say): the tab alone has them.
    Refused,
}

pub(crate) fn note(app: &MailApp, ui: &mut Ui, t: &Tokens) {
    let said = match app.hosted_signatures {
        Standing::Kept => tl!(
            "Your signatures are kept on the server: you find them again wherever you open your mail. One named after a mailbox's address comes from the site; once you change it here it is yours, and stays as you left it."
        ),
        Standing::Refused => tl!(
            "The server could not keep your signatures, which may be too large together: what you changed here is lost when this tab closes. Make their pictures smaller, or delete one."
        ),
        Standing::NotKept => {
            tl!("These mailboxes' signatures come from the site that opened them: a change made here is lost when this tab closes.")
        }
    };
    let color = if app.hosted_signatures == Standing::Refused { t.red } else { t.text_dim };
    ui.label(egui::RichText::new(said).font(regular(11.5)).color(color));
    if let Some(open) = &app.services.signatures_open {
        if ui.link(tl!("Change them on the site")).clicked() {
            open();
        }
    } else if let Some(home) = &app.services.signatures_home {
        ui.add(egui::Hyperlink::from_label_and_url(tl!("Change them on the site"), home).open_in_new_tab(true));
    }
}

#[cfg(test)]
#[path = "hosted_signatures_tests.rs"]
mod tests;
