// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the lists a hosting page's side menu gathers from every mailbox.
//! What the side menu of a hosting page's tab gathers from every mailbox of the person's, beside upstream's All Accounts
//! ([`crate::unified`], a folder of one kind of each): the flagged mail wherever it is filed, and what waits in each mailbox's
//! « Plus tard » folder, which is no folder of a kind. A view over the mailboxes' own folders, as All Accounts is: nothing is
//! copied, and what is done to a message is done in its own mailbox. It lasts while the folder it was opened on is in view, and is
//! not kept between sessions.

use mailcraft_model::{FlagStatus, FolderKind, Id, Message};

use crate::{Module, Session};

/// The most folders of one mailbox a run reads for the list in view.
const MAX_BESIDE: usize = 8;

/// A list gathered from every mailbox (`view.gathered`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gathered {
    /// The flagged messages, but those in Deleted Items and Junk Email.
    Flagged,
    /// What was put away for later.
    Snoozed,
}

impl Gathered {
    pub const ALL: [Gathered; 2] = [Gathered::Flagged, Gathered::Snoozed];

    pub fn code(self) -> &'static str {
        match self {
            Gathered::Flagged => "flagged",
            Gathered::Snoozed => "snoozed",
        }
    }

    pub fn parse(code: &str) -> Option<Gathered> {
        Gathered::ALL.into_iter().find(|g| g.code() == code)
    }
}

/// Every message of `mailbox` that is flagged is pinned, and no other ([`Session::one_pin`]).
pub fn pins_as_flags(mailbox: &mut mailcraft_model::Mailbox) {
    let apart = |m: &Message| m.pinned != (m.flag == FlagStatus::Flagged);
    let apart: Vec<Id> = mailbox.messages.values().filter(|m| apart(m)).map(|m| m.id).collect();
    for id in apart {
        if let Ok(m) = mailbox.message_mut(id) {
            m.pinned = !m.pinned;
        }
    }
}

impl Session {
    /// The gathered list in view, if one is.
    pub fn gathered(&self) -> Option<Gathered> {
        let (gathered, anchor) = self.view.gathered?;
        (self.view.module == Module::Mail && self.view.folder == anchor).then_some(gathered)
    }

    /// The folders `gathered` looks in.
    pub fn folders_of(&self, gathered: Gathered) -> Vec<Id> {
        match gathered {
            Gathered::Flagged => {
                let hidden: std::collections::HashSet<Id> = self
                    .mailbox
                    .folders
                    .iter()
                    .filter(|f| matches!(f.kind, FolderKind::Deleted | FolderKind::Junk))
                    .flat_map(|f| self.mailbox.subtree(f.id))
                    .collect();
                self.mailbox.folders.iter().map(|f| f.id).filter(|id| !hidden.contains(id)).collect()
            }
            Gathered::Snoozed => self.mailbox.accounts_in_order().into_iter().filter_map(|a| self.mailbox.snoozed_folder(a.id)).collect(),
        }
    }

    /// The folders the gathered list in view looks in, while one is.
    pub fn gathered_folders(&self) -> Option<Vec<Id>> {
        self.gathered().map(|gathered| self.folders_of(gathered))
    }

    /// The folders of `account` that a list of several mailboxes in view (upstream's All Accounts, or a gathered one) looks in, for a
    /// run of the account to read them as it reads the folder in view: for the flagged mail those that have some, at most
    /// [`MAX_BESIDE`].
    pub fn folders_beside(&self, account: Id) -> Vec<Id> {
        let of_account = |id: &Id| self.mailbox.folder(*id).is_some_and(|f| f.account == account);
        let mut folders: Vec<Id> = match (crate::unified::of(self), self.gathered()) {
            (Some(kind), _) => crate::unified::folders(&self.mailbox, kind),
            (None, Some(gathered)) => self.folders_of(gathered),
            (None, None) => return Vec::new(),
        };
        folders.retain(of_account);
        if self.gathered() == Some(Gathered::Flagged) {
            let flagged: std::collections::HashSet<Id> =
                self.mailbox.messages.values().filter(|m| m.flag == FlagStatus::Flagged).map(|m| m.folder).collect();
            folders.retain(|f| flagged.contains(f));
        }
        folders.truncate(MAX_BESIDE);
        folders
    }

    /// Whether the gathered list in view, if one is, has `m` (of a folder it looks in).
    pub(crate) fn gathers(&self, m: &Message) -> bool {
        self.gathered() != Some(Gathered::Flagged) || m.flag == FlagStatus::Flagged
    }

    /// One pin, as Spark has it: in a hosting page's tab a message pinned is a message flagged, which its server keeps (`$flagged`) and
    /// every device shows. What the list puts on top is made the same as the flag at the end of each command that changes the
    /// mailbox, a run's answer taken in among them.
    pub(crate) fn one_pin(&mut self) {
        if !self.keeps_local {
            pins_as_flags(&mut self.mailbox);
        }
    }

    /// The folder that stands in view for `gathered`: a « Plus tard » folder; for the flagged mail an Archive, else any folder that
    /// is no Inbox, so that what only an Inbox has (« Traité », « Prioritaire ») isn't offered over it.
    pub(crate) fn anchor_of(&self, gathered: Gathered) -> Option<Id> {
        let folders = self.folders_of(gathered);
        let kind = |id: &Id| self.mailbox.folder(*id).map(|f| f.kind);
        match gathered {
            Gathered::Snoozed => folders.first().copied(),
            Gathered::Flagged => folders
                .iter()
                .find(|f| kind(f) == Some(FolderKind::Archive))
                .or_else(|| folders.iter().find(|f| kind(f) != Some(FolderKind::Inbox)))
                .or_else(|| folders.first())
                .copied(),
        }
    }

    /// How many messages `gathered` lists.
    pub fn gathered_count(&mut self, gathered: Gathered) -> usize {
        match gathered {
            Gathered::Flagged => self.flagged_count(),
            Gathered::Snoozed => {
                let counts = self.folder_counts();
                self.folders_of(gathered).into_iter().map(|f| counts.total(f)).sum()
            }
        }
    }

    /// The flagged messages, counted once per change to the mailbox (the menu asks at every frame).
    fn flagged_count(&mut self) -> usize {
        let rev = self.rev();
        if let Some((at, n)) = self.flagged_at
            && at == rev
        {
            return n;
        }
        let folders: std::collections::HashSet<Id> = self.folders_of(Gathered::Flagged).into_iter().collect();
        let n = self.mailbox.messages.values().filter(|m| m.flag == FlagStatus::Flagged && folders.contains(&m.folder)).count();
        self.flagged_at = Some((rev, n));
        n
    }
}
