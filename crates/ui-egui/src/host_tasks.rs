// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): a hosting page that takes a message as a task between colleagues.

//! A hosting page that takes a message as a task (Neoffice's desk at `/app/neomail`, which hands the browser build
//! `tasks: true` where its tasks between colleagues are open to the person: apps/mailcraft-web/src/host.rs). The window
//! offers Give as a Task ([`COMMAND`]), a button of the Respond group of Mail's Home tab ([`ribbon`]) and an entry of a
//! message's context menu: a click hands the page the message ([`message`]), and the page opens its tasks beside the
//! message, where the person gives it to a colleague, to Nora or to themself.
//!
//! The page is handed the message's mailbox and its id on the server, and nothing else, as for Share in Synk
//! (host_share.rs, whose [`crate::host_share::named`] says which messages): its server reads the message itself, under
//! its own rules of who may.

use serde_json::{Value, json};

use crate::MailApp;
use crate::ribbon::{Item, Size, Tab};

/// What the message to the page is called (`type`).
pub const TYPE: &str = "mailcraft:task";
/// The window's command, which the ribbon's button and the context menu run.
pub const COMMAND: &str = "ui.giveTask";
/// The group of Mail's Home tab the button is in.
const RESPOND: &str = "Respond";

/// What a hosting page that takes a message as a task handed over.
pub struct Tasks {
    /// The addresses of the mailboxes it handed over: only their messages are offered.
    pub mailboxes: Vec<String>,
    /// Hand the page a message of the window's ([`message`]).
    pub post: Box<dyn Fn(&Value)>,
}

/// The message to the page for the message of the mailbox `account` (its address) whose id on the server is `email`.
pub fn message(account: &str, email: &str) -> Value {
    json!({"type": TYPE, "account": account, "email": email})
}

/// The message in the reading pane as the page is told it, or why it can't be handed to the page, in the interface's
/// language. One message at a time: of several selected, only the one the selection ends on would become a task, while
/// the person means them all.
pub(crate) fn target(app: &MailApp) -> Result<(String, String), String> {
    let tasks = app.services.tasks.as_ref().ok_or_else(|| tl!("Nothing here takes a message as a task.").to_string())?;
    if app.session.sel.messages.len() != 1 || app.session.reading().is_none() {
        return Err(tl!("Select a message first").to_string());
    }
    crate::host_share::named(app, &tasks.mailboxes, tl!("Only a message of a mailbox the page handed over can be given as a task."))
}

/// Whether the command can run now: a page takes messages as tasks, and the message in the reading pane is one.
pub(crate) fn enabled(app: &MailApp) -> bool {
    target(app).is_ok()
}

/// Hand the page the message in the reading pane, for it to open its tasks beside it: `{"handed": true}`, or why not.
pub(crate) fn run(app: &MailApp) -> Result<Value, String> {
    let (account, email) = target(app)?;
    if let Some(tasks) = app.services.tasks.as_ref() {
        (tasks.post)(&message(&account, &email));
    }
    Ok(json!({"handed": true}))
}

/// The button in the Respond group of Mail's Home tab, beside the answers, where a page takes messages as tasks.
pub(crate) fn ribbon(app: &MailApp, tab: &mut Tab) {
    if app.services.tasks.is_none() || app.ui.tab == "Message" || app.session.view.module != mailcraft_engine::Module::Mail {
        return;
    }
    let Some(respond) = tab.groups.iter_mut().find(|g| g.title == RESPOND) else { return };
    // After Forward: an answer, then what is given to somebody else to do, before the group's lesser commands.
    let after = respond.items.iter().position(|i| i.key == "mail.forward").map_or(respond.items.len(), |at| at + 1);
    respond.items.insert(
        after,
        Item {
            key: COMMAND,
            icon: "giveTask",
            label: "Give as\na Task",
            tip: "Give this message to a colleague as a task",
            command: Some((COMMAND, json!({}))),
            menu: None,
            size: Size::Big,
            checked: false,
            toggle: false,
            section: 2,
            rank: 2,
            plain: false,
            under: None,
            pending: false,
            classic_only: false,
        },
    );
}

#[cfg(test)]
mod tests;
