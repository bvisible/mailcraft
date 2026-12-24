// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the types of upstream's pictures-through-the-server (#1524), from its
// //// Neoffice — jmap_mail.rs, which this fork doesn't build (its JMAP run is jmap_job.rs). `reading/remote.rs` asks for them; no
// //// Neoffice — build of ours sets `Services::jmap_pictures`, and no run of ours says an account stores its mail encrypted, so
// //// Neoffice — that way is never taken (and, taken, it would download nothing: a placeholder, never a direct download).
//! What a host that has a JMAP account's server fetch a message's pictures is asked, and why one
//! didn't come ([`crate::Services::jmap_pictures`]).

use mailcraft_model::Id;
use mailcraft_model::secret::Secret;

use crate::MailApp;

/// A picture a message of the account has on the web, which the host is to have the account's server
/// fetch ([`crate::Services::jmap_pictures`], #1524).
pub struct JmapPictureJob {
    /// The account: its address, its session's, and how its secret is sent.
    pub email: String,
    pub session: String,
    pub bearer: bool,
    /// The account's secret; empty when none was typed yet, or the host holds it.
    pub secret: Secret,
    /// The picture's address, as the message gave it.
    pub url: String,
    /// Whether the host may look in and keep it in its picture cache ([`crate::Services::pictures`]).
    pub keep: bool,
    /// Why the server is **not to be asked** now, when it isn't: it turned the credential down, or asked to
    /// be left alone. The host then looks in its picture cache alone, and this is its answer otherwise.
    pub hold: Option<NoPicture>,
}

/// Why a picture didn't come through the account's server. What each says reads on after
/// "couldn't be downloaded:".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoPicture {
    /// No password or token at hand: nothing was sent.
    SignIn,
    /// The server turned the password or token down when the account's session was asked for: the account is
    /// signed out, as when a run is turned down.
    Refused,
    /// It let the session be read, and answered the picture's own request as if the password or token were no
    /// good. That may be what the picture's host said, passed on, so the account stays signed in: only its
    /// pictures wait, until it has another secret or a Send/Receive went well with this one.
    Denied,
    /// The server asks to be left alone, for so many seconds when it said so.
    Busy(Option<u32>),
    TooLarge,
    Unreachable,
    /// The server couldn't, or wouldn't.
    Failed,
    /// The server doesn't offer to, and the host can't download pictures itself (the browser).
    NotOffered,
    /// The server doesn't offer to, and the host's own download failed: why, in the host's words.
    Direct(String),
}

impl NoPicture {
    /// In the window's language: our own words, nothing the server said, no address.
    pub fn words(self) -> String {
        match self {
            NoPicture::Direct(why) => return why,
            NoPicture::SignIn | NoPicture::Refused => tl!("the account isn't signed in: press Send/Receive, then try again"),
            NoPicture::Denied => tl!("the account's server refused to download it: press Send/Receive, then try again"),
            NoPicture::Busy(_) => tl!("the account's server is being asked too often just now: try again later"),
            NoPicture::TooLarge => tl!("it is too large to show"),
            NoPicture::Unreachable => tl!("the account's server couldn't be reached"),
            NoPicture::Failed => tl!("the account's server couldn't download it"),
            NoPicture::NotOffered => tl!("the account's server doesn't download pictures, and this build can't"),
        }
        .to_string()
    }
}

impl MailApp {
    /// The secret a picture job of the JMAP account `account` goes with, when one is at hand: the one
    /// typed this session, or none (empty) when the host holds the credential.
    pub(crate) fn jmap_secret_held(&self, account: Id) -> Option<String> {
        if self.services.jmap_host_credentials {
            return Some(String::new());
        }
        self.passwords.get(&account).map(|p| p.to_string())
    }

    /// The server of the JMAP account `account` turned its secret down: it is forgotten, and no round by
    /// itself goes back until the owner asks for its Send/Receive.
    pub(crate) fn jmap_secret_refused(&mut self, account: Id) {
        self.passwords.remove(&account);
        self.jmap_refused.insert(account);
        self.remote_pictures.refusal_heard(account);
    }

    /// The owner is told that the server of `account` turned its sign-in down, in the status bar and in the
    /// account's problems, when no run of its own says so.
    pub(crate) fn say_turned_down(&mut self, account: Id) {
        let name = self.session.mailbox.account(account).map(|a| a.name.clone()).unwrap_or_default();
        let said = mailcraft_i18n::said!("The server turned down the sign-in for {name}: sign in again", name);
        self.status(said.in_lang(crate::i18n::current()));
        self.note_said_problems(account, vec![said], true);
    }
}
