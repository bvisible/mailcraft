// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): « Traité » in the Inbox of a hosting page's tab, as Spark has it: a round
// //// Neoffice — to mark a message done, one for each group of the list, the quick actions of a row, and what was just done.

//! « Traité » as Spark has it, in the Inbox of a hosting page's tab (`Session::keeps_local` false): done is archived
//! (`mail.archive`: the account's Archive folder, Spark's Done; upstream has no other notion of it), in a click.
//! - Each row under the pointer shows its round at its left: a click marks it done; on its right, its quick actions (read or
//!   unread, pin, flag, move, delete), those the window has, in place of upstream's two (flag, delete).
//! - Each group's heading (Today, Yesterday, This week…) has its round: a click marks the whole group done.
//! - What was marked done today is kept, each with « Annuler » (back to the folder it was in) and « Tout annuler »: in the list
//!   of variant D in a panel over its foot, not a section that stays in the way (`panel`): it comes when something was marked
//!   done, as one line (« 3 messages marqués comme traités », « Annuler », « Voir tout »), goes by itself after a few seconds
//!   (the pointer on it keeps it), and is brought back by the tick and its count beside « Afficher les traités » (`chip`),
//!   where it lists all of them and stays until it is closed. In the other lists, above them, « Marqués comme traités (N) »,
//!   folded or open. A host keeps it between visits ([`MailApp::done_items`],
//!   [`MailApp::set_done_items`]: the web build keeps it on the Neoffice server, by each message's Message-ID, and puts it back
//!   for the messages that are in their account's Archive).
//! - Whatever archives in such a tab marks done ([`before_archive`], [`after_archive`]: `MailApp::run`): Backspace, which the
//!   round's words name, the ribbon's Archive, a menu's, in any folder. Done is archived, nothing else, and what was done
//!   elsewhere than in the Inbox has its way back too: the section shows it in the folder it came from, and in the Inbox, with
//!   everything else done today. (Not a message waiting in « Plus tard »: its server brings it back from there at its time, and
//!   « Annuler » could not give it that time again. It is archived as before.)
//!
//! The round is ink on the paper (dark: the bright paper on the espresso), a ring at rest, full under the pointer; what was
//! done wears the signal's tint (the design system's, as the window's tokens are in a hosting page's tab).

use std::collections::BTreeMap;

use egui::{Align2, Color32, Id as EguiId, Pos2, Rect, Response, Sense, Stroke, Ui, pos2, vec2};
use mailcraft_engine::Module;
use mailcraft_engine::list::Row;
use mailcraft_model::{FolderKind, Id, Message};
use mailcraft_time::Timestamp;
use serde_json::json;

use super::card_buttons::{Kind, button};
use crate::MailApp;
use crate::theme::{Tokens, paint_clipped, regular, semibold};

/// The room a row and a group's heading give their round, left of the read switch.
pub(super) const LEAD: f32 = 26.0;
/// The round: its radius, and its centre from the row's left edge.
const ROUND: f32 = 8.0;
const ROUND_X: f32 = 15.0;
/// The list as Spark has it (variant D, `super::spark_list`): a lead column this wide holds the unread dot, which becomes a round
/// of this radius under the pointer, in its middle.
pub(super) const D_LEAD: f32 = 40.0;
const D_ROUND: f32 = 11.0;
/// The quick actions: each button, and the gap between two.
const QUICK: egui::Vec2 = egui::vec2(26.0, 22.0);
const QUICK_GAP: f32 = 2.0;
/// The section of what was done: its heading, its rows, and how many rows show before it scrolls.
const HEAD_H: f32 = 30.0;
const ROW_H: f32 = 26.0;
const ROWS_SHOWN: f32 = 6.0;

/// What was marked done (in this session, and what a host put back from the last ones), newest first, and whether its section
/// is open.
#[derive(Default)]
pub(crate) struct Done {
    pub(crate) items: Vec<Item>,
    pub(crate) open: bool,
    /// Something was just marked done: the panel comes for a few seconds (set by [`after_archive`], taken by the next draw).
    fresh: bool,
    /// Until when (the clock of the window) the panel stays after something was marked done.
    until: Option<f64>,
}

/// A message marked done: its Message-ID (what names it from one visit to the next), the folder it was in, when it was marked,
/// and what its row said.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: Id,
    pub message_id: String,
    pub from: Id,
    pub at: Timestamp,
    pub who: String,
    pub subject: String,
}

impl MailApp {
    /// What was marked done, newest first: for a host that keeps it between visits.
    pub fn done_items(&self) -> &[Item] {
        &self.done.items
    }

    /// Put `items` as what was marked done (a host's, from the last visits: each message where it is now, and the folder to
    /// put it back in), newest first. The section shows those of today.
    pub fn set_done_items(&mut self, mut items: Vec<Item>) {
        items.sort_by_key(|i| std::cmp::Reverse(i.at));
        let mut seen = std::collections::HashSet::new();
        items.retain(|i| seen.insert(i.id));
        self.done.items = items;
    }
}

/// What the section shows: what was marked done today (the person's day) and still is, its message here in its account's
/// Archive (one put back from elsewhere, or gone from the mailbox, no longer shows), newest first.
fn today(app: &MailApp) -> Vec<Item> {
    let day = app.session.today();
    let mailbox = &app.session.mailbox;
    let done = |i: &&Item| mailbox.message(i.id).and_then(|m| mailbox.folder(m.folder)).is_some_and(|f| f.kind == FolderKind::Archive);
    app.done.items.iter().filter(|i| app.session.local(i.at).date == day).filter(done).cloned().collect()
}

/// What the section shows in the folder in view: in the Inbox (where « Traité » is offered) everything of [`today`]; in another
/// folder of a hosting page's tab, what was marked done from it today ([`before_archive`]); nothing where the window keeps its
/// mail.
fn here(app: &MailApp) -> Vec<Item> {
    if offered(app) {
        return today(app);
    }
    if app.session.keeps_local || app.session.view.module != Module::Mail {
        return Vec::new();
    }
    let folder = app.session.view.folder;
    today(app).into_iter().filter(|i| i.from == folder).collect()
}

/// Where a row's or a heading's round is, from the left edge `x` of the list and the middle `y` of its line: in the lead column
/// of variant D (`d`), else left of the read switch. Its centre and radius.
pub(super) fn round_at(x: f32, y: f32, d: bool) -> (Pos2, f32) {
    if d { (pos2(x + D_LEAD / 2.0, y), D_ROUND) } else { (pos2(x + ROUND_X, y), ROUND) }
}

/// Whether `m` is listed as done: in its account's Archive, which « Afficher les traités » lists beside the Inbox.
pub(crate) fn listed_done(app: &MailApp, m: &Message) -> bool {
    app.session.view.show_done
        && !app.session.keeps_local
        && app.session.mailbox.folder(m.folder).is_some_and(|f| f.kind == FolderKind::Archive)
        && app.session.mailbox.folder(app.session.view.folder).is_some_and(|f| f.kind == FolderKind::Inbox)
}

/// The server id of `account`'s Archive while « Afficher les traités » lists it beside the account's Inbox: a run of the account
/// reads it too, so that what is shown done is what its server has.
pub(crate) fn archive_shown(s: &mailcraft_engine::Session, account: Id) -> Option<String> {
    if s.keeps_local || !s.view.show_done || s.view.module != Module::Mail {
        return None;
    }
    let inbox = s.mailbox.folder_of_kind(account, FolderKind::Inbox)?;
    let listed = s.all_inboxes().map_or(s.view.folder == inbox, |all| all.contains(&inbox));
    if !listed {
        return None;
    }
    let archive = s.mailbox.folder_of_kind(account, FolderKind::Archive)?;
    s.mailbox.folder(archive)?.server.as_ref().map(|server| server.id.clone()).filter(|id| !id.is_empty())
}

/// Whether a row has these quick actions (`bar`) in place of upstream's two: where « Traité » is offered, among search results
/// where a host carries Nora's sorting, as in the Inbox (the ⚡ of an Inbox's message among them: priority.rs), and in the
/// « Plus tard » folder its server keeps, where the clock brings a message back now (snooze_hosted.rs).
pub(crate) fn quick_offered(app: &MailApp) -> bool {
    offered(app) || super::priority::searched(app) || crate::snooze_hosted::in_view(app)
}

/// Whether « Traité » is offered: a hosting page's tab, its Inbox in view.
pub(crate) fn offered(app: &MailApp) -> bool {
    !app.session.keeps_local
        && app.session.view.module == Module::Mail
        && app.session.mailbox.folder(app.session.view.folder).is_some_and(|f| f.kind == FolderKind::Inbox)
}

/// Mark `ids` done: archived, which keeps them in the section with the folder each was in ([`after_archive`]). `false` when
/// nothing was.
pub(crate) fn mark(app: &mut MailApp, ids: &[Id]) -> bool {
    if ids.is_empty() {
        return false;
    }
    app.run("mail.archive", json!({"ids": ids})).is_ok_and(|v| v.get("moved").and_then(serde_json::Value::as_u64).is_some_and(|n| n > 0))
}

/// What `mail.archive` (`params`) is to take in a hosting page's tab, before it runs, as the section keeps a message done: each
/// with the folder it is in and what its row says. `None` where the window keeps its mail (upstream's Archive alone). Not a
/// message waiting in « Plus tard » (see the module's documentation).
pub(crate) fn before_archive(app: &mut MailApp, params: &serde_json::Value) -> Option<Vec<Item>> {
    if app.session.keeps_local {
        return None;
    }
    // (As the command names them: `id`, `ids`, else what is selected, from the list the command reads too.)
    let ids = mailcraft_engine::p::ids_strict(params).ok().flatten().unwrap_or_else(|| app.session.acting_on());
    let at = app.session.now();
    // (Nor one in « Plus tard » whose record the server has not told yet.)
    let snoozed = crate::snooze_hosted::folders(&app.session);
    let items = ids
        .iter()
        .filter_map(|id| app.session.mailbox.message(*id))
        .filter(|m| !m.snooze.is_some_and(|z| z.waiting()) && !snoozed.contains(&m.folder))
        .map(|m| Item {
            id: m.id,
            message_id: m.message_id.clone(),
            from: m.folder,
            at,
            who: m.from.display().to_string(),
            subject: m.subject.trim().to_string(),
        })
        .collect();
    Some(items)
}

/// After `mail.archive` ran: `items` ([`before_archive`]) whose message left the folder it was in are marked done, newest
/// first in the section. `false` when none did.
pub(crate) fn after_archive(app: &mut MailApp, items: Vec<Item>) -> bool {
    let moved: Vec<Item> = items.into_iter().filter(|i| app.session.mailbox.message(i.id).is_some_and(|m| m.folder != i.from)).collect();
    if moved.is_empty() {
        return false;
    }
    // « Prioritaire » of their mailboxes is read again (priority.rs), a minute after the last time at the earliest.
    let accounts: std::collections::BTreeSet<Id> = moved.iter().filter_map(|i| app.session.mailbox.message(i.id).map(|m| m.account)).collect();
    for account in accounts {
        if let Some(name) = crate::nora::page_mailbox(app, account) {
            app.nora.sorting.priority_stale(&name);
        }
    }
    // Newest first, each once: in one pass, however many were archived at once.
    let ids: std::collections::HashSet<Id> = moved.iter().map(|i| i.id).collect();
    let mut items = moved;
    items.extend(std::mem::take(&mut app.done.items).into_iter().filter(|d| !ids.contains(&d.id)));
    app.done.items = items;
    app.done.fresh = true;
    true
}

/// Put one back where it was, and out of the section.
pub(crate) fn undo(app: &mut MailApp, id: Id) {
    let Some(item) = app.done.items.iter().find(|i| i.id == id).cloned() else { return };
    let here = app.session.mailbox.message(id).map(|m| m.folder);
    if here.is_some_and(|folder| folder != item.from) && app.run("mail.move", json!({"ids": [id], "folder": item.from})).is_err() {
        return;
    }
    app.done.items.retain(|i| i.id != id);
}

/// Put back all of what the section shows ([`here`]), each where it was: one move for each folder they came from.
pub(crate) fn undo_all(app: &mut MailApp) {
    let all: Vec<Id> = here(app).iter().map(|i| i.id).collect();
    undo_these(app, &all);
}

/// Put back those of `ids` that were marked done here (an open group's « Tout annuler »: its own), each where it was.
pub(crate) fn undo_these(app: &mut MailApp, ids: &[Id]) {
    let asked: std::collections::HashSet<Id> = ids.iter().copied().collect();
    let mut by_folder: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    for item in app.done.items.iter().filter(|i| asked.contains(&i.id)) {
        if app.session.mailbox.message(item.id).is_some_and(|m| m.folder != item.from) {
            by_folder.entry(item.from).or_default().push(item.id);
        }
    }
    let mut kept = std::collections::HashSet::new();
    for (folder, moved) in by_folder {
        if app.run("mail.move", json!({"ids": moved, "folder": folder})).is_err() {
            kept.extend(moved);
        }
    }
    app.done.items.retain(|i| !asked.contains(&i.id) || kept.contains(&i.id));
}

/// The messages of the group whose heading is on row `first`: its rows until the next heading. Not a group of Principal's (its
/// notifications or newsletters, of every day: `Row::bundle`), which has its own round.
pub(super) fn group_ids(rows: &[Row], first: usize) -> Vec<Id> {
    let mut ids = Vec::new();
    for (i, row) in rows.iter().enumerate().skip(first) {
        if i > first && row.group.is_some() {
            break;
        }
        if row.bundle.is_none() {
            ids.extend(row.members.iter().copied());
        }
    }
    ids
}

/// The round: a ring at rest, full with its tick under the pointer; `done` wears the signal's tint.
fn paint_round(ui: &Ui, t: &Tokens, center: Pos2, hovered: bool, done: bool) {
    paint_round_of(ui, t, center, ROUND, hovered, done);
}

/// [`paint_round`] of `radius` (variant D's is larger, its ring a little heavier).
fn paint_round_of(ui: &Ui, t: &Tokens, center: Pos2, radius: f32, hovered: bool, done: bool) {
    let p = ui.painter();
    let k = radius / ROUND;
    let tick = |color: Color32| {
        p.add(egui::Shape::line(
            vec![
                pos2(center.x - 3.6 * k, center.y + 0.2 * k),
                pos2(center.x - 1.0 * k, center.y + 2.8 * k),
                pos2(center.x + 3.8 * k, center.y - 2.8 * k),
            ],
            Stroke::new(1.6, color),
        ));
    };
    if done {
        p.circle_filled(center, radius, if hovered { t.accent } else { t.accent_soft });
        tick(if hovered { t.on_accent } else { t.accent_soft_text });
    } else if hovered {
        p.circle_filled(center, radius, t.accent);
        tick(t.on_accent);
    } else {
        let width = if radius > ROUND { 1.5 } else { 1.2 };
        p.circle_stroke(center, radius - width / 2.0, Stroke::new(width, t.text_dim));
    }
}

/// The tooltip of a round: what it does, and the key that archives.
fn round_tip(app: &MailApp, resp: Response, words: &str) -> Response {
    let key = crate::widgets::shortcut_text(app, "mail.archive");
    let said = if key.is_empty() { words.to_string() } else { format!("{words} ({key})") };
    resp.on_hover_text(said)
}

/// A row's round at `center` (of `radius`, [`round_at`]), while the row is under the pointer: `true` when it was clicked (marked
/// done).
pub(super) fn row_round(app: &mut MailApp, ui: &Ui, key: (Id, u16), row: &Row, (center, radius): (Pos2, f32), shown: bool) -> bool {
    let at = Rect::from_center_size(center, vec2(2.0 * radius + 6.0, 2.0 * radius + 6.0));
    if !shown {
        return false;
    }
    let t = Tokens::get(ui.ctx());
    let resp = ui.interact(at, ui.scope_id().with(("msg_done", key)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let resp = round_tip(app, resp, tl!("Mark as done"));
    app.hit.add("doneRound", row.id, at);
    paint_round_of(ui, &t, center, radius, resp.hovered(), false);
    resp.clicked() && mark(app, &row.members)
}

/// The round of a row « Afficher les traités » lists as done (its message is in its account's Archive), always shown, full: a
/// click puts it back in its account's Inbox. `true` when it was clicked and it went back.
pub(super) fn listed_done_round(app: &mut MailApp, ui: &Ui, key: (Id, u16), row: &Row, (center, radius): (Pos2, f32)) -> bool {
    let at = Rect::from_center_size(center, vec2(2.0 * radius + 6.0, 2.0 * radius + 6.0));
    let t = Tokens::get(ui.ctx());
    let resp = ui
        .interact(at, ui.scope_id().with(("msg_undone", key)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tl!("Put it back in the Inbox"));
    app.hit.add("doneListed", row.id, at);
    paint_round_of(ui, &t, center, radius, resp.hovered(), true);
    resp.clicked() && back_to_inbox(app, &row.members)
}

/// Put `ids` back in their accounts' Inboxes (a message listed as done), and out of the section of what was done here.
fn back_to_inbox(app: &mut MailApp, ids: &[Id]) -> bool {
    let mut by_inbox: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    for id in ids {
        let Some(m) = app.session.mailbox.message(*id) else { continue };
        if let Some(inbox) = app.session.mailbox.folder_of_kind(m.account, FolderKind::Inbox).filter(|inbox| *inbox != m.folder) {
            by_inbox.entry(inbox).or_default().push(*id);
        }
    }
    let mut back = false;
    for (inbox, ids) in by_inbox {
        if app.run("mail.move", json!({"ids": ids, "folder": inbox})).is_ok() {
            app.done.items.retain(|i| !ids.contains(&i.id));
            back = true;
        }
    }
    back
}

/// A group's round at `center` (of `radius`, [`round_at`]), before its heading `heading`: a click marks the whole group done. At
/// rest a faint ring (`ring`), or nothing (variant D: it shows under the pointer, as a row's does).
pub(super) fn group_round(app: &mut MailApp, ui: &Ui, heading: Rect, (center, radius): (Pos2, f32), ring: bool, rows: &[Row], first: usize) {
    let at = Rect::from_center_size(center, vec2(2.0 * radius + 6.0, 2.0 * radius + 6.0));
    let t = Tokens::get(ui.ctx());
    let resp = ui.interact(at, ui.scope_id().with(("group_done", first)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let n = group_ids(rows, first).len();
    let resp = round_tip(app, resp, &tln!(n, "Mark {n} message as done", "Mark these {n} messages as done"));
    app.hit.add("doneGroup", first as u64, at);
    let over = ui.rect_contains_pointer(heading.union(at));
    if over || resp.hovered() {
        paint_round_of(ui, &t, center, radius, resp.hovered(), false);
    } else if ring {
        // At rest a faint ring: the group can be done in a click.
        ui.painter().circle_stroke(center, radius - 0.6, Stroke::new(1.0, t.border_strong));
    }
    if resp.clicked() {
        let ids = group_ids(rows, first);
        mark(app, &ids);
    }
}

/// A quick action of a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Quick {
    Read,
    Pin,
    Move,
    Delete,
    /// « Prioritaire » (⚡): in or out of it (priority.rs).
    Priority,
    /// « Plus tard » (the clock): its times, or bring it back now, where the mailbox's server keeps it (snooze_hosted.rs).
    Snooze,
}

/// A row's quick actions, right to left from its end: delete, move, the clock of « Plus tard » where its server keeps it, flag,
/// pin, read, and ⚡ where « Prioritaire » is offered.
pub(super) struct Bar {
    buttons: Vec<(Quick, Response, Rect)>,
    /// The mailbox of the row's message on the server and its JMAP id, and whether it is in « Prioritaire », where it is offered.
    priority: Option<(String, String, bool)>,
    /// Where the leftmost starts: the marks before it keep clear of it.
    pub(super) left: f32,
}

/// The quick actions of the row under the pointer (or whose move menu is open), on the sender's line at the row's end.
pub(super) fn bar(app: &mut MailApp, ui: &Ui, key: (Id, u16), row: &Row, m: &Message, rect: Rect, line1: f32) -> Bar {
    let unread = row.unread > 0;
    let mut at = Rect::from_center_size(pos2(rect.max.x - QUICK.x / 2.0 - 4.0, line1), QUICK);
    let mut buttons = Vec::new();
    // ⚡: where « Prioritaire » is offered, and among search results, for a message of an Inbox its server has (priority.rs).
    let priority = super::priority::bolt_of(app, m);
    let mut quicks = vec![Quick::Delete, Quick::Move];
    if crate::snooze_hosted::offered(app, &row.members) || crate::snooze_hosted::returnable(app, &row.members) {
        quicks.push(Quick::Snooze);
    }
    // (One pin: the flag is it, `Session::one_pin`.)
    quicks.extend([Quick::Pin, Quick::Read]);
    if priority.is_some() {
        quicks.push(Quick::Priority);
    }
    for quick in quicks.iter().copied() {
        let tip = match quick {
            Quick::Snooze => tlc!("snooze", "Later"),
            Quick::Priority if priority.as_ref().is_some_and(|(_, _, on)| *on) => tl!("Take out of Priority"),
            Quick::Priority => tl!("Put in Priority"),
            Quick::Delete => tl!("Delete"),
            Quick::Move => tl!("Move"),
            Quick::Pin if m.pinned => tl!("Unpin"),
            Quick::Pin => tl!("Pin"),
            Quick::Read if unread => tl!("Mark as read"),
            Quick::Read => tl!("Mark as unread"),
        };
        let resp = ui.interact(at, ui.scope_id().with(("msg_quick", quick as u8, key)), Sense::click()).on_hover_text(tip);
        let name = match quick {
            Quick::Delete => "doneQuickDelete",
            Quick::Move => "doneQuickMove",
            Quick::Pin => "doneQuickPin",
            Quick::Read => "doneQuickRead",
            Quick::Priority => "doneQuickPriority",
            Quick::Snooze => "doneQuickSnooze",
        };
        app.hit.add(name, row.id, at);
        buttons.push((quick, resp, at));
        at = at.translate(vec2(-(QUICK.x + QUICK_GAP), 0.0));
    }
    let left = buttons.last().map_or(rect.max.x, |(_, _, r)| r.min.x);
    Bar { buttons, priority, left }
}

/// Whether the row's move menu, or its menu of « Plus tard »'s times, is open: its quick actions stay while the pointer is in it.
pub(super) fn menu_open(ui: &Ui, key: (Id, u16)) -> bool {
    [Quick::Move, Quick::Snooze].iter().any(|quick| {
        let id = ui.scope_id().with(("msg_quick", *quick as u8, key));
        egui::Popup::is_id_open(ui.ctx(), id.with("popup"))
    })
}

/// Paint the quick actions.
pub(super) fn paint_bar(ui: &Ui, t: &Tokens, bar: &Bar, row: &Row, m: &Message) {
    let p = ui.painter();
    for (quick, resp, at) in &bar.buttons {
        if resp.hovered() {
            p.rect_filled(*at, 4.0, t.pressed);
        }
        if *quick == Quick::Priority {
            let on = bar.priority.as_ref().is_some_and(|(_, _, on)| *on);
            let color = if on {
                t.selection_edge
            } else if resp.hovered() {
                t.text
            } else {
                t.text_dim
            };
            super::priority::paint_bolt(p, at.center(), color);
            if on {
                super::priority::fill_bolt(p, at.center(), color);
            }
            continue;
        }
        let (icon, on) = match quick {
            Quick::Delete => ("delete", false),
            Quick::Move => ("move", false),
            Quick::Pin => ("pin", m.pinned),
            Quick::Read if row.unread > 0 => ("markRead", false),
            Quick::Read => ("markUnread", false),
            Quick::Snooze => ("clock", false),
            // (Drawn above.)
            Quick::Priority => continue,
        };
        let color = if on || resp.hovered() { t.text } else { t.text_dim };
        crate::icons::paint(p, Rect::from_center_size(at.center(), vec2(16.0, 16.0)), icon, color, t.accent);
    }
}

/// Do what was clicked in the quick actions, and keep the move menu while it is open. `true` when the row went (deleted,
/// moved).
pub(super) fn bar_clicks(app: &mut MailApp, bar: &Bar, row: &Row) -> bool {
    let unread = row.unread > 0;
    for (quick, resp, _) in &bar.buttons {
        if *quick == Quick::Move {
            let mut moved = false;
            egui::Popup::menu(resp).show(|ui| {
                ui.set_min_width(180.0);
                crate::ribbon::folder_menu_of(ui, app, Some(row.id), |app, folder| {
                    moved = app.run("mail.move", json!({"folder": folder, "ids": row.members})).is_ok();
                });
            });
            if moved {
                return true;
            }
            continue;
        }
        if *quick == Quick::Snooze {
            let mut gone = false;
            egui::Popup::menu(resp).show(|ui| {
                gone = crate::snooze_hosted::menu(ui, app, &row.members);
            });
            if gone {
                return true;
            }
            continue;
        }
        if !resp.clicked() {
            continue;
        }
        let (command, args) = match quick {
            Quick::Delete => ("mail.delete", json!({"ids": row.members})),
            Quick::Pin => ("mail.pin", json!({"ids": [row.id]})),
            Quick::Read if unread => ("mail.markRead", json!({"ids": row.members})),
            Quick::Read => ("mail.markUnread", json!({"ids": [row.id]})),
            Quick::Move | Quick::Snooze => continue,
            Quick::Priority => {
                if let Some((account, email, on)) = bar.priority.clone() {
                    crate::nora::sorting::act(app, crate::nora::sorting::Intent::Priority { account, email, on: !on });
                }
                return false;
            }
        };
        let _ = app.run(command, args);
        return *quick == Quick::Delete;
    }
    false
}

/// « Marqués comme traités (N) » above the list, while something was marked done: its heading folds or opens it, « Tout
/// annuler » puts them all back, and open, each with « Annuler ».
pub(super) fn section(app: &mut MailApp, ui: &mut Ui) {
    let shown = here(app);
    if shown.is_empty() {
        return;
    }
    let t = Tokens::get(ui.ctx());
    let n = shown.len();
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEAD_H), Sense::hover());
    app.hit.add("doneSection", 0, head);
    let all_words = tl!("Undo all");
    let all_w = ui.painter().layout_no_wrap(all_words.to_string(), regular(12.0), t.accent_text).size().x;
    let all_at = Rect::from_center_size(pos2(head.max.x - 14.0 - all_w / 2.0, head.center().y), vec2(all_w + 8.0, 22.0));
    let fold_at = Rect::from_min_max(head.min, pos2(all_at.min.x - 6.0, head.max.y));
    let fold = ui
        .interact(fold_at, EguiId::unique("done_section_fold"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(if app.done.open { tl!("Hide what was marked as done") } else { tl!("Show what was marked as done") });
    let all = ui.interact(all_at, EguiId::unique("done_section_undo_all"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    app.hit.add("doneUndoAll", 0, all_at);
    let p = ui.painter();
    paint_round(ui, &t, pos2(head.min.x + ROUND_X, head.center().y), false, true);
    let title = crate::i18n::fmt(tl!("Marked as done ({count})"), &[("count", &n.to_string())]);
    let x = head.min.x + LEAD + 14.0;
    let w = paint_clipped(p, pos2(x, head.center().y), (all_at.min.x - x - 24.0).max(0.0), &title, semibold(12.0), t.group_label);
    let chevron = pos2(x + w + 10.0, head.center().y);
    let icon = if app.done.open { "expanded" } else { "collapsed" };
    crate::icons::paint(p, Rect::from_center_size(chevron, vec2(10.0, 10.0)), icon, t.text_dim, t.accent);
    if all.hovered() {
        p.rect_filled(all_at, 4.0, t.hover);
    }
    p.text(all_at.center(), Align2::CENTER_CENTER, all_words, regular(12.0), t.accent_text);
    let mut undo_one = None;
    if app.done.open {
        let items = shown;
        let height = ROW_H * (items.len() as f32).min(ROWS_SHOWN);
        egui::ScrollArea::vertical().id_salt("done_section_rows").max_height(height).auto_shrink([false, true]).show(ui, |ui| {
            for item in &items {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
                let words = tl!("Undo");
                let undo_w = ui.painter().layout_no_wrap(words.to_string(), regular(12.0), t.accent_text).size().x;
                let undo_at = Rect::from_center_size(pos2(r.max.x - 14.0 - undo_w / 2.0, r.center().y), vec2(undo_w + 8.0, 20.0));
                let resp = ui
                    .interact(undo_at, ui.scope_id().with(("done_undo", item.id)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(tl!("Put it back where it was"));
                app.hit.add("doneUndo", item.id, undo_at);
                let p = ui.painter();
                if resp.hovered() {
                    p.rect_filled(undo_at, 4.0, t.hover);
                }
                paint_round(ui, &t, pos2(r.min.x + ROUND_X, r.center().y), false, true);
                let x = r.min.x + LEAD + 14.0;
                let room = (undo_at.min.x - x - 10.0).max(0.0);
                let who_w = paint_clipped(p, pos2(x, r.center().y), (room * 0.4).min(room), &item.who, semibold(12.0), t.text);
                let subject = if item.subject.is_empty() { tl!("(no subject)") } else { item.subject.as_str() };
                paint_clipped(p, pos2(x + who_w + 10.0, r.center().y), (room - who_w - 10.0).max(0.0), subject, regular(12.0), t.text_dim);
                p.text(undo_at.center(), Align2::CENTER_CENTER, words, regular(12.0), t.accent_text);
                if resp.clicked() {
                    undo_one = Some(item.id);
                }
            }
        });
    }
    ui.painter().line_segment(
        [pos2(ui.min_rect().min.x + 12.0, ui.cursor().min.y), pos2(ui.min_rect().max.x - 10.0, ui.cursor().min.y)],
        Stroke::new(1.0, t.border_faint),
    );
    if fold.clicked() {
        app.done.open = !app.done.open;
    }
    if all.clicked() {
        undo_all(app);
    } else if let Some(id) = undo_one {
        undo(app, id);
    }
}

/// The panel of what was marked done, in the list of variant D: how long it stays once something was marked done, its widest,
/// the room it keeps round it, and its rows.
const FLASH_SECONDS: f64 = 6.0;
const PANEL_MAX_W: f32 = 460.0;
const PANEL_ROOM: f32 = 12.0;
const PANEL_PAD: f32 = 12.0;
const PANEL_ROW_H: f32 = 38.0;
const PANEL_ROWS: usize = 5;

/// What the panel shows: what was marked done today, in an open group of Principal that group's alone.
fn panel_items(app: &MailApp) -> Vec<Item> {
    let group = super::bundle::open_group(app.session.view.filter).filter(|_| offered(app));
    here(app).into_iter().filter(|i| group.is_none_or(|g| app.session.mailbox.message(i.id).is_some_and(|m| m.stream == Some(g)))).collect()
}

/// How many the chip of the list's header counts: what was marked done today (the panel's).
pub(super) fn count(app: &MailApp) -> usize {
    panel_items(app).len()
}

/// The tick and its count beside « Afficher les traités », right of `right`, its middle on `y`: a click brings the panel and
/// lists all of them, another puts it away. How wide it is.
pub(super) fn chip(app: &mut MailApp, ui: &Ui, t: &Tokens, right: f32, y: f32, n: usize) -> f32 {
    let words = n.to_string();
    let words_w = ui.painter().layout_no_wrap(words.clone(), semibold(12.5), t.text).size().x;
    let size = vec2(30.0 + words_w, 28.0);
    let at = Rect::from_min_size(pos2(right - size.x, y - size.y / 2.0), size);
    let resp = ui
        .interact(at, ui.scope_id().with("done_chip"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(if app.done.open { tl!("Hide what was marked as done") } else { tl!("Show what was marked as done") });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Marked as done")));
    app.hit.add("doneChip", 0, at);
    let p = ui.painter();
    let fill = if app.done.open {
        t.accent_soft
    } else if resp.hovered() {
        t.hover
    } else {
        Color32::TRANSPARENT
    };
    p.rect(at, egui::CornerRadius::same(14), fill, Stroke::new(1.0, t.border), egui::StrokeKind::Inside);
    paint_round_of(ui, t, pos2(at.min.x + 14.0, at.center().y), 7.0, false, true);
    p.text(pos2(at.min.x + 26.0, at.center().y), Align2::LEFT_CENTER, words, semibold(12.5), t.text);
    if resp.clicked() {
        app.done.open = !app.done.open;
        app.done.until = None;
    }
    size.x
}

/// What a click in the panel asks.
enum Asked {
    UndoThese(Vec<Id>),
    UndoAll,
    ShowAll,
    Close,
}

/// The panel over the foot of the list of variant D, while something was marked done a few seconds ago or the person brought it
/// back (`chip`): one line for what was just done, or all of today's rows with « Tout annuler ».
pub(super) fn panel(app: &mut MailApp, ui: &mut Ui) {
    let items = panel_items(app);
    let now = ui.input(|i| i.time);
    if std::mem::take(&mut app.done.fresh) {
        app.done.until = Some(now + FLASH_SECONDS);
    }
    if items.is_empty() {
        app.done.open = false;
        app.done.until = None;
        return;
    }
    let flashing = app.done.until.is_some_and(|until| now < until);
    if !flashing {
        app.done.until = None;
    }
    if !app.done.open && !flashing {
        return;
    }
    let t = Tokens::get(ui.ctx());
    let ctx = ui.ctx().clone();
    let full = app.done.open;
    // The list's foot: the panel stands over it, the last rows under it.
    let room = ui.max_rect().intersect(ui.clip_rect());
    let width = (room.width() - 2.0 * PANEL_ROOM).clamp(240.0, PANEL_MAX_W);
    let rows = items.len().min(PANEL_ROWS);
    let height = if full { 36.0 + PANEL_ROW_H * rows as f32 + 44.0 + 2.0 * PANEL_PAD } else { 40.0 + 2.0 * PANEL_PAD };
    let pos = pos2(room.min.x + PANEL_ROOM, (room.max.y - PANEL_ROOM - height).max(room.min.y));
    let mut asked: Option<Asked> = None;
    let area = egui::Area::new(egui::Id::unique("done_panel")).order(egui::Order::Foreground).fixed_pos(pos).constrain(false).show(&ctx, |ui| {
        egui::Frame::NONE
            .fill(t.surface)
            .stroke(Stroke::new(1.0, t.border))
            .corner_radius(egui::CornerRadius::same(14))
            .shadow(egui::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(if t.dark { 110 } else { 34 }) })
            .inner_margin(egui::Margin::same(PANEL_PAD as i8))
            .show(ui, |ui| {
                ui.set_width(width - 2.0 * PANEL_PAD);
                ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                asked = if full { panel_all(app, ui, &t, &items) } else { panel_line(app, ui, &t, &items) };
            });
    });
    app.hit.add("doneSection", 0, area.response.rect);
    // The pointer on it keeps it; else it goes by itself, and the window is drawn again to see it go.
    if ctx.input(|i| i.pointer.hover_pos()).is_some_and(|at| area.response.rect.contains(at)) && app.done.until.is_some() {
        app.done.until = Some(now + FLASH_SECONDS);
    }
    if app.done.until.is_some() {
        ctx.request_repaint_after(std::time::Duration::from_millis(300));
    }
    match asked {
        Some(Asked::UndoThese(ids)) => undo_these(app, &ids),
        Some(Asked::UndoAll) => {
            let all: Vec<Id> = items.iter().map(|i| i.id).collect();
            undo_these(app, &all);
        }
        Some(Asked::ShowAll) => {
            app.done.open = true;
            app.done.until = None;
        }
        Some(Asked::Close) => {
            app.done.open = false;
            app.done.until = None;
        }
        None => {}
    }
}

/// The panel as one line: what was just marked done, « Annuler » and « Voir tout (N) ».
fn panel_line(app: &mut MailApp, ui: &mut Ui, t: &Tokens, items: &[Item]) -> Option<Asked> {
    let newest = items.first()?;
    let batch: Vec<&Item> = items.iter().take_while(|i| i.at == newest.at).collect();
    let said = if batch.len() == 1 {
        tl!("Marked as done").to_owned()
    } else {
        tln!(batch.len(), "{n} message marked as done", "{n} messages marked as done")
    };
    let detail = if batch.len() == 1 {
        let subject = if newest.subject.is_empty() { tl!("(no subject)") } else { newest.subject.as_str() };
        format!("{} · {}", newest.who, subject)
    } else {
        String::new()
    };
    let mut asked = None;
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let cross = crate::widgets::icon_button(ui, "close", tl!("Close"), 14.0, true);
        app.hit.add("doneClose", 0, cross.rect);
        if cross.clicked() {
            asked = Some(Asked::Close);
        }
        let all = button(ui, t, Kind::Link, tl!("See all"));
        app.hit.add("doneSeeAll", 0, all.rect);
        if all.clicked() {
            asked = Some(Asked::ShowAll);
        }
        let undo = button(ui, t, Kind::Quiet, tl!("Undo"));
        app.hit.add("doneUndoBatch", 0, undo.rect);
        if undo.clicked() {
            asked = Some(Asked::UndoThese(batch.iter().map(|i| i.id).collect()));
        }
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            paint_round_of_at(ui, t, 11.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add(egui::Label::new(egui::RichText::new(said).font(semibold(13.5)).color(t.text)).truncate());
                if !detail.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(detail).font(regular(12.0)).color(t.text_dim)).truncate());
                }
            });
        });
    });
    asked
}

/// The panel with all of today's: its heading with « Tout annuler » and the cross, then a row each with « Annuler ».
fn panel_all(app: &mut MailApp, ui: &mut Ui, t: &Tokens, items: &[Item]) -> Option<Asked> {
    let mut asked = None;
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 36.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let cross = crate::widgets::icon_button(ui, "close", tl!("Close"), 14.0, true);
        app.hit.add("doneClose", 0, cross.rect);
        if cross.clicked() {
            asked = Some(Asked::Close);
        }
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            paint_round_of_at(ui, t, 11.0);
            let title = crate::i18n::fmt(tl!("Marked as done ({count})"), &[("count", &items.len().to_string())]);
            ui.add(egui::Label::new(egui::RichText::new(title).font(semibold(14.0)).color(t.text)).truncate());
        });
    });
    egui::ScrollArea::vertical().id_salt("done_panel_rows").max_height(PANEL_ROW_H * PANEL_ROWS as f32).auto_shrink([false, true]).show(ui, |ui| {
        for item in items {
            ui.allocate_ui_with_layout(vec2(ui.available_width(), PANEL_ROW_H), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let undo = button(ui, t, Kind::Link, tl!("Undo")).on_hover_text(tl!("Put it back where it was"));
                app.hit.add("doneUndo", item.id, undo.rect);
                if undo.clicked() {
                    asked = Some(Asked::UndoThese(vec![item.id]));
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let subject = if item.subject.is_empty() { tl!("(no subject)") } else { item.subject.as_str() };
                    ui.add(egui::Label::new(egui::RichText::new(format!("{}  ", item.who)).font(semibold(13.0)).color(t.text)).truncate());
                    ui.add(egui::Label::new(egui::RichText::new(subject).font(regular(13.0)).color(t.text_dim)).truncate());
                });
            });
        }
    });
    // « Tout annuler » under the rows, at the right.
    ui.add_space(6.0);
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let all = button(ui, t, Kind::Quiet, tl!("Undo all"));
        app.hit.add("doneUndoAll", 0, all.rect);
        if all.clicked() {
            asked = Some(Asked::UndoAll);
        }
    });
    asked
}

/// « Traité » among the actions of the message being read, where it is offered: the message is marked done and the panel it is
/// read in goes back to the list (the next message is selected, and the panel stays shut on it).
pub(crate) fn reading_button(app: &mut MailApp, ui: &mut Ui, m: &Message) {
    if !reading_offered(app, m) {
        return;
    }
    let label = tlc!("done", "Done");
    let button = crate::widgets::icon_text_button(ui, "check", label, true);
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    app.hit.add("readingDone", m.id, button.rect);
    let button = button.on_hover_text(tl!("Mark as done"));
    if button.clicked() {
        super::reading_over::done(app, m.id);
    }
}

/// What the bar over a message shown as a page has of a row's quick actions, as icons of their own: Prioritaire where it is offered,
/// read or not, Pin, Move.
pub(crate) fn reading_quick(app: &mut MailApp, ui: &mut Ui, t: &Tokens, m: &Message) {
    if m.id == 0 || m.draft {
        return;
    }
    let icon = |app: &mut MailApp, ui: &mut Ui, name: &str, words: &str, hit: &'static str| {
        let resp = crate::widgets::icon_button(ui, name, words, 17.0, true);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words));
        app.hit.add(hit, m.id, resp.rect);
        resp
    };
    if let Some((account, email, on)) = super::priority::bolt_of(app, m) {
        let words = if on { tl!("Take out of Priority") } else { tl!("Put in Priority") };
        let resp = icon(app, ui, "", words, "readingPriority");
        super::priority::paint_bolt(ui.painter(), resp.rect.center(), if on { t.selection_edge } else { t.icon });
        if on {
            super::priority::fill_bolt(ui.painter(), resp.rect.center(), t.selection_edge);
        }
        if resp.clicked() {
            crate::nora::sorting::act(app, crate::nora::sorting::Intent::Priority { account, email, on: !on });
        }
    }
    let unread = !m.read;
    let (name, words, command) =
        if unread { ("markRead", tl!("Mark as read"), "mail.markRead") } else { ("markUnread", tl!("Mark as unread"), "mail.markUnread") };
    if icon(app, ui, name, words, "readingUnread").clicked() {
        let _ = app.run(command, json!({"ids": [m.id]}));
    }
    // (Pinned, it wears the colour of what is on, as the bolt does.)
    let resp = icon(app, ui, if m.pinned { "" } else { "pin" }, if m.pinned { tl!("Unpin") } else { tl!("Pin") }, "readingPin");
    if m.pinned {
        crate::icons::paint(ui.painter(), Rect::from_center_size(resp.rect.center(), vec2(17.0, 17.0)), "pin", t.selection_edge, t.accent);
    }
    if resp.clicked() {
        let _ = app.run("mail.pin", json!({"ids": [m.id]}));
    }
    let resp = icon(app, ui, "move", tl!("Move"), "readingMove");
    egui::Popup::menu(&resp).show(|ui| {
        ui.set_min_width(180.0);
        crate::ribbon::folder_menu_of(ui, app, Some(m.id), |app, folder| {
            let _ = app.run("mail.move", json!({"folder": folder, "ids": [m.id]}));
        });
    });
}

/// Whether « Traité » is offered for the message being read.
pub(crate) fn reading_offered(app: &MailApp, m: &Message) -> bool {
    m.id != 0 && offered(app)
}

/// What [`reading_button`] takes of the row of actions, beside the others: its words, and the room between two.
pub(crate) fn reading_room(app: &MailApp, ui: &Ui, spacing: f32) -> f32 {
    if offered(app) { crate::widgets::icon_text_width(ui, tlc!("done", "Done")) + spacing } else { 0.0 }
}

/// A full round with its tick, `radius` wide, at the cursor: what was done.
fn paint_round_of_at(ui: &mut Ui, t: &Tokens, radius: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(2.0 * radius, 2.0 * radius), Sense::hover());
    paint_round_of(ui, t, r.center(), radius, false, true);
}

#[cfg(test)]
#[path = "done_tests.rs"]
mod tests;
