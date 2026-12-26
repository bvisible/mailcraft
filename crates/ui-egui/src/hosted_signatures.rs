// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): File › Signatures in a tab of a hosting page.

//! File › Signatures in a tab of a hosting page ([`mailcraft_engine::Session::keeps_local`] false): the mailboxes it
//! handed over came with the signatures of its site, and those the person makes here are kept on the mailboxes' server, by the
//! build ([`Standing`]; the browser build's kept.rs), when that server keeps them. In place of the line that says the signatures
//! are kept on this computer, the page says which it is, and links to where its site writes its own
//! ([`crate::Services::signatures_home`]), in a new tab: the window's own tab stays where it is. A page that has its own
//! signature builder ([`crate::Services::signatures_open`]) opens it over the window instead, on the same link.
//!
//! A signature changed in such a tab is saved by itself, [`QUIET_MS`] after the last key ([`typed`], [`save_typed`]), and the
//! build writes it to the server at once ([`MailApp::take_signature_saved`]). Upstream saves it when another is chosen or File is
//! left, which a tab can't count on: the page around it has a menu of its own, which hides the window without leaving anything in
//! it, and the tab is closed or read again from there.

use egui::{Event, Ui};
use mailcraft_model::signature::MAX_TEXT;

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

/// How long after the last key a signature being changed is saved, and after its first change at the latest while the keys go on.
pub(crate) const QUIET_MS: f64 = 800.0;
pub(crate) const MOST_MS: f64 = 5_000.0;

/// The signature being changed in a hosting page's tab, between its first change and the moment it is saved by itself.
#[derive(Clone, Debug, Default)]
pub(crate) struct Typing {
    /// When it was first changed since it was last saved, and when a key last wrote ([`crate::now_ms`]).
    since: Option<(f64, f64)>,
    /// The step of the history the last save made, by where the history stood after it, and the signature it is of: the saves of
    /// one signature that follow each other are one step.
    step: Option<(u64, String)>,
    /// Saved since the build last asked ([`MailApp::take_signature_saved`]).
    saved: bool,
}

/// When a change first made at `first`, the last key at `last`, is saved.
fn due(first: f64, last: f64) -> f64 {
    (last + QUIET_MS).min(first + MOST_MS)
}

/// How many characters the open signature has, when it has more than one may: it isn't saved as it is.
fn too_long(app: &MailApp) -> Option<usize> {
    app.session.signature_edit.as_ref().filter(|e| e.dirty).map(|e| e.body.text().len()).filter(|n| *n > MAX_TEXT)
}

/// What File › Signatures says beside Save, and whether it is what went wrong: that the signature is too long to be saved (in any
/// window), and in a hosting page's tab that a change (`dirty`) is about to be saved, or that the server wouldn't have it. None
/// where upstream's words stand.
pub(crate) fn beside_save(app: &MailApp, dirty: bool) -> Option<(String, bool)> {
    if let Some(n) = too_long(app) {
        let (max, n) = (MAX_TEXT.to_string(), n.to_string());
        let said = tl!("Not saved: a signature holds at most {max} characters, and this one has {n}.");
        return Some((crate::i18n::fmt(said, &[("max", &max), ("n", &n)]), true));
    }
    match app.hosted_signatures {
        _ if app.session.keeps_local => None,
        Standing::Kept if dirty => Some((tl!("Changed: saved in a moment.").to_string(), false)),
        Standing::Refused if !dirty => Some((tl!("The server could not keep this change: see the top of the page.").to_string(), true)),
        _ => None,
    }
}

/// Note what was just done to the open signature, on its page, for [`save_typed`]. Called where the page is drawn: the window's
/// logic also runs in a tab behind another, and sees the keys of the last time it was drawn over and over.
pub(crate) fn typed(app: &mut MailApp, ui: &Ui) {
    let dirty = app.session.signature_edit.as_ref().is_some_and(|e| e.dirty);
    if app.session.keeps_local || !dirty || too_long(app).is_some() {
        app.signature_typing.since = None;
        return;
    }
    let wrote = |e: &Event| matches!(e, Event::Text(_) | Event::Paste(_) | Event::Cut | Event::Ime(_) | Event::Key { pressed: true, .. });
    let now = crate::now_ms();
    match &mut app.signature_typing.since {
        Some((_, last)) if ui.input(|i| i.events.iter().any(wrote)) => *last = now,
        Some(_) => {}
        since => {
            *since = Some((now, now));
            ui.ctx().request_repaint();
        }
    }
}

/// Save the signature being changed once it is time ([`due`]), leaving it open with its caret, its undo and its pictures.
pub(crate) fn save_typed(app: &mut MailApp, ctx: &egui::Context) {
    let Some((first, last)) = app.signature_typing.since else { return };
    let Some(name) = app.session.signature_edit.as_ref().filter(|e| e.dirty).map(|e| e.signature.name.clone()) else {
        app.signature_typing.since = None;
        return;
    };
    let left = due(first, last) - crate::now_ms();
    if left > 0.0 {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left.min(QUIET_MS) / 1000.0));
        return;
    }
    app.signature_typing.since = None;
    let step = (app.session.undo_steps_moved(), name);
    let goes_on = app.signature_typing.step.as_ref() == Some(&step);
    match app.session.save_signature_alone(goes_on) {
        Ok(moved) => {
            app.signature_typing.step = Some((moved, step.1));
            app.signature_typing.saved = true;
        }
        // (Still to be saved, and said so: the page around the tab asks before it closes, `MailApp::unsent_work`.)
        Err(e) => log::warn!("a signature couldn't be saved by itself: {e}"),
    }
}

impl MailApp {
    /// Whether a signature was saved by itself since this was last asked: the build that keeps them on a server writes it at once.
    pub fn take_signature_saved(&mut self) -> bool {
        std::mem::take(&mut self.signature_typing.saved)
    }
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

#[cfg(test)]
#[path = "signature_typed_tests.rs"]
mod typed_tests;
