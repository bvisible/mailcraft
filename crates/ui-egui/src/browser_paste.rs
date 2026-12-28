// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): Paste of a text's menu where the clipboard answers later, in a browser.

//! The system's clipboard is read at once by a desktop host; a browser reads it outside a paste of its own only when
//! asked, and answers later (`navigator.clipboard`), once the person allowed it if it asks them. Upstream's web build has no
//! clipboard at all, and Paste stayed greyed there: a right click pasted nothing.
//!
//! So Paste and Paste Text Only, chosen in a text's menu or in the ribbon, have the host ask the browser
//! ([`crate::RichClipboard::read_later`]) in the frame of the click, while it is the person's gesture; the text has the
//! keyboard back meanwhile. What the browser read is then given to the text Paste was chosen on, by the way what a desktop
//! reads takes ([`super::carry_out`]): its text, and for a message's body the HTML beside it. A text that is gone by then gets
//! nothing, and nor does any other. When the browser doesn't let it read, the window says which keys paste.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};

use egui::{Context, Event, Id};

use super::{Asked, Captured, Item, Takes};
use crate::{ClipboardRead, MailApp};

/// A Paste waiting for what the browser reads.
#[derive(Clone)]
struct Waiting {
    asked: Asked,
    answer: Arc<Mutex<Receiver<ClipboardRead>>>,
}

fn waiting() -> Id {
    super::asked().with("neoffice-browser-paste")
}

/// Have the clipboard read for the Paste `asked`, when it is one that answers later: whether it is. The one asked before it,
/// if its answer hasn't come, is forgotten.
pub(super) fn start(app: &MailApp, ctx: &Context, asked: Asked) -> bool {
    let Some(board) = app.services.clipboard.as_ref().filter(|b| !b.reads_on_demand()) else { return false };
    if let Some(answer) = board.read_later() {
        ctx.data_mut(|d| d.insert_temp(waiting(), Waiting { asked, answer: Arc::new(Mutex::new(answer)) }));
    }
    true
}

/// The Paste whose clipboard has been read since, once, as the input its text is to be given.
pub(super) fn arrived(app: &mut MailApp, ctx: &Context) -> Option<(Asked, Vec<Event>, Option<Captured>)> {
    let Waiting { asked, answer } = ctx.data(|d| d.get_temp::<Waiting>(waiting()))?;
    let read = match answer.lock().unwrap_or_else(PoisonError::into_inner).try_recv() {
        Err(TryRecvError::Empty) => return None,
        read => read.ok(),
    };
    ctx.data_mut(|d| d.remove::<Waiting>(waiting()));
    let read = read?;
    let text = read.text.unwrap_or_default().replace("\r\n", "\n");
    if text.is_empty() {
        if read.refused {
            app.status(tl!("Paste with Ctrl+V (⌘V on a Mac): the browser did not let NeoMail read the clipboard."));
        }
        return None;
    }
    let captured = match asked.item {
        Item::PasteText => Some(Captured::default()),
        _ => (asked.takes != Takes::Text).then(|| Captured { html: read.html.filter(|html| !html.trim().is_empty()) }),
    };
    Some((asked, vec![Event::Paste(text)], captured))
}
