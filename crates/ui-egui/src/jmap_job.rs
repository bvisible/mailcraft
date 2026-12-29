// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent)
//! A JMAP account's Send/Receive in the window (RFC 8620, 8621).
//!
//! The engine says what a run should do ([`jmap_mail_request`], `sync.jmapRequest`) and takes in
//! what it brought back ([`apply_jmap_mail`], `sync.applyJmap`). The host does the talking in
//! between, as a task of its own ([`crate::Services::jmap`]): a thread on the desktop, `fetch` in
//! the browser. This file is the window's part: the job the host is handed ([`JmapJob`]), starting
//! a run ([`MailApp::start_jmap_mail`]) and taking in its pieces as they come
//! ([`MailApp::poll_jmap`]).
//!
//! **The pieces come through a plain channel**, not a bounded one as Microsoft Graph's do. In a
//! browser the host's task runs on the window's own thread, so a `send` that waited until the
//! window had taken a piece would wait for ever. The host wakes the window for each piece, and the
//! window takes a few a frame. Nothing piles up without limit: a run reads so many mailboxes, each
//! up to the account's window (500 messages at most).
//!
//! **The secret** that opens the server (a password, or a bearer token) is the host's when it holds
//! the credential itself ([`crate::Services::jmap_host_credentials`]): then no job carries one and
//! the owner is never asked for a password. Otherwise it is asked for as an IMAP account's is, kept
//! for the session, and a password (never a bearer token, which is an access token) is remembered
//! by the system's credential store once a run has gone through with it. It is in the job and
//! nowhere else: not in the request, not in a debug line.
//!
//! **A server that turns the secret down** ends the run with a plain line, and no run starts by
//! itself for that account until the owner asks for one: asking again would only be refused again.
//! Where the host holds the credentials, one it was given since (another mailbox's job renewed it, the
//! page signed in again) is a reason to ask: the mailbox has a quiet run of its own, which clears what the
//! refused one left on screen ([`MailApp::ask_renewed_again`]).
//!
//! **What the owner changes here** (a read mark, a flag, a move, a delete, Deleted Items emptied) is what the
//! engine counts as waiting to go ([`MailApp::waiting_to_go`]); the window notices it within a couple of seconds
//! and starts a run for it (`auto_sync`), which carries the changes first and reads the Inbox and the folder on
//! screen, and the mailboxes the changes moved messages into, no more: its status says "Sending your changes…".
//! What a run could not tell the server (it was busy, it did not answer) stays counted and is tried again by the
//! next round; what it refused is put back and said once, and is not counted any more, so that nothing loops. A
//! change made while a run is under way is not one it was told to send: the run's end does not make it wait, and the
//! next run starts for it at once. A server that said it was busy is left alone for as long as it asked (a quarter
//! of an hour at most) before a run starts by itself for what waits.
//!
//! **Messages fetched whole** are asked for by [`crate::graph_fetch`], which dispatches by the kind
//! of account: the message the owner opens and the Inbox's newest in the background come as a
//! [`JmapFetchJob`] to [`crate::Services::jmap_fetch`], with the secret of the run (or none, when the
//! host holds the credential), and what comes back is the same
//! [`GraphFetchResult`](mailcraft_model::sync::GraphFetchResult) a Microsoft account's fetch gives.
//! A fetch never asks for a password and never reads the system's credential store: without a
//! secret at hand (nobody has signed in this session) it is not started, and the reading pane says
//! the message is not on this computer yet.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::TryRecvError;

use mailcraft_engine::cmd::jmap_mail::{apply_jmap_mail, jmap_mail_request};
use mailcraft_model::secret::Secret;
use mailcraft_model::sync::{JmapFetchRequest, JmapMailRequest, JmapMailResult};
use mailcraft_model::{AccountKind, FolderKind, Id};
use serde_json::{Value, json};

use crate::MailApp;

/// Pieces of a run taken in at most in a frame: each one redraws the lists, and the window should
/// stay quick.
const PIECES_A_FRAME: usize = 4;

/// Most problem lines kept for a run: what is past them is of the same kind and is left out.
const MOST_PROBLEMS: usize = 200;

/// Most changes looked at, at the end of a run, for any that were not in it (the most a request holds).
const MAX_CHANGES_COMPARED: usize = mailcraft_model::sync::MAX_MESSAGE_CHANGES;

/// The longest, in seconds, that a server's wish to be left alone keeps the window from starting runs for what waits.
const MAX_CALM_SECONDS: u64 = 900;

/// The shortest time, in milliseconds, between two runs that start by themselves for a mailbox its server turned down, however
/// many credentials the host is given meanwhile: two mailboxes refused for good would else renew, each for the other, for ever.
const ASK_RENEWED_AGAIN_MS: f64 = 600_000.0;

/// The JMAP accounts turned down where the host holds the credentials ([`MailApp::ask_renewed_again`]).
#[derive(Default)]
pub(crate) struct TurnedDown {
    /// How many credentials the host had been given when each was turned down ([`crate::Services::jmap_renewals`]).
    renewals: HashMap<Id, u64>,
    /// When (in ms) a run last started by itself for each.
    asked_again: HashMap<Id, f64>,
}

/// What the host is asked to do for one run of a JMAP account ([`crate::Services::jmap`]).
pub struct JmapJob {
    /// What the run reads, sends and changes: the engine's `sync.jmapRequest`, with the address of
    /// the server's session resource.
    pub request: JmapMailRequest,
    /// The secret that opens the server: the account's password, or a bearer token when
    /// `request.bearer` is set. `None` when the host holds the credential itself
    /// ([`crate::Services::jmap_host_credentials`]).
    pub secret: Option<Secret>,
    /// Set when the owner stops the run (Cancel): the host's run stops at the next safe place and
    /// says so in its last piece (`stopped`). It is [`crate::Services::sync_cancel`], which the
    /// window clears when it starts a run.
    pub cancel: Arc<AtomicBool>,
}

/// Counts and flags only: never the secret, nor the server's address, nor the account's.
impl std::fmt::Debug for JmapJob {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JmapJob")
            .field("request", &self.request)
            .field("secret", &self.secret.is_some())
            .field("cancel", &self.cancel.load(Ordering::Relaxed))
            .finish()
    }
}

/// What the host is asked to fetch ([`crate::Services::jmap_fetch`]): messages of a JMAP account, whole.
pub struct JmapFetchJob {
    /// Which messages, and from where: the engine's `sync.jmapFetchRequest`, with the address of the
    /// server's session resource.
    pub request: JmapFetchRequest,
    /// The secret that opens the server: the account's password, or a bearer token when
    /// `request.bearer` is set. `None` when the host holds the credential itself
    /// ([`crate::Services::jmap_host_credentials`]).
    pub secret: Option<Secret>,
    /// Set when the owner stops the downloads (Stop): the host's task stops before the next message
    /// and answers with what it has. It is the one the window keeps for the background's batch
    /// (`graph_fetch`); a message the owner opened is not stopped by it.
    pub cancel: Arc<AtomicBool>,
}

/// Counts and flags only: never the secret, nor the server's address, nor the account's, nor a message's id.
impl std::fmt::Debug for JmapFetchJob {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JmapFetchJob")
            .field("request", &self.request)
            .field("secret", &self.secret.is_some())
            .field("cancel", &self.cancel.load(Ordering::Relaxed))
            .finish()
    }
}

impl MailApp {
    /// Whether `account` is kept in step with a JMAP server.
    pub(crate) fn is_jmap(&self, account: Id) -> bool {
        self.session.mailbox.account(account).is_some_and(|a| a.kind == AccountKind::Jmap)
    }

    /// What a fetch of messages of the JMAP account `account` is opened with, when it can be opened now:
    /// `Some(None)` when the host holds the credential (the job carries no secret), `Some(Some(secret))`
    /// with the one of this session otherwise, and `None` when there is none at hand (nobody has signed in
    /// since the program started: a fetch asks for no password and doesn't read the system's store) or the
    /// server turned it down since the last run. A lookup in memory, nothing more.
    pub(crate) fn jmap_fetch_secret(&self, account: Id) -> Option<Option<Secret>> {
        if self.jmap_refused.contains(&account) {
            return None;
        }
        if self.services.jmap_host_credentials {
            return Some(None);
        }
        self.passwords.get(&account).cloned().map(Some)
    }

    /// A Send/Receive of an account kept in step with a JMAP server: hands the host a job with
    /// what the engine says the run should do, and takes its pieces in from then on
    /// ([`MailApp::poll_jmap`]).
    ///
    /// The owner's own Send/Receive and the first run of an account read every mailbox; a run that
    /// started by itself (`quiet`) reads the Inbox and the folder on screen, and asks for the share
    /// of requests that work nobody waits for gets. Without a secret at hand (and with a host that
    /// doesn't hold the credential) the owner is asked for a password, as for an IMAP account; a
    /// run that started by itself asks nobody.
    pub(crate) fn start_jmap_mail(&mut self, account: Id, quiet: bool) -> Result<Value, String> {
        let owner = self
            .session
            .mailbox
            .account(account)
            .filter(|a| a.kind == AccountKind::Jmap)
            .cloned()
            .ok_or_else(|| tl!("This account isn't kept in step with a JMAP server").to_string())?;
        // A run started for what was changed here alone (`auto_sync` noticed it waiting): the same quiet run, which carries
        // the changes first, and says what it is for.
        let pushing = self.session.driver.round.push_only_next.remove(&account) && quiet;
        if self.services.jmap.is_none() {
            return Err(tl!("This build can't connect to JMAP servers").to_string());
        }
        let bearer = owner.jmap.as_ref().is_some_and(|server| server.bearer);
        let secret = if self.services.jmap_host_credentials {
            None
        } else if let Some(secret) = self.jmap_secret(account, bearer) {
            Some(secret)
        } else if quiet {
            // Nobody asked for this run: no dialog is put in front of the owner.
            return Err(format!("{} {}", tl!("Use Send/Receive to sign in to"), owner.email));
        } else {
            self.dialog = crate::dialogs::Dialog::open("password", self, &json!({"account": account}));
            return Ok(json!({"pending": "password"}));
        };
        // The folder on screen is read besides the Inbox, when it is one of this account's that the
        // server has.
        let on_screen = self
            .session
            .mailbox
            .folder(self.session.view.folder)
            .filter(|f| f.account == account && f.kind != FolderKind::Inbox)
            .and_then(|f| f.server.as_ref())
            .map(|server| server.id.clone());
        let mut also: Vec<String> = on_screen.into_iter().collect();
        // //// Neoffice — with « Afficher les traités », the account's Archive, which its Inbox's list shows (`view.showDone`).
        also.extend(crate::mail_view::done::archive_shown(&self.session, account));
        // //// Neoffice — and with a list of several mailboxes in view (their Sent mail together, the flagged mail), the account's
        // //// Neoffice — folders it looks in.
        for folder in self.session.folders_beside(account) {
            let server = self.session.mailbox.folder(folder).filter(|f| f.kind != FolderKind::Inbox).and_then(|f| f.server.as_ref());
            if let Some(id) = server.map(|server| server.id.clone()).filter(|id| !id.is_empty() && !also.contains(id)) {
                also.push(id);
            }
        }
        let request = jmap_mail_request(&self.session, account, !quiet, &also, quiet).map_err(|e| e.to_string())?;
        self.jmap_sent = request.changes.iter().filter_map(|change| serde_json::to_string(change).ok()).collect();
        // (And the messages it sends and the drafts it files, as they stand: one sent or saved meanwhile is new to the next run.)
        self.jmap_sent.extend(request.sends.iter().map(|send| format!("send {}", send.message)));
        self.jmap_sent.extend(request.drafts.iter().map(|draft| format!("draft {} {}", draft.message, draft.saves)));
        // The owner's own Send/Receive brings the account's calendars too, once its mail is read (jmap_pim.rs).
        if !quiet {
            self.jmap_pim_asked_for(account);
        }
        self.services.sync_cancel.store(false, Ordering::Relaxed);
        // //// Neoffice — upstream's #1524, in the fork's run: how this run goes says whether a server that turned a picture
        // //// Neoffice — request down takes the secret now.
        self.remote_pictures.run_started(account, secret.as_deref().unwrap_or_default());
        let job = JmapJob { request, secret, cancel: self.services.sync_cancel.clone() };
        self.jmap_problems.clear();
        // A run is a fresh try: what the server said of the secret before is not held against it.
        self.jmap_refused.remove(&account);
        // //// Neoffice — what it sends is marked so, on disk, before it leaves (upstream's AU3-26, `sending.rs`): an answer that never comes
        // //// Neoffice — back leaves the message held at the next run, never sent a second time.
        let pieces = self.hand_jmap(account, job)?;
        self.jmap_rx = Some((account, quiet, pieces));
        self.session.sync_status = if pushing { tl!("Sending your changes…") } else { tl!("Sending and receiving…") }.to_string();
        Ok(json!({"started": true, "account": account, "jmap": true}))
    }

    /// Put in line the JMAP accounts whose server turned the credential down before the host was given a new one: their
    /// refusal is of the old one, and nothing else would take its line off the screen (neoffice-maintenance#3156). One run
    /// each by itself in [`ASK_RENEWED_AGAIN_MS`]; one that is refused again counts from the credentials given by then, its
    /// own among them. Called as the window looks for what to start (`auto_sync`), `idle` when something may.
    pub(crate) fn ask_renewed_again(&mut self, idle: bool, now: f64) {
        self.jmap_turned_down.renewals.retain(|account, _| self.jmap_refused.contains(account));
        if self.jmap_refused.is_empty() || !self.services.jmap_host_credentials {
            return;
        }
        let given = self.services.jmap_renewals.load(Ordering::Relaxed);
        let refused: Vec<Id> = self.jmap_refused.iter().copied().filter(|account| self.is_jmap(*account)).collect();
        let mut again = false;
        for account in refused {
            let since = *self.jmap_turned_down.renewals.entry(account).or_insert(given);
            let waited = self.jmap_turned_down.asked_again.get(&account).is_none_or(|last| now - last >= ASK_RENEWED_AGAIN_MS);
            if !idle || given <= since || !waited || !self.session.driver.auto_sync() {
                continue;
            }
            self.jmap_refused.remove(&account);
            self.jmap_turned_down.renewals.remove(&account);
            self.jmap_turned_down.asked_again.insert(account, now);
            if !self.session.driver.round.is_queued(account) {
                self.session.driver.round.queue.push_back((account, true));
                again = true;
            }
        }
        if again {
            let round: Vec<Id> = self.session.driver.round.queue.iter().map(|(account, _)| *account).collect();
            self.session.sync_progress.begin(&round);
        }
    }

    /// The secret a JMAP account's run is opened with, when one is at hand: the one typed this
    /// session, else, for a password, the one the system remembers. A bearer token is only ever in
    /// memory.
    pub(crate) fn jmap_secret(&mut self, account: Id, bearer: bool) -> Option<Secret> {
        if !bearer
            && !self.passwords.contains_key(&account)
            && let Some(password) = self.jmap_remembered(account)
        {
            self.passwords.insert(account, password.into());
        }
        self.passwords.get(&account).cloned()
    }

    /// What the system remembers of the password of the JMAP account `account`: under the name made of that account
    /// itself (its address and its server, `MailApp::secret_key`), so that another account of the same address in the
    /// mailbox (an IMAP one, say) is never asked in its place.
    pub(crate) fn jmap_remembered(&self, account: Id) -> Option<String> {
        if !self.ui.remember_sign_in {
            return None;
        }
        let a = self.session.mailbox.account(account)?;
        self.services.secrets.as_ref()?.get(&Self::secret_key("password", a)).filter(|secret| !secret.is_empty())
    }

    /// Have the system remember the password of the JMAP account `account`, when the owner wants that (see
    /// [`MailApp::jmap_remembered`]).
    fn jmap_remember(&self, account: Id, password: &str) {
        if !self.ui.remember_sign_in || password.is_empty() || self.data_removed {
            return;
        }
        let Some(a) = self.session.mailbox.account(account) else { return };
        if let Some(store) = &self.services.secrets
            && let Err(e) = store.set(&Self::secret_key("password", a), password)
        {
            log::warn!("couldn't keep the sign-in for next time: {e}");
        }
    }

    /// Take in what the JMAP run under way has brought so far, a few pieces a frame. The pieces
    /// arrive in the order things were done, each whole in itself, so mail shows up while the rest
    /// is still on its way; the piece that isn't `partial` ends the run. A sender that is dropped
    /// before that piece is a run that stopped unexpectedly. (Public for a host's tests, which
    /// have no window.)
    pub fn poll_jmap(&mut self) {
        let Some((account, _, rx)) = &self.jmap_rx else { return };
        let account = *account;
        let mut pieces = Vec::new();
        let mut dropped = false;
        while pieces.len() < PIECES_A_FRAME {
            match rx.try_recv() {
                Ok(piece) => {
                    let last = !piece.partial;
                    pieces.push(piece);
                    if last {
                        break;
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    dropped = true;
                    break;
                }
            }
        }
        for piece in pieces {
            self.take_jmap_piece(account, piece);
            // The last piece ended the run: whatever the host sends after it is not read.
            if self.jmap_rx.is_none() {
                return;
            }
        }
        if dropped {
            self.jmap_run_stopped_early(account);
        }
    }

    /// One piece of the run of `account`.
    fn take_jmap_piece(&mut self, account: Id, mut piece: JmapMailResult) {
        // The pieces of a run are for the run's account, whatever they name; the engine still
        // checks the address they carry against the account's.
        piece.account = account;
        let (last, stopped) = (!piece.partial, piece.stopped);
        if piece.auth_refused {
            self.jmap_refused.insert(account);
        }
        // New mail may be waiting to be fetched whole: the background looks again at once.
        if !piece.pages.is_empty() {
            self.session.driver.fetch.wake();
        }
        // A folder a message read by its id went into since the run began is not emptied of it (host_menu.rs).
        crate::host_menu::spare(self, account, &mut piece);
        match apply_jmap_mail(&mut self.session, piece) {
            Ok(said) => {
                let errors = said["errors"].as_array().map(|all| all.iter().filter_map(Value::as_str).map(str::to_string));
                let room = MOST_PROBLEMS.saturating_sub(self.jmap_problems.len());
                self.jmap_problems.extend(errors.into_iter().flatten().take(room));
                // A server that is busy for so long is not asked for what waits to go before then (a run of the owner's is).
                if last {
                    match said["busyFor"].as_u64().filter(|seconds| *seconds > 0) {
                        Some(seconds) => {
                            let wait = seconds.min(MAX_CALM_SECONDS) as f64 * 1_000.0;
                            self.jmap_calm.insert(account, crate::now_ms() + wait);
                        }
                        // (A run that reached the server and found it well: one that did not tells nothing of it.)
                        None if !stopped && said["errors"].as_array().is_some_and(Vec::is_empty) => {
                            self.jmap_calm.remove(&account);
                            self.remote_pictures.run_went_well(account); // //// Neoffice — see `start_jmap_mail`.
                        }
                        None => {}
                    }
                }
            }
            Err(e) => {
                if self.jmap_problems.len() < MOST_PROBLEMS {
                    self.jmap_problems.push(e.to_string());
                }
                // //// Neoffice — a piece that was refused may have said what became of a send: it stays in doubt (`run_answered`).
                self.session.driver.sending.doubted();
            }
        }
        if last {
            self.finish_jmap_run(account, stopped);
        }
    }

    /// The run of `account` is over: its last piece is in. What it said is kept for the problems
    /// report, a secret the server turned down is forgotten, one that worked is remembered, and
    /// what still waits to go to the server doesn't start another run every few seconds.
    fn finish_jmap_run(&mut self, account: Id, stopped: bool) {
        self.jmap_rx = None;
        // //// Neoffice — what it sent is filed, and what it didn't is known not to have gone (upstream's AU3-26, `sending.rs`).
        self.session.send_run_answered(account);
        crate::host_menu::run_over(self, account);
        // Its part of the run is over, however its last piece went in.
        self.session.sync_progress.end(account, stopped);
        let mut errors = std::mem::take(&mut self.jmap_problems);
        errors.dedup();
        let bearer = self.session.mailbox.account(account).is_some_and(|a| a.jmap.as_ref().is_some_and(|server| server.bearer));
        if self.jmap_refused.contains(&account) {
            // The password is forgotten, so that the next try asks for it again; a sign-in that
            // the host holds is the host's to renew. No run starts by itself for this account
            // until the owner asks for one (`can_sync_quietly`).
            self.passwords.remove(&account);
            // Under the name bound to the account's server, and under the one from before secrets were bound.
            if !bearer
                && let Some(store) = &self.services.secrets
                && let Some(a) = self.session.mailbox.account(account)
            {
                store.delete(&Self::secret_key("password", a));
                store.delete(&Self::legacy_secret_key("password", &a.email));
            }
            let said = if self.services.jmap_host_credentials {
                tl!("The server refused the sign-in. Sign in again, then use Send/Receive.")
            } else {
                tl!("The server refused the sign-in. Use Send/Receive to enter it again.")
            };
            self.session.sync_status = said.to_string();
            if errors.is_empty() {
                errors.push(said.to_string());
            }
        } else {
            if let Some(first) = errors.first() {
                self.session.sync_status = first.clone();
            } else if [tl!("Sending and receiving…"), tl!("Sending your changes…")].contains(&self.session.sync_status.as_str()) {
                // The run is over: it never says it is still going.
                self.session.sync_status.clear();
            }
            // It went through: this password is worth remembering.
            if errors.is_empty()
                && !bearer
                && let Some(password) = self.passwords.get(&account)
            {
                self.jmap_remember(account, password);
            }
        }
        self.note_sync_problems(account, &errors, true);
        self.note_jmap_pushed(account);
    }

    /// The host's sender was dropped before the last piece of the run of `account`: whatever came
    /// is in, and the run is over without having finished.
    fn jmap_run_stopped_early(&mut self, account: Id) {
        log::warn!("jmap, account {account}: the run stopped without its last piece (its task ended early)");
        self.jmap_rx = None;
        crate::host_menu::run_over(self, account);
        self.session.sync_progress.end(account, true);
        let said = tl!("Send/Receive stopped unexpectedly").to_string();
        let mut errors = std::mem::take(&mut self.jmap_problems);
        errors.push(said.clone());
        self.session.sync_status = said;
        self.note_sync_problems(account, &errors, false);
        self.note_jmap_pushed(account);
    }

    /// [`MailApp::note_pushed`] for the end of a JMAP run. What the server did not take is noted, so that it is not tried
    /// again at once; but a change made while the run was under way, which it was not told to send, is not: it starts
    /// the next run now (a count alone cannot tell a change that waited from one that is new).
    fn note_jmap_pushed(&mut self, account: Id) {
        let sent = std::mem::take(&mut self.jmap_sent);
        self.note_pushed(account);
        let waiting = mailcraft_engine::cmd::jmap_up::message_changes(&self.session, account, MAX_CHANGES_COMPARED).0;
        let changed = waiting.iter().filter_map(|change| serde_json::to_string(change).ok()).any(|change| !sent.contains(&change));
        // A message sent, or a draft saved, while the run was under way goes as soon as it ends too, not after the wait a
        // refusal is given.
        use mailcraft_engine::cmd::jmap_send;
        let sends = jmap_send::sends(&self.session, account).iter().any(|send| !sent.contains(&format!("send {}", send.message)));
        let drafts =
            jmap_send::drafts(&self.session, account).iter().any(|draft| !sent.contains(&format!("draft {} {}", draft.message, draft.saves)));
        if changed || sends || drafts {
            self.session.driver.round.push_again_soon(account, 1, crate::now_ms());
        }
    }
}

#[cfg(test)]
#[path = "jmap_job_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "jmap_fetch_tests.rs"]
mod fetch_tests;

#[cfg(test)]
#[path = "jmap_send_tests.rs"]
mod send_tests;
