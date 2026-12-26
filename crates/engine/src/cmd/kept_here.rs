// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent)
//! What a session that keeps nothing of its own between visits ([`Session::keeps_local`] false: a hosting page's tab)
//! refuses, because it would be gone at the next visit: what lives on this computer alone.
//!
//! - **Tasks** are kept on this computer only: such a session doesn't offer them at all (`view.tasks`, the module bar,
//!   `tasks.new`, Add to Tasks), as the old base hid Notes for the same reason ([`tasks_refusal`]).
//! - **Importing** a file puts its messages, events, tasks and contacts here, where nothing stays ([`import_refusal`]).
//! - **Public keys and certificates** (File › Options › Security, `keys.import`, `keys.remove`) are kept in the mailbox, where nothing
//!   stays between visits, and the keys of a contact's card are a card's, which a server's address book doesn't keep ([`keys_refusal`]).
//! - **A contact's categories and whether it is a favourite** are this computer's, whichever book the contact is in
//!   ([`marks_refusal`]).
//!
//! - **Send Later, Delay Delivery and follow-up reminders** (upstream's #950 and #948): the message waits in the Outbox of this
//!   computer and the reminder rings here, so neither goes nor rings once the tab is closed ([`later_refusal`]); and a reminder
//!   "if nobody replies" would be a second way beside Nora's follow-up, which the mailbox's server keeps. Undo Send stays: its
//!   wait is seconds, in the tab that is open.
//! - **Calendars subscribed to on the web** (upstream's #209): the subscription is kept in the mailbox, and only a host that
//!   reaches the web updates it; the browser build has none, so it would never be updated and be gone at the next visit
//!   ([`subscription_refusal`]). Unsubscribing stays.
//! - **The order of folders and of Favorites** (upstream's #1514): "kept on this computer", never sent to a server, so it would
//!   be lost at the next visit ([`order_refusal`]). The folders stay where the pane puts them, « Plus tard » right after Drafts.
//! - **A rule's desktop alert, a due day for the flag a rule sets, and a copy a rule makes of a JMAP account's mail** (upstream's
//!   #566, [`rule_refusal`]). The rules themselves are kept by the hosting page's server (`kept.rs` of the browser build), and
//!   run when the person runs them: a JMAP run puts no new mail through them, so an alert "as it arrives" would never ring; a
//!   flag's due date is not the server's to keep ([`due_refusal`]); and a JMAP server keeps a message in one mailbox, so a
//!   copy would be a message only this tab has ([`mailcraft_model::COPY_JMAP`], wherever the account is kept).
//! - **Shaded rows** (upstream's #1657): the list of such a tab is the design system's (variant D), which has no bands, and the
//!   choice would be lost at the next visit ([`own_list_refusal`]).
//!
//! - **A calendar of the mailbox's own** (« On this computer »: Add Calendar, Move to the Account's Calendar): the calendars of
//!   such a tab are its servers' ([`own_calendar_refusal`], `hosted_calendar`).
//! - **The Favorites of a Microsoft account** ([`outlook_favorites_refusal`]): no page hands one over. The person's own stay.
//! - **Removing a mailbox** ([`account_removal_refusal`]): the page hands it over again at the next visit.
//! - **Another mailbox in place of the page's** (File › New Mailbox, Sample Mailbox, Open Mailbox File: [`mailbox_file_refusal`]):
//!   it would take the place of the mailboxes the page handed over, and of what of them waits to go up, until the next visit.
//! - **Work Offline** ([`offline_refusal`]): what is sent waits in the tab's Outbox, gone when the tab is closed. Turning it
//!   off stays.
//!
//! The reasons are fixed words, which a greyed control says on hover too; the window reads them in its own language.

use mailcraft_model::{Action, Rule};

use crate::Session;

/// Why Tasks are not offered: they are kept on this computer only.
pub const NO_TASKS_HERE: &str = "This page keeps no tasks: they would be gone at the next visit";
/// Why nothing is imported: what a file brings is kept on this computer only.
pub const NO_IMPORT_HERE: &str = "This page keeps nothing of its own between visits: what is imported would be gone at the next one";
/// Why a contact's categories and whether it is a favourite can't be set: they are kept on this computer only.
pub const NO_MARKS_HERE: &str = "This page keeps no categories or favorites: they would be gone at the next visit";

/// Why a problem isn't reported to MailCraft's makers from such a page: it is a hosting page's, whose people tell theirs to whoever runs it.
pub const NO_SUPPORT_HERE: &str = "This page reports problems to the people who run it, not to MailCraft's makers";

/// Why Public keys are not imported or removed: they are kept in the mailbox, which a hosting page's tab doesn't keep.
pub const NO_KEYS_HERE: &str = "This page keeps no certificates or keys: they would be gone at the next visit";

/// Whether Tasks are offered: where what is made here is kept.
pub fn tasks_offered(s: &Session) -> bool {
    s.keeps_local
}

/// Why Tasks are not offered, when they aren't.
pub fn tasks_refusal(s: &Session) -> Option<&'static str> {
    (!tasks_offered(s)).then_some(NO_TASKS_HERE)
}

/// Why a file is not imported, when it isn't.
pub fn import_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(NO_IMPORT_HERE)
}

/// Why Feedback and Get Support, which open MailCraft's own issue tracker, and Report a Problem, which starts a report to its makers,
/// are not offered, when they aren't: the session is a hosting page's tab (it keeps nothing of its own).
pub fn support_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(NO_SUPPORT_HERE)
}

/// Why Public keys can't be imported or removed, when they can't.
pub fn keys_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(NO_KEYS_HERE)
}

/// Why Send Later, Delay Delivery and the follow-up reminders are not offered: they wait on this computer alone.
pub const NO_LATER_HERE: &str =
    "This page keeps nothing of its own: a message to send later, or a reminder, would wait in this tab and neither go nor ring once it is closed";

/// Upstream's commands of Send Later and Delay Delivery (#950) and of follow-up reminders (#948): what they keep waits on this
/// computer. Undo Send (`compose.undoSend`, `sync.waitBeforeSending`) and Cancel Send (`mail.cancelSend`) are not among them.
pub const LATER: &[&str] = &[
    "compose.sendLater",
    "compose.delay",
    "mail.setSendTime",
    "compose.followUp",
    "mail.reminder",
    "mail.clearReminder",
    "mail.settleReminders",
    "mail.dueReminders",
    "mail.dismissReminder",
    "mail.postponeReminder",
];

/// Why Send Later, Delay Delivery and the follow-up reminders are not offered, when they aren't.
pub fn later_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(NO_LATER_HERE)
}

/// Why no calendar is subscribed to on the web: it would not be updated here, and would be gone at the next visit.
pub const NO_SUBSCRIPTIONS_HERE: &str =
    "This page keeps nothing of its own: a calendar subscribed to here would not be updated and would be gone at the next visit";

/// Upstream's commands that subscribe to a calendar on the web or keep one up to date (#209). Unsubscribing is not among them.
pub const SUBSCRIBED: &[&str] = &["calendar.subscribe", "calendar.refreshSubscribed", "calendar.subscriptionSettings"];

/// Why no calendar is subscribed to on the web, when none is.
pub fn subscription_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(NO_SUBSCRIPTIONS_HERE)
}

/// Why the order of folders and of Favorites isn't the person's to choose: it is kept on this computer alone.
pub const NO_ORDER_HERE: &str = "This page keeps no order of folders: it would be lost at the next visit";

/// Upstream's commands that put a folder, or one of the Favorites, in another place (#1514).
pub const ORDERED: &[&str] = &["folder.reorder", "folder.reorderFavorite"];

/// Why folders and Favorites aren't put in another order, when they aren't.
pub fn order_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(NO_ORDER_HERE)
}

/// Why every other row isn't shaded: the list of a hosting page's tab is the design system's, which has no bands.
pub const OWN_LIST: &str = "This page's message list has a look of its own";

/// Upstream's command that shades every other row of its list (#1657).
pub const SHADED: &str = "view.shadeRows";

/// Why the rows of the list aren't shaded, when they aren't.
pub fn own_list_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(OWN_LIST)
}

/// Why a rule shows no desktop alert: a hosting page's rules run when the person runs them.
pub const NO_RULE_ALERT_HERE: &str = "This page's rules run when you run them, not as mail arrives: a rule shows no desktop alert here";

/// Why the rule `r` can't be made here, when it can't: it shows a desktop alert or flags with a due day in a hosting page's tab,
/// or copies the mail of a JMAP account, or into one.
pub fn rule_refusal(s: &Session, r: &Rule) -> Option<&'static str> {
    if r.alert && !s.keeps_local {
        return Some(NO_RULE_ALERT_HERE);
    }
    r.actions.iter().find_map(|a| match a {
        Action::FlagFor(_) => due_refusal(s),
        Action::CopyTo(folder) => {
            let into = s.mailbox.folder(*folder).map_or(0, |f| f.account);
            (s.mailbox.is_jmap(r.account) || s.mailbox.is_jmap(into)).then_some(mailcraft_model::COPY_JMAP)
        }
        _ => None,
    })
}

/// Why a hosting page's tab makes no calendar of its own, and moves nothing from one.
pub const NO_OWN_CALENDAR: &str = "This page keeps no calendar of its own: the calendars here are those of your mailboxes' servers";

/// Upstream's commands about calendars of the mailbox's own (`hosted_calendar`).
pub const OWN_CALENDARS: &[&str] = &["calendar.addCalendar", "calendar.moveToAccount"];

/// Why no calendar of the mailbox's own is made, or emptied, when none is.
pub fn own_calendar_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(NO_OWN_CALENDAR)
}

/// Why the Favorites aren't Outlook's: they follow a Microsoft account's, and a hosting page hands none over.
pub const NO_OUTLOOK_HERE: &str = "This page's Favorites are your own";

/// Upstream's commands about the Favorites of a Microsoft account. Adding a folder to the Favorites and taking it out stay.
pub const OUTLOOK_FAVORITES: &[&str] = &["view.favorites", "sync.applyFavorites"];

/// Why the Favorites don't follow Outlook's, when they don't.
pub fn outlook_favorites_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(NO_OUTLOOK_HERE)
}

/// Why a mailbox isn't removed here: its site hands it over at every visit, so it would be back at the next one.
pub const NO_REMOVAL_HERE: &str = "This page's mailboxes come from the site that opened them: remove one there";

/// Why a mailbox isn't removed, when it isn't.
pub fn account_removal_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(NO_REMOVAL_HERE)
}

/// Why no other mailbox is opened or started here: it would take the place of the page's own until the next visit.
pub const NO_MAILBOX_FILE_HERE: &str = "This page shows the mailboxes its site hands over: another one would take their place until the next visit";

/// Why File › New Mailbox, Sample Mailbox and Open Mailbox File are not offered, when they aren't (red on 01.12.2026: offered, and
/// they replaced what the page had handed over, with the drafts that had not gone up yet).
pub fn mailbox_file_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(NO_MAILBOX_FILE_HERE)
}

/// Why Work Offline isn't turned on here: what is sent would wait in the tab and be gone when it is closed.
pub const NO_OFFLINE_HERE: &str = "This page works online: a message sent offline would wait in the tab and be gone when it is closed";

/// Why Work Offline isn't turned on, when it isn't: in a tab that keeps nothing, and that is online (turning it off stays).
pub fn offline_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local && !s.prefs.offline).then_some(NO_OFFLINE_HERE)
}

/// Why upstream's contacts folders (#1917) aren't offered: a hosting page's contacts are those of its mailboxes' address books, which
/// the fork's run keeps (`remote_contacts`). Moving one would offer a folder of this computer, which keeps nothing between visits.
pub const NO_FOLDERS_HERE: &str = "This page's contacts are those of your mailboxes' address books, where each one stays";

/// Upstream's commands of contacts folders (#1917): moving contacts between them, and People showing one of them alone.
pub const CONTACT_FOLDERS: &[&str] = &["people.moveToFolder", "view.peopleFolder"];

/// Why upstream's All Accounts (#625) isn't offered: a hosting page's Inboxes are listed together in « Toutes les boîtes »
/// (`view.allInboxes`), first of its Favorites and in the page's own menu, and each mailbox's other folders are its own.
pub const NO_ALL_ACCOUNTS_HERE: &str = "This page lists your Inboxes together in All Inboxes";

/// Upstream's command that lists every account's folder of a kind together (#625).
pub const ALL_ACCOUNTS: &str = "view.allAccounts";

/// Why upstream's spelling (#1797) isn't offered: its one dictionary is US English, and a hosting page's people write in their
/// own language, which the browser checks as they type.
pub const NO_SPELLING_HERE: &str = "This page has no dictionary of your language: your browser checks your spelling as you type";

/// Upstream's command that walks the spelling of the message being written (F7).
pub const SPELLING: &str = "review.spelling";

/// The longest wait before sending a hosting page's tab offers (Undo Send, #1799): a message waits in the tab, and one that
/// waited longer would be held there, unsaid, if the tab were closed meanwhile.
pub const HOSTED_MOST_WAIT: u8 = 30;

/// Why a longer wait before sending isn't offered, where it isn't.
pub const NO_LONG_WAIT_HERE: &str =
    "This page waits at most 30 seconds before sending: a message waiting longer would stay in this tab if it were closed";

/// Why a wait of `seconds` before sending isn't offered, when it isn't: longer than [`HOSTED_MOST_WAIT`] in a hosting page's tab.
pub fn wait_refusal(s: &Session, seconds: u8) -> Option<&'static str> {
    (!s.keeps_local && seconds > HOSTED_MOST_WAIT).then_some(NO_LONG_WAIT_HERE)
}

/// Why a message is neither signed nor encrypted here: the certificates and keys are kept in the mailbox, which a hosting page's tab
/// doesn't keep, and the mailbox server's run sends a message as it is written.
pub const NO_PROTECTION_HERE: &str = "This page signs and encrypts no mail: its certificates and keys would be gone at the next visit";

/// Why no delivery receipt is asked for here: the mailbox server's run asks for none.
pub const NO_RECEIPT_HERE: &str = "This page's mail server asks for no delivery receipt";

/// Why a search isn't saved in Favorites here: it is kept in the mailbox, which a hosting page's tab doesn't keep.
pub const NO_SAVED_SEARCHES_HERE: &str = "This page keeps no saved searches: they would be gone at the next visit";

/// Why no sign-in application is set here: the mailboxes come from the site that opened them.
pub const NO_SIGN_IN_HERE: &str = "This page's mailboxes come from the site that opened them: their sign-in is set there";

/// Why no default account is chosen here: the choice is kept in the mailbox, which a hosting page's tab doesn't keep.
pub const NO_DEFAULT_HERE: &str = "This page keeps no default account: the choice would be gone at the next visit";

/// Why File › Options' start view (#1400) isn't taken: a hosting page's tab opens on what its page asks for.
pub const NO_START_HERE: &str = "This page opens on what its site asks for: the start view can't be chosen here";

// //// Neoffice — upstream's commands of v0.17.0 to v0.18.0 a hosting page's tab doesn't offer, each with why: signing and
// //// Neoffice — encrypting (S/MIME, OpenPGP), delivery receipts, saved searches, the list in columns and groups that collapse
// //// Neoffice — (its list is the design system's, with Principal's own rows), the To-Do List (no tasks here), the sign-in
// //// Neoffice — applications of a provider, and the default account.
pub const V018_REFUSED: &[(&str, &str)] = &[
    ("compose.sign", NO_PROTECTION_HERE),
    ("compose.encrypt", NO_PROTECTION_HERE),
    ("account.setSigning", NO_PROTECTION_HERE),
    ("account.setEncryption", NO_PROTECTION_HERE),
    ("mail.decryptAgain", NO_PROTECTION_HERE),
    ("compose.deliveryReceipt", NO_RECEIPT_HERE),
    ("search.favorite", NO_SAVED_SEARCHES_HERE),
    ("search.unfavorite", NO_SAVED_SEARCHES_HERE),
    ("view.columns", OWN_LIST),
    ("view.collapseGroup", OWN_LIST),
    ("view.expandGroup", OWN_LIST),
    ("view.collapseAllGroups", OWN_LIST),
    ("view.expandAllGroups", OWN_LIST),
    ("view.todoList", NO_TASKS_HERE),
    ("account.oauthDefaults", NO_SIGN_IN_HERE),
    ("account.oauthRestoreDefaults", NO_SIGN_IN_HERE),
    ("account.setDefault", NO_DEFAULT_HERE),
];

/// Why the mailbox isn't kept encrypted here: there is no mailbox file, the messages stay on their server.
pub const NO_ENCRYPTION_HERE: &str = "This page keeps no mailbox on this computer to encrypt: your messages stay on their server";

/// Why upstream's Folders view (#2727) isn't offered: the folders are in the page's own menu.
pub const NO_FOLDERS_VIEW_HERE: &str = "This page lists your folders in its own menu";

// //// Neoffice — upstream's commands of v0.19.0 a hosting page's tab doesn't offer, each with why: the mailbox kept encrypted
// //// Neoffice — (there is no mailbox file), the Folders view, and unread messages marked by a bar (the list is the design system's).
pub const V019_REFUSED: &[(&str, &str)] =
    &[("file.encryption", NO_ENCRYPTION_HERE), ("view.folders", NO_FOLDERS_VIEW_HERE), ("view.highlightUnread", OWN_LIST)];

/// Why the command `id` is refused whoever asks (a script, an agent, a call that names its messages), when it is one of [`LATER`],
/// [`SUBSCRIBED`], [`ORDERED`], [`OWN_CALENDARS`] or [`OUTLOOK_FAVORITES`], [`SHADED`], or removes an account; or, since upstream's
/// v0.16.0, one of [`CONTACT_FOLDERS`], [`ALL_ACCOUNTS`] or [`SPELLING`]; since v0.18.0, one of [`V018_REFUSED`]; since v0.19.0, one of [`V019_REFUSED`].
pub fn later_refusal_of(s: &Session, id: &str) -> Option<&'static str> {
    if s.keeps_local {
        return None;
    }
    if let Some((_, why)) = V018_REFUSED.iter().chain(V019_REFUSED).find(|(command, _)| *command == id) {
        return Some(why);
    }
    if CONTACT_FOLDERS.contains(&id) {
        return Some(NO_FOLDERS_HERE);
    }
    if id == ALL_ACCOUNTS {
        return Some(NO_ALL_ACCOUNTS_HERE);
    }
    if id == SPELLING {
        return Some(NO_SPELLING_HERE);
    }
    if LATER.contains(&id) {
        later_refusal(s)
    } else if SUBSCRIBED.contains(&id) {
        subscription_refusal(s)
    } else if ORDERED.contains(&id) {
        order_refusal(s)
    } else if id == SHADED {
        own_list_refusal(s)
    } else if OWN_CALENDARS.contains(&id) {
        own_calendar_refusal(s)
    } else if OUTLOOK_FAVORITES.contains(&id) {
        outlook_favorites_refusal(s)
    } else if id == "account.remove" {
        account_removal_refusal(s)
    } else {
        None
    }
}

/// [`later_refusal`], then upstream's own condition: a message being written.
pub(crate) fn later_while_writing(s: &Session) -> Option<&'static str> {
    later_refusal(s).or_else(|| super::needs_compose(s))
}

/// [`later_refusal`], then upstream's own condition: a selected message.
pub(crate) fn later_on_messages(s: &Session) -> Option<&'static str> {
    later_refusal(s).or_else(|| super::needs_message(s))
}

/// Why a contact's categories and whether it is a favourite can't be set, when they can't.
pub fn marks_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(NO_MARKS_HERE)
}

/// Why a flag isn't given a due date: a JMAP server keeps a message's flag (`$flagged`) and nothing of its date, which the tab
/// would lose at the next visit. A flag without a date is set everywhere.
pub const NO_DUE_HERE: &str = "This page keeps no due date for a flag: its server keeps the flag alone, and the date would be gone at the next visit";

/// Why a flag isn't given a due date, when it isn't: a hosting page's tab.
pub fn due_refusal(s: &Session) -> Option<&'static str> {
    (!s.keeps_local).then_some(NO_DUE_HERE)
}

/// Why « Toutes les boîtes » and « Afficher les traités » are not offered: the list of a hosting page's tab has them (variant D),
/// the program that keeps its mail keeps upstream's list.
pub const HOSTED_ONLY: &str = "This view is offered in NeoMail only";

/// Why a view of the hosted list is not offered, when it isn't: the session keeps its mail.
pub fn hosted_refusal(s: &Session) -> Option<&'static str> {
    s.keeps_local.then_some(HOSTED_ONLY)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Wednesday 2026-10-14 16:00 UTC.
    const NOW: i64 = 1_791_993_600;

    fn sample(keeps_local: bool) -> Session {
        let mut s = Session::at(crate::sample::mailbox(NOW, 0), NOW, 0);
        s.keeps_local = keeps_local;
        s
    }

    #[test]
    fn tasks_are_not_offered_in_a_tab_that_keeps_nothing() {
        let mut s = sample(false);
        // Not in front, not made, not made of a message; and the key does nothing.
        let refused = s.run("view.tasks", &json!({})).unwrap_err().to_string();
        assert!(refused.contains(NO_TASKS_HERE), "{refused}");
        assert_ne!(s.view.module, crate::Module::Tasks);
        let before = s.mailbox.tasks.len();
        assert!(s.run("tasks.new", &json!({"title": "Water the plants"})).unwrap_err().to_string().contains(NO_TASKS_HERE));
        let message = s.mailbox.messages.keys().next().copied().unwrap();
        assert!(s.run("tasks.fromMessage", &json!({"id": message})).unwrap_err().to_string().contains(NO_TASKS_HERE));
        assert_eq!((s.mailbox.tasks.len(), s.view.module == crate::Module::Tasks), (before, false));
        for id in ["view.tasks", "tasks.new"] {
            assert_eq!(s.registry.get(id).and_then(|spec| (spec.enabled)(&s)), Some(NO_TASKS_HERE), "{id}");
        }
        // The other modules open as ever.
        for id in ["view.mail", "view.calendar", "view.people"] {
            s.run(id, &json!({})).unwrap();
        }
    }

    #[test]
    fn feedback_and_get_support_open_no_tracker_in_a_tab_that_keeps_nothing() {
        let mut s = sample(false);
        for id in ["help.feedback", "help.support"] {
            let refused = s.run(id, &json!({})).unwrap_err().to_string();
            assert!(refused.contains(NO_SUPPORT_HERE), "{id}: {refused}");
            assert_eq!(s.registry.get(id).and_then(|spec| (spec.enabled)(&s)), Some(NO_SUPPORT_HERE), "{id}");
        }
        // The pages that only say what MailCraft is stay (What's New is Neoffice's there), and a session that keeps its own offers all.
        for id in ["help.help", "help.training", "help.whatsNew"] {
            assert!(s.run(id, &json!({})).is_ok(), "{id}");
        }
        let mut open = sample(true);
        for id in ["help.feedback", "help.support"] {
            assert!(open.run(id, &json!({})).is_ok(), "{id}");
        }
    }

    #[test]
    fn no_other_mailbox_takes_the_place_of_the_pages_and_work_offline_is_not_turned_on_in_a_tab_that_keeps_nothing() {
        // Red on 01.12.2026: File › Open & Export offered them, and Work Offline would keep what is sent in the tab.
        let mut s = sample(false);
        let accounts = s.mailbox.accounts.len();
        for (id, params) in
            [("file.new", json!({})), ("file.new", json!({"sample": true})), ("file.open", json!({"name": "x.mailcraft", "data": ""}))]
        {
            let refused = s.run(id, &params).unwrap_err().to_string();
            assert!(refused.contains(NO_MAILBOX_FILE_HERE), "{id}: {refused}");
            assert_eq!(s.registry.get(id).and_then(|spec| (spec.enabled)(&s)), Some(NO_MAILBOX_FILE_HERE), "{id}");
        }
        assert_eq!(s.mailbox.accounts.len(), accounts, "what the page handed over stays");
        let refused = s.run("sync.offline", &json!({"value": true})).unwrap_err().to_string();
        assert!(refused.contains(NO_OFFLINE_HERE), "{refused}");
        assert!(!s.prefs.offline);
        // Offline already (a choice made before), it can be turned off.
        s.prefs.offline = true;
        assert_eq!(s.run("sync.offline", &json!({"value": false})).unwrap()["offline"], false);
        // A session that keeps its own offers all.
        let mut open = sample(true);
        assert!(open.run("sync.offline", &json!({"value": true})).is_ok());
        assert!(open.run("file.new", &json!({})).is_ok());
    }

    #[test]
    fn an_app_that_keeps_tasks_offers_them() {
        let mut s = sample(true);
        s.run("view.tasks", &json!({})).unwrap();
        assert_eq!(s.view.module, crate::Module::Tasks);
        assert!(s.run("tasks.new", &json!({"title": "Water the plants"})).is_ok());
        assert_eq!(tasks_refusal(&s), None);
    }

    #[test]
    fn a_contacts_categories_favourite_and_an_import_are_refused_where_nothing_is_kept() {
        let mut s = sample(false);
        let contact = s.mailbox.contacts.keys().next().copied().unwrap();
        s.sel.contact = Some(contact);
        for (id, params) in [("people.favorite", json!({"id": contact})), ("people.categorize", json!({"id": contact, "category": "Red category"}))] {
            assert!(s.run(id, &params).unwrap_err().to_string().contains(NO_MARKS_HERE), "{id}");
            assert_eq!(s.registry.get(id).and_then(|spec| (spec.enabled)(&s)), Some(NO_MARKS_HERE), "{id}");
        }
        let card = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Gus Hale\r\nEMAIL:gus@example.org\r\nEND:VCARD\r\n";
        let data = mailcraft_charset::base64::STANDARD.encode(card);
        let refused = s.run("file.import", &json!({"name": "gus.vcf", "data": data})).unwrap_err().to_string();
        assert!(refused.contains(NO_IMPORT_HERE), "{refused}");
        // Kept here, they go on as before.
        let mut s = sample(true);
        s.run("people.favorite", &json!({"id": contact})).unwrap();
        s.run("file.import", &json!({"name": "gus.vcf", "data": data})).unwrap();
        assert!(s.mailbox.contacts.values().any(|c| c.first == "Gus" || c.display_name == "Gus Hale" || c.name() == "Gus Hale"));
    }

    #[test]
    fn the_order_of_folders_and_favorites_and_shaded_rows_are_refused_whoever_asks() {
        let mut s = sample(false);
        let account = s.mailbox.accounts[0].id;
        let folders: Vec<u64> = (0..2)
            .map(|n| s.run("folder.new", &json!({"name": format!("Project {n}"), "account": account})).unwrap()["id"].as_u64().unwrap())
            .collect();
        for id in &folders {
            s.run("folder.favorite", &json!({"id": id, "value": true})).unwrap();
        }
        let places = |s: &Session| folders.iter().map(|id| s.mailbox.folder(*id).map(|f| (f.place, f.favorite_place))).collect::<Vec<_>>();
        let before = places(&s);
        for id in ORDERED {
            let refused = s.run(id, &json!({"id": folders[1], "before": folders[0]})).unwrap_err().to_string();
            assert!(refused.contains(NO_ORDER_HERE), "{id}: {refused}");
            assert_eq!(s.registry.get(id).and_then(|spec| (spec.enabled)(&s)), Some(NO_ORDER_HERE), "{id}");
        }
        assert_eq!(places(&s), before, "nothing was put elsewhere");
        let refused = s.run(SHADED, &json!({"value": true})).unwrap_err().to_string();
        assert!(refused.contains(OWN_LIST) && !s.prefs.shade_rows, "{refused}");
        // Kept here, they run as upstream has them.
        s.keeps_local = true;
        for id in ORDERED {
            s.run(id, &json!({"id": folders[1], "before": folders[0]})).unwrap();
        }
        s.run(SHADED, &json!({"value": true})).unwrap();
        assert!(s.prefs.shade_rows);
    }

    // //// Neoffice — upstream's commands of v0.17.0 to v0.18.0 a hosting page's tab doesn't offer (`V018_REFUSED`).
    #[test]
    fn upstreams_commands_of_v018_the_page_cant_hold_are_refused_whoever_asks() {
        let mut s = sample(false);
        // //// Neoffice — (and v0.19.0's, `V019_REFUSED`.)
        for (id, why) in V018_REFUSED.iter().chain(V019_REFUSED) {
            assert!(s.registry.get(id).is_some(), "{id} is a command");
            let refused = s.run(id, &json!({"id": 1, "account": 1, "value": true, "name": "x", "query": "y"})).unwrap_err().to_string();
            assert!(refused.contains(why), "{id}: {refused}");
        }
        // Folded groups (kept from a session that offered them) don't fold this page's list.
        let folder = s.view.folder;
        let group = s.rows().iter().find_map(|r| r.group.clone()).unwrap();
        s.prefs.collapsed_groups.entry(folder).or_default().insert(group);
        s.groups_changed();
        assert!(!s.groups_collapse() && s.rows().iter().all(|r| r.folded.is_none()));
        // A session that keeps its own offers them all.
        s.keeps_local = true;
        assert!(V018_REFUSED.iter().chain(V019_REFUSED).all(|(id, _)| later_refusal_of(&s, id).is_none()));
    }

    /// A rule in a hosting page's tab: what its server keeps and what runs when the person runs it, and nothing else. A desktop
    /// alert, a flag's due day and a copy of a JMAP account's mail are refused, by `rules.add` and nothing of the rule is made.
    #[test]
    fn a_rule_shows_no_alert_flags_no_day_and_copies_nothing_in_a_hosting_pages_tab() {
        let mut s = sample(false);
        s.jmap_runs = true;
        let jmap = json!({"email": "ada@example.org", "kind": "jmap", "jmap": {"session": "https://jmap.example.org/session", "bearer": true}});
        let account = s.run("account.add", &jmap).unwrap()["id"].as_u64().unwrap();
        let inbox = s.mailbox.folder_of_kind(account, mailcraft_model::FolderKind::Inbox).unwrap();
        let rules = s.mailbox.rules.len();
        let add = |s: &mut Session, actions: serde_json::Value, alert: bool| {
            let rule = json!({"name": "Bills", "account": account, "conditions": [{"type": "subjectContains", "value": "invoice"}],
                "exceptions": [{"type": "subjectContains", "value": "reminder"}], "actions": actions, "alert": alert});
            s.run("rules.add", &rule)
        };
        for (actions, alert, why) in [
            (json!([{"type": "markRead"}]), true, NO_RULE_ALERT_HERE),
            (json!([]), true, NO_RULE_ALERT_HERE),
            (json!([{"type": "flagFor", "value": "today"}]), false, NO_DUE_HERE),
            (json!([{"type": "copyTo", "value": inbox}]), false, mailcraft_model::COPY_JMAP),
        ] {
            let refused = add(&mut s, actions.clone(), alert).unwrap_err().to_string();
            assert!(refused.contains(why), "{actions} {alert}: {refused}");
        }
        assert_eq!(s.mailbox.rules.len(), rules, "nothing was made");
        add(&mut s, json!([{"type": "flag"}, {"type": "markRead"}, {"type": "clearCategories"}]), false).unwrap();
        // The program that keeps its mail: an alert and a day too, and no copy of a JMAP account's mail all the same.
        s.keeps_local = true;
        add(&mut s, json!([{"type": "flagFor", "value": "today"}]), true).unwrap();
        assert!(add(&mut s, json!([{"type": "copyTo", "value": inbox}]), false).unwrap_err().to_string().contains(mailcraft_model::COPY_JMAP));
    }
}
