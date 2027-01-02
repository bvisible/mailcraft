// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): Send Later, Delay Delivery and follow-up reminders are not offered in a hosting page's tab.

//! Upstream's Send Later and Delay Delivery (#950) keep the message in the Outbox of this computer until its time, and its
//! follow-up reminders (#948) ring here: in a tab whose mailboxes a hosting page handed over (Neoffice's desk at `/app/neomail`,
//! `/neomail`, Neodesk's NeoMail window), which keeps nothing between visits, a message would not go and a reminder would not
//! ring once the tab is closed; and a reminder "if nobody replies" would be a second way beside Nora's follow-up, which the
//! mailbox's server keeps. There they are not drawn ([`offered`]): not the arrow beside Send, not Delay Delivery nor Follow Up
//! of the message being written, not Add Reminder in Follow Up and in a message's menu, not Change Send Time over a message
//! waiting in the Outbox, not in Search Commands, and their windows don't open; and the commands refuse whoever asks
//! (`mailcraft_engine::cmd::kept_here::later_refusal`). Undo Send stays: its wait is seconds, in the tab that is open.
//!
//! The calendars subscribed to on the web (#209) go the same way: the browser build has no host to update them, and the
//! subscription would be gone at the next visit (`kept_here::subscription_refusal`): not Open Calendar › From Internet…, not the
//! Subscribed calendars of File › Info, not Search Commands, and their window doesn't open.
//!
//! The order of folders and Favorites (#1514) would be lost at the next visit (`kept_here::order_refusal`): no row of the folder
//! pane is dragged up or down, no Move Up and Move Down in its menu (`nav.rs`), neither command in Search Commands. And the list's
//! Shade Rows (#1657) is not offered, its list being the design system's (`kept_here::own_list_refusal`).
//!
//! The calendars of the mailbox's own (Add Calendar, Move to the Account's Calendar: `kept_here::own_calendar_refusal`), the
//! Favorites of a Microsoft account (`kept_here::outlook_favorites_refusal`) and what else is of Microsoft's alone
//! ([`MICROSOFT_ONLY`]) are not in Search Commands; File › Info removes no mailbox (`kept_here::account_removal_refusal`).
//!
//! Where the host has no dictionary (the browser build), Review shows no Spelling (#954), whose menu would only say so.
//!
//! A flag's due date too: a JMAP server keeps a message's flag and nothing of its date. Follow Up offers the flag without a date
//! only (not Today, Tomorrow, This Week, Next Week), and a date asked for is refused (`kept_here::due_refusal`); a flag set stays.

use crate::MailApp;
use crate::ribbon::{Menu, Tab};
use mailcraft_engine::cmd::kept_here::{LATER, ORDERED, OUTLOOK_FAVORITES, OWN_CALENDARS, SHADED, SUBSCRIBED, V018_REFUSED, V019_REFUSED};
use serde_json::{Value, json};

/// The windows of Send Later, Delay Delivery, Change Send Time, the reminders and a subscription (`ui.dialog`'s names).
const DIALOGS: [&str; 6] = ["sendLater", "delay", "sendTime", "addReminder", "followUpDate", "subscribe"];

/// Whether the window offers Send Later, Delay Delivery and the follow-up reminders: where what it keeps stays (not a hosting
/// page's tab).
pub(crate) fn offered(app: &MailApp) -> bool {
    app.session.keeps_local
}

/// Upstream's commands about calendars subscribed to on the web that have nothing to act on where none can be subscribed to:
/// unsubscribing from one, and a host's look at them (which calendars are due, and what it brought). They are not refused (an
/// unsubscribe has no calendar to name, the others nothing to do), only left out of Search Commands.
pub(crate) const SUBSCRIPTION_LEFTOVERS: [&str; 3] = ["calendar.unsubscribe", "sync.subscriptionRequest", "sync.applySubscription"];

/// This fork's commands that only a hosting page's code runs: what the mailbox's server keeps of « Plus tard » and of the Inbox's
/// tabs, and what it answered. Nobody does them by hand, and their names read like things one does (« Mettre en Plus tard » beside
/// « Plus tard »): never in Search Commands, wherever the window is.
pub(crate) const HOST_PLUMBING: [&str; 7] = [
    "mail.setSnoozes",
    "mail.snoozeAnswered",
    "mail.setStreams",
    "mail.offerStreamCorrection",
    "mail.streamCorrected",
    // (What a JMAP book's contacts made, changed or deleted here are to its server, and what it answered: the host's side.)
    "sync.bookChanges",
    "sync.applyBookChanges",
];

/// Upstream's commands that do nothing without what nobody types into a search box: picked there, each answered in English that a
/// parameter is missing (« `name` (string) is required »). Left out of Search Commands in a hosting page's tab, which has the button,
/// the menu or the window that runs each with what it takes; what has a page or a window to open opens it ([`opens`]).
/// `nothing_search_commands_offers_in_a_hosting_pages_tab_asks_for_a_parameter` runs all that is listed and refuses a new one.
// //// Neoffice — first upstream's of v0.15.0 (the spelling menu's and the Picture size strip's) and of v0.18.0 (the address strip's
// //// Neoffice — Remove), then the 97 others that test found on 0.19.0.
pub(crate) const WANT_PARAMS: [&str; 100] = [
    // A place in the text and the words or the size put there, a picture, an address: the editor, its menus and its strips run them.
    "compose.replaceText",
    "compose.picture.set",
    "compose.picture.replace",
    "compose.removeRecipients",
    "compose.select",
    "compose.type",
    "compose.setTableCell",
    "compose.addTableRow",
    "compose.addTableColumn",
    "compose.removeAttachment",
    "compose.signatureAsText",
    "format.size",
    "format.color",
    "format.highlight",
    "format.font",
    // A file or a picture of the message, a folder, a category, a reaction: the message's own buttons and menus.
    "mail.categorize",
    "mail.openAttachment",
    "mail.saveAttachment",
    "mail.savePicture",
    "mail.removeAttachment",
    "mail.react",
    "mail.cancelSend",
    "mail.correctStream",
    "search.openServerResult",
    "folder.select",
    "folder.move",
    // Which way, how many, whose: the menus of the View tab and over the lists.
    "view.readingPane",
    "view.navigationBar",
    "view.gathered",
    "view.sort",
    "view.filter",
    "view.previewLines",
    "view.taskFilter",
    "view.taskAccount",
    "view.peopleAccount",
    "view.days",
    "view.timeScale",
    "view.frontCalendar",
    "people.search",
    "people.arrange",
    "tasks.arrange",
    "tasks.categorize",
    // An event's answer, time or look, and which calendar: the event's window and the list of calendars.
    "calendar.move",
    "calendar.respond",
    "calendar.showAs",
    "calendar.reminder",
    "calendar.categorize",
    "calendar.importance",
    "calendar.responseOptions",
    "calendar.removeCalendar",
    "calendar.showCalendar",
    "calendar.showOnly",
    "calendar.color",
    // The rest of what the page or the window of [`opens`] does, which Search Commands finds once: under its own name.
    "rules.edit",
    "rules.remove",
    "rules.enable",
    "rules.fromMessage",
    "rules.move",
    "rules.keepOnServer",
    "category.rename",
    "category.remove",
    "junk.remove",
    // A mailbox's own settings, which its site keeps.
    "account.forgetEwsCertificate",
    "account.move",
    "account.offlineSize",
    "account.senderAddresses",
    "account.setSenderAddresses",
    "account.davOff",
    // Greyed there for good, and with no window of their own: another kind of account's, or what would be gone at the next visit.
    "view.gmailCategories",
    "calendar.removeShared",
    "calendar.hideListedCopy",
    "account.addSharedMailbox",
    "account.removeSharedMailbox",
    "account.davSet",
    "keys.import",
    "keys.remove",
    // What a host tells a server and what came back: no person runs them.
    "sync.applyMailboxSettings",
    "sync.applyNotes",
    "sync.noteChanges",
    "sync.applyNoteChanges",
    "sync.ruleChanges",
    "sync.applyRuleChanges",
    "sync.applyRules",
    "sync.categoryChanges",
    "sync.applyCategoryChanges",
    "sync.categoryWrites",
    "sync.applyAutomaticReplies",
    "sync.applyGraph",
    "sync.applyGraphFetch",
    "sync.applyGraphSearch",
    "sync.applyJmap",
    "sync.applyJmapFetch",
    "sync.applyEws",
    "sync.applyEwsFetch",
    "sync.holdSends",
    "sync.applyBooks",
    "sync.applyDav",
    "sync.taskChanges",
    "sync.applyTaskChanges",
    "sync.applyTasks",
];

/// The page or the window that Search Commands opens for a command it finds and nobody can run from there: where what the command does
/// is done, by the name a person looks for. `None` for a command that runs as it is.
fn opens(id: &str) -> Option<(&'static str, Value)> {
    let page = |name: &str| ("ui.backstage", json!({"value": true, "page": name}));
    let window = |name: &str| ("ui.dialog", json!({"name": name}));
    Some(match id {
        "signature.set" => page("signatures"),
        "account.edit" => page("info"),
        "sync.waitBeforeSending" => page("options"),
        "rules.add" => window("rules"),
        "category.set" => window("categories"),
        "junk.add" => window("junkOptions"),
        // (As its key and the menu bar do: `keys::window_command`.)
        "view.search" => ("ui.focusSearch", json!({})),
        _ => return None,
    })
}

/// Run the command `id` picked in Search Commands: what it [`opens`] where it has a parameter to ask for; Cut, Copy and Paste of the
/// message being written by the clipboard, as the ribbon's buttons do (bare, Paste asked for the text to paste).
pub(crate) fn run_found(app: &mut MailApp, ctx: &egui::Context, id: &str) -> Result<Value, String> {
    if crate::text_menu::compose_clipboard(app, ctx, id) {
        return Ok(json!({"pending": id}));
    }
    match opens(id) {
        Some((command, params)) => app.run(command, params),
        None => app.run(id, json!({})),
    }
}

/// Upstream's commands of v0.17.0 to v0.18.0 that only a desktop's host runs (what it asks an Exchange, Zimbra or IMAP server,
/// and what came back): a hosting page hands over JMAP mailboxes alone, so they are left out of Search Commands there.
pub(crate) const V018_HOST_SIDE: [&str; 7] = [
    "sync.ewsDirectoryRequest",
    "sync.applyEwsDirectory",
    "sync.imapFetchRequest",
    "sync.applyImapFetch",
    "sync.zimbraRequest",
    "sync.applyZimbra",
    "sync.zimbraFetchRequest",
];

/// Upstream's commands of v0.19.0 that a hosting page's tab has nothing for: the mailbox file kept encrypted and its recovery key,
/// the unread count on macOS's Dock, signing out of Microsoft everywhere (no page hands over a Microsoft account), and removing the
/// program's data from this browser (it would leave the copy of the mail this fork keeps there: `data_removal.rs`).
pub(crate) const V019_NOT_HERE: [&str; 7] = [
    "ui.encryptMailbox",
    "ui.decryptMailbox",
    "ui.showRecoveryKey",
    "ui.encryptionLeftovers",
    "ui.dockBadge",
    "ui.endMicrosoftSessions",
    "ui.removeAllData",
];

/// Whether `id` is one of upstream's commands of v0.17.0 to v0.19.0 that a hosting page's tab refuses (`kept_here::V018_REFUSED`,
/// `kept_here::V019_REFUSED`).
fn refused_since_018(id: &str) -> bool {
    V018_REFUSED.iter().chain(V019_REFUSED).any(|(command, _)| *command == id)
}

/// Upstream's commands that do something for a Microsoft (or Exchange) account alone, which no page hands over: not refused (each
/// says there is none), only left out of Search Commands.
pub(crate) const MICROSOFT_ONLY: [&str; 3] = ["category.addToOutlook", "account.graphSwitch", "account.thinOffline"];

/// Upstream's commands of v0.16.0 that a hosting page's tab doesn't offer: contacts folders (#1917) and the spelling of its one US
/// English dictionary (#1797), which the engine refuses there (`kept_here`); All Accounts (#625), which the side menu's entries
/// run (side_menu.rs), one for each kind of folder, beside All Inboxes; and what a host is to tell a
/// server of upstream's contacts folders (`sync.contactChanges`, a host's side: none here); Replace Subject Text, which
/// only that spelling runs; an Exchange server account's online archive (#1818), which no page hands over; and the window's own
/// of the mailbox kept in the browser (GHSA-v5j8: Replace and Download the Stored Mailbox, which a hosting page's tab has none
/// of), of signatures read from a file (#1878: the page's are its site's) and of the spelling options and dictionary.
pub(crate) const V016_NOT_HERE: [&str; 17] = [
    "people.moveToFolder",
    "sync.contactChanges",
    "sync.applyContactChanges",
    "view.peopleFolder",
    "view.allAccounts",
    "review.spelling",
    "compose.replaceSubject",
    "account.archive.hide",
    "account.archive.show",
    "ui.replaceStoredMailbox",
    "ui.downloadStoredMailbox",
    "ui.signatureFile",
    "ui.chooseSignatureFile",
    "ui.spelling",
    "ui.dictionary.add",
    "ui.dictionary.ignore",
    "ui.dictionary.remove",
];

/// Whether Search Commands leaves `id` out: one of their commands, in a tab that doesn't offer them; or a hosting page's own.
pub(crate) fn hidden(app: &MailApp, id: &str) -> bool {
    let lists = [
        LATER,
        SUBSCRIBED,
        ORDERED,
        OWN_CALENDARS,
        OUTLOOK_FAVORITES,
        &SUBSCRIPTION_LEFTOVERS[..],
        &WANT_PARAMS[..],
        &MICROSOFT_ONLY[..],
        &V016_NOT_HERE[..],
        &V018_HOST_SIDE[..],
        &V019_NOT_HERE[..],
    ];
    // //// Neoffice — (and `V018_REFUSED`, upstream's v0.18.0.)
    let kept_here = lists.iter().any(|list| list.contains(&id)) || id == SHADED || id == "account.remove" || refused_since_018(id);
    // //// Neoffice — (Snooze asks for its time in the window of « Plus tard », which a mailbox's server has to keep: none there, no Snooze.)
    let no_time = id == "mail.snooze" && crate::snooze_hosted::search_label(app, id).is_none();
    // //// Neoffice — one entry for File › Signatures, « Signatures », which opens the page ([`opens`]): the others work on the signature open there.
    let on_its_page = id.starts_with("signature.") && id != "signature.set";
    HOST_PLUMBING.contains(&id) || !offered(app) && (kept_here || no_time || on_its_page)
}

/// Whether the window `name` (`ui.dialog`) doesn't open: one of theirs, in a tab that doesn't offer them.
pub(crate) fn dialog_hidden(app: &MailApp, name: &str) -> bool {
    !offered(app) && DIALOGS.contains(&name)
}

/// Delay Delivery, the Follow Up of the message being written and Shade Rows taken out of `tab` where the window doesn't offer them
/// (the Follow Up of a message read stays: its flags are the server's; its Add Reminder is left out, `ribbon::follow_up_items`),
/// and Spelling where the host has no dictionary.
pub(crate) fn ribbon(app: &MailApp, tab: &mut Tab) {
    if offered(app) {
        return;
    }
    // //// Neoffice — a group that loses all it held (Options › Encrypt) goes with it.
    tab.groups.retain_mut(|group| {
        let held = group.items.len();
        group.items.retain(|item| {
            // //// Neoffice — (and upstream's v0.16.0 commands it doesn't offer, `V016_NOT_HERE`: Move to Contacts Folder; and
            // //// Neoffice — v0.18.0's, `V018_REFUSED`: Sign, Encrypt, Request a Delivery Receipt.)
            item.command.as_ref().is_none_or(|(id, _)| !LATER.contains(id) && *id != SHADED && !V016_NOT_HERE.contains(id) && !refused_since_018(id))
                && item.menu != Some(Menu::ComposeFollowUp)
                && (item.menu != Some(Menu::Spelling) || app.services.spelling.is_some())
        });
        held == 0 || !group.items.is_empty()
    });
}

#[cfg(test)]
#[path = "host_later_tests.rs"]
mod tests;
