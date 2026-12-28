// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the Blocked Senders sort what arrives in a JMAP account.

//! The Blocked Senders of a JMAP account's mailbox sort its mail ([`Mailbox::sort_junk`]). Upstream sorts what an IMAP or a
//! Microsoft run brings once the folder was read whole, and « never a first download »; the fork's JMAP run ([`super::jmap_mail`])
//! sorted nothing: a blocked sender's next message lay in the Inbox. And a tab of a hosting page is new at every visit: what came
//! while it was closed comes as a first download.
//!
//! So what is sorted is told by the message, not by the run: unread, in the Inbox, received in the last [`DAYS`] days. What was read
//! stays where it is, as does older mail. The move goes up with the next run, as one the person makes.
//!
//! - After a run, among the messages it brought ([`after_run`]): one the server would not move is not tried at every run.
//! - When the lists come from the server, which may be after the mail ([`after_lists`]).
//!
//! The Safe Senders take nothing out of Junk E-mail here: a listed message comes without its `Authentication-Results`, and its
//! `From:` is the sender's word.

use std::collections::HashSet;

use mailcraft_model::time::Timestamp;
use mailcraft_model::{FolderKind, Id, JunkList, Mailbox};

/// How many days back an unread message of a blocked sender is taken out of the Inbox: those the new senders' cards look at.
pub const DAYS: i64 = 14;

/// The messages in the Inbox of `account`, to tell those a run brings ([`after_run`]).
pub fn in_inbox(mb: &Mailbox, account: Id) -> HashSet<Id> {
    mb.folder_of_kind(account, FolderKind::Inbox).map(|inbox| mb.messages_in(inbox).map(|m| m.id).collect()).unwrap_or_default()
}

/// Sort what a run brought into the Inbox of `account`, which had the messages `before`. How many went to Junk E-mail.
pub fn after_run(mb: &mut Mailbox, account: Id, before: &HashSet<Id>, now: Timestamp) -> usize {
    sort(mb, account, now, |id| !before.contains(&id))
}

/// Sort the Inbox of `account` by lists that have just come. How many messages went to Junk E-mail.
pub fn after_lists(mb: &mut Mailbox, account: Id, now: Timestamp) -> usize {
    sort(mb, account, now, |_| true)
}

fn sort(mb: &mut Mailbox, account: Id, now: Timestamp, wanted: impl Fn(Id) -> bool) -> usize {
    let (Some(inbox), Some(junk)) = (mb.folder_of_kind(account, FolderKind::Inbox), mb.folder_of_kind(account, FolderKind::Junk)) else {
        return 0;
    };
    let Some(lists) = mb.junk_lists(account).filter(|lists| !lists.blocked.is_empty()) else { return 0 };
    let since = now.saturating_sub(DAYS * 86_400);
    let blocked: Vec<Id> = mb
        .messages_in(inbox)
        .filter(|m| !m.read && !m.draft && m.received >= since && wanted(m.id))
        .filter(|m| lists.verdict(&m.from.email) == Some(JunkList::Blocked))
        .map(|m| m.id)
        .collect();
    // (A server that has no such folder: the message stays, as Block Sender leaves it.)
    blocked.into_iter().filter(|id| !mb.stays_out_of(*id, junk) && mb.sort_junk(*id)).count()
}
