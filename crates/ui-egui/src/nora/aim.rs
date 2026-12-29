// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the message a request to Nora is about, whatever is opened while she works.
//! What the person was looking at when they asked Nora something: she takes seconds to answer, and they go on reading. Her reply to
//! one person, written into a reply to another because that message was on screen by then, is the worst this pane can do (seen on
//! 29.12.2026). So a request keeps the message it was asked about: that is the one she reads ([`super::observe`]), answers and
//! writes into, until the next request.

use mailcraft_engine::{Compose, ComposeMode};
use mailcraft_model::Id;

use super::super::forward;
use super::is_blank;
use crate::MailApp;

/// The messages a request is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Aim {
    /// The one being read, or the one the message being written answers.
    pub(crate) reading: Option<Id>,
    /// The one being written, by its id; then the one Nora opened.
    writing: Option<u64>,
}

impl Aim {
    /// What the window shows now.
    fn of(app: &MailApp) -> Aim {
        let writing = app.session.compose.as_ref();
        let answered = writing.and_then(|c| c.source).filter(|id| app.session.mailbox.message(*id).is_some());
        Aim { reading: answered.or_else(|| app.session.sel.focus()), writing: writing.map(|c| c.id) }
    }
}

/// What the last request is about; with none, what the window shows.
pub(crate) fn aim(app: &MailApp) -> Aim {
    app.nora.assist.aim.unwrap_or_else(|| Aim::of(app))
}

/// The person asks: what they are looking at is what they ask about.
pub(super) fn asked(app: &mut MailApp) {
    app.nora.assist.aim = Some(Aim::of(app));
    app.nora.assist.turn = app.nora.assist.turn.wrapping_add(1);
}

/// Nora reads the window. A request made with no message open is about the first one she reads.
pub(super) fn read(app: &mut MailApp) {
    let reading = app.session.sel.focus();
    if let Some(aim) = app.nora.assist.aim.as_mut().filter(|aim| aim.reading.is_none()) {
        aim.reading = reading;
    }
}

/// The message being written that is current is the one she opened for this request: what she writes next goes there.
pub(super) fn opened(app: &mut MailApp) {
    let writing = app.session.compose_id();
    if let Some(aim) = app.nora.assist.aim.as_mut() {
        aim.writing = writing;
    }
    forward::came(app);
}

/// The message being written that the request is about: that one; else, opened since, a reply to the message it is about or one with
/// nothing in it yet. Never another the person opened meanwhile.
pub(crate) fn writing(app: &MailApp) -> Option<&Compose> {
    let aim = aim(app);
    let about = |c: &&Compose| is_blank(c) || (c.source.is_some() && c.source == aim.reading);
    aim.writing.and_then(|id| app.session.composing_by_id(id)).or_else(|| app.session.compose.as_ref().filter(about))
}

/// The reply being written that the request is about, or any reply to the message it is about.
pub(super) fn replying(app: &MailApp) -> Option<&Compose> {
    writing(app).filter(|c| is_reply(c)).or_else(|| reply_to(app, aim(app).reading?))
}

/// The reply to `message` being written, when one is.
pub(super) fn reply_to(app: &MailApp, message: Id) -> Option<&Compose> {
    app.session.all_composing().find(|c| is_reply(c) && c.source == Some(message))
}

pub(super) fn is_reply(c: &Compose) -> bool {
    matches!(c.mode, ComposeMode::Reply | ComposeMode::ReplyAll)
}
