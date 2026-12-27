// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mail: the folder pane, the message list and the reading pane (or the message being written).
//!
//! The message list is laid out to the pixel from classic Outlook's at 100 %: every number below
//! is a distance measured there, in points (pixels at 100 %).

use std::sync::Arc;

use egui::{Align2, Color32, Rect, Sense, Stroke, Ui, pos2, vec2};
use mailcraft_engine::cmd::sync_progress::RunState;
use mailcraft_engine::list::Row;
use mailcraft_engine::{Drawn, Filter, Pane, SortBy};
use mailcraft_model::sync::SyncPhase;
use mailcraft_model::{AccountKind, FlagStatus, FolderKind, Id, Importance, Message};
use serde_json::json;

use crate::theme::{Tokens, paint_clipped, regular, semibold};
use crate::widgets::{OVERLAY_SCROLL_INSET, overlay_scroll_style, scroll_ink};
use crate::{MailApp, icons};

pub(crate) mod columns;
mod server_rows;
// //// Neoffice — the inbox's tabs by kind of sender, the boxes to tick messages and the bar to archive them.
mod stream_tabs;
// //// Neoffice — « Traité » as Spark has it: a round to mark a row or a group done, a row's quick actions, what was done (done.rs);
// //// Neoffice — public for a host that keeps what was done between visits (its `Item`).
pub mod done;
// //// Neoffice — the list's short header as Spark has it (variant D): the view's name and its menu, Show done, search, new message.
pub(crate) mod header;
// //// Neoffice — the groups of Principal (variant D): its notifications and its newsletters, each a row that opens them.
mod bundle;
// //// Neoffice — « Prioritaire » at the head of Principal, and « Nouveaux expéditeurs » over it (variant D).
pub(crate) mod new_senders;
pub(crate) mod priority;
// //// Neoffice — the page of a search before anything is typed, as Spark has it (light_chrome.rs).
pub(crate) mod search_page;
// //// Neoffice — the reading pane as a panel that comes over the list (`Pane::Over`).
pub(crate) mod reading_over;
// //// Neoffice — the buttons of the cards over the list, as the design system draws them (new senders, what was marked done).
mod card_buttons;

// //// Neoffice — the list as Spark has it (variant D) where the mail is a hosting page's (a session that keeps nothing of its own):
// the short header (header.rs), one mark at a row's left (the unread dot, the round of « Traité » under the pointer), no box to tick
// (a click selects, ⌘/Ctrl and Shift add), the day's titles with their round, Nora's bar over the list (nora/ask_bar.rs). The
// desktop keeps upstream's list.
pub(crate) fn spark_list(app: &MailApp) -> bool {
    !app.session.keeps_local
}

// //// Neoffice — a day's title in variant D: its height, and its text.
const D_GROUP_H: f32 = 36.0;
const D_GROUP_TEXT: f32 = 13.0;
// //// Neoffice — and the room a conversation's arrow takes after the lead column.
const D_ARROW: f32 = 18.0;
// //// Neoffice — a row of variant D is one line, this high, where the list is at least this wide; its picture's radius there, and
// //// Neoffice — the room such a list leaves at each of its sides (as Spark: its rows have air round them, and no line between them).
const D_ONE_LINE_H: f32 = 42.0;
const D_ONE_LINE_MIN: f32 = 720.0;
const D_ONE_LINE_RADIUS: f32 = 13.0;
const D_SIDE_ROOM: f32 = 12.0;
// //// Neoffice — a chosen row, or the one under the pointer, is a rounded fill without an edge (variant D).
const D_ROW_CORNER: f32 = 8.0;

// //// Neoffice — the radius of a row's picture: smaller in variant D's single line.
fn picture_radius(d: bool, one: bool) -> f32 {
    if d && one { D_ONE_LINE_RADIUS } else { AVATAR_RADIUS }
}

// //// Neoffice — the room at each side of variant D's list in `width` (`D_SIDE_ROOM`): its header keeps it too. None in a list as
// //// Neoffice — narrow as the one beside a message.
pub(super) fn side_room(width: f32) -> f32 {
    if width >= D_SIDE_ROOM_MIN { D_SIDE_ROOM } else { 0.0 }
}
const D_SIDE_ROOM_MIN: f32 = 480.0;

// //// Neoffice — where the words over the rows start in a list `width` wide: as the senders' names, under its title.
fn words_at(width: f32) -> f32 {
    side_room(width) + if width >= D_SIDE_ROOM_MIN { done::D_LEAD } else { 16.0 }
}
// //// Neoffice — the subject and the preview of that line.
const D_ONE_LINE_TEXT: f32 = 14.0;
// //// Neoffice — the sender's name in variant D, and the time.
const D_SENDER_TEXT: f32 = 14.0;
const D_DATE_TEXT: f32 = 12.5;

// //// Neoffice — the rows are one line (variant D: where the list is wide enough): said by the list, read by its rows.
fn say_one_line(ui: &Ui, one: bool) {
    ui.data_mut(|d| d.insert_temp(egui::Id::unique("d_one_line"), one));
}

// //// Neoffice — (see `say_one_line`.)
fn one_line(ui: &Ui) -> bool {
    ui.data(|d| d.get_temp::<bool>(egui::Id::unique("d_one_line"))).unwrap_or(false)
}

// //// Neoffice — the sender's column of variant D's single line: 30 % of the row's text, from 70 to 230 (the design's).
fn d_sender_width(room: f32) -> f32 {
    (room * 0.3).clamp(ONE_LINE_SENDER_MIN, 230.0).min(room.max(0.0))
}

/// What a drag out of the message list carries: the messages to file in the folder they are
/// let go over (`nav::folder_row` takes them).
pub(crate) struct MessageDrag(pub Vec<Id>);

/// A group heading in the list (Today, Yesterday…): a box with a line round it.
const GROUP_H: f32 = 25.0;
/// A group heading's text: 9 pt.
const GROUP_TEXT: f32 = 12.0;
/// The sender's name, and the tabs above the list: 11 pt.
const SENDER_TEXT: f32 = 15.0;
/// Subject, time and preview: 8 pt.
const LIST_TEXT: f32 = 11.0;
/// How the list is arranged, in its header: 9 pt.
const SORT_TEXT: f32 = 12.0;
/// The list's header (the filter's tabs, the arrangement). Its last pixel row is the line under
/// the tab in use.
const HEADER_H: f32 = 48.0;
/// From one tab in the header to the next.
const TAB_GAP: f32 = 14.0;
/// The least of a tab's name that is worth showing.
const TAB_MIN: f32 = 22.0;
/// What is in a row keeps this far from the list's left edge: the line under it, the box of a
/// group heading, the bar an unread message wears and the fill of a selected one start here.
const ROW_INSET: f32 = 2.0;
/// How wide the read/unread switch at a row's left edge is.
const READ_STRIP: f32 = 12.0;
/// How wide the stripe of an account's colour is at a row's left edge (#893).
const ACCOUNT_STRIPE: f32 = 3.0;
/// Where a row's text starts, from the list's left edge.
const TEXT_LEFT: f32 = 30.0;
/// How far in the messages listed under their open conversation start (#503).
const UNDER_INDENT: f32 = 18.0;
/// Rows end this far from the list's right edge: a gap, the scroll bar's lane, and its margin.
const SCROLL_LANE: f32 = SCROLL_GAP + SCROLL_TRACK + SCROLL_MARGIN;
const SCROLL_GAP: f32 = 7.0;
const SCROLL_TRACK: f32 = 17.0;
const SCROLL_MARGIN: f32 = 5.0;
/// The scroll bar's handle, in the middle of its lane.
const SCROLL_HANDLE: f32 = 9.0;
/// The ends of the lane, each with an arrow in it: the handle travels between them.
const SCROLL_END: f32 = 19.0;
/// The time ends this far from a row's right end. What is right of it is the flag's column.
const TIME_RIGHT: f32 = 24.0;
/// Sender, subject and preview end this far from a row's right end, where the time's column
/// starts: every row's text stops at the same place, whatever its time.
const TEXT_RIGHT: f32 = 98.0;
/// Where a quick action (delete, flag) on the row under the pointer takes a click.
const QUICK_TARGET: egui::Vec2 = egui::vec2(28.0, 22.0);
/// The clear space between the quick actions, and between them and the marks before them.
const QUICK_GAP: f32 = 6.0;
/// How far in from the list's sides a selected row's card is drawn (where it has an outline
/// rather than a bar).
const ROW_CARD_INSET: f32 = 4.0;
/// The clear space between the quick actions and the card's right edge, so that a hovered
/// action's shade stays inside the card's outline.
const QUICK_CARD_GAP: f32 = 2.0;
/// The middle of the sender's capitals, from a row's top: they stand 15 below the line above.
const SENDER_Y: f32 = 21.0;
/// The middle of the subject's (and the time's) capitals, from a row's top.
const SUBJECT_Y: f32 = 37.5;
/// The top of the preview's first line box, from a row's top: its text ends 15 above the line
/// under a row.
const PREVIEW_TOP: f32 = 45.0;
/// From one line of preview to the next.
const PREVIEW_PITCH: f32 = 13.0;
/// A row with one line of preview, the line under it included.
const ROW_H: f32 = 72.0;
/// What a row loses without a preview: the preview's line and the gap above it.
const PREVIEW_FIRST: f32 = 15.0;
/// With sender images on, the picture before a row's text: its radius, its middle from the
/// row's top (level between the sender's and the subject's lines), and the room after it.
const AVATAR_RADIUS: f32 = 16.0;
// //// Neoffice — the room a row of variant D keeps for its sender and its subject beside its round, at the least: in a narrower
// //// Neoffice — row there is no round (`message_row`).
const D_ROUND_TEXT_MIN: f32 = 90.0;
const AVATAR_Y: f32 = 29.0;
const AVATAR_GAP: f32 = 10.0;

/// While messages are being dragged: a small label by the pointer saying how many.
fn drag_ghost(ui: &Ui) {
    let Some(drag) = egui::DragAndDrop::payload::<MessageDrag>(ui.ctx()) else { return };
    let Some(pos) = ui.ctx().pointer_interact_pos() else { return };
    let t = Tokens::get(ui.ctx());
    let text = tln!(drag.0.len(), "{n} message", "{n} messages");
    egui::Area::new(egui::Id::unique("message_drag_ghost")).order(egui::Order::Tooltip).fixed_pos(pos + vec2(14.0, 16.0)).interactable(false).show(
        ui.ctx(),
        |ui| {
            egui::Frame::NONE
                .fill(t.menu)
                .stroke(Stroke::new(1.0, t.border_strong))
                .corner_radius(4.0)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(text).font(regular(12.0)).color(t.text));
                });
        },
    );
}

// //// Neoffice — the least a message being written, or read beside Nora's pane, is left of the window's width (`message_room`).
pub(crate) const WRITING_MIN: f32 = 380.0;
// //// Neoffice — (see `WRITING_MIN`.)
pub(crate) const READING_MIN: f32 = 380.0;
// //// Neoffice — the narrowest the list is made while the message beside it keeps its room (`message_room`).
pub(crate) const LIST_MIN: f32 = 240.0;
// //// Neoffice — the narrowest a pane at the right of the window is made (Nora's, the Échanges).
pub(crate) const PANE_MIN: f32 = 240.0;
// //// Neoffice — the list's width a window starts with (`UiState::list_width`): the most of a wider list that
// //// Neoffice — `pane_in_message_place` counts.
pub(crate) const LIST_START: f32 = 380.0;

// //// Neoffice — whether Nora's pane, `pane` wide, takes the place of the message being read in a window `room` wide (what the
// //// Neoffice — panes at its right and the mail share), as Spark has it: where the list at the person's width (`list_width`,
// //// Neoffice — `LIST_MIN` to `LIST_START`: a wider list narrows first, as it did), the pane at its width and a readable message
// //// Neoffice — (`READING_MIN`) don't stand side by side. With the widths a window starts with (the list 380, the pane 330), below
// //// Neoffice — 1090. The folder pane, where it is shown, gives way before (`message_room`): it isn't counted.
pub(crate) fn pane_in_message_place(room: f32, list_width: f32, pane: f32) -> bool {
    let list = if list_width.is_finite() { list_width.clamp(LIST_MIN, LIST_START) } else { LIST_START };
    let pane = if pane.is_finite() { pane.max(PANE_MIN) } else { PANE_MIN };
    room < list + pane + READING_MIN
}

// //// Neoffice — whether the message beside the list is one being read in the reading pane at the right of the mail (none being
// //// Neoffice — written there): what Nora's pane may take the place of (`pane_in_message_place`).
pub(crate) fn reading_at_right(app: &MailApp) -> bool {
    app.session.view.module == mailcraft_engine::Module::Mail && app.session.view.reading_pane == Pane::Right && !composing_in_pane(app)
}

// //// Neoffice — the reading pane's message being written (#286): one in a window of its own isn't there.
fn composing_in_pane(app: &MailApp) -> bool {
    crate::windows::compose_window::pane_compose(app).is_some_and(|c| app.session.compose_id() == Some(c))
}

// //// Neoffice — what the message beside the list is doing, for the room it keeps (`message_room`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Beside {
    /// Nothing is kept: the list over the message (Bottom), or a message read with Nora's pane closed.
    Nothing,
    /// A message read beside Nora's pane: the folder pane gives way and the list narrows, never more (it is how the
    /// person goes to another message).
    Reading,
    /// A message being written: the folder pane gives way, the list narrows, then gives way too.
    Writing,
    /// Nora's pane in the place of the message being read (`pane_in_message_place`): the list takes the room, the folder pane
    /// stays where the list keeps its narrowest beside it, and the message comes back when the pane closes or the window widens.
    Pane,
}

// //// Neoffice — how the folder pane and the list make room for the message beside them in a narrow window (or beside
// Nora's pane, which takes its share first): a message being written keeps `WRITING_MIN` to be written in, one read beside
// Nora's pane `READING_MIN` where the list can narrow that far. The folder pane gives way first, then the list narrows to
// the room left, then (a message being written) gives way too; nothing of the person's own widths changes, and all comes
// back once the message is sent, saved or closed, or the pane closed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MessageRoom {
    /// The folder pane is drawn (it is shown and there is room for it).
    pub folders: bool,
    /// The list is drawn.
    pub list: bool,
    /// The list's width meanwhile, when it is narrower than the person's own.
    pub list_width: Option<f32>,
    /// The message is drawn beside the list (not while Nora's pane stands in its place: `Beside::Pane`).
    pub message: bool,
}

// //// Neoffice — see `MessageRoom`. `room`: the width the mail module has; `folders`: the folder pane's width when it is shown.
pub(crate) fn message_room(room: f32, folders: Option<f32>, list_width: f32, beside: Beside) -> MessageRoom {
    let keep = match beside {
        Beside::Nothing => return MessageRoom { folders: folders.is_some(), list: true, list_width: None, message: true },
        Beside::Pane => {
            return MessageRoom { folders: folders.is_some_and(|width| room - width >= LIST_MIN), list: true, list_width: None, message: false };
        }
        Beside::Reading => READING_MIN,
        Beside::Writing => WRITING_MIN,
    };
    let folders_shown = folders.is_some_and(|width| room - width >= LIST_MIN + keep);
    let left = room - if folders_shown { folders.unwrap_or_default() } else { 0.0 };
    let list = beside == Beside::Reading || left >= LIST_MIN + keep;
    let list_width = (list && list_width > left - keep).then_some((left - keep).max(LIST_MIN));
    MessageRoom { folders: folders_shown, list, list_width, message: true }
}

pub fn show(app: &mut MailApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    drag_ghost(ui);
    // The reading pane's message being written (#286): one in a window of its own isn't here.
    // //// Neoffice — (`composing_in_pane`, which `reading_at_right` reads too.)
    let composing = composing_in_pane(app);
    let pane = app.session.view.reading_pane;
    // //// Neoffice — the room the message beside the list keeps (`message_room`); the list over it (Bottom) takes nothing
    // of its width.
    // //// Neoffice — (none where the side menu has the folders: side_menu.rs.)
    let own_pane = app.services.host_menu.is_none() && !crate::nav::side_menu::on(app);
    let shown_folders = (own_pane && app.session.view.folder_pane).then_some(app.ui.folder_pane_width);
    let beside = match (pane, composing) {
        (Pane::Bottom, _) => Beside::Nothing,
        // //// Neoffice — over the list, a message written takes the place one read has: the list keeps its width (reading_over.rs).
        (Pane::Over, true) if !reading_over::page(app) => Beside::Nothing,
        (_, true) => Beside::Writing,
        // //// Neoffice — Nora's pane in the message's place where the window is too narrow for both (`pane_in_message_place`).
        (Pane::Right, false) if crate::nora::assist::in_message_place(app) => Beside::Pane,
        // //// Neoffice — the Échanges pane stands where Nora's does (exchanges.rs).
        (Pane::Right, false) if crate::nora::assist::shown(app) || crate::exchanges::shown(app) => Beside::Reading,
        _ => Beside::Nothing,
    };
    let room = message_room(ui.available_width(), shown_folders, app.ui.list_width, beside);
    // //// Neoffice — neither the pane nor its strip where a hosting page lists the folders in its own menu: the list starts at the window's left edge (host_menu.rs).
    // //// Neoffice — nor, while the message beside the list needs the room (`message_room`), the pane.
    // (The Folders view, #2727, is the pane: it shows even where the pane was hidden.)
    if own_pane && ((app.session.view.folder_pane && room.folders) || app.session.view.folder_list) {
        // //// Neoffice — where it was drawn, for the tests of what stands beside what (`folderPane`).
        let before = ui.available_rect_before_wrap();
        crate::nav::folder_pane(app, ui);
        let after = ui.available_rect_before_wrap();
        app.hit.add("folderPane", 0, Rect::from_min_max(before.min, pos2(after.min.x, before.max.y)));
    } else if own_pane && !app.session.view.folder_pane {
        // Hidden: a narrow strip stays, with the button that brings the pane back.
        crate::nav::folder_pane_strip(app, ui);
    }
    // //// Neoffice — (`composing` and `pane` are read above, for `message_room`.)
    // The list takes the whole width when the reading pane is off, unless a message is being written.
    // //// Neoffice — and while Nora's pane stands in the message's place (`Beside::Pane`); where each is drawn, for the tests of
    // //// Neoffice — what stands beside what (`mailList`, `readingPane`).
    // //// Neoffice — `Pane::Over`: the list has the whole width, and the message selected opens in a panel over it (reading_over.rs).
    // //// Neoffice — or in the list's place (`reading_over::page`), a message being written as one read.
    if pane == Pane::Over && composing {
        reading_over::writing(app, ui, &t);
        return;
    }
    if pane == Pane::Over && reading_over::page(app) && reading_over::up(app) {
        reading_over::full(app, ui, &t);
        return;
    }
    if ((pane == Pane::Off || pane == Pane::Over) && !composing) || !room.message {
        let drawn = egui::CentralPanel::default().frame(egui::Frame::NONE.fill(t.surface)).show(ui, |ui| list(app, ui));
        app.hit.add("mailList", 0, drawn.response.rect);
        if pane == Pane::Over && !composing && room.message {
            reading_over::show(app, ui, drawn.response.rect, &t);
        }
        return;
    }
    let frame = egui::Frame::NONE.fill(t.surface).stroke(Stroke::new(1.0, t.border));
    if pane == Pane::Bottom {
        let max = (ui.available_height() - 140.0).max(160.0);
        let h = if app.ui.list_height > 0.0 { app.ui.list_height } else { (ui.available_height() * 0.42).clamp(140.0, 520.0) };
        // The splitter under the list: egui names a panel's resize handle after the panel.
        let splitter = ui.scope_id().with_salt(egui::IdSalt::new("message_list")).with("__resize");
        let shown = egui::Panel::top("message_list")
            .default_size(h.min(max))
            .size_range(120.0..=max)
            .resizable(true)
            .frame(frame)
            .show(ui, |ui| list(app, ui));
        app.hit.add("messageList", 0, shown.response.rect);
        // Only the owner's resize of the splitter changes the height kept, by a drag (its last frame
        // included) or through assistive technology: a window too short for it lays the list out
        // shorter, and that isn't kept (#1372).
        let dragged = ui.ctx().read_response(splitter).is_some_and(|r| r.dragged() || r.drag_stopped());
        if dragged || splitter_asked(ui, splitter) {
            app.ui.list_height = shown.response.rect.height();
        }
    } else if room.list {
        // //// Neoffice — while the message beside the list needs the room, the list narrows to what is left, under another id,
        // so that the person's own width (the list's, and egui's memory of it) stays as it was; a message being written,
        // with less room still, has it give way (`message_room`).
        if let Some(width) = room.list_width {
            let drawn = egui::Panel::left("message_list_beside_writing").exact_size(width).resizable(false).frame(frame).show(ui, |ui| list(app, ui));
            // //// Neoffice — (`mailList`.)
            app.hit.add("mailList", 0, drawn.response.rect);
        } else {
            let max = (ui.available_width() - 260.0).max(260.0);
            restore_pane_width(ui, "message_list", app.ui.list_width.min(max));
            let shown = egui::Panel::left("message_list")
                .default_size(app.ui.list_width.min(max))
                .size_range(240.0..=max)
                .resizable(true)
                .frame(frame)
                .show(ui, |ui| list(app, ui));
            app.hit.add("messageList", 0, shown.response.rect);
            keep_pane_width(ui, "message_list", &mut app.ui.list_width, shown.response.rect.width());
            // //// Neoffice — (`mailList`.)
            app.hit.add("mailList", 0, shown.response.rect);
        }
    }
    // //// Neoffice — (where it is drawn: `readingPane`.)
    let reading = egui::CentralPanel::default().frame(egui::Frame::NONE.fill(t.surface)).show(ui, |ui| {
        if composing {
            // Each message being written has fields of its own (#286): two never share a caret.
            let compose = app.session.compose_id();
            ui.push_id(("compose", compose), |ui| crate::compose::show(app, ui));
        } else {
            crate::reading::show(app, ui);
        }
    });
    // //// Neoffice — (`readingPane`: see above.)
    app.hit.add("readingPane", 0, reading.response.rect);
    // Enter on a selected draft goes on writing it (#651). Only a new press that is the main
    // window's, with nothing focused: not a text field's, nor a dialog's.
    if !composing && app.session.sel.messages.len() == 1 {
        let draft = app.session.reading().and_then(|id| app.session.mailbox.messages.get(&id)).is_some_and(|m| m.draft);
        if draft && crate::keys::take_enter_alone(ui.ctx(), ui.layer_id()) {
            let _ = app.run("mail.editDraft", json!({}));
        }
    }
}

/// Before a left pane is shown: if the window has squeezed it narrower than the width the owner
/// chose (`kept`), forget egui's own memory of its width, so the pane starts again from `kept`
/// (limited for drawing by its range and the room there is) and grows back with the window.
pub(crate) fn restore_pane_width(ui: &Ui, panel: &'static str, kept: f32) {
    let id = ui.scope_id().with_salt(egui::IdSalt::new(panel));
    let dragging = ui.ctx().read_response(id.with("__resize")).is_some_and(|r| r.dragged());
    let drawn = ui.data(|d| d.get_temp::<f32>(id.with("__drawn")));
    if !dragging && drawn.is_some_and(|w| (w - kept).abs() > 0.5) {
        ui.data_mut(|d| d.remove::<egui::containers::panel::PanelState>(id));
    }
}

/// After a left pane is shown, `drawn` wide: only the owner's resize (a drag, its last frame
/// included, or assistive technology) changes the width kept; a window too small for it draws the
/// pane narrower, and that isn't kept.
pub(crate) fn keep_pane_width(ui: &Ui, panel: &'static str, kept: &mut f32, drawn: f32) {
    let id = ui.scope_id().with_salt(egui::IdSalt::new(panel));
    let resize = id.with("__resize");
    if ui.ctx().read_response(resize).is_some_and(|r| r.dragged() || r.drag_stopped()) || splitter_asked(ui, resize) {
        *kept = drawn;
    }
    ui.data_mut(|d| d.insert_temp(id.with("__drawn"), drawn));
}

/// Whether assistive technology asked the splitter `id` this frame to move (AccessKit's Increment,
/// Decrement or SetValue, which egui's panel answers by resizing).
fn splitter_asked(ui: &Ui, id: egui::Id) -> bool {
    use egui::accesskit::Action;
    ui.input(|i| [Action::Increment, Action::Decrement, Action::SetValue].into_iter().any(|a| i.has_accesskit_action_request(id, a)))
}

/// A row and the line under it: 72 with one line of preview (15 clear above the sender's
/// capitals and 15 under the preview's), 13 more for each further line, 57 with none. It depends
/// on nothing but the number of preview lines, so where a row is can be worked out without
/// laying out the rows before it.
fn row_height(preview_lines: u8) -> f32 {
    match preview_lines.min(3) {
        0 => ROW_H - PREVIEW_FIRST,
        n => ROW_H + f32::from(n - 1) * PREVIEW_PITCH,
    }
}

/// How far down a row's two lines go when there is nothing to preview: half the room the preview
/// lines would have had, so that the sender and the subject sit in the middle of the row.
fn empty_preview_drop(preview_lines: u8) -> f32 {
    match preview_lines.min(3) {
        0 => 0.0,
        n => (PREVIEW_FIRST + f32::from(n - 1) * PREVIEW_PITCH) / 2.0,
    }
}

/// How long, in seconds, a row's two lines take to move when its preview comes or goes, as when a
/// message's body arrives.
const EMPTY_PREVIEW_EASE: f32 = 0.2;

/// A row of the single-line list: the sender, the subject, the marks and the time on one line.
const ONE_LINE_H: f32 = 32.0;

/// The least a single-line row leaves for the sender's name.
const ONE_LINE_SENDER_MIN: f32 = 70.0;

/// How wide the sender's name is in a single-line row, of the room the row has for text: a third,
/// not less than 90 or more than 220 (and never more than the room).
fn one_line_sender_width(room: f32) -> f32 {
    (room / 3.0).clamp(ONE_LINE_SENDER_MIN, 220.0).min(room.max(0.0))
}

/// What a row gives up with tighter spacing (`view.density`): a single-line row stays centred on
/// its line, a taller one gives half of it up above the sender and half under its last line.
const TIGHTER_ONE_LINE: f32 = 6.0;
const TIGHTER_ROWS: f32 = 10.0;

/// How much shorter a row is with tighter spacing on (`tight`): nothing when it is off.
fn tightening(tight: bool, one_line: bool) -> f32 {
    match (tight, one_line) {
        (false, _) => 0.0,
        (true, true) => TIGHTER_ONE_LINE,
        (true, false) => TIGHTER_ROWS,
    }
}

/// What a row gives up in a dense look ([`Tokens::dense`], Classic Light, #1203), on top of
/// tighter spacing and in the same way: half above the sender and half under the last line.
const DENSE_ONE_LINE: f32 = 4.0;
const DENSE_ROWS: f32 = 8.0;

/// How wide the bar in the accent is down a selected row's left edge ([`Tokens::row_bar`]).
const ROW_BAR_W: f32 = 3.0;
/// How wide the bar in the accent is down an unread row's left edge with View › Highlight Unread
/// Messages (#2817).
const UNREAD_BAR_W: f32 = 4.0;

/// Where an unread row's bar (View › Highlight Unread Messages, #2817) starts: beside the
/// account's stripe when there is one, never under it, and in a look whose selection is a bar
/// (#1203) just right of where that bar goes, so that a selected row shows both.
fn unread_bar_left(rect: Rect, stripe: bool, row_bar: bool) -> f32 {
    let edge = if stripe { rect.min.x + 2.0 + ACCOUNT_STRIPE } else { rect.min.x + ROW_INSET };
    if row_bar { edge + ROW_BAR_W + 1.0 } else { edge }
}

/// How much shorter a row is in all: tighter spacing (`tight`) and a dense look (`dense`).
fn row_tightening(tight: bool, dense: bool, one_line: bool) -> f32 {
    let look = match (dense, one_line) {
        (false, _) => 0.0,
        (true, true) => DENSE_ONE_LINE,
        (true, false) => DENSE_ROWS,
    };
    tightening(tight, one_line) + look
}

/// A group heading of the list in the interface language: the engine's dates (`Today`) are
/// names the catalogue has, and so is the heading of what is pinned.
/// The owner's category names are drawn as they are spelt, never through the catalogue.
fn group_name(group: &str, category: bool) -> &str {
    if category {
        group
    } else if group == "Pinned" {
        tl!("Pinned")
    } else if group == mailcraft_engine::list::NO_CATEGORY {
        tl!("No category")
    } else {
        tl!(group)
    }
}

/// A group's heading on the list (#929): a chevron that shows whether the group is open, its
/// name, and for a collapsed group how many messages it has. The heading is the switch for its
/// group and nothing else: a click anywhere on it turns it over, by the pointer or from the
/// keyboard, and it selects no message. A collapsed group's row is drawn selected while the
/// keyboard is on it, which is what Right expands.
#[allow(clippy::too_many_arguments)]
fn group_heading(app: &mut MailApp, ui: &mut Ui, row: &Row, group: &str, gr: Rect, drawn: &Drawn, focus: Option<(Id, u16)>, t: &Tokens) {
    let name = group_name(group, row.category);
    // A heading is a switch only where the groups collapse (#929): with them turned off, under
    // categories (a message is listed under each of its own) and during a search, a click would
    // send a command the engine refuses, so the heading is drawn and left alone. Pinned and
    // "No category" carry no category of their own and would otherwise look clickable there.
    if row.category || !app.session.groups_collapse() {
        paint_clipped(ui.painter(), pos2(gr.min.x + 16.0, gr.center().y + 3.0), gr.width() - 22.0, name, semibold(GROUP_TEXT), t.group_label);
        return;
    }
    // (Collapsed, it says how many messages it has: `folded` counts the list's rows.)
    let label = match row.folded.map(|_| row.members.len()) {
        Some(n) => crate::i18n::fmt(&tln!(n, "{name} ({n} message)", "{name} ({n} messages)"), &[("name", name), ("n", &n.to_string())]),
        None => name.to_string(),
    };
    let resp = ui.interact(gr, ui.scope_id().with(("group_heading", row.id, row.copy)), Sense::click());
    let folded = row.folded.is_some();
    if folded && drawn.shows(row) {
        ui.painter().rect_filled(gr, 4.0, if focus == Some((row.id, row.copy)) { t.selection } else { t.selection_unfocused });
    } else if resp.hovered() {
        // A heading is the switch for its group whether the group is open or collapsed (#929),
        // so it lights under the pointer either way.
        ui.painter().rect_filled(gr, 4.0, t.hover);
    }
    // Reached with Tab or the arrow keys (Enter or Space turns it over): where the keyboard is.
    if resp.has_focus() {
        ui.painter().rect_stroke(gr, 4.0, Stroke::new(1.5, t.accent), egui::StrokeKind::Inside);
    }
    let c = pos2(gr.min.x + 8.0, gr.center().y + 2.0);
    crate::nav::chevron(ui.painter(), c, 3.5, !folded, t.group_label);
    paint_clipped(ui.painter(), pos2(gr.min.x + 16.0, gr.center().y + 3.0), gr.width() - 22.0, &label, semibold(GROUP_TEXT), t.group_label);
    app.hit.add("groupHeading", row.id, gr);
    // For a screen reader: the group, and whether it is open.
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    ui.ctx().accesskit_node_builder(resp.id, |node| node.set_expanded(!folded));
    // A heading is the switch for its group and nothing else (#929): a click anywhere on it, by
    // the pointer or from the keyboard and a screen reader, turns it over. A double-click, as
    // classic Outlook has it, turns it over once: the second press of it is left alone. The
    // heading names its group by its own row, not its words: the program's Pinned group and a
    // sender called "Pinned" have the same heading (#2289).
    if resp.clicked() && !resp.double_clicked() {
        let id = if folded { "view.expandGroup" } else { "view.collapseGroup" };
        let _ = app.run(id, json!({"id": row.id}));
    }
}

/// What the arrangement is called in the list's header, in the interface language.
fn sort_label(sort: SortBy) -> &'static str {
    match sort {
        SortBy::Date => tl!("By Date"),
        SortBy::From => tl!("By From"),
        SortBy::Subject => tl!("By Subject"),
        SortBy::Size => tl!("By Size"),
        SortBy::Importance => tl!("By Importance"),
        SortBy::Categories => tl!("By Categories"),
        SortBy::Attachments => tl!("By Attachments"),
        SortBy::Flag => tl!("By Flag"),
        SortBy::Read => tl!("By Read"),
    }
}

/// What is on top of the list, for the arrow that turns it over, in the interface language.
fn direction_label(sort: SortBy, descending: bool) -> &'static str {
    match (sort, descending) {
        (SortBy::Date, true) => tl!("Newest on top"),
        (SortBy::Date, false) => tl!("Oldest on top"),
        (SortBy::From | SortBy::Subject | SortBy::Categories, false) => tl!("A on top"),
        (SortBy::From | SortBy::Subject | SortBy::Categories, true) => tl!("Z on top"),
        (SortBy::Size, true) => tl!("Largest on top"),
        (SortBy::Size, false) => tl!("Smallest on top"),
        (SortBy::Importance, true) => tl!("High on top"),
        (SortBy::Importance, false) => tl!("Low on top"),
        (SortBy::Attachments | SortBy::Flag, true) => tl!("Marked on top"),
        (SortBy::Attachments | SortBy::Flag, false) => tl!("Unmarked on top"),
        (SortBy::Read, true) => tl!("Unread on top"),
        (SortBy::Read, false) => tl!("Read on top"),
    }
}

/// The header above the list: All and Unread as tabs on the left (the filter in use in the
/// accent colour, with a line under it), and on the right how the list is arranged, with the
/// arrow that turns it over. The folder's name is in the window's title and in the folder pane.
// //// Neoffice — `streams`: what the inbox's tabs by kind of sender count, where the folder in view has them (stream_tabs.rs).
fn list_header(app: &mut MailApp, ui: &mut Ui, streams: Option<&mailcraft_model::StreamCounts>) {
    let t = Tokens::get(ui.ctx());
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEADER_H), Sense::hover());
    let rows_end = r.max.x - lane_width(app);

    // The arrow: up while the list starts where its arrangement naturally starts (the newest,
    // A, the largest), down once it is turned over.
    let (sort, descending) = (app.session.view.sort, app.session.view.sort_descending);
    let arrow = Rect::from_center_size(pos2(rows_end - 11.0, r.min.y + 33.0), vec2(20.0, 22.0));
    let arrow_resp = ui.interact(arrow, ui.scope_id().with("list_direction"), Sense::click()).on_hover_text(direction_label(sort, descending));
    app.hit.add("listSort", 1, arrow);
    if arrow_resp.hovered() {
        ui.painter().rect_filled(arrow, 4.0, t.hover);
    }
    paint_direction(ui.painter(), arrow.center(), direction_up(sort, descending), t.text);
    if arrow_resp.clicked() {
        let _ = app.run("view.reverseSort", json!({}));
    }

    // The arrangement and its menu.
    let label = sort_label(sort);
    let label_w = ui.ctx().fonts_mut(|f| f.layout_no_wrap(label.to_string(), regular(SORT_TEXT), t.text).size().x);
    let label_end = rows_end - 46.0;
    let sr = Rect::from_min_max(pos2(label_end - label_w - 6.0, r.min.y + 22.0), pos2(rows_end - 25.0, r.min.y + 44.0));
    let sresp = ui.interact(sr, ui.scope_id().with("list_sort"), Sense::click());
    app.hit.add("listSort", 0, sr);
    if sresp.hovered() {
        ui.painter().rect_filled(sr, 4.0, t.hover);
    }
    ui.painter().text(pos2(label_end, r.min.y + 33.5), Align2::RIGHT_CENTER, label, regular(SORT_TEXT), t.text);
    let chevron = pos2(rows_end - 36.0, r.min.y + 34.0);
    let line = Stroke::new(1.2, t.text);
    ui.painter().line(vec![chevron + vec2(-4.5, -2.5), chevron + vec2(0.0, 2.5), chevron + vec2(4.5, -2.5)], line);
    let filter = app.session.view.filter;
    egui::Popup::menu(&sresp).show(|ui| {
        ui.set_min_width(170.0);
        for s in SortBy::ALL {
            crate::widgets::mi_check(ui, app, s.label(), s == sort, "view.sort", json!({"by": s}));
        }
        // A second key (#2828): what the first ranks alike is put in order by it.
        let then_by = app.session.view.then_by.first().copied();
        let (primary, descending) = (sort, descending);
        ui.menu_button(tl!("Then By"), |ui| {
            crate::widgets::mi_check(ui, app, "None", then_by.is_none(), "view.sort", json!({"by": primary, "descending": descending}));
            for s in SortBy::ALL.into_iter().filter(|s| *s != primary && *s != SortBy::Categories) {
                let then = json!([{"by": s, "descending": s.starts_high()}]);
                crate::widgets::mi_check(
                    ui,
                    app,
                    s.label(),
                    then_by.is_some_and(|k| k.by == s),
                    "view.sort",
                    json!({"by": primary, "descending": descending, "then": then}),
                );
            }
        });
        ui.separator();
        crate::widgets::mi(ui, app, "Reverse Sort", "view.reverseSort", json!({}));
        let conv = app.session.view.conversations;
        crate::widgets::mi_check(ui, app, "Show as Conversations", conv, "view.conversations", json!({}));
        // The filters that have no tab of their own.
        ui.separator();
        // //// Neoffice — where the inbox has its tabs by kind of sender, they are in this menu too (stream_tabs.rs).
        if streams.is_some() {
            stream_tabs::menu(ui, app);
        }
        for f in Filter::ALL {
            crate::widgets::mi_check(ui, app, f.label(), f == filter, "view.filter", json!({"value": f}));
        }
    });

    // //// Neoffice — an inbox whose messages a server said the kind of sender of has its tabs by kind (Main, Notifications,
    // Newsletters) in place of All and Unread, which stay in the arrangement's menu.
    if let Some(counts) = streams {
        stream_tabs::header_tabs(app, ui, &t, r, counts, r.min.x + TEXT_LEFT - 1.0, sr.min.x - 8.0);
        return;
    }
    // The tabs. A filter that has none (Flagged, Has Attachments, To Me) shows as a third one
    // while it is in use.
    let width = |f: Filter| ui.ctx().fonts_mut(|fonts| fonts.layout_no_wrap(tl!(f.label()).to_string(), regular(SENDER_TEXT), t.text).size().x);
    let mut tabs = vec![(Filter::All, 0u64, width(Filter::All)), (Filter::Unread, 1, width(Filter::Unread))];
    if !matches!(filter, Filter::All | Filter::Unread) {
        tabs.push((filter, 2, width(filter)));
    }
    // A tab is its text with a little either side (the line under it is that wide), and the
    // next one starts 14 further on.
    let mut x = r.min.x + TEXT_LEFT - 1.0;
    // In a list too narrow for them all, the tab in use is the last to give: the others are
    // cut short, then left out (the arrangement's menu has every filter), then it is cut too.
    let mut over = tabs.iter().map(|(.., w)| w + 3.0).sum::<f32>() + TAB_GAP * tabs.len().saturating_sub(1) as f32 - (sr.min.x - 8.0 - x);
    for (.., w) in tabs.iter_mut().rev().filter(|(f, ..)| *f != filter) {
        let cut = over.clamp(0.0, (*w - TAB_MIN).max(0.0));
        *w -= cut;
        over -= cut;
    }
    while over > 0.0 {
        let Some(i) = tabs.iter().rposition(|(f, ..)| *f != filter) else { break };
        let (.., w) = tabs.remove(i);
        over -= w + 3.0 + TAB_GAP;
    }
    for (f, n, w) in tabs {
        let on = f == filter;
        let label = tl!(f.label());
        let w = if on { w - over.max(0.0) } else { w };
        if w < TAB_MIN / 2.0 {
            continue;
        }
        let tab = Rect::from_min_max(pos2(x, r.min.y + 18.0), pos2(x + w + 3.0, r.max.y));
        let resp = ui.interact(tab.expand2(vec2(5.0, 0.0)), ui.scope_id().with(("list_tab", n)), Sense::click());
        app.hit.add("listTab", n, tab);
        paint_clipped(ui.painter(), pos2(x + 2.0, r.min.y + 31.5), w + 1.0, label, regular(SENDER_TEXT), if on { t.accent_text } else { t.text });
        let under = Rect::from_min_max(pos2(tab.min.x, r.max.y - 1.0), tab.max);
        if on {
            ui.painter().rect_filled(under, 0.0, t.accent_text);
        } else if resp.hovered() {
            ui.painter().rect_filled(under, 0.0, t.border_strong);
        }
        if resp.clicked() && !on {
            let _ = app.run("view.filter", json!({"value": f}));
        }
        x = tab.max.x + TAB_GAP;
    }
}

/// Which way the arrows that say how the list runs point: up while it starts where its
/// arrangement naturally starts, down once it is turned over.
fn direction_up(sort: SortBy, descending: bool) -> bool {
    descending == sort.starts_high()
}

/// The arrow that says which way the list runs: a stem with a head, 7 wide and 12 tall.
fn paint_direction(p: &egui::Painter, c: egui::Pos2, up: bool, color: Color32) {
    let line = Stroke::new(1.2, color);
    let tip = if up { -5.5 } else { 5.5 };
    let barb = if up { -2.0 } else { 2.0 };
    p.line_segment([c + vec2(0.0, -tip), c + vec2(0.0, tip)], line);
    p.line(vec![c + vec2(-3.5, barb), c + vec2(0.0, tip), c + vec2(3.5, barb)], line);
}

/// How much of the list's right edge its scroll bar keeps for itself: the lane, or nothing where
/// scroll bars float over what they scroll ([`MailApp::overlay_scroll_bars`]).
fn lane_width(app: &MailApp) -> f32 {
    if app.overlay_scroll_bars { 0.0 } else { SCROLL_LANE }
}

/// The list's scroll bar: a slim rounded handle that is always there while the list is longer
/// than its pane. Its lane and arrows are painted by [`scroll_lane`] and [`scroll_arrows`].
fn scroll_style(ui: &mut Ui, t: &Tokens) {
    let style = ui.style_mut();
    style.spacing.scroll = egui::style::ScrollStyle {
        // Over the lane the rows leave free, not beside the content: rows are as wide whether
        // the list scrolls or not.
        floating: true,
        floating_allocated_width: 0.0,
        bar_width: SCROLL_HANDLE,
        floating_width: SCROLL_HANDLE,
        bar_inner_margin: 0.0,
        bar_outer_margin: SCROLL_MARGIN + (SCROLL_TRACK - SCROLL_HANDLE) / 2.0,
        handle_min_length: 17.0,
        foreground_color: false,
        dormant_background_opacity: 0.0,
        active_background_opacity: 0.0,
        interact_background_opacity: 0.0,
        dormant_handle_opacity: 1.0,
        active_handle_opacity: 1.0,
        interact_handle_opacity: 1.0,
        fade: egui::style::ScrollFadeStyle { strength: 0.0, ..Default::default() },
        ..egui::style::ScrollStyle::solid()
    };
    let ink = scroll_ink(t);
    let round = egui::CornerRadius::same(5);
    let widgets = &mut style.visuals.widgets;
    (widgets.inactive.bg_fill, widgets.inactive.corner_radius) = (ink, round);
    (widgets.hovered.bg_fill, widgets.hovered.corner_radius) = (ink.lerp_to_gamma(t.text, 0.35), round);
    (widgets.active.bg_fill, widgets.active.corner_radius) = (ink.lerp_to_gamma(t.text, 0.6), round);
}

/// The lane the scroll bar's handle runs in, right of the rows: a step darker than the list.
fn scroll_lane(outer: Rect) -> Rect {
    Rect::from_min_max(pos2(outer.max.x - SCROLL_MARGIN - SCROLL_TRACK, outer.min.y), pos2(outer.max.x - SCROLL_MARGIN, outer.max.y))
}

/// The arrows at the ends of the scroll bar's lane: a click moves the list by a row, and holding
/// one keeps it moving. They sit on top of the bar, so they are asked after the list is drawn.
fn scroll_arrows(app: &mut MailApp, ui: &mut Ui, lane: Rect, out: &egui::scroll_area::ScrollAreaOutput<()>, row_h: f32) {
    let t = Tokens::get(ui.ctx());
    let furthest = (out.content_size.y - out.inner_rect.height()).max(0.0);
    for up in [true, false] {
        let zone = if up {
            Rect::from_min_max(lane.min, pos2(lane.max.x, lane.min.y + SCROLL_END))
        } else {
            Rect::from_min_max(pos2(lane.min.x, lane.max.y - SCROLL_END), lane.max)
        };
        // It takes drags too, so that a press on it is not one on the bar underneath.
        let resp = ui.interact(zone, ui.scope_id().with(("list_scroll_arrow", up)), Sense::click_and_drag());
        app.hit.add("listScroll", u64::from(!up), zone);
        // A triangle 9 wide and 7 tall, its point 5 from the end of the lane.
        let (tip, base) = if up { (zone.min.y + 5.0, zone.min.y + 12.0) } else { (zone.max.y - 5.0, zone.max.y - 12.0) };
        let x = zone.center().x;
        let color = if resp.hovered() { t.text } else { scroll_ink(&t) };
        ui.painter().add(egui::Shape::convex_polygon(vec![pos2(x, tip), pos2(x + 4.5, base), pos2(x - 4.5, base)], color, Stroke::NONE));
        let held = resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.press_start_time().is_some_and(|since| i.time - since > 0.35));
        let by = if resp.clicked() {
            row_h
        } else if held {
            row_h * 14.0 * ui.input(|i| i.stable_dt).min(0.1)
        } else {
            0.0
        };
        if by > 0.0 {
            // The area's offset can't be set from outside any more: the next frame's area is
            // handed the new one when it is built.
            let to = (out.state.clamped_offset().y + if up { -by } else { by }).clamp(0.0, furthest);
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("message_list_scroll_to"), to));
            ui.ctx().request_repaint();
        }
    }
}

/// While a search is on, a bar over the list says so: how many it found and where, with a way
/// back to the folder (✕, or Esc). Search is quick enough that the list changing by itself
/// went unnoticed (#115).
fn search_bar(app: &mut MailApp, ui: &mut Ui, found: usize) {
    let on = !app.session.view.search.trim().is_empty();
    // It fades in when a search starts; with no search it is gone at once, ready to fade again.
    let shown = ui.ctx().animate_bool_with_time(ui.scope_id().with("search_bar_fade"), on, if on { crate::motion::fade(ui, 0.15) } else { 0.0 });
    if !on {
        return;
    }
    let t = Tokens::get(ui.ctx());
    let mb = &app.session.mailbox;
    let folder = mb.folder(app.session.view.folder);
    let unified = mailcraft_engine::unified::of(&app.session);
    let scope = match app.session.view.scope {
        mailcraft_engine::Scope::Everywhere => tl!("All Mailboxes").to_string(),
        // Every account's folder of a kind in view (#625): those folders, or those mailboxes.
        mailcraft_engine::Scope::Mailbox if unified.is_some() => tl!("All Accounts").to_string(),
        mailcraft_engine::Scope::Folder | mailcraft_engine::Scope::Subfolders if let Some(kind) = unified => {
            crate::nav::unified_name(kind).to_string()
        }
        // The account in view, by the name the folder pane gives it (#493).
        mailcraft_engine::Scope::Mailbox => folder
            .and_then(|f| mb.account(f.account))
            .map(|a| if a.name.trim().is_empty() { a.email.trim().to_string() } else { a.name.trim().to_string() })
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| tl!("Current Mailbox").to_string()),
        mailcraft_engine::Scope::Subfolders => {
            folder.map(|f| crate::i18n::fmt(tl!("{folder} and its subfolders"), &[("folder", &crate::nav::folder_label(mb, f))])).unwrap_or_default()
        }
        // (A shared mailbox's folder with the mailbox it is in, #70.)
        mailcraft_engine::Scope::Folder => folder.map(|f| crate::nav::folder_label(mb, f)).unwrap_or_default(),
    };
    let said = match found {
        0 => crate::i18n::fmt(tl!("No results in {scope}"), &[("scope", &scope)]),
        n => crate::i18n::fmt(&tln!(n, "{n} result in {scope}", "{n} results in {scope}"), &[("scope", &scope)]),
    };
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - lane_width(app), 30.0), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
    // //// Neoffice — words alone where the search has its way back beside the field (search_page.rs): no band, no ✕.
    if crate::light_chrome::on(app) && spark_list(app) {
        let x = r.min.x + words_at(r.width());
        crate::theme::paint_clipped(ui.painter(), pos2(x, r.center().y), r.max.x - x - 16.0, &said, regular(D_GROUP_TEXT), t.text_dim);
        return;
    }
    let fill = t.selection.gamma_multiply(shown);
    ui.painter().rect_filled(r.shrink2(vec2(6.0, 3.0)), 4.0, fill);
    let close = Rect::from_center_size(pos2(r.max.x - 22.0, r.center().y), vec2(22.0, 22.0));
    crate::theme::paint_clipped(ui.painter(), pos2(r.min.x + 16.0, r.center().y), close.min.x - r.min.x - 24.0, &said, semibold(12.0), t.text);
    let x = ui.interact(close, ui.scope_id().with("search_bar_close"), Sense::click()).on_hover_text(tl!("Clear search (Esc)"));
    x.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Clear search")));
    app.hit.add("searchBarClose", 0, close);
    if x.hovered() {
        ui.painter().rect_filled(close, 4.0, t.hover);
    }
    let ink = if x.hovered() { t.text } else { t.text_dim };
    let c = close.center();
    for (a, b) in [(vec2(-4.5, -4.5), vec2(4.5, 4.5)), (vec2(-4.5, 4.5), vec2(4.5, -4.5))] {
        ui.painter().line_segment([c + a, c + b], Stroke::new(1.4, ink));
    }
    if x.clicked() {
        app.search_text.clear();
        let _ = app.run("view.clearSearch", json!({}));
    }
}

// //// Neoffice — the list, then Nora's bar over it in variant D (nora/ask_bar.rs): over the whole of the list's room.
fn list(app: &mut MailApp, ui: &mut Ui) {
    let room = ui.max_rect();
    list_rows(app, ui);
    // //// Neoffice — (not over a message being written at the list's right.)
    if spark_list(app) && !(composing_in_pane(app) && app.session.view.reading_pane == Pane::Over) {
        crate::nora::ask_bar::show(app, ui, room);
    }
}

// //// Neoffice — (upstream's `list`, under another name: see `list`.)
fn list_rows(app: &mut MailApp, ui: &mut Ui) {
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    // //// Neoffice — the inbox's tabs by kind of sender: counted once for the header and the rows.
    let streams = stream_tabs::counts(app);
    // //// Neoffice — variant D (`spark_list`): no box to tick in a row, the short header, and the tabs in a row of their own under it.
    let d = spark_list(app);
    stream_tabs::say_shown(ui, streams.is_some() && !d);
    if d {
        header::show(app, ui);
    } else {
        list_header(app, ui, streams.as_ref());
    }
    // //// Neoffice — a search with nothing typed yet has the list's place (search_page.rs).
    if d && search_page::shown(app) {
        search_page::show(app, ui);
        return;
    }
    // //// Neoffice — and where the header has no room for the tabs, they have a row of their own; in variant D there are none: Principal
    // //// Neoffice — has its groups, which open as the tabs did (bundle.rs).
    if let Some(counts) = &streams
        && !d
        && stream_tabs::row_wanted(ui)
    {
        stream_tabs::tabs_row(app, ui, counts);
    }
    // Gmail's categories, when they are tabs above a Gmail Inbox's list (#911).
    crate::gmail_tabs::row(app, ui);
    // //// Neoffice — (the list's notices, told whether the tabs are there, in the list's density.)
    list_notices(app, ui, streams.is_some(), d);
    // Columns only where all of them fit, as the target falls back to its compact rows; the choice
    // stays on, and they come back when the list is wide enough. Decided here, for this frame's
    // width, so that the heading and every row agree.
    let room = ui.available_width();
    let lane = lane_width(app);
    // //// Neoffice — not in a hosting page's tab, whose list is this fork's own (`kept_here::V018_REFUSED`), whatever a
    // //// Neoffice — preference kept from elsewhere says.
    let in_columns = app.session.keeps_local && app.session.prefs.columns.enabled && columns::fits(&app.session.prefs.columns, room, lane);
    if in_columns {
        columns::header(app, ui, room, lane);
    }
    list_body(app, ui, in_columns);
}

// //// Neoffice — `tabbed`: the inbox is in tabs by kind of sender; `d`: variant D.
fn list_notices(app: &mut MailApp, ui: &mut Ui, tabbed: bool, d: bool) {
    let t = Tokens::get(ui.ctx());
    let rows = app.session.rows();
    let listed = app.listed_in(&rows);
    search_bar(app, ui, listed);
    // //// Neoffice — the bar that archives what is ticked, or everything in the tab; in variant D what is selected only (an open
    // //// Neoffice — group's header has « Tout traiter »).
    if tabbed && (if d { app.session.sel.messages.len() >= 2 } else { stream_tabs::bar_shown(app, &rows) }) {
        stream_tabs::bar(app, ui, &rows);
    }
    // //// Neoffice — « Classé dans … Faire de même pour les prochains e-mails de … ? », after a choice of tab (stream_correct.rs).
    crate::stream_correct::offer_bar(app, ui);
    // //// Neoffice — « Marqués comme traités (N) »: what was marked done in this session (done.rs); in variant D its rows joined by a rail.
    if d {
        done::panel(app, ui);
        // //// Neoffice — the windows of « Nouveaux expéditeurs » (new_senders.rs), whose cards are over the rows (`list_body`).
        new_senders::windows(app, ui);
    } else {
        done::section(app, ui);
    }
    // A search covers what is here: of a message not fetched yet, its headers and preview (R3.2).
    if !app.session.view.search.trim().is_empty() {
        // (Counted as the list was built, not at every frame.)
        let partly = app.session.unfetched_in_view();
        if partly > 0 {
            let said = crate::i18n::fmt(
                tl!("{count} messages weren't searched in full: only their beginning is here until they download."),
                &[("count", &partly.to_string())],
            );
            // //// Neoffice — (under the number of results where that line has no band.)
            let left = if crate::light_chrome::on(app) && spark_list(app) { words_at(ui.available_width()) as i8 } else { 12 };
            egui::Frame::NONE.inner_margin(egui::Margin { left, right: 12, top: 4, bottom: 4 }).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new(said).font(regular(11.5)).color(t.text_dim));
            });
        }
    }
    // While the word index is being built, what it hasn't got yet is searched more slowly (R6.2).
    if !app.session.view.search.trim().is_empty() && matches!(app.session.word_index(), mailcraft_engine::WordIndex::Building { .. }) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
        ui.painter().rect_filled(r, 0.0, t.panel);
        let text = tl!("Still indexing: some older mail is searched more slowly");
        paint_clipped(ui.painter(), pos2(r.min.x + 10.0, r.min.y + 4.0), r.width() - 20.0, text, regular(11.5), t.text_dim);
        app.hit.add("stillIndexing", 0, r);
    }
    // A search that reads the text of messages goes as far into older mail as its time (and the
    // reading it may do) allows, and says how far that was: one it didn't get to is never taken
    // for one that doesn't match.
    if app.session.unsearched > 0 && !app.session.view.search.trim().is_empty() {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
        ui.painter().rect_filled(r, 0.0, t.panel);
        let n = app.session.unsearched;
        let text = tln!(
            n,
            "{n} older message wasn't searched: there wasn't time to read it",
            "{n} older messages weren't searched: there wasn't time to read them"
        );
        paint_clipped(ui.painter(), pos2(r.min.x + 10.0, r.min.y + 4.0), r.width() - 20.0, &text, regular(11.5), t.text_dim);
    }
}

/// Whether the selected server folder's IMAP account is receiving mail.
fn receiving_mail(app: &MailApp) -> bool {
    let mailbox = &app.session.mailbox;
    let Some(folder) = mailbox.folder(app.session.view.folder) else { return false };
    if folder.remote.is_empty() || !mailbox.account(folder.account).is_some_and(|a| a.kind == AccountKind::Imap) {
        return false;
    }
    app.session.sync_progress.accounts.iter().any(|run| {
        run.account == folder.account
            && run.state == RunState::Running
            && (run.phase == Some(SyncPhase::NewMail) || (run.phase == Some(SyncPhase::Inbox) && folder.kind == FolderKind::Inbox))
    })
}

fn list_body(app: &mut MailApp, ui: &mut Ui, in_columns: bool) {
    let t = Tokens::get(ui.ctx());
    let rows = app.session.rows();
    // //// Neoffice — variant D (`spark_list`), and the room a row and a group's heading give their round to mark them done; a
    // //// Neoffice — day's title is taller there (`D_GROUP_H`).
    let d = spark_list(app);
    let lead = if done::offered(app) && !d { done::LEAD } else { 0.0 };
    let group_h = if d { D_GROUP_H } else { GROUP_H };
    // //// Neoffice — in variant D a row is one line of 48 where the list is wide enough (`D_ONE_LINE_MIN`), told to the rows
    // //// Neoffice — (`one_line`).
    let one_line = app.session.prefs.one_line || in_columns || (d && ui.available_width() >= D_ONE_LINE_MIN);
    say_one_line(ui, one_line);
    // The rows of a search on the server keep the height the preview lines ask for.
    let server_h = if in_columns { ONE_LINE_H } else { row_height(app.session.prefs.preview_lines) };
    // //// Neoffice — (`D_ONE_LINE_H`.)
    let row_h = if one_line { if d { D_ONE_LINE_H } else { ONE_LINE_H } } else { server_h };
    let row_h = row_h - row_tightening(app.session.prefs.tight_spacing, t.dense, one_line);
    // Below the local results of a search: More results on the server, and what came (R6.2).
    let searching = !app.session.view.search.trim().is_empty();
    let local: std::collections::HashSet<Id> =
        if searching { rows.iter().flat_map(|r| r.members.iter().copied()).collect() } else { Default::default() };
    let below = if searching { server_rows::height(app, &local, server_h) } else { 0.0 };
    let overlay = app.overlay_scroll_bars;
    let lane_w = lane_width(app);
    let swipe_scope = crate::swipe::Scope { opening: app.session.openings(), folder: app.session.view.folder, list: ui.scope_id() };
    if rows.is_empty() {
        crate::swipe::reconcile(ui, swipe_scope, |_, _| false);
        let r = ui.available_rect_before_wrap();
        // Painting the placeholder alone takes no space: keep the panel at its chosen size,
        // including while its splitter is dragged in an empty folder or search.
        ui.expand_to_include_rect(r);
        let msg = if searching {
            tl!("Nothing matches the search.")
        } else if app.session.view.filter != Filter::All {
            tl!("Nothing matches this filter.")
        } else if receiving_mail(app) {
            tl!("Receiving mail…")
        } else {
            tl!("Nothing here yet.")
        };
        ui.painter().text(pos2(r.center().x, r.min.y + 60.0), Align2::CENTER_CENTER, msg, regular(12.5), t.text_dim);
        if below > 0.0 {
            let room = Rect::from_min_max(pos2(r.min.x, r.min.y + 90.0), r.max);
            ui.scope_builder(egui::UiBuilder::new().max_rect(room), |ui| {
                let plain = ui.style().clone();
                if overlay {
                    overlay_scroll_style(ui, &t);
                }
                egui::ScrollArea::vertical().id_salt("message_list_server").auto_shrink([false, false]).show_viewport(ui, |ui, viewport| {
                    ui.set_style(plain);
                    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), below), Sense::hover());
                    let (left, width) = (area.min.x, (area.width() - lane_w).max(0.0));
                    server_rows::show(app, ui, &local, left, area.min.y, width, server_h, viewport.translate(area.min.to_vec2()), in_columns);
                });
            });
        }
        return;
    }
    // //// Neoffice — the ⚡ of search results (priority.rs): « Prioritaire » read for the mailboxes of what was found, no section.
    if d && priority::searched(app) {
        for (inbox, account) in priority::searched_boxes(app, rows.iter().map(|r| r.id)) {
            let newest = app.session.mailbox.messages_in(inbox).map(|m| m.id).max();
            app.nora.sorting.want_priority(&account, newest);
        }
    }
    // //// Neoffice — « Prioritaire » at the head of Principal (priority.rs): read for each mailbox in view, its height before the rows.
    let waiting = if d && priority::offered(app) {
        for (inbox, account) in priority::boxes(app) {
            let newest = app.session.mailbox.messages_in(inbox).map(|m| m.id).max();
            app.nora.sorting.want_priority(&account, newest);
        }
        priority::waiting(app)
    } else {
        Vec::new()
    };
    // //// Neoffice — and over it « Nouveaux expéditeurs » (new_senders.rs): both go up with the rows, as Spark's.
    let senders = if d { new_senders::over_list(app, ui) } else { None };
    let senders_h = senders.as_ref().map_or(0.0, |_| new_senders::HEIGHT);
    let head = senders_h + priority::height(ui, &waiting, row_h);
    let side = if d { side_room(ui.available_width()) } else { 0.0 };
    // Where each row starts: rows are the same height, group headings add theirs. With View ›
    // Shade Alternate Rows, which of them wear the band: every other one, the first under each
    // heading plain (#1657).
    let mut tops = Vec::with_capacity(rows.len());
    let mut shaded = Vec::with_capacity(rows.len());
    // //// Neoffice — (after « Prioritaire », `head`.)
    let mut y = head;
    let mut nth = 0usize;
    for row in rows.iter() {
        // //// Neoffice — (`group_h`: a day's title in variant D.)
        if row.group.is_some() {
            y += group_h;
            nth = 0;
        }
        tops.push(y);
        // //// Neoffice — never in variant D, the list of a hosting page's tab (`kept_here::own_list_refusal`).
        shaded.push(!d && app.session.prefs.shade_rows && nth % 2 == 1);
        // A collapsed group is its heading alone (#929).
        if row.folded.is_none() {
            nth = nth.wrapping_add(1);
            y += row_h;
        }
    }
    let rows_end = y;
    // //// Neoffice — and room at its foot for Nora's bar (variant D), so that its last row scrolls above it.
    let bottom = if d { crate::nora::ask_bar::room_below(app, ui.max_rect()) } else { 0.0 };
    let total = y + below + bottom;
    let reveal = std::mem::take(&mut app.reveal_selection);
    // After a new arrangement the selected row goes to the middle of the list (#1511).
    let centered = std::mem::take(&mut app.reveal_centered);
    // The row the focus is on: the one clicked or stepped to, else the message's first (#503: a
    // newer message of its open conversation came, and its own row there is another), and for one
    // picked as its conversation, the conversation's row.
    let focus = app.session.sel.focus_in(&rows).and_then(|i| rows.get(i)).map(|r| (r.id, r.copy));
    // What is drawn selected (#503).
    let drawn = drawn_selection(app, &rows);
    let outer = ui.available_rect_before_wrap();
    // Page Up and Page Down move by the rows that fit (#426).
    app.list_page_rows = ((outer.height() / row_h).floor() as usize).max(1);
    let lane = scroll_lane(outer);
    let scrolls = total > outer.height();
    // (A bar that floats over the rows has no lane to paint and no arrows.)
    if scrolls && !overlay {
        ui.painter().rect_filled(lane, SCROLL_TRACK / 2.0, t.lane);
    }
    // The handle keeps clear of the arrows at the ends of its lane (a lane too short for them
    // has none).
    let arrows = scrolls && !overlay && lane.height() >= 4.0 * SCROLL_END;
    let travel = if arrows { outer.shrink2(vec2(0.0, SCROLL_END)) } else { outer };
    let plain = ui.style().clone();
    if overlay {
        overlay_scroll_style(ui, &t);
    } else {
        scroll_style(ui, &t);
    }
    let mut area = egui::ScrollArea::vertical().id_salt("message_list").auto_shrink([false, false]).scroll_bar_rect(travel);
    if let Some(to) = ui.ctx().data_mut(|d| d.remove_temp::<f32>(egui::Id::unique("message_list_scroll_to"))) {
        area = area.vertical_scroll_offset(to);
    }
    let out = area.show_viewport(ui, |ui, viewport| {
        // The bar's looks are the bar's alone.
        ui.set_style(plain);
        let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), total), Sense::hover());
        // //// Neoffice — (`side`: the room at each side of variant D's list.)
        let origin = area.min + vec2(side, 0.0);
        // Rows end where the scroll bar's lane starts, whether the list scrolls or not (at the
        // list's right edge where the bar floats over them).
        // //// Neoffice — (`side`.)
        let width = (area.width() - lane_w - 2.0 * side).max(0.0);
        // After a move from the keyboard, the row with the focus comes into view, however far it
        // is (End, Page Down), with its group's heading when it starts one.
        if reveal
            && let Some(i) = rows.iter().position(|r| Some((r.id, r.copy)) == focus)
            && let (Some(top), Some(row)) = (tops.get(i).copied(), rows.get(i))
        {
            // //// Neoffice — (`group_h`.)
            let above = if row.group.is_some() { group_h } else { 0.0 };
            let below = if row.folded.is_some() { 0.0 } else { row_h };
            // //// Neoffice — (`bottom`: clear of Nora's bar.)
            let rect = Rect::from_min_max(pos2(origin.x, origin.y + top - above), pos2(origin.x + width, origin.y + top + below + bottom));
            ui.scroll_to_rect(rect, centered.then_some(egui::Align::Center));
        }
        // //// Neoffice — « Nouveaux expéditeurs » and « Prioritaire », where they are in view.
        if let Some(senders) = senders.as_ref().filter(|_| viewport.min.y < senders_h) {
            new_senders::strip(app, ui, Rect::from_min_size(origin, vec2(width, senders_h)), senders);
        }
        if head > senders_h && viewport.min.y < head {
            let at = Rect::from_min_size(origin + vec2(0.0, senders_h), vec2(width, head - senders_h));
            priority::show(app, ui, at, &waiting, row_h, &drawn, focus);
        }
        // Only the rows in view are laid out.
        let first = tops.partition_point(|top| top + row_h < viewport.min.y).saturating_sub(1);
        crate::swipe::reconcile(ui, swipe_scope, |id, copy| {
            rows.iter()
                .enumerate()
                .skip(first)
                .take_while(|(i, _)| tops.get(*i).is_some_and(|top| *top <= viewport.max.y))
                .any(|(i, row)| row.id == id && row.copy == copy && tops.get(i).is_some_and(|top| *top + row_h > viewport.min.y))
        });
        for (i, row) in rows.iter().enumerate().skip(first) {
            let Some(top) = tops.get(i).copied() else { break };
            // //// Neoffice — (`group_h`.)
            if top - group_h > viewport.max.y {
                break;
            }
            // //// Neoffice — a day's title in variant D: in the room after the lead column, near its foot, its round in the lead column
            // //// Neoffice — under the pointer (done.rs).
            if let (true, Some(group)) = (d, &row.group) {
                let gr = Rect::from_min_max(pos2(origin.x, origin.y + top - group_h), pos2(origin.x + width, origin.y + top));
                let y = gr.max.y - 6.0 - D_GROUP_TEXT / 2.0;
                let x = gr.min.x + done::D_LEAD;
                paint_clipped(ui.painter(), pos2(x, y), gr.max.x - x - 10.0, group_name(group, row.category), regular(D_GROUP_TEXT), t.text_dim);
                if done::offered(app) && !done::group_ids(&rows, i).is_empty() {
                    done::group_round(app, ui, gr, done::round_at(gr.min.x, y, true), false, &rows, i);
                }
            } else if let Some(group) = &row.group {
                // Text on the list itself: no bar, no box.
                let gr = Rect::from_min_max(pos2(origin.x + ROW_INSET, origin.y + top - GROUP_H), pos2(origin.x + width, origin.y + top));
                // //// Neoffice — after the round that marks the whole group done (done.rs), where it is offered (`lead`).
                group_heading(app, ui, row, group, gr.with_min_x(gr.min.x + lead), &drawn, focus, &t);
                // //// Neoffice — the round that marks the whole group done (done.rs).
                if lead > 0.0 {
                    let at = done::round_at(gr.min.x - ROW_INSET, gr.center().y + 3.0, false);
                    done::group_round(app, ui, gr, at, true, &rows, i);
                }
            }
            if row.folded.is_none() {
                let rect = Rect::from_min_size(pos2(origin.x, origin.y + top), vec2(width, row_h));
                // //// Neoffice — a group of Principal is a row of its own (bundle.rs).
                if row.bundle.is_some() {
                    bundle::row(app, ui, row, rect, one_line);
                    continue;
                }
                let shade = shaded.get(i).copied().unwrap_or(false);
                message_row(app, ui, row, rect, Look { drawn: &drawn, focus, shade, in_columns }, swipe_scope);
            }
        }
        if below > 0.0 {
            server_rows::show(app, ui, &local, origin.x, origin.y + rows_end, width, server_h, viewport.translate(origin.to_vec2()), in_columns);
        }
    });
    // //// Neoffice — the header has a hairline under it only once the list is scrolled (variant D, as Spark).
    if d && out.state.clamped_offset().y > 1.0 {
        ui.painter().hline(outer.x_range(), outer.min.y + 0.5, Stroke::new(1.0, t.rule));
    }
    if arrows {
        scroll_arrows(app, ui, lane, &out, row_h);
    }
}

/// How wide the folder a search result is in may be drawn: the time's column.
const FOLDER_W: f32 = TEXT_RIGHT - TIME_RIGHT;

/// The folder a search result is in (#195), in the time's column: a folder's mark and its name
/// in `text_dim` (4.5:1 or more on every row's background, selected, flagged or under the
/// pointer, in both palettes), ending at `end` and cut short with an ellipsis to the column's
/// width. Where it starts.
/// Most of a message's Gmail labels a row of the list shows (#1153), and the widest one's tag.
const LIST_LABELS: usize = 2;
const LIST_LABEL_MAX: f32 = 80.0;
/// How much of the line they are on a row's tags leave, at the least, from the text's left.
const PREVIEW_KEPT: f32 = 60.0;

/// The Gmail labels a row shows (#1153): the first [`LIST_LABELS`] of those shown, and how many
/// more there are.
fn list_labels<'a>(s: &'a mailcraft_engine::Session, m: &'a Message) -> (Vec<&'a str>, usize) {
    let folder = s.mailbox.folder(m.folder).map(|f| f.remote.as_str()).unwrap_or_default();
    let labels: Vec<&str> = m.shown_gmail_labels(folder).take(LIST_LABELS).collect();
    let more = if labels.is_empty() { 0 } else { m.shown_gmail_labels(folder).count().saturating_sub(labels.len()) };
    (labels, more)
}

/// A row's Gmail label tags as they fit in `room` points: each laid out, how many more are said as
/// "+N", and the width of the lot with the gap after it (0 when nothing is shown).
#[derive(Default)]
struct TagPlan {
    tags: Vec<std::sync::Arc<egui::Galley>>,
    more: usize,
    width: f32,
}

/// The tags of `labels` (and `more` besides) that fit in `room`: the last tags go into "+N" first,
/// and when not even that fits, nothing is shown.
fn plan_tags(p: &egui::Painter, labels: &[&str], more: usize, room: f32) -> TagPlan {
    if labels.is_empty() || room <= 0.0 {
        return TagPlan::default();
    }
    let mut tags: Vec<std::sync::Arc<egui::Galley>> =
        labels.iter().map(|label| crate::widgets::label_tag_text(p, mailcraft_model::gmail::label_leaf(label), 10.0, LIST_LABEL_MAX)).collect();
    let plus = |n: usize| if n == 0 { 0.0 } else { p.layout_no_wrap(format!("+{n}"), regular(10.0), egui::Color32::WHITE).size().x + 4.0 };
    loop {
        let more_now = more.saturating_add(labels.len().saturating_sub(tags.len()));
        let width = tags.iter().map(|t| crate::widgets::label_tag_width(t) + 4.0).sum::<f32>() + plus(more_now);
        if width <= room {
            return TagPlan { tags, more: more_now, width };
        }
        if tags.pop().is_none() {
            return TagPlan::default();
        }
    }
}

fn paint_result_folder(p: &egui::Painter, end: egui::Pos2, label: &str, t: &Tokens) -> f32 {
    const ICON: f32 = 12.0;
    const GAP: f32 = 3.0;
    let width = FOLDER_W - ICON - GAP;
    if label.is_empty() {
        return end.x;
    }
    let mut job = egui::text::LayoutJob::single_section(
        label.to_string(),
        egui::text::TextFormat { font_id: regular(LIST_TEXT), color: t.text_dim, ..Default::default() },
    );
    job.wrap = egui::text::TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    let galley = p.layout_job(job);
    let size = galley.size();
    let x = end.x - size.x;
    p.galley(pos2(x, end.y - size.y / 2.0), galley, t.text_dim);
    let icon = x - GAP - ICON;
    icons::paint(p, Rect::from_min_size(pos2(icon, end.y - ICON / 2.0), vec2(ICON, ICON)), "folder", t.text_dim, t.accent);
    icon
}

/// What a row says of its message's size (#273): only while the list is arranged by size, and
/// only when the size is known ([`Message::list_size`]); never "900 bytes", but KB at the least,
/// as the size of a picture is said.
fn size_label(s: &mailcraft_engine::Session, m: &Message) -> Option<String> {
    let bytes = (s.view.sort == SortBy::Size).then(|| m.list_size()).flatten()?;
    Some(mailcraft_model::size_label_in(crate::i18n::current(), bytes.max(1024)))
}

/// Whether a row names the folder its message is in, under the time: in a search of more than
/// one folder (its subfolders, its mailbox or every mailbox), as Outlook's rows do (#195, #493);
/// in one folder the owner knows which it is.
fn shows_folder(s: &mailcraft_engine::Session) -> bool {
    s.view.scope != mailcraft_engine::Scope::Folder && !mailcraft_model::search::Query::parse(&s.view.search).is_empty()
}

/// Whether the list may hold mail of more than one account: every account's Inbox and the like
/// (#625), or a search of every mailbox, with more than one account to search. Its rows then wear their accounts' colours (#893); elsewhere the
/// owner knows whose mail it is, and the rows stay as they were.
// //// Neoffice — and « Toutes les boîtes » (`Session::all_inboxes`), with more than one Inbox.
fn mixes_accounts(s: &mailcraft_engine::Session) -> bool {
    // (Or every account's folder of a kind, #625.)
    // //// Neoffice — (or a list gathered from every mailbox, with more than one: `Session::gathered`.)
    if mailcraft_engine::unified::of(s).is_some() || (s.gathered().is_some() && s.mailbox.accounts.len() > 1) {
        return true;
    }
    // //// Neoffice — (with « Toutes les boîtes », below.)
    (s.view.scope == mailcraft_engine::Scope::Everywhere
        && s.mailbox.accounts.len() > 1
        && !mailcraft_model::search::Query::parse(&s.view.search).is_empty())
        // //// Neoffice — (see above.)
        || s.all_inboxes().is_some_and(|all| all.len() > 1)
}

/// The colour of the stripe on `m`'s row (#893): its account's, in a list of more than one
/// account's mail ([`mixes_accounts`]); `None` elsewhere, and for an account without one.
fn account_stripe(s: &mailcraft_engine::Session, m: &Message) -> Option<mailcraft_model::Rgb> {
    mixes_accounts(s).then(|| s.mailbox.account(m.account).and_then(|a| a.color)).flatten()
}

/// The previews of the rows the list drew last, so that drawing them again reads no message a
/// second time. Each is kept while its message is the one it was made from.
#[derive(Clone, Default)]
struct Previews {
    /// Per message: what its line was made from, and the line.
    lines: std::collections::HashMap<Id, (PreviewOf, Arc<str>)>,
    /// The pass of the window the lines below were read in, and how many bodies were read from
    /// disk for lines in it ([`MAX_PREVIEW_READS`]).
    pass: u64,
    reads: usize,
}

/// Most lines a pass of the window makes from a body read from disk: the rest wait a pass or two,
/// blank, so that a list scrolled into old mail doesn't stop to read a screenful of bodies at once.
const MAX_PREVIEW_READS: usize = 4;

/// What a preview was made from: the message, held weakly, and how much was asked for. A
/// message is never written on in place while it is held so (`Arc::make_mut` moves it), and its
/// place can't be taken by another while the line remembers it, so a message changed, however
/// often while off screen, is never taken for the one the line was made from.
type PreviewOf = (std::sync::Weak<Message>, usize);

/// Most previews kept: a few screens of rows.
const MAX_PREVIEWS: usize = 512;

/// What is remembered of the words of messages that are gone, or that `gone` says are, is let go of.
pub(crate) fn forget_previews(ctx: &egui::Context, gone: impl Fn(&Message) -> bool) {
    ctx.data_mut(|data| {
        let kept = data.get_temp_mut_or_default::<Previews>(egui::Id::unique("message_list_previews"));
        kept.lines.retain(|_, ((of, _), _)| of.upgrade().is_some_and(|m| !gone(&m)));
    });
}

/// The line remembered for message `id`.
#[cfg(test)]
pub(crate) fn remembered_preview(ctx: &egui::Context, id: Id) -> Option<String> {
    let kept = ctx.data(|data| data.get_temp::<Previews>(egui::Id::unique("message_list_previews")))?;
    kept.lines.get(&id).map(|(_, line)| line.to_string())
}

/// The first words of `m` for its row, as `make` makes them ([`mailcraft_engine::list::row_preview`],
/// which reads a body kept on disk), remembered.
fn preview(ui: &Ui, m: &Arc<Message>, max_chars: usize, make: impl FnOnce(&Message, usize) -> String) -> Arc<str> {
    let pass = ui.ctx().cumulative_pass_nr();
    let mut later = false;
    let line = ui.data_mut(|data| {
        let kept = data.get_temp_mut_or_default::<Previews>(egui::Id::unique("message_list_previews"));
        // Kept through changes to the mailbox: a line is made again when its message isn't the
        // one it was made from (a change to the mailbox every minute, as mail is
        // looked for, made every row on screen read its message's body again).
        if kept.lines.len() > MAX_PREVIEWS {
            kept.lines.clear();
        }
        match kept.lines.get(&m.id) {
            Some(((made_of, chars), line)) if std::ptr::eq(made_of.as_ptr(), Arc::as_ptr(m)) && *chars == max_chars => line.clone(),
            _ => {
                if m.body_is_kept() {
                    if kept.pass != pass {
                        (kept.pass, kept.reads) = (pass, 0);
                    }
                    if kept.reads >= MAX_PREVIEW_READS {
                        later = true;
                        return Arc::from("");
                    }
                    kept.reads += 1;
                }
                let line: Arc<str> = make(m, max_chars).into();
                kept.lines.insert(m.id, ((Arc::downgrade(m), max_chars), line.clone()));
                line
            }
        }
    });
    if later {
        ui.ctx().request_repaint();
    }
    line
}

/// Where a message's follow-up flag stands, as its row in the list shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FollowUp {
    /// Not flagged, or the flag is done with: the row is as any other.
    None,
    /// Flagged: the row wears a faint tint.
    Flagged,
    /// Flagged, and due on a day before today: its text is red as well.
    Overdue,
}

impl FollowUp {
    pub(crate) fn of(m: &mailcraft_model::Message, session: &mailcraft_engine::Session) -> FollowUp {
        match (m.flag, m.flag_due) {
            (FlagStatus::Flagged, Some(due)) if session.local(due).date < session.today() => FollowUp::Overdue,
            (FlagStatus::Flagged, _) => FollowUp::Flagged,
            (FlagStatus::Complete | FlagStatus::None, _) => FollowUp::None,
        }
    }
}

/// One message in the list: the sender in the larger size, the subject with the time at the end
/// of its line, then the preview in the dimmer colour; marks at the right of the sender's line,
/// category marks and the size of a conversation at the right of the preview's.
/// What the list's `rows` draw selected ([`mailcraft_engine::Session::drawn`]), kept while they
/// and the selection stay as they are: in a large list, working it out goes through every row,
/// which a frame can't afford (#503). The rows are held weakly: held, the session would copy
/// all of them to put one row's unread count right after a read mark.
fn drawn_selection(app: &mut MailApp, rows: &Arc<Vec<Row>>) -> Arc<Drawn> {
    let sel = &app.session.sel;
    if let Some((was, messages, whole, drawn)) = &app.drawn
        && std::ptr::eq(was.as_ptr(), Arc::as_ptr(rows))
        && *messages == sel.messages
        && *whole == sel.whole
    {
        return drawn.clone();
    }
    let drawn = Arc::new(app.session.drawn(rows));
    app.drawn = Some((Arc::downgrade(rows), sel.messages.clone(), sel.whole.clone(), drawn.clone()));
    drawn
}

/// How a row of the list is drawn, besides what its message says: what is drawn selected, the
/// row the focus is on, and whether it wears the band of a shaded row (#1657).
#[derive(Clone, Copy)]
struct Look<'a> {
    drawn: &'a Drawn,
    focus: Option<(Id, u16)>,
    shade: bool,
    /// Whether the list is in columns (#344).
    in_columns: bool,
}

fn message_row(app: &mut MailApp, ui: &mut Ui, row: &Row, rect: Rect, look: Look<'_>, scope: crate::swipe::Scope) {
    let over = ui.rect_contains_pointer(rect) && egui::DragAndDrop::payload::<MessageDrag>(ui.ctx()).is_none();
    let swipe = crate::swipe::input(ui, scope, (row.id, row.copy), &row.members, over, rect.width(), (app.ui.swipe_left, app.ui.swipe_right));
    if let Some((action, members)) = swipe.completed
        && let Some(command) = action.command()
    {
        let _ = app.run(command, json!({"ids": members}));
        return;
    }
    if swipe.offset.abs() < 0.1 {
        return message_row_content(app, ui, row, rect, look);
    }
    let t = Tokens::get(ui.ctx());
    let (background, ink) = if swipe.action == crate::swipe::Action::Delete {
        (t.red, if ui.visuals().dark_mode { t.ink_on_light } else { Color32::WHITE })
    } else {
        (t.accent, t.on_accent)
    };
    let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    p.rect_filled(rect, 0.0, background);
    let left = swipe.offset > 0.0;
    let edge = if left { rect.min.x } else { rect.max.x };
    let center = pos2(edge + if left { 28.0 } else { -28.0 }, rect.center().y);
    let icon_rect = Rect::from_center_size(center, vec2(20.0, 20.0));
    icons::paint(&p, icon_rect, swipe.action.code(), ink, ink);
    if swipe.offset.abs() > 90.0 {
        let x = edge + if left { 46.0 } else { -46.0 };
        p.text(
            pos2(x, rect.center().y),
            if left { Align2::LEFT_CENTER } else { Align2::RIGHT_CENTER },
            swipe.action.label(),
            regular(LIST_TEXT),
            ink,
        );
    }
    let moved = rect.translate(vec2(swipe.offset, 0.0));
    p.rect_filled(moved, 0.0, t.surface);
    ui.scope(|ui| {
        ui.set_clip_rect(rect.intersect(ui.clip_rect()));
        message_row_content(app, ui, row, moved, look);
    });
}

impl MailApp {
    /// How many messages (or conversations) `rows` list ([`mailcraft_engine::list::listed`], a walk
    /// over every row), counted again only when the rows are others than those last counted: the
    /// status bar and the list's header ask at every frame.
    pub(crate) fn listed_in(&mut self, rows: &Arc<Vec<Row>>) -> usize {
        // (The rows are held weakly: a Weak keeps the allocation, so the same address is the same rows.)
        if let Some((was, n)) = &self.listed_count
            && std::ptr::eq(was.as_ptr(), Arc::as_ptr(rows))
        {
            return *n;
        }
        let n = mailcraft_engine::list::listed(rows);
        self.listed_count = Some((Arc::downgrade(rows), n));
        n
    }
}

fn message_row_content(app: &mut MailApp, ui: &mut Ui, row: &Row, rect: Rect, look: Look<'_>) {
    let Look { drawn, focus, shade, in_columns } = look;
    let t = Tokens::get(ui.ctx());
    // The shared pointer, not a copy of the message.
    let Some(m) = app.session.mailbox.messages.get(&row.id).cloned() else { return };
    // A message listed under two categories is two rows, each with ids of its own.
    let key = (row.id, row.copy);
    let resp = ui.interact(rect, ui.scope_id().with(("msg", key)), Sense::click_and_drag());
    app.hit.add("message", row.id, rect);
    let unread = row.unread > 0;
    // //// Neoffice — « Traité » (done.rs): its round left of the read switch, which moves right by the room it takes.
    let done = done::offered(app);
    // //// Neoffice — variant D (`spark_list`): the lead column holds the one mark of the row, the unread dot, which is the round of
    // //// Neoffice — « Traité » under the pointer where it is offered (the quick actions have the read switch), else the read switch; a
    // //// Neoffice — message « Afficher les traités » lists as done wears its round, full.
    let d = spark_list(app);
    let listed_done = d && done::listed_done(app, &m);
    let lead = if done && !d { done::LEAD } else { 0.0 };
    // The strip down the left edge is a switch between read and unread. It sits on top of the
    // row, so a click there changes the mark and leaves the selection alone.
    let read_switch = |ui: &mut Ui, at: Rect, tag: &'static str| {
        crate::widgets::tip(
            ui.interact(at, ui.scope_id().with((tag, key)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand),
            if unread { tl!("Mark as read") } else { tl!("Mark as unread") },
        )
    };
    // Where mail of several accounts is listed together, its account's colour (#893): painted below.
    let stripe_color = account_stripe(&app.session, &m);
    // With View › Highlight Unread Messages the switch reaches over all of the row's bar (an
    // unread row's, or the outline a read row shows under the pointer), which can end past
    // `READ_STRIP` (#2817).
    // //// Neoffice — (not in variant D, whose unread mark is its dot.)
    let highlight = app.session.prefs.highlight_unread && !d;
    let highlighted = unread && highlight;
    // //// Neoffice — (`highlight`, as above.)
    let strip_end = if highlight {
        (rect.min.x + lead + READ_STRIP).max(unread_bar_left(rect, stripe_color.is_some(), t.row_bar) + UNREAD_BAR_W)
    } else {
        // //// Neoffice — (`lead`: see below.)
        rect.min.x + lead + READ_STRIP
    };
    // //// Neoffice — after the round of « Traité » (`lead`); the lead column in variant D, where the round takes it when offered.
    let strip = if d {
        Rect::from_min_max(rect.min, pos2(rect.min.x + done::D_LEAD, rect.max.y))
    } else {
        // //// Neoffice — (`lead`: see above.)
        Rect::from_min_max(pos2(rect.min.x + lead, rect.min.y), pos2(strip_end, rect.max.y))
    };
    let read_resp = (!d || !(done || listed_done)).then(|| {
        app.hit.add("messageRead", row.id, strip);
        read_switch(ui, strip, "msg_read")
    });
    // //// Neoffice — (variant D: one line where the list is wide enough, as the list said it: `one_line`.)
    let one = if d { one_line(ui) } else { app.session.prefs.one_line || in_columns };
    let line1 = if one { rect.center().y } else { rect.min.y + SENDER_Y };
    let line2 = if one { rect.center().y } else { rect.min.y + SUBJECT_Y };
    // With tighter spacing a row's lines move up by half of what it gave up (`view.density`), and
    // in a dense look by half of what that takes too.
    let lines = if one { 0 } else { app.session.prefs.preview_lines.min(3) };
    let opened = app.session.row_view(&m);
    if opened.is_some() {
        // (Its line and its paperclip are of an Encrypted message: see `issue_screenshots`.)
        app.decrypted_drawn = Some(app.epoch);
    }
    let words_of = opened.as_ref().unwrap_or(&m);
    let said = (lines > 0).then(|| preview(ui, words_of, usize::from(lines) * 200, |m, n| mailcraft_engine::list::row_preview(&app.session, m, n)));
    // A message with nothing to preview (one not downloaded yet) has its two lines in the middle
    // of its row, not at the top with the preview's room left blank under them: that blank looked
    // like the gap between messages and put the next sender with this subject (#1657).
    // When the body arrives, the lines ease up to make room for its preview rather than jump
    // (at once with Animations off). The ease is kept per number of preview lines, so changing
    // that moves every row at once rather than sliding the empty ones.
    // //// Neoffice — variant D keeps its lines where they are.
    let nothing_said = !d && said.as_ref().is_some_and(|s| s.trim().is_empty());
    let drop = if nothing_said { empty_preview_drop(lines) } else { 0.0 };
    let drop = if lines == 0 {
        drop
    } else {
        let ease = crate::motion::fade(ui, EMPTY_PREVIEW_EASE);
        ui.ctx().animate_value_with_time(ui.scope_id().with(("messageEmptyDrop", key, lines)), drop, ease)
    };
    let lift = row_tightening(app.session.prefs.tight_spacing, t.dense, one) / 2.0 - drop;
    let (line1, line2) = if one { (line1, line2) } else { (line1 - lift, line2 - lift) };
    // //// Neoffice — in variant D the marks of the lead column (the unread dot, the round of « Traité », a conversation's arrow) stand
    // //// Neoffice — on the middle of the sender's picture, which is lower than the sender's line: on that line they sat at the top of a
    // //// Neoffice — row of two lines and a preview, away from the picture they stand beside (2026-12-15). Upstream's list is unchanged.
    let lead_y = if d && !one { rect.min.y - lift + AVATAR_Y } else { line1 };
    // //// Neoffice — in the inbox's tabs by kind of sender a box ticks the row (what a Ctrl+click does), on top of the row; after
    // //// Neoffice — the round of « Traité » where it is offered (`lead`, done.rs).
    let tick = (stream_tabs::shown(ui) && !d).then(|| stream_tabs::row_box(ui, key, rect.translate(vec2(lead, 0.0)), line1));
    // The unread dot (8.5..15.5 from the row's edge) extends a few points past `strip` (0..12), so
    // clicking or hovering its right half works as the read switch too while staying clear of a
    // conversation's arrow (17..29, #2475).
    // //// Neoffice — after `lead`; not under the box that ticks the row, and variant D's lead column already holds its dot.
    let dot_resp = (!d && tick.is_none())
        .then(|| read_switch(ui, Rect::from_min_max(pos2(strip.max.x, line1 - 11.0), pos2(rect.min.x + lead + 16.5, line1 + 11.0)), "msg_read_dot"));
    let read_hovered = read_resp.iter().chain(dot_resp.iter()).any(egui::Response::hovered);
    let read_clicked = read_resp.iter().chain(dot_resp.iter()).any(egui::Response::clicked);
    // A conversation's row has an arrow centered between the unread dot and the text (#503, #2475):
    // a click opens or closes it, as Right and Left do.
    let conversation = row.conversation();
    // //// Neoffice — after the round of « Traité » where it is offered (`lead`); in variant D, after the lead column; past the box
    // //// Neoffice — that ticks the row, to the text, where one is drawn.
    let arrow_rect = if d {
        Rect::from_min_max(pos2(strip.max.x - 2.0, lead_y - 11.0), pos2(strip.max.x + D_ARROW, lead_y + 11.0))
    } else if tick.is_some() {
        Rect::from_min_max(pos2(strip.max.x, line1 - 11.0), pos2(rect.min.x + lead + TEXT_LEFT, line1 + 11.0))
    } else {
        Rect::from_min_max(pos2(rect.min.x + lead + 17.0, line1 - 11.0), pos2(rect.min.x + lead + 29.0, line1 + 11.0))
    };
    let arrow = conversation.then(|| {
        let tip_text = if row.open { tl!("Hide the messages of this conversation") } else { tl!("Show the messages of this conversation") };
        app.hit.add("conversationArrow", row.id, arrow_rect);
        crate::widgets::tip(
            ui.interact(arrow_rect, ui.scope_id().with(("msg_arrow", key)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand),
            tip_text,
        )
    });
    // Quick actions on the row under the pointer, at the right of the sender's line: flag (where
    // a flagged message wears its flag) and delete. Like the read switch they sit on top of the
    // row and leave the selection alone.
    let over = ui.rect_contains_pointer(rect) && egui::DragAndDrop::payload::<MessageDrag>(ui.ctx()).is_none();
    // Wide enough to hit without aiming, a gap between them, and short enough to stay off the
    // time on the subject's line.
    // In from a floating scroll bar's thumb, and inside a selected row's outlined card so that a
    // hovered action's shade never crosses the card's edge (the card is drawn in from the list's
    // edge; a selection drawn as a bar runs to the edge and needs no room).
    let card_room = if t.row_bar { 0.0 } else { ROW_CARD_INSET + QUICK_CARD_GAP };
    let quick_inset = (if app.overlay_scroll_bars { OVERLAY_SCROLL_INSET } else { 0.0 }).max(card_room);
    let flag_target = Rect::from_center_size(pos2(rect.max.x - quick_inset - QUICK_TARGET.x / 2.0, line1), QUICK_TARGET);
    let delete_rect = flag_target.translate(vec2(-(QUICK_TARGET.x + QUICK_GAP), 0.0));
    let flagged = m.flag == FlagStatus::Flagged;
    // A completed message keeps its check mark under the pointer, and a click clears it rather
    // than flagging it again (#2001).
    let complete = m.flag == FlagStatus::Complete;
    // //// Neoffice — where « Traité » is offered, the row's quick actions are Spark's (done.rs), kept while its move menu is open;
    // //// Neoffice — so are they among search results where a host carries Nora's sorting, with the ⚡ (`done::quick_offered`).
    let sparks = done::quick_offered(app);
    let spark = (sparks && (over || done::menu_open(ui, key))).then(|| done::bar(app, ui, key, row, &m, rect, line1));
    let quick = (over && !sparks).then(|| {
        let delete = ui.interact(delete_rect, ui.scope_id().with(("msg_delete", key)), Sense::click()).on_hover_text(tl!("Delete"));
        let flag = ui.interact(flag_target, ui.scope_id().with(("msg_flag", key)), Sense::click()).on_hover_text(if flagged || complete {
            tl!("Clear flag")
        } else {
            tl!("Flag for follow-up")
        });
        app.hit.add("messageDelete", row.id, delete_rect);
        app.hit.add("messageFlag", row.id, flag_target);
        (delete, flag)
    });
    // What Delete takes is what is drawn selected: an open conversation's row when it was picked
    // as the conversation, and under it the rows of what is taken (#503).
    let selected = drawn.shows(row);
    // The focus is on one of a message's rows: the one clicked or stepped to.
    let focus = focus == Some((row.id, row.copy));
    let p = ui.painter();
    // The row is what is above the line under it; its content starts a little in from the list's edge.
    let body = Rect::from_min_max(pos2(rect.min.x + ROW_INSET, rect.min.y), pos2(rect.max.x, rect.max.y - 1.0));
    let follow_up = FollowUp::of(&m, &app.session);
    // //// Neoffice — (no tint in variant D: a flagged message wears its flag.)
    let flag_tint = !d && matches!(follow_up, FollowUp::Flagged | FollowUp::Overdue);
    // //// Neoffice — or Spark's quick actions are up (done.rs). (`read_hovered`: no read switch in variant D's lead column where the
    // //// Neoffice — round is.)
    let hovered = resp.hovered() || read_hovered || arrow.as_ref().is_some_and(egui::Response::hovered) || quick.is_some() || spark.is_some();
    // The row's layers, bottom up; its coloured text (an unread sender in the accent's colour, an
    // overdue one in red, "[Draft]") is fitted to what they make, which no one colour of the
    // palette is (#1657).
    let layers = t.list_row_layers(shade, flag_tint, selected.then_some(focus), hovered);
    // A shaded row's band is laid under everything else, from the list's edge to the row's end.
    if let Some(band) = layers.band {
        p.rect_filled(Rect::from_min_max(rect.min, pos2(rect.max.x, rect.max.y - 1.0)), 0.0, band);
        app.hit.add("messageShade", row.id, body);
    }
    // A selected row is a rounded card a little in from the list's edges: its fill and an
    // accent edge (quieter while the list has no focus); a flag's tint is laid first, so it shows
    // through the selection rather than being replaced by it; the pointer's shade goes over the
    // tint of a row that is not selected.
    // (With a bar in the accent instead of the outline, #1203, the card runs to the list's edge.)
    let card = if t.row_bar { body.shrink2(vec2(0.0, 1.0)) } else { body.shrink2(vec2(ROW_CARD_INSET, 1.0)) };
    let corner = f32::from(t.control_radius);
    // //// Neoffice — in variant D the whole row, rounded, with no edge.
    let (card, corner) = if d { (Rect::from_min_max(rect.min, pos2(rect.max.x, rect.max.y - 1.0)), D_ROW_CORNER) } else { (card, corner) };
    if let Some(tint) = layers.flag {
        p.rect_filled(card, corner, tint);
        if !selected {
            app.hit.add("messageFlagShade", row.id, body);
        }
    }
    if let Some(fill) = layers.selection {
        p.rect_filled(card, corner, fill);
        let edge = if focus { t.selection_edge } else { t.selection_edge_unfocused };
        if t.row_bar {
            // (Beside the account's stripe when there is one, never over it.)
            let left = if stripe_color.is_some() { (rect.min.x + 2.0 + ACCOUNT_STRIPE).max(card.min.x) } else { card.min.x };
            let bar = Rect::from_min_max(pos2(left, card.min.y), pos2(left + ROW_BAR_W, card.max.y));
            p.rect_filled(bar, corner.min(ROW_BAR_W / 2.0), edge);
            app.hit.add("messageSelectionBar", row.id, bar);
        // //// Neoffice — (no edge in variant D.)
        } else if !d {
            p.rect_stroke(card, corner, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
        }
    }
    if let Some(pointer) = layers.hover {
        p.rect_filled(card, corner, pointer);
    }
    let under = layers.under();
    // Past its due date, its text is red.
    let overdue = follow_up == FollowUp::Overdue;
    if overdue {
        app.hit.add("messageOverdue", row.id, body);
    }
    // Unread wears a dot in the accent; under the pointer a read message shows a ring, so the
    // switch can be found. Placed at body.min.x + 10 (8.5..15.5 from the row's edge) so it clears
    // both the left card/selection bar (<= 8) and a conversation's arrow (17..29, #2475).
    // With View › Highlight Unread Messages it wears a bar in the accent down the row's left edge
    // instead, as unread results from the server do, and a read row under the pointer the bar's
    // faint outline in the ring's place (#2817; [`unread_bar_left`]).
    // //// Neoffice — clear of the box that ticks the row (its left edge, 7 further right): left of it where the box is drawn; and
    // //// Neoffice — after the round of « Traité » (`lead`). In the Neoffice look the dot is the signal (a field, not text).
    // //// Neoffice — in variant D, in the middle of the lead column, and not while the round of « Traité » takes its place (`rounded`).
    let dot =
        if d { pos2(rect.min.x + done::D_LEAD / 2.0, lead_y) } else { pos2(body.min.x + lead + if tick.is_some() { 5.0 } else { 10.0 }, line1) };
    let dot_radius = if d { 4.0 } else { 3.5 };
    let rounded = d && ((done && over) || listed_done);
    let bar_left = unread_bar_left(rect, stripe_color.is_some(), t.row_bar);
    let bar = Rect::from_min_max(pos2(bar_left, body.min.y + 1.0), pos2(bar_left + UNREAD_BAR_W, body.max.y - 1.0));
    if highlighted {
        p.rect_filled(bar, 0.0, t.accent);
        app.hit.add("messageUnreadBar", row.id, bar);
    // //// Neoffice — (`highlight`, not in variant D.)
    } else if read_hovered && highlight {
        p.rect_stroke(bar, 0.0, Stroke::new(1.0, t.selection_edge_unfocused), egui::StrokeKind::Inside);
        app.hit.add("messageReadBarOutline", row.id, bar);
    } else if unread && !rounded {
        p.circle_filled(dot, dot_radius, if t.neoffice { t.selection_edge } else { t.accent });
        let at = Rect::from_center_size(dot, vec2(2.0 * dot_radius, 2.0 * dot_radius));
        app.hit.add("messageDot", row.id, at);
        app.hit.add("messageUnreadDot", row.id, at);
    // //// Neoffice — (the design system's edge colour.)
    } else if read_hovered {
        p.circle_stroke(dot, dot_radius - 0.5, Stroke::new(1.2, t.selection_edge_unfocused));
    }
    // //// Neoffice — (no line between the rows of variant D.)
    if !selected && !d {
        p.line_segment([pos2(body.min.x + 12.0, rect.max.y - 0.5), pos2(rect.max.x - 10.0, rect.max.y - 0.5)], Stroke::new(1.0, t.rule));
    }
    // Where mail of several accounts is listed together, a stripe of its account's colour down
    // the row's left edge (#893), left of the selection's card so that it shows on a selected row too.
    // //// Neoffice — in variant D a ring round the sender's picture says it, where pictures are shown (`pictured`, below).
    // //// Neoffice — In a hosting page's tab every row of variant D has its round (the sender's initials, or their domain's icon),
    // //// Neoffice — where the row is wide enough for it to cost nobody their name: with it, the sender and the subject keep
    // //// Neoffice — `D_ROUND_TEXT_MIN` (in a list of about 300 and more); in a narrower one the text has its room, the one mark stays.
    // //// Neoffice — (Measured without the step of a message under its open conversation: the rows of a conversation all have it or not.)
    let d_text_left = done::D_LEAD + if app.session.view.conversations { D_ARROW } else { 0.0 };
    let round_fits = !d || one || rect.max.x - TEXT_RIGHT - (rect.min.x + d_text_left + 2.0 * AVATAR_RADIUS + AVATAR_GAP) >= D_ROUND_TEXT_MIN;
    // //// Neoffice — (its radius: `picture_radius`, in `row_lines`.)
    let rounds = ((d && crate::sender_images::hosted(app)) || app.ui.sender_images) && round_fits;
    let ringed = d && rounds;
    if let Some(color) = stripe_color.filter(|_| !ringed) {
        let stripe = Rect::from_min_max(pos2(rect.min.x + 1.0, rect.min.y + 3.0), pos2(rect.min.x + 1.0 + ACCOUNT_STRIPE, rect.max.y - 3.0));
        p.rect_filled(stripe, 1.5, crate::theme::c32(color));
        // (In High Contrast an edge in the text's colour, so that a mid-tone stays in sight.)
        if t.high_contrast {
            p.rect_stroke(stripe, 1.5, Stroke::new(1.0, t.text), egui::StrokeKind::Inside);
        }
        app.hit.add("messageAccountColor", row.id, stripe);
    }
    // What is in the row is laid out from its top as in a row of the full height, moved with its
    // lines: up with tighter spacing and in a dense look, down with nothing to preview (the
    // background and the line under it are the row's own, above). (Where the row really ends stays
    // where it is: the preview may come down to it.)
    let row_bottom = rect.max.y - 1.0;
    let rect = if one { rect } else { rect.translate(vec2(0.0, -lift)) };
    // //// Neoffice — the box that ticks the row.
    if let Some((tick_resp, at)) = &tick {
        stream_tabs::paint_box(app, ui, &t, row.id, tick_resp, *at, selected);
    }
    if let Some(arrow) = &arrow {
        let at = Rect::from_center_size(arrow_rect.center(), vec2(12.0, 12.0));
        icons::paint(p, at, if row.open { "expanded" } else { "collapsed" }, if arrow.hovered() { t.text } else { t.icon }, t.accent);
    }

    if in_columns {
        // The count is the conversation's in every folder, as the row's lines give it (#503).
        let count = if row.conversation() { row.size() } else { 1 };
        columns::paint(app, ui, &m, rect, unread, count, row.under.is_some(), false, under);
        if let Some((delete, flag)) = &quick {
            let flag_icon = if complete { "complete" } else { "flag" };
            for (resp, at, icon) in [(delete, delete_rect, "delete"), (flag, flag_target, flag_icon)] {
                if resp.hovered() {
                    p.rect_filled(at, 4.0, t.pressed);
                }
                let ink = if icon != "delete" && (flagged || complete) { t.icon } else { t.text_dim };
                icons::paint(p, Rect::from_center_size(at.center(), vec2(16.0, 16.0)), icon, ink, t.accent);
            }
        }
    } else {
        row_lines(
            app,
            ui,
            m.clone(),
            row,
            rect,
            &LineLook {
                unread,
                overdue,
                one,
                line1,
                line2,
                flagged,
                flag_target,
                delete_rect,
                quick: &quick,
                preview_lines: lines,
                said,
                nothing_said,
                row_bottom,
                under,
                // //// Neoffice — variant D's density, rounds and lead (the design system's list).
                d,
                rounds,
                lead,
                spark: &spark,
            },
        );
    }

    // Quick actions over the row under the pointer.
    if resp.hovered() && !selected {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(400));
    }
    // Dragging a row carries it to a folder: the whole selection when the row is part of it,
    // otherwise just what the row stands for.
    if resp.drag_started() {
        let mut ids: Vec<Id> = if selected { app.session.acting_on() } else { row.members.clone() };
        // The row grabbed first: what a drop on the module bar opens (#873).
        if let Some(at) = ids.iter().position(|id| *id == row.id) {
            ids[..=at].rotate_right(1);
        }
        resp.dnd_set_drag_payload(MessageDrag(ids));
    }
    // //// Neoffice — the round of « Traité », drawn over the row, and Spark's quick actions (done.rs); in variant D in the lead column,
    // //// Neoffice — and full on a message listed as done, which it puts back in the Inbox.
    let round = done::round_at(rect.min.x, lead_y, d);
    if listed_done {
        if done::listed_done_round(app, ui, key, row, round) {
            return;
        }
    } else if done::row_round(app, ui, key, row, round, done && over) {
        return;
    }
    if let Some(bar) = &spark
        && done::bar_clicks(app, bar, row)
    {
        return;
    }
    if let Some((delete, flag)) = &quick {
        if delete.clicked() {
            let _ = app.run("mail.delete", json!({"ids": row.members}));
            return;
        }
        if flag.clicked() {
            let command = if complete { "mail.clearFlag" } else { "mail.toggleFlag" };
            let _ = app.run(command, json!({"ids": [row.id]}));
        }
    }
    // //// Neoffice — a click on the box ticks or unticks the message and leaves the others as they are.
    if let Some((tick_resp, _)) = &tick
        && tick_resp.clicked()
    {
        let _ = app.run("mail.select", json!({"id": row.id, "copy": row.copy, "extend": true}));
    }
    if let Some(arrow) = &arrow
        && arrow.clicked()
    {
        let command = if row.open { "mail.collapseConversation" } else { "mail.expandConversation" };
        let _ = app.run(command, json!({"id": row.id}));
        return;
    }
    if read_clicked {
        // A conversation is read once all of it is; its newest message makes it unread again.
        let (command, ids) = if unread { ("mail.markRead", row.members.clone()) } else { ("mail.markUnread", vec![row.id]) };
        let _ = app.run(command, json!({"ids": ids}));
    }
    clicks(app, ui, &resp, row, &m, selected);
}

/// Whether a row names who its message went to rather than who wrote it: sent, drafts and outbox;
/// a message under its conversation only in a list of those, so a reply in Sent Items listed in
/// the Inbox says who wrote it, and so does mail that came in, listed in Sent Items (#503).
fn outgoing(s: &mailcraft_engine::Session, m: &Message, under: bool) -> bool {
    let outgoing_folder = |folder| s.mailbox.folder(folder).is_some_and(mailcraft_engine::columns::is_outgoing);
    outgoing_folder(m.folder) && (!under || outgoing_folder(s.view.folder))
}

/// Who a row names (see [`outgoing`]).
fn who(s: &mailcraft_engine::Session, m: &Message, under: bool) -> String {
    if outgoing(s, m, under) {
        let names: Vec<&str> = m.to.iter().map(|a| a.display()).collect();
        if names.is_empty() { tl!("(no recipients)").to_string() } else { names.join("; ") }
    } else {
        m.from.display().to_string()
    }
}

/// Where a row's lines go and what they show, worked out by [`message_row`].
struct LineLook<'a> {
    unread: bool,
    overdue: bool,
    one: bool,
    line1: f32,
    line2: f32,
    flagged: bool,
    flag_target: Rect,
    delete_rect: Rect,
    quick: &'a Option<(egui::Response, egui::Response)>,
    /// How many lines of preview, the preview's text (none for a message that has none yet), and
    /// whether it was empty (#1657).
    preview_lines: u8,
    said: Option<Arc<str>>,
    nothing_said: bool,
    /// The row's bottom before its lines were moved, and the ground the ink is read on.
    row_bottom: f32,
    under: Color32,
    // //// Neoffice — this fork's row: variant D, whether a picture fits, the room of « Traité »'s round, Spark's quick actions.
    d: bool,
    rounds: bool,
    lead: f32,
    spark: &'a Option<done::Bar>,
}

/// The row's lines: who, the subject, the time, the marks and the preview (not in columns, #344).
fn row_lines(app: &mut MailApp, ui: &mut Ui, m: Arc<Message>, row: &Row, rect: Rect, look: &LineLook) {
    let LineLook {
        unread,
        overdue,
        one,
        line1,
        line2,
        flagged,
        flag_target,
        delete_rect,
        quick,
        preview_lines,
        said,
        nothing_said,
        row_bottom,
        under,
        // //// Neoffice — (variant D's, as above.)
        d,
        rounds,
        lead,
        spark,
    } = look;
    let (unread, overdue, one, line1, line2, flagged, flag_target, delete_rect, preview_lines, nothing_said, row_bottom, under) =
        (*unread, *overdue, *one, *line1, *line2, *flagged, *flag_target, *delete_rect, *preview_lines, *nothing_said, *row_bottom, *under);
    // //// Neoffice — (see `LineLook`: the ring of an account's colour is variant D's, round the picture.)
    let (d, rounds, lead) = (*d, *rounds, *lead);
    let ringed = d && rounds;
    // A completed message keeps its check mark under the pointer (#2001).
    let complete = m.flag == FlagStatus::Complete;
    let t = Tokens::get(ui.ctx());
    let ink = |c: Color32| t.text_ink_on(c, under);
    let p = ui.painter();
    let who = who(&app.session, &m, row.under.is_some());
    // The picture (or the initials) of who wrote it, or of who it went to.
    // //// Neoffice — in variant D in a single line too, at its middle (`d`).
    let pictured = rounds && (!one || d);
    let radius = picture_radius(d, one);
    // A message under its open conversation starts a step further in (#503).
    // //// Neoffice — after the round of « Traité » where it is offered (`lead`); in variant D after the lead column, and the arrow of a
    // //// Neoffice — conversation where conversations are shown.
    let text_left = if d { done::D_LEAD + if app.session.view.conversations { D_ARROW } else { 0.0 } } else { TEXT_LEFT + lead }
        + if row.under.is_some() { UNDER_INDENT } else { 0.0 };
    if pictured {
        let pictured_who = if outgoing(&app.session, &m, row.under.is_some()) { m.to.first().unwrap_or(&m.from) } else { &m.from };
        // //// Neoffice — (`one`: variant D's single line, its picture at its middle.)
        // //// Neoffice — (`radius`.)
        let center = pos2(rect.min.x + text_left + radius, if one { rect.center().y } else { rect.min.y + AVATAR_Y });
        crate::sender_images::avatar(app, ui, center, radius, &m, pictured_who);
        // //// Neoffice — where the round is (variant D: clear of the lead column's one mark, `done::D_LEAD`).
        app.hit.add("messageRound", row.id, Rect::from_center_size(center, vec2(2.0 * radius, 2.0 * radius)));
        // //// Neoffice — the ring of its account's colour, where mail of several accounts is listed together (variant D).
        if let Some(color) = account_stripe(&app.session, &m).filter(|_| ringed) {
            ui.painter().circle_stroke(center, radius + 1.0, Stroke::new(2.0, crate::theme::c32(color)));
            app.hit.add("messageAccountColor", row.id, Rect::from_center_size(center, vec2(2.0 * radius + 4.0, 2.0 * radius + 4.0)));
        }
    }
    // //// Neoffice — (`radius`.)
    let left = rect.min.x + text_left + if pictured { 2.0 * radius + AVATAR_GAP } else { 0.0 };
    // Where the time ends, and where the text of every line does.
    let time_end = rect.max.x - TIME_RIGHT;
    let text_end = rect.max.x - TEXT_RIGHT;

    // The sender's line. On its right, the marks: the flag in its own column at the row's end
    // (the quick actions take that place while the pointer is over the row), the others before it.
    let flag_mark = Rect::from_center_size(flag_target.center(), vec2(12.0, 12.0));
    // //// Neoffice — in a hosting page's tab a flagged message wears its pin alone (`Session::one_pin`).
    let flag = if m.flag == FlagStatus::Flagged && !app.session.keeps_local { FlagStatus::None } else { m.flag };
    let sender_line_end = if flag == FlagStatus::None { time_end } else { time_end.min(flag_mark.min.x - 2.0) };
    let mut x = sender_line_end;
    let date = crate::dates::mail_label(&app.session, m.account, mailcraft_engine::list::when(&m));
    // //// Neoffice — a message waiting in « Plus tard » says when it comes back instead, where its server keeps it (snooze_hosted.rs).
    let date = crate::snooze_hosted::row_label(app, &m).unwrap_or(date);
    // //// Neoffice — in variant D's single line, the time, the subject and the preview are larger (`d_text`).
    let d_text = if d && one { D_ONE_LINE_TEXT } else { LIST_TEXT };
    // With View › Highlight Unread Messages an unread message's subject and time are in the
    // accent's text colour too, not only its sender (#2817).
    // //// Neoffice — (not in variant D, as above.)
    let highlight = app.session.prefs.highlight_unread && !d;
    // //// Neoffice — (`highlight`, as just said.)
    let unread_ink = if highlight { ink(t.accent_text) } else { t.text };
    let (date_font, date_color) = match (unread, overdue) {
        (true, false) => (semibold(d_text.min(13.0)), unread_ink),
        (true, true) => (semibold(d_text.min(13.0)), ink(t.overdue)),
        (false, _) => (regular(d_text.min(13.0)), if overdue { ink(t.overdue) } else { t.text }),
    };
    // //// Neoffice — in variant D the time is small and quiet on every row: what is unread has its dot.
    let (date_font, date_color) = if d { (regular(D_DATE_TEXT), if overdue { date_color } else { t.text_dim }) } else { (date_font, date_color) };
    if let Some((delete, flag)) = &quick {
        for (resp, at, icon, color) in [
            (delete, delete_rect, "delete", t.text_dim),
            (flag, flag_target, if complete { "complete" } else { "flag" }, if flagged || complete { t.icon } else { t.text_dim }),
        ] {
            if resp.hovered() {
                p.rect_filled(at, 4.0, t.pressed);
            }
            icons::paint(p, Rect::from_center_size(at.center(), vec2(16.0, 16.0)), icon, color, t.accent);
        }
        // The marks keep clear of delete, so a click meant for the row doesn't land on it.
        x = delete_rect.min.x - QUICK_GAP;
    } else if let Some(bar) = &spark {
        // //// Neoffice — Spark's quick actions (done.rs), and the marks keep clear of them.
        done::paint_bar(ui, &t, bar, row, &m);
        x = bar.left - QUICK_GAP;
    } else {
        // //// Neoffice — (`flag`: see above.)
        match flag {
            FlagStatus::Flagged => icons::paint(p, flag_mark, "flag", t.icon, t.accent),
            FlagStatus::Complete => icons::paint(p, flag_mark, "complete", t.icon, t.accent),
            FlagStatus::None => {}
        }
    }
    // In a single line the time comes before the marks, and the quick actions take its place
    // while the pointer is over the row.
    let mut one_date_w = 0.0;
    // //// Neoffice — or Spark's (done.rs).
    if one && quick.is_none() && spark.is_none() {
        one_date_w = p.text(pos2(sender_line_end, line1), Align2::RIGHT_CENTER, &date, date_font.clone(), date_color).width();
        x = sender_line_end - one_date_w - 10.0;
    }
    // The server says its sender's checks failed, or its name hides another address (#508): the
    // first of the marks, where it is seen.
    let warned = crate::reading::warning_mark(app, &m);
    if warned {
        app.hit.add("messageWarning", row.id, Rect::from_center_size(pos2(x - 6.0, line1), vec2(12.0, 12.0)));
    }
    // What checking its Digital signature found (#30): its seal, after the warning.
    let seal = crate::reading::signature_seal(app, &m);
    if seal.is_some() {
        let at = if warned { x - 15.0 } else { x };
        app.hit.add("messageSignature", row.id, Rect::from_center_size(pos2(at - 6.0, line1), vec2(12.0, 12.0)));
    }
    let mut marker = |icon: &str, color: Color32| {
        icons::paint(p, Rect::from_center_size(pos2(x - 6.0, line1), vec2(12.0, 12.0)), icon, color, t.accent);
        x -= 15.0;
    };
    if warned {
        marker("warning", t.icon);
    }
    if let Some(seal) = seal {
        marker(seal, t.icon);
    }
    // //// Neoffice — the clock of a message waiting in « Plus tard », the overdue colour when its server could not bring it
    // //// Neoffice — back (snooze_hosted.rs).
    if let Some(failed) = crate::snooze_hosted::row_mark(app, &m) {
        marker("clock", if failed { t.overdue } else { t.text_dim });
    }
    // A meeting that came by mail wears its mark; its calendar part is not one of its files.
    let (meeting, files) = crate::reading::row_marks(&app.session, &m);
    if let Some(meeting) = meeting {
        marker(meeting, t.icon);
    }
    // //// Neoffice — (in variant D's single line the paper clip is after the subject: below.)
    if files && !(d && one) {
        marker("attach", t.text_dim);
    }
    match m.importance {
        Importance::High => marker("highImportance", t.icon),
        Importance::Low => marker("lowImportance", t.icon),
        Importance::Normal => {}
    }
    if m.pinned {
        marker("pin", t.text_dim);
    }
    if m.answered {
        marker("reply", t.text_dim);
    } else if m.forwarded {
        marker("forward", t.text_dim);
    }
    // Arranged by size, the message's size (#273); in a single line it comes before the marks, so
    // the sender's name stops short of it there, and a line with no room for both keeps the name.
    let size = size_label(&app.session, &m)
        .map(|label| p.layout_no_wrap(label, regular(LIST_TEXT), t.text_dim))
        .filter(|g| !one || x - 4.0 - (g.size().x + 6.0) >= left + ONE_LINE_SENDER_MIN);
    let size_room = if one { size.as_ref().map_or(0.0, |g| g.size().x + 6.0) } else { 0.0 };
    // A Gmail account's labels of it (#1153), as tags at the tail: what is painted after them
    // there (the folder in a search of every mailbox, the category marks and the size of a
    // conversation) is kept room for, and in a single line the sender's name keeps its least
    // width, as for the size; tags that don't fit go into "+N", and that too when it doesn't.
    let (labels, labels_more) = list_labels(&app.session, &m);
    let elsewhere = row.under.is_some() && m.folder != app.session.view.folder;
    // In every account's Inbox (#625), the account it is in, where a search names the folder.
    let unified = mailcraft_engine::unified::of(&app.session).is_some();
    let shown_folder = (shows_folder(&app.session) || elsewhere || unified).then(|| app.session.mailbox.folder(m.folder)).flatten();
    let tail_after = shown_folder.map_or(0.0, |_| FOLDER_W + 6.0)
        + m.categories.len().min(4) as f32 * 13.0
        + if row.conversation() { row.size().to_string().len() as f32 * 6.5 + 15.0 } else { 0.0 };
    let one_tags =
        if one { plan_tags(p, &labels, labels_more, x - 4.0 - size_room - tail_after - (left + ONE_LINE_SENDER_MIN)) } else { TagPlan::default() };
    // //// Neoffice — (in variant D every sender is heavier, read or not, as Spark's: what is unread has its dot.)
    let who_font = if unread || d { semibold(if d { D_SENDER_TEXT } else { SENDER_TEXT }) } else { regular(SENDER_TEXT) };
    // //// Neoffice — in variant D's single line the sender's column is wider (`d_sender_width`).
    let sender_w = if d { d_sender_width(time_end - left) } else { one_line_sender_width(time_end - left) };
    let who_end = if one { (left + sender_w).min(x - 4.0 - size_room - one_tags.width) } else { text_end.min(x - 4.0) };
    let mut who_x = left;
    if m.draft {
        // //// Neoffice — (in variant D the word alone, at the sender's size and in the accent's text colour, as Spark has it.)
        let (said, font, color) = if d {
            (tl!("[Draft]").trim_matches(['[', ']']), who_font.clone(), t.accent_text)
        } else {
            (tl!("[Draft]"), regular(SENDER_TEXT), t.red)
        };
        let w = paint_clipped(p, pos2(left, line1), (who_end - left).max(0.0), said, font, ink(color));
        who_x += w + if d { 8.0 } else { 5.0 };
    }
    // //// Neoffice — (a draft to nobody yet says that it is a draft, and no more.)
    let who = if d && m.draft && m.to.is_empty() { String::new() } else { who };
    // An unread sender is in the accent's text colour as well as heavier, so that unread mail
    // stands out from read mail down the list (#1657).
    // //// Neoffice — not in variant D (the design system's list): there the dot is the signal, the sender heavier and in ink.
    let who_color = match (overdue, unread && !d) {
        (true, _) => ink(t.overdue),
        (false, true) => ink(t.accent_text),
        (false, false) => t.text,
    };
    let w = paint_clipped(p, pos2(who_x, line1), (who_end - who_x).max(0.0), &who, who_font, who_color);
    app.hit.add("messageSender", row.id, Rect::from_min_max(pos2(left, line1 - 7.0), pos2(who_x + w, line1 + 7.0)));

    // The subject's line, with the time at its end.
    let date_w = if one { one_date_w } else { p.text(pos2(time_end, line2), Align2::RIGHT_CENTER, &date, date_font, date_color).width() };
    let mut subject_end = if one { time_end } else { text_end.min(time_end - date_w - 8.0) };

    // The size; in a search of every mailbox the folder it is in; then category marks and the
    // size of a conversation: at the right of the preview's first line, under the time, before
    // the time when no preview is shown or there is nothing to preview (so they move down with
    // the subject, #1657), or before the marks in a single line.
    let preview_y = rect.min.y + PREVIEW_TOP + PREVIEW_PITCH / 2.0 + 0.5;
    let tail_on_subject = preview_lines == 0 || nothing_said;
    let (mut sx, tail_y) = if one {
        (x, line1)
    } else if !tail_on_subject {
        (time_end, preview_y)
    } else {
        (time_end - date_w - 8.0, line2)
    };
    if let Some(galley) = size {
        let at = Align2::RIGHT_CENTER.anchor_size(pos2(sx, tail_y), galley.size());
        p.galley(at.min, galley, t.text_dim);
        app.hit.add("messageSize", row.id, at);
        sx = at.min.x - 6.0;
    }
    // (And under an open conversation, a message of another folder: a reply in Sent Items, #503.)
    if let Some(folder) = shown_folder {
        let mb = &app.session.mailbox;
        let label = match mb.account(folder.account).filter(|_| unified && !elsewhere && !shows_folder(&app.session)) {
            Some(a) => crate::nav::account_label(a),
            None => crate::nav::result_folder_label(mb, folder),
        };
        let end = sx;
        sx = paint_result_folder(p, pos2(end, tail_y), &label, &t) - 6.0;
        app.hit.add("messageFolder", row.id, Rect::from_min_max(pos2(sx + 6.0, tail_y - 7.0), pos2(end, tail_y + 7.0)));
    }
    // The labels' tags: planned above in a single line; otherwise in what is left of their line
    // (the preview's first, or the subject's) down to a little of it (never over the picture at
    // the row's left).
    let after_folder = tail_after - shown_folder.map_or(0.0, |_| FOLDER_W + 6.0);
    let tags = if one { one_tags } else { plan_tags(p, &labels, labels_more, sx - after_folder - (left + PREVIEW_KEPT)) };
    if tags.more > 0 {
        let w = p.text(pos2(sx, tail_y), Align2::RIGHT_CENTER, format!("+{}", tags.more), regular(10.0), t.text_dim).width();
        sx -= w + 4.0;
    }
    for text in tags.tags.into_iter().rev() {
        let w = crate::widgets::label_tag_width(&text);
        let start = sx - w;
        crate::widgets::paint_label_tag(p, pos2(start, tail_y), text, 14.0);
        app.hit.add("messageGmailLabel", row.id, Rect::from_min_max(pos2(start, tail_y - 7.0), pos2(sx, tail_y + 7.0)));
        sx = start - 4.0;
    }
    for c in m.categories.iter().take(4) {
        let color = crate::theme::c32(app.session.mailbox.category_color_of(m.account, c));
        p.rect_filled(Rect::from_center_size(pos2(sx - 5.0, tail_y), vec2(10.0, 10.0)), 2.0, color);
        sx -= 13.0;
    }
    // How many messages the conversation has, in every folder: what opens under it (#503).
    // //// Neoffice — (after the subject in variant D's single line: below.)
    if row.conversation() && !(d && one) {
        let n = row.size().to_string();
        let w = n.len() as f32 * 6.5 + 10.0;
        let br = Rect::from_min_max(pos2(sx - w, tail_y - 7.0), pos2(sx, tail_y + 7.0));
        p.rect_filled(br, 7.0, t.pressed);
        p.text(br.center(), Align2::CENTER_CENTER, n, regular(10.0), t.text_dim);
        sx -= w + 5.0;
    }
    if tail_on_subject {
        subject_end = subject_end.min(sx - 6.0);
    }
    let subject = if m.subject.trim().is_empty() { tl!("(no subject)") } else { m.subject.as_str() };
    // //// Neoffice — (`d_text`.)
    let (sfont, scolor) = match (unread, overdue) {
        (true, false) => (semibold(d_text), unread_ink),
        (true, true) => (semibold(d_text), ink(t.overdue)),
        (false, _) => (regular(d_text), if overdue { ink(t.overdue) } else { t.text }),
    };
    // //// Neoffice — (variant D: the subject plain on every row, as Spark's.)
    let sfont = if d { regular(d_text) } else { sfont };
    let subject_x = if one { who_end + 10.0 } else { left };
    // //// Neoffice — in variant D's single line how many messages the conversation has and the paper clip are after the subject:
    // //// Neoffice — their room.
    let count = (d && one && row.conversation()).then(|| row.size().to_string());
    let clip = d && one && files;
    let after_subject = count.as_ref().map_or(0.0, |n| n.len() as f32 * 6.5 + 10.0 + 8.0) + if clip { 20.0 } else { 0.0 };
    let subject_end = if one && d { subject_end - after_subject } else { subject_end };
    // The words of the search in view, tinted in the subject and the preview (#2086).
    // Not "(no subject)": that is the window's own words, not the message's.
    let found = |field| crate::search_marks::Found::in_view(app, ui.ctx(), field);
    let subject_marks =
        found(mailcraft_model::words::SUBJECT).filter(|_| !m.subject.trim().is_empty()).map(|f| f.in_text(subject)).unwrap_or_default();
    // //// Neoffice — (its width: variant D's preview starts after it.)
    let subject_w = crate::theme::paint_clipped_marked(
        p,
        pos2(subject_x, line2),
        (subject_end - subject_x).max(0.0),
        subject,
        sfont,
        scolor,
        false,
        &subject_marks,
        t.find_highlight,
    );
    // //// Neoffice — in variant D's single line, the preview after the subject, as far as the line goes.
    if one && d {
        let mut from = subject_x + subject_w + 8.0;
        if let Some(n) = count {
            let at = Rect::from_min_size(pos2(from, line2 - 8.0), vec2(n.len() as f32 * 6.5 + 10.0, 16.0));
            p.rect_filled(at, 4.0, t.pill_quiet);
            p.text(at.center(), Align2::CENTER_CENTER, n, regular(11.0), t.text_dim);
            from = at.max.x + 8.0;
        }
        if clip {
            icons::paint(p, Rect::from_center_size(pos2(from + 6.0, line2), vec2(12.0, 12.0)), "attach", t.text_dim, t.accent);
            from += 20.0;
        }
        let subject_end = subject_end + after_subject;
        if subject_end - from > 24.0 {
            let said = preview(ui, &m, 200, |m, n| mailcraft_engine::list::row_preview(&app.session, m, n));
            paint_clipped(p, pos2(from, line2), subject_end - from, &said, regular(d_text), t.text_dim);
        }
    }

    // Then the preview: whole words, as many lines as asked for, and no mark where it stops.
    let preview_end = text_end.min(sx - 6.0);
    if let Some(said) = said.as_deref().filter(|s| !s.trim().is_empty())
        && preview_end - left > 4.0
    {
        let format =
            egui::text::TextFormat { font_id: regular(LIST_TEXT), color: t.text_dim, line_height: Some(PREVIEW_PITCH), ..Default::default() };
        let mut job = egui::text::LayoutJob::default();
        job.append(said, 0.0, format);
        if let Some(found) = found(mailcraft_model::words::BODY) {
            crate::search_marks::tint(&mut job, &found.in_text(said), t.find_highlight);
        }
        job.wrap = egui::text::TextWrapping {
            max_width: preview_end - left,
            max_rows: usize::from(preview_lines),
            break_anywhere: false,
            overflow_character: None,
        };
        let galley = p.layout_job(job);
        // A word too long for the column runs on: it stops at the column's edge. It stops above
        // the line under the row, not above where that line would be in a row moved with its
        // lines: in a row short enough the preview would lose its lower part, and while the lines
        // ease up after a body arrives it would run past the row's line.
        let clip = Rect::from_min_max(pos2(left, rect.min.y), pos2(preview_end, row_bottom)).intersect(p.clip_rect());
        p.with_clip_rect(clip).galley(pos2(left, rect.min.y + PREVIEW_TOP), galley, t.text_dim);
    }
}

fn clicks(app: &mut MailApp, ui: &Ui, resp: &egui::Response, row: &Row, m: &Message, selected: bool) {
    let (id, copy) = (row.id, row.copy);
    let mods = ui.input(|i| i.modifiers);
    if resp.clicked() {
        let _ = app.run("mail.select", json!({"id": id, "copy": copy, "extend": mods.command, "range": mods.shift}));
    }
    // A double click opens the message in a window of its own: a draft ready to be written in
    // (#286), any other to read.
    if resp.double_clicked() {
        let _ = app.run("ui.openWindow", json!({"message": id}));
    }
    // A right click on a row outside the selection acts on that row (a conversation's row and
    // its newest message's own row under it are two rows, #503), shown as a click shows it (#727).
    // When the row can't be selected (the message being written can't be saved), no menu opens:
    // its Delete would act on the selection as it was.
    // //// Neoffice — (its menu opens over the list, not the message: reading_over.rs.)
    app.over.peek = true;
    let refused = resp.secondary_clicked() && !selected && app.run("mail.select", json!({"id": id, "copy": copy})).is_err();
    app.over.peek = false;
    if refused {
        return;
    }
    // //// Neoffice — what the menu holds is on its own, for « … » of the message's bar too (`message_menu`).
    resp.context_menu(|ui| message_menu(app, ui, id, m));
}

// //// Neoffice — the menu of the message `id`, the one selected: a right click's on its row, and « … » in the bar over it
// //// Neoffice — (reading_over.rs). Upstream has it in `clicks`; nothing in it is ours but what is marked.
fn message_menu(app: &mut MailApp, ui: &mut Ui, id: Id, m: &Message) {
    let (read, flagged, pinned) = (m.read, m.flag == FlagStatus::Flagged, m.pinned);
    let sent = app.session.mailbox.folder(m.folder).is_some_and(|f| f.kind == mailcraft_model::FolderKind::Sent);
    // //// Neoffice — (a scope, so that upstream's lines stay as they are.)
    ui.scope(|ui| {
        ui.set_min_width(200.0);
        use crate::widgets::mi;
        if m.draft {
            mi(ui, app, "Open Draft", "mail.editDraft", json!({}));
            ui.separator();
        } else {
            mi(ui, app, "Open in a Window", "ui.openWindow", json!({"message": id}));
            if sent {
                mi(ui, app, "Resend Message", "mail.resend", json!({}));
            }
            ui.separator();
        }
        mi(ui, app, "Reply", "mail.reply", json!({}));
        mi(ui, app, "Reply All", "mail.replyAll", json!({}));
        mi(ui, app, "Reply and Delete", "mail.replyAndDelete", json!({}));
        mi(ui, app, "Forward", "mail.forward", json!({}));
        mi(ui, app, "Forward as Attachment", "mail.forwardAsAttachment", json!({}));
        // //// Neoffice — Give as a Task, where the hosting page takes a message as a task between colleagues (host_tasks.rs).
        if app.services.tasks.is_some() {
            mi(ui, app, "Give as a Task", crate::host_tasks::COMMAND, json!({}));
        }
        // //// Neoffice — Share in Synk, where the hosting page takes a message to share in its team chat (host_share.rs).
        if app.services.share.is_some() {
            mi(ui, app, "Share in Synk", crate::host_share::COMMAND, json!({}));
            // //// Neoffice — Chat in Synk, with the sender or everyone of the message (host_share.rs).
            mi(ui, app, "Chat with the Sender", crate::host_share::CHAT_SENDER, json!({}));
            mi(ui, app, "Chat with Everyone", crate::host_share::CHAT_ALL, json!({}));
        }
        ui.separator();
        mi(
            ui,
            app,
            if read { tl_later!("Mark as Unread") } else { tl_later!("Mark as Read") },
            if read { "mail.markUnread" } else { "mail.markRead" },
            json!({}),
        );
        // //// Neoffice — (in a hosting page's tab the pin is the flag: « Pin » alone, below.)
        if app.session.keeps_local {
            mi(
                ui,
                app,
                if flagged { tl_later!("Clear Flag") } else { tl_later!("Follow Up") },
                if flagged { "mail.clearFlag" } else { "mail.flag" },
                json!({}),
            );
        }
        crate::ribbon::follow_up_items(ui, app);
        mi(ui, app, if pinned { tl_later!("Unpin") } else { tl_later!("Pin") }, "mail.pin", json!({}));
        ui.menu_button(tl!("Categorize"), |ui| {
            let ids = app.session.sel.messages.clone();
            let accounts = crate::ribbon::selected_accounts(app);
            let carried = crate::ribbon::selected_categories(app);
            crate::ribbon::category_menu(
                ui,
                app,
                &accounts,
                &carried,
                "mail.categorize",
                |app, name| ids.iter().all(|id| app.session.mailbox.message(*id).is_some_and(|m| m.has_category(name))),
                Some("mail.clearCategories"),
            );
        });
        ui.separator();
        // (Greyed for mail a JMAP account's server has, which stays where it is for now.)
        let movable = app.session.enabled("mail.move");
        ui.add_enabled_ui(movable, |ui| {
            ui.menu_button(tl!("Move"), |ui| {
                crate::ribbon::folder_menu_all(ui, app, |app, folder| {
                    let _ = app.run("mail.move", json!({"folder": folder}));
                });
            });
        });
        // Copy to Folder beside Move, where it is looked for first (#1772), as Home › Move has it.
        ui.add_enabled_ui(app.session.enabled("mail.copy"), |ui| {
            ui.menu_button(tl!("Copy to Folder"), |ui| {
                crate::ribbon::folder_menu_copy(ui, app, |app, folder| {
                    let _ = app.run("mail.copy", json!({"folder": folder}));
                });
            });
        });
        // Create Rule… and Always Move for this row's message, as Home › Rules has them (#2257).
        ui.menu_button(tl!("Rules"), |ui| crate::ribbon::rules_menu(ui, app, Some(id)));
        // Gmail's categories, for mail of a Gmail Inbox, where moves between them are on (#911).
        crate::gmail_move::menu(app, ui);
        mi(ui, app, "Archive", "mail.archive", json!({}));
        // //// Neoffice — « Plus tard », where the mailbox's server keeps it: its times, or bring it back now (snooze_hosted.rs).
        crate::snooze_hosted::context_menu(app, ui);
        // //// Neoffice — « Classer dans », where the mailbox's server keeps a choice of tab (stream_correct.rs).
        crate::stream_correct::context_menu(app, ui);
        ui.menu_button(tl!("Junk"), |ui| crate::ribbon::junk_menu(ui, app));
        mi(ui, app, "Delete", "mail.delete", json!({}));
        ui.separator();
        mi(ui, app, "Add to Tasks", "tasks.fromMessage", json!({}));
        mi(ui, app, "Add Sender to Contacts", "people.fromMessage", json!({}));
        mi(ui, app, "Find Related Messages", "mail.findRelated", json!({}));
        mi(ui, app, "Messages from Sender", "mail.findFromSender", json!({"id": id}));
        // Only when it can be done: the bar above the message says the same (#1207). With several
        // messages selected, each sender of theirs once.
        let picked = app.session.sel.messages.clone();
        if picked.len() > 1 {
            // With the engine's own check, as the bar; kept while nothing changes.
            let lists = crate::reading::unsubscribe::any_offered(app, &picked);
            if lists {
                mi(ui, app, "Unsubscribe from Their Lists", "ui.unsubscribeMany", json!({}));
            }
        } else if crate::reading::unsubscribe::offered(app, m) {
            mi(ui, app, "Unsubscribe", "ui.unsubscribe", json!({"message": id}));
        }
        mi(ui, app, "Save Message As…", "file.exportMessage", json!({}));
        mi(ui, app, "Print…", "file.print", json!({}));
        mi(ui, app, "Save as PDF…", "file.saveAsPdf", json!({}));
        mi(ui, app, "View Source", "mail.viewSource", json!({}));
        mi(ui, app, "Details", "mail.details", json!({"id": id}));
    });
}

#[cfg(test)]
mod account_stripe_tests;
#[cfg(test)]
mod complete_quick_tests;
#[cfg(test)]
mod density_tests;
#[cfg(test)]
mod focus_stays_tests;
#[cfg(test)]
mod forward_attachment_tests;
#[cfg(test)]
mod from_sender_menu_tests;
#[cfg(test)]
mod hidden_selection_tests;
#[cfg(test)]
mod highlight_unread_tests;
#[cfg(test)]
mod list_height_tests;
#[cfg(test)]
mod open_conversation_tests;
#[cfg(test)]
mod overlay_scroll_tests;
#[cfg(test)]
mod pane_width_tests;
// //// Neoffice — (reading_over.rs.)
#[cfg(test)]
mod quick_inside_card_tests;
#[cfg(test)]
mod readability_tests;
#[cfg(test)]
mod reading_over_tests;
// //// Neoffice — tests of the page of a search, and of the inbox's tabs by kind of sender.
#[cfg(test)]
mod search_page_tests;
#[cfg(test)]
mod stream_tabs_tests;
// //// Neoffice — tests of the list of variant D in a hosting page's tab.
#[cfg(test)]
mod variant_d_tests;
#[cfg(test)]
mod wheel_scroll_tests;

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::Queryable as _;
    use mailcraft_engine::Session;
    use mailcraft_model::Body;

    use super::*;
    use crate::Services;

    /// Wednesday 2026-10-14 16:00 UTC.
    const NOW: i64 = 1_791_993_600;

    /// A row's line of a message whose body is in memory.
    fn list_preview(m: &Message, n: usize) -> String {
        mailcraft_engine::list::preview(m, n)
    }

    type Window = egui_kittest::Harness<'static, MailApp>;

    fn app() -> MailApp {
        let mut app = MailApp::new(Session::at(mailcraft_engine::sample::mailbox(NOW, 0), NOW, 0), Services::default());
        app.autosave = false;
        app.session.driver.set_auto_sync(false);
        // The lane and its arrows, on a Mac too (`overlay_scroll_tests` has the bar that floats).
        app.overlay_scroll_bars = false;
        app
    }

    /// The whole window, through real frames.
    fn window(app: MailApp, size: (f32, f32)) -> Window {
        let mut harness = egui_kittest::Harness::builder()
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .with_size(vec2(size.0, size.1))
            .with_step_dt(1.0 / 60.0)
            .build_ui_state(
                |ui, app: &mut MailApp| {
                    let ctx = ui.ctx().clone();
                    app.logic(&ctx);
                    app.ui(ui);
                },
                app,
            );
        harness.run_steps(4);
        let _ = harness.state_mut().execute("ui.dismissReminder", json!({"all": true}));
        harness.run_steps(3);
        harness
    }

    fn hover(harness: &mut Window, pos: egui::Pos2) {
        harness.event(egui::Event::PointerMoved(pos));
        harness.run_steps(3);
    }

    fn click_at(harness: &mut Window, pos: egui::Pos2) {
        harness.event(egui::Event::PointerMoved(pos));
        harness.step();
        for pressed in [true, false] {
            harness.event(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE });
            harness.step();
        }
        harness.run_steps(3);
    }

    /// Something of the list (`kind`, `id` as the control channel names them), where it was drawn.
    fn at(harness: &Window, kind: &str, id: u64) -> Rect {
        harness.state().hit.rect(kind, id).unwrap_or_else(|| panic!("no {kind} {id} on screen"))
    }

    /// The rows that were drawn, top to bottom, each with where it is.
    fn drawn(harness: &mut Window) -> Vec<(Row, Rect)> {
        let rows = harness.state_mut().session.rows();
        rows.iter().filter_map(|row| harness.state().hit.rect("message", row.id).map(|rect| (row.clone(), rect))).collect()
    }

    fn message(harness: &Window, id: Id) -> Message {
        harness.state().session.mailbox.message(id).cloned().unwrap()
    }

    #[test]
    fn a_rows_height_is_its_preview_lines_and_nothing_else() {
        // One line of preview: 15 clear above the sender's capitals (11 tall), 7 to the subject's
        // (8 tall), 7 to the preview's (8 tall), 15 under them, and the line under the row.
        assert_eq!(row_height(1), 15.0 + 11.0 + 7.0 + 8.0 + 7.0 + 8.0 + 15.0 + 1.0);
        assert_eq!([row_height(0), row_height(1), row_height(2), row_height(3)], [57.0, 72.0, 85.0, 98.0]);
        assert_eq!(row_height(200), row_height(3));
        assert_eq!(SCROLL_LANE, 29.0);
    }

    /// Show in Groups off draws no headings, and the single-line list draws every row as tall
    /// as one line, with more rows in the same window.
    #[test]
    fn the_list_without_groups_and_in_a_single_line() {
        let mut a = app();
        a.execute("view.groups", json!({"value": false})).unwrap();
        let mut harness = window(a, (1280.0, 1100.0));
        let rows = drawn(&mut harness);
        assert!(rows.len() >= 6);
        assert!(rows.iter().all(|(row, _)| row.group.is_none()));
        for pair in rows.windows(2) {
            assert_eq!(pair[1].1.min.y - pair[0].1.min.y, row_height(1));
        }
        let before = rows.len();
        harness.state_mut().execute("view.oneLine", json!({"value": true})).unwrap();
        harness.run_steps(3);
        let rows = drawn(&mut harness);
        assert!(rows.len() >= before);
        for (_, rect) in &rows {
            assert_eq!(rect.height(), ONE_LINE_H);
        }
        assert_eq!(one_line_sender_width(0.0), 0.0);
        assert_eq!(one_line_sender_width(10_000.0), 220.0);
    }

    /// Whatever a row shows (read or unread, flagged, with a file, with category marks, pinned,
    /// a whole conversation, selected, under the pointer), it is as tall as the number of preview
    /// lines says, in a narrow list and in one as wide as the window: where a row is follows
    /// from the rows before it without laying any of them out.
    #[test]
    fn every_row_is_as_tall_as_the_preview_asks_for() {
        for lines in 0..=3u8 {
            for conversations in [false, true] {
                for (pane, size) in [("right", (1280.0, 1100.0)), ("off", (1280.0, 1100.0)), ("right", (640.0, 1100.0))] {
                    let what = format!("{lines} lines, conversations {conversations}, pane {pane}, {size:?}");
                    let mut a = app();
                    a.execute("view.previewLines", json!({"value": lines})).unwrap();
                    a.execute("view.conversations", json!({"value": conversations})).unwrap();
                    a.execute("view.readingPane", json!({"value": pane})).unwrap();
                    let mut harness = window(a, size);
                    // More marks on the rows in view than the sample has: a second and a third
                    // category, a flag that is done with.
                    let ids: Vec<Id> = drawn(&mut harness).iter().map(|(row, _)| row.id).collect();
                    assert!(ids.len() >= 6, "{what}: {} rows", ids.len());
                    for (id, command, params) in [
                        (ids[1], "mail.categorize", json!({"category": "Red category", "value": true})),
                        (ids[1], "mail.categorize", json!({"category": "Green category", "value": true})),
                        (ids[2], "mail.complete", json!({})),
                    ] {
                        let mut params = params;
                        params["ids"] = json!([id]);
                        harness.state_mut().execute(command, params).unwrap_or_else(|e| panic!("{what}: {command}: {e}"));
                    }
                    harness.run_steps(3);

                    let want = row_height(lines);
                    let check = |harness: &mut Window, state: &str| -> Vec<(Row, Rect)> {
                        let rows = drawn(harness);
                        let (first, _) = rows.first().cloned().unwrap();
                        assert!(first.group.is_some(), "{what}, {state}: the list starts with a heading");
                        for pair in rows.windows(2) {
                            let ((_, above), (row, rect)) = (&pair[0], &pair[1]);
                            assert_eq!(rect.height(), want, "{what}, {state}: row {}", row.id);
                            let heading = if row.group.is_some() { GROUP_H } else { 0.0 };
                            assert_eq!(rect.min.y - above.min.y, want + heading, "{what}, {state}: row {}", row.id);
                            assert_eq!((rect.min.x, rect.max.x), (above.min.x, above.max.x), "{what}, {state}: row {}", row.id);
                        }
                        rows
                    };
                    let rows = check(&mut harness, "at rest");
                    // What the rows in view show between them.
                    let shown: Vec<Message> = rows.iter().map(|(row, _)| message(&harness, row.id)).collect();
                    let any = |test: &dyn Fn(&Message) -> bool| shown.iter().any(test);
                    assert!(any(&|m| m.read) && any(&|m| !m.read), "{what}: read and unread");
                    assert!(any(&|m| m.flag == FlagStatus::Flagged) && any(&|m| m.flag == FlagStatus::Complete), "{what}: flags");
                    assert!(any(&|m| m.has_attachments()) && any(&|m| m.categories.len() >= 2) && any(&|m| m.pinned), "{what}: marks");
                    assert!(any(&|m| m.importance != Importance::Normal), "{what}: importance");
                    assert_eq!(rows.iter().any(|(row, _)| row.members.len() > 1), conversations, "{what}: conversations");

                    // Selected, with the keys on it; and another under the pointer, with its buttons.
                    let (selected, hovered) = (rows[4].0.id, rows[2].0.id);
                    harness.state_mut().execute("mail.select", json!({"id": selected})).unwrap();
                    hover(&mut harness, rows[2].1.center());
                    let after = check(&mut harness, "selected and hovered");
                    assert_eq!(
                        after.iter().map(|(_, rect)| *rect).collect::<Vec<_>>(),
                        rows.iter().map(|(_, rect)| *rect).collect::<Vec<_>>(),
                        "{what}"
                    );
                    assert_eq!(harness.state().session.sel.focus(), Some(selected));
                    assert!(
                        rows[2].1.contains_rect(at(&harness, "messageFlag", hovered))
                            && rows[2].1.contains_rect(at(&harness, "messageDelete", hovered))
                    );
                }
            }
        }
    }

    /// The parts of a row a script (or a hand) can reach are where the row shows them: the row
    /// itself from the list's edge to the scroll bar's lane, the read switch down its left edge,
    /// and flag and delete at the right of the sender's line while the pointer is over it.
    #[test]
    fn the_parts_of_a_row_are_where_it_shows_them() {
        let mut harness = window(app(), (1280.0, 800.0));
        let rows = drawn(&mut harness);
        let (row, rect) = rows[3].clone();
        let list = at(&harness, "listTab", 0).min.x - (TEXT_LEFT - 1.0);
        assert_eq!(rect.min.x, list, "a row starts at the list's edge");
        assert_eq!(rect.height(), ROW_H);
        // Under the header, with its heading: nothing of the list is above the header's end.
        let header_end = at(&harness, "listTab", 0).max.y;
        assert_eq!(rows[0].1.min.y, header_end + GROUP_H);

        let strip = at(&harness, "messageRead", row.id);
        assert_eq!((strip.min, strip.max), (rect.min, pos2(rect.min.x + READ_STRIP, rect.max.y)));
        assert!(harness.state().hit.rect("messageFlag", row.id).is_none(), "nothing is offered until the pointer is there");

        hover(&mut harness, rect.center());
        let (flag, delete) = (at(&harness, "messageFlag", row.id), at(&harness, "messageDelete", row.id));
        // The flag is in its own column at the row's end, delete before it, both on the sender's line.
        assert!(flag.max.x <= rect.max.x && (flag.center().y - (rect.min.y + SENDER_Y)).abs() < 0.01);
        assert_eq!(delete.center().y, flag.center().y);
        assert!(delete.max.x <= flag.min.x && delete.min.x > rect.max.x - TEXT_RIGHT, "the buttons keep out of the text's column");
        // Big enough to hit without aiming, and apart, so a click meant for one doesn't take the other.
        for b in [flag, delete] {
            assert!(b.width() >= 28.0 && b.height() >= 22.0, "{b:?}");
        }
        assert!(flag.min.x - delete.max.x >= 6.0);
        assert!(flag.max.y < rect.min.y + SUBJECT_Y - 4.0, "and off the subject's line, where the time is");

        // They do what they say, and the selection stays where it was.
        let selected = harness.state().session.sel.messages.clone();
        click_at(&mut harness, flag.center());
        assert_eq!(message(&harness, row.id).flag, FlagStatus::Flagged);
        let was_read = message(&harness, row.id).read;
        click_at(&mut harness, strip.center());
        assert_eq!(message(&harness, row.id).read, !was_read);
        assert_eq!(harness.state().session.sel.messages, selected);
        // The rest of the row selects.
        click_at(&mut harness, pos2(rect.min.x + TEXT_LEFT + 40.0, rect.min.y + SUBJECT_Y));
        assert_eq!(harness.state().session.sel.focus(), Some(row.id));

        // The scroll bar's lane is right of every row, inside the list.
        let rows_end = rect.max.x;
        let sort = at(&harness, "listSort", 1);
        assert!(sort.max.x <= rows_end && sort.min.x > at(&harness, "listSort", 0).min.x);
    }

    /// The header: All and Unread are tabs that run `view.filter`; a filter without a tab shows
    /// as a third one while it is in use; the arrangement opens its menu (`view.sort`, and the
    /// other filters), and the arrow turns the list over (`view.reverseSort`).
    #[test]
    fn the_header_filters_and_arranges_the_list() {
        let mut harness = window(app(), (1280.0, 800.0));
        let filter = |harness: &Window| harness.state().session.view.filter;
        let tab = |harness: &Window, n: u64| harness.state().hit.rect("listTab", n);
        assert_eq!(filter(&harness), Filter::All);
        assert!(tab(&harness, 0).is_some() && tab(&harness, 1).is_some() && tab(&harness, 2).is_none());
        let (all, unread) = (at(&harness, "listTab", 0), at(&harness, "listTab", 1));
        assert!(all.max.x < unread.min.x && unread.max.x < at(&harness, "listSort", 0).min.x, "tabs on the left, the arrangement on the right");

        let everything = drawn(&mut harness).len();
        click_at(&mut harness, unread.center());
        assert_eq!(filter(&harness), Filter::Unread);
        let rows = drawn(&mut harness);
        assert!(!rows.is_empty() && rows.len() < everything && rows.iter().all(|(row, _)| row.unread > 0));
        click_at(&mut harness, all.center());
        assert_eq!((filter(&harness), drawn(&mut harness).len()), (Filter::All, everything));

        // A filter that has no tab of its own.
        harness.state_mut().execute("view.filter", json!({"value": "flagged"})).unwrap();
        harness.run_steps(3);
        let third = at(&harness, "listTab", 2);
        assert!(third.min.x > at(&harness, "listTab", 1).max.x && third.max.x < at(&harness, "listSort", 0).min.x);
        click_at(&mut harness, all.center());
        assert_eq!(filter(&harness), Filter::All);
        assert!(tab(&harness, 2).is_none());

        // The arrow.
        let order = |harness: &mut Window| drawn(harness).iter().map(|(row, _)| row.id).collect::<Vec<_>>();
        let (newest_first, was) = (order(&mut harness), harness.state().session.view.sort_descending);
        let arrow = at(&harness, "listSort", 1).center();
        click_at(&mut harness, arrow);
        assert_eq!(harness.state().session.view.sort_descending, !was);
        assert_ne!(order(&mut harness), newest_first);
        click_at(&mut harness, arrow);
        assert_eq!(order(&mut harness), newest_first);

        // The arrangement's menu: how the list is arranged, and every filter.
        let open = |harness: &mut Window| {
            let arrangement = at(harness, "listSort", 0).center();
            click_at(harness, arrangement);
        };
        open(&mut harness);
        for label in [
            "Date",
            "From",
            "Subject",
            "Size",
            "Importance",
            "Reverse Sort",
            "Show as Conversations",
            "Unread",
            "Flagged",
            "Has Attachments",
            "To Me",
        ] {
            assert!(harness.query_all_by_label_contains(label).next().is_some(), "the menu offers {label}");
        }
        harness.get_by_label_contains("Subject").click();
        harness.run_steps(4);
        assert_eq!((harness.state().session.view.sort, harness.state().session.view.sort_descending), (SortBy::Subject, false));
        open(&mut harness);
        harness.get_by_label_contains("Has Attachments").click();
        harness.run_steps(4);
        assert_eq!(filter(&harness), Filter::Attachments);
        assert!(drawn(&mut harness).iter().all(|(row, _)| message(&harness, row.id).has_attachments()));
        assert!(tab(&harness, 2).is_some());

        // In a list too narrow for every tab, the one in use is the one that stays.
        let mut a = app();
        a.ui.list_width = 240.0;
        a.execute("view.filter", json!({"value": "attachments"})).unwrap();
        let narrow = window(a, (760.0, 800.0));
        let in_use = at(&narrow, "listTab", 2);
        assert!(in_use.width() > TAB_MIN && in_use.max.x < at(&narrow, "listSort", 0).min.x, "{in_use:?}");
        assert!(narrow.state().hit.rect("listTab", 1).is_none(), "Unread makes room for it");
    }

    // //// Neoffice — the desk hides the page that frames NeoMail (`display: none`): the window has no room for a while,
    // then comes back; the list and the folder pane are as wide as they were left (maintenance#1793).
    #[test]
    fn a_window_with_no_room_for_a_while_keeps_the_widths_of_the_panes() {
        let mut harness = window(app(), (1280.0, 800.0));
        let widths = |h: &Window| (h.state().ui.list_width, h.state().ui.folder_pane_width);
        let before = widths(&harness);
        assert!(before.0 > 300.0, "the list is drawn at the person's width first: {before:?}");
        harness.set_size(vec2(0.0, 0.0));
        harness.run_steps(6);
        assert_eq!(widths(&harness), before, "nothing is recorded while the window has no room");
        harness.set_size(vec2(1280.0, 800.0));
        harness.run_steps(6);
        assert_eq!(widths(&harness), before, "back, the panes are as they were left");
    }

    /// The header says how the list is arranged and which way it runs, in words for each.
    #[test]
    fn the_arrangement_has_a_name_and_a_direction() {
        for sort in SortBy::ALL {
            assert!(sort_label(sort).starts_with("By ") && sort_label(sort).ends_with(sort.label()));
            assert_ne!(direction_label(sort, true), direction_label(sort, false));
        }
        assert_eq!(direction_label(SortBy::Date, true), "Newest on top");
        assert_eq!(direction_label(SortBy::From, false), "A on top");
    }

    /// The arrows at the ends of the scroll bar move the list by a row, and stop at its ends.
    #[test]
    fn the_scroll_bars_arrows_move_the_list_by_a_row() {
        let mut a = app();
        let inbox = a.session.view.folder;
        for i in 0..60u32 {
            let from = mailcraft_model::Address::new(format!("Sender {i}"), format!("s{i}@example.org"));
            let m = Message {
                folder: inbox,
                subject: format!("Message {i}"),
                from,
                date: NOW - 3600,
                received: NOW - 3600 - i64::from(i),
                ..Default::default()
            };
            a.session.mailbox.add_message(m).unwrap();
        }
        a.session.mailbox_changed();
        let mut harness = window(a, (1280.0, 800.0));
        let (up, down) = (at(&harness, "listScroll", 0), at(&harness, "listScroll", 1));
        let rows = drawn(&mut harness);
        // In the lane right of the rows, at its two ends.
        assert!((up.min.x - rows[0].1.max.x - SCROLL_GAP).abs() < 0.01 && (up.width() - SCROLL_TRACK).abs() < 0.01 && up.max.y < down.min.y);
        let (row, was) = rows[5].clone();
        click_at(&mut harness, down.center());
        assert_eq!(at(&harness, "message", row.id).min.y, was.min.y - ROW_H);
        click_at(&mut harness, down.center());
        assert_eq!(at(&harness, "message", row.id).min.y, was.min.y - 2.0 * ROW_H);
        for _ in 0..4 {
            click_at(&mut harness, up.center());
        }
        assert_eq!(at(&harness, "message", row.id), was, "back at the top, and no further");
        // A list that fits has no bar and no arrows, and its rows are just as wide.
        harness.state_mut().execute("view.filter", json!({"value": "flagged"})).unwrap();
        harness.run_steps(3);
        assert!(harness.state().hit.rect("listScroll", 0).is_none());
        let few = drawn(&mut harness);
        assert_eq!((few[0].1.min.x, few[0].1.max.x), (was.min.x, was.max.x));
    }

    /// The preview under a subject is what the message says to its reader, worked out when the
    /// row is drawn: mail that was here before reads as cleanly as mail that comes now, and
    /// nothing in the message is touched. A line is read once, until the mailbox changes.
    #[test]
    fn previews_are_what_the_messages_say() {
        let kept = |harness: &Window, id: Id| -> Option<String> {
            harness
                .ctx
                .data(|data| data.get_temp::<Previews>(egui::Id::unique("message_list_previews")))
                .and_then(|p| p.lines.get(&id).map(|(_, line)| line.to_string()))
        };
        let mut a = app();
        let inbox = a.session.view.folder;
        // As a newsletter is stored: a text part full of what its sender's program left in it,
        // and the HTML a reader sees.
        let body = Body {
            text: "&zwnj; &zwnj; &zwnj; &zwnj; &zwnj;\n[image: Fernhollow]\nhttps://click.fernhollow.example/t/9f3a7c?u=88213\n".into(),
            html: Some(format!(
                "<html><head><style>.x {{ color: red }}</style></head><body><div style=\"display:none\">Wool layers are back.{}</div>\
                 <p><a href=\"https://click.fernhollow.example/t/9f3a7c?u=88213\">See what is new</a></p></body></html>",
                "&zwnj;&nbsp;&#847;".repeat(120)
            )),
        };
        let from = mailcraft_model::Address::new("Fernhollow Outfitters", "news@fernhollow.example");
        let id = a
            .session
            .mailbox
            .add_message(Message {
                folder: inbox,
                subject: "New this week".into(),
                from,
                date: NOW,
                received: NOW,
                body: body.clone(),
                ..Default::default()
            })
            .unwrap();
        a.session.mailbox_changed();
        let mut harness = window(a, (1280.0, 800.0));
        assert!(harness.state().hit.rect("message", id).is_some(), "the message is in view");
        assert_eq!(kept(&harness, id).as_deref(), Some("Wool layers are back. See what is new"));
        assert_eq!(message(&harness, id).body, body, "the message is as it was stored");
        // Every row's line is clean, whatever its message holds.
        for (row, _) in drawn(&mut harness) {
            let line = kept(&harness, row.id).unwrap();
            assert!(!line.is_empty() && !line.contains("&zwnj") && !line.contains("http") && !line.contains("  "), "{line:?}");
        }
        // With more lines to fill it is read again, for a longer line that says the same.
        harness.state_mut().execute("view.previewLines", json!({"value": 3})).unwrap();
        harness.run_steps(3);
        assert_eq!(kept(&harness, id).as_deref(), Some("Wool layers are back. See what is new"));
        // The body changes (a draft is written on, a message comes down in full): so does its line.
        if let Ok(m) = harness.state_mut().session.mailbox.message_mut(id) {
            m.body = Body { text: "Plain words now.".into(), html: None };
        }
        harness.state_mut().session.mailbox_changed();
        harness.run_steps(3);
        assert_eq!(kept(&harness, id).as_deref(), Some("Plain words now."));
    }

    /// Lines of bodies kept on disk are made a few a pass, the others blank until a later pass.
    #[test]
    fn few_lines_a_pass_read_a_body_from_disk() {
        let kept = |id: u64| {
            let r = mailcraft_model::ContentRef { sha256: [id as u8; 32], len: 64 };
            let kept = Box::new(mailcraft_model::KeptBody { text: Some(r), ..Default::default() });
            Arc::new(Message { id, kept: Some(kept), ..Default::default() })
        };
        let messages: Vec<Arc<Message>> = (1..=10).map(kept).collect();
        let made = std::cell::Cell::new(0);
        egui::__run_test_ui(|ui| {
            for m in &messages {
                let _ = preview(ui, m, 40, |_, _| {
                    made.set(made.get() + 1);
                    "Words".into()
                });
            }
        });
        assert_eq!(made.get(), MAX_PREVIEW_READS);
    }

    /// Lines are remembered for the rows in view, not for a mailbox's worth of scrolling.
    #[test]
    fn remembered_previews_are_few() {
        let messages: Vec<Arc<Message>> = (1..=3 * MAX_PREVIEWS as u64)
            .map(|id| Arc::new(Message { id, body: Body { text: format!("Message number {id} says hello"), html: None }, ..Default::default() }))
            .collect();
        egui::__run_test_ui(|ui| {
            for m in &messages {
                assert_eq!(&*preview(ui, m, 40, list_preview), format!("Message number {} says hello", m.id).as_str());
            }
            let kept = ui.data(|data| data.get_temp::<Previews>(egui::Id::unique("message_list_previews"))).unwrap();
            assert!(kept.lines.len() <= MAX_PREVIEWS + 1, "{}", kept.lines.len());
            // Asked again, the same line; asked for less, a shorter one; after a change, a new one.
            let first = messages.last().unwrap();
            assert!(Arc::ptr_eq(&preview(ui, first, 40, list_preview), &preview(ui, first, 40, list_preview)));
            assert_eq!(preview(ui, first, 14, list_preview).chars().count(), 15);
            let changed = Arc::new(Message { body: Body { text: "Other words".into(), html: None }, ..(**first).clone() });
            assert_eq!(&*preview(ui, &changed, 40, list_preview), "Other words");
            // Replaced while off screen, and the message the line was made from let go of: one
            // with a body of the same length, wherever it is put, has its own line.
            drop(changed);
            for words in ["Fresh words", "Third words"] {
                let again = Arc::new(Message { body: Body { text: words.into(), html: None }, ..(**first).clone() });
                assert_eq!(&*preview(ui, &again, 40, list_preview), words);
            }
        });
    }

    /// A flagged message's row wears a faint tint, as in Outlook; one whose follow-up was due on
    /// a day before today has red text as well. A completed flag wears neither, and a selected
    /// row is the selection's colour whatever its flag.
    #[test]
    fn flagged_rows_are_tinted_and_overdue_ones_red() {
        let mut a = app();
        let ids: Vec<Id> = a.session.rows().iter().take(5).map(|r| r.id).collect();
        a.execute("mail.clearFlag", json!({"ids": ids})).unwrap();
        a.execute("mail.flag", json!({"ids": [ids[0]], "due": "2026-10-09"})).unwrap();
        a.execute("mail.flag", json!({"ids": [ids[1]], "due": "2026-10-14"})).unwrap();
        a.execute("mail.flag", json!({"ids": [ids[2]]})).unwrap();
        a.execute("mail.flag", json!({"ids": [ids[3]], "due": "2026-10-01"})).unwrap();
        a.execute("mail.complete", json!({"ids": [ids[3]]})).unwrap();
        let follow_ups: Vec<FollowUp> = ids.iter().map(|id| FollowUp::of(a.session.mailbox.messages.get(id).unwrap(), &a.session)).collect();
        assert_eq!(follow_ups, [FollowUp::Overdue, FollowUp::Flagged, FollowUp::Flagged, FollowUp::None, FollowUp::None], "due today is not overdue");
        a.execute("mail.select", json!({"id": ids[4]})).unwrap();
        let mut harness = window(a, (1440.0, 900.0));
        harness.run_steps(3);
        let look = |harness: &Window, id: Id| {
            let hit = &harness.state().hit;
            (hit.rect("messageFlagShade", id).is_some(), hit.rect("messageOverdue", id).is_some())
        };
        let looks: Vec<(bool, bool)> = ids.iter().map(|id| look(&harness, *id)).collect();
        assert_eq!(looks, [(true, true), (true, false), (true, false), (false, false), (false, false)]);
        // Selected, the row is the selection's colour (its text stays red when it is overdue).
        harness.state_mut().execute("mail.select", json!({"id": ids[0]})).unwrap();
        harness.run_steps(3);
        assert_eq!(look(&harness, ids[0]), (false, true));
        // The tint is neither the list, the selection nor the pointer's shade, in either palette.
        for t in [Tokens::light(), Tokens::dark()] {
            let flagged = t.list_row_layers(false, true, None, false);
            assert_eq!((flagged.flag, flagged.selection), (Some(t.flagged_row), None));
            let picked = t.list_row_layers(false, true, Some(true), false);
            assert_eq!(picked.selection, Some(t.selection.gamma_multiply(crate::theme::LIST_FLAGGED_SELECTION)));
            let plain = t.list_row_layers(false, false, None, false);
            assert_eq!((plain.band, plain.flag, plain.selection, plain.hover), (None, None, None, None));
            assert!(![t.surface, t.selection, t.hover].contains(&t.flagged_row));
        }
    }
    /// #195: in a search of every mailbox a row names its folder, as a server's result does; in
    /// one folder, or with nothing searched, it doesn't. Two accounts' Inboxes are told apart.
    #[test]
    fn a_search_of_every_mailbox_names_each_rows_folder() {
        let mut a = app();
        assert!(!shows_folder(&a.session));
        a.execute("view.search", json!({"query": "budget", "scope": "folder"})).unwrap();
        assert!(!shows_folder(&a.session));
        a.execute("view.search", json!({"query": "budget", "scope": "everywhere"})).unwrap();
        assert!(shows_folder(&a.session));
        a.execute("view.search", json!({"query": "- @", "scope": "everywhere"})).unwrap();
        assert!(!shows_folder(&a.session), "nothing asked for yet: the folder's own list");
        let mb = &mut a.session.mailbox;
        let first = mb.inbox().unwrap();
        let projects = mb.folders.iter().find(|f| f.name == "Projects").unwrap().id;
        assert_eq!(crate::nav::result_folder_label(mb, mb.folder(first).unwrap()), "Inbox", "one account: the name alone");
        let work = mb.add_account(mailcraft_model::Account { name: "Work".into(), email: "me@work.example".into(), ..Default::default() });
        let second = mb.folders.iter().find(|f| f.account == work && f.kind == mailcraft_model::FolderKind::Inbox).unwrap().id;
        assert_eq!(crate::nav::result_folder_label(mb, mb.folder(second).unwrap()), "Inbox - Work");
        assert!(crate::nav::result_folder_label(mb, mb.folder(first).unwrap()).starts_with("Inbox - "));
        assert_eq!(crate::nav::result_folder_label(mb, mb.folder(projects).unwrap()), "Projects", "a name only one has");
    }

    /// #273: arranged by size, each row says its message's size where the folder of a search
    /// result goes: under the time, or before it with no preview; in a search of every mailbox
    /// the size is nearest the time and the folder before it. Otherwise no row says it.
    #[test]
    fn arranged_by_size_each_row_says_its_size() {
        let mut a = app();
        // Of a Microsoft account's message only the start is here; another has the mark of a
        // message too large to download, which any sender could have written.
        let ids: Vec<Id> = a.session.rows().iter().map(|row| row.id).collect();
        let (partial, marked, whole) = (ids[1], ids[2], ids[3]);
        let m = a.session.mailbox.message_mut(partial).unwrap();
        m.body = mailcraft_model::Body { text: "Only the start".into(), html: None };
        m.attachments.clear();
        m.unfetched = true;
        m.server = Some(mailcraft_model::sync::ServerMessage { size: 5 << 19, ..Default::default() });
        a.session.mailbox.message_mut(marked).unwrap().headers.push((mailcraft_model::NOT_DOWNLOADED.into(), "62914560".into()));
        let said = |a: &MailApp, id: Id| size_label(&a.session, a.session.mailbox.message(id).unwrap());
        assert_eq!((said(&a, partial), said(&a, whole)), (None, None), "arranged by date");
        a.execute("view.sort", json!({"by": "size", "descending": true})).unwrap();
        assert_eq!((said(&a, partial), said(&a, marked), said(&a, whole)), (Some("2.5 MB".into()), None, Some("1 KB".into())));
        a.execute("view.sort", json!({"by": "date"})).unwrap();

        let mut harness = window(a, (1200.0, 800.0));
        let sizes = |harness: &mut Window| -> Vec<(Row, Rect, Option<Rect>)> {
            drawn(harness).into_iter().map(|(row, rect)| (row.clone(), rect, harness.state().hit.rect("messageSize", row.id))).collect()
        };
        assert!(sizes(&mut harness).iter().all(|(_, _, size)| size.is_none()), "arranged by date");

        harness.state_mut().execute("view.sort", json!({"by": "size", "descending": true})).unwrap();
        harness.run_steps(3);
        let rows = sizes(&mut harness);
        assert!(rows.len() > 3);
        // Largest on top after what is pinned: the message whose server gave its size.
        assert_eq!(rows.iter().find(|(row, _, _)| !message(&harness, row.id).pinned).map(|(row, _, _)| row.id), Some(partial));
        // The one with the mark says nothing; every other row says its size.
        assert!(harness.state().hit.rect("messageSize", marked).is_none());
        for (row, rect, size) in rows.iter().filter(|(row, _, _)| row.id != marked) {
            let size = size.unwrap_or_else(|| panic!("row {} says no size", row.id));
            // Right-aligned at the time's end, on the preview's first line: under the time.
            assert!((size.max.x - (rect.max.x - TIME_RIGHT)).abs() <= 1.0, "row {}: {size:?} in {rect:?}", row.id);
            assert!(size.min.y > rect.min.y + PREVIEW_TOP - 2.0 && size.max.y < rect.max.y, "row {}", row.id);
            assert!(size.width() < FOLDER_W, "row {}: the time's column", row.id);
        }

        // With no preview, on the subject's line before the time.
        harness.state_mut().execute("view.previewLines", json!({"value": 0})).unwrap();
        harness.run_steps(3);
        for (row, rect, size) in sizes(&mut harness).into_iter().filter(|(row, _, _)| row.id != marked) {
            let size = size.unwrap_or_else(|| panic!("row {} says no size", row.id));
            assert!(size.max.x < rect.max.x - TIME_RIGHT - 20.0, "row {}: before the time", row.id);
            assert!(size.center().y > rect.center().y, "row {}: on the subject's line", row.id);
        }
        harness.state_mut().execute("view.previewLines", json!({"value": 1})).unwrap();

        // In a single line, on that line before the marks and the time.
        harness.state_mut().execute("view.oneLine", json!({"value": true})).unwrap();
        harness.run_steps(3);
        for (row, rect, size) in sizes(&mut harness).into_iter().filter(|(row, _, _)| row.id != marked) {
            let size = size.unwrap_or_else(|| panic!("row {} says no size", row.id));
            assert!(size.max.x < rect.max.x - TIME_RIGHT - 20.0, "row {}: before the time", row.id);
            assert!((size.center().y - rect.center().y).abs() <= 2.0, "row {}: on its one line", row.id);
        }
        harness.state_mut().execute("view.oneLine", json!({"value": false})).unwrap();

        // A search of every mailbox: the size, then the folder before it.
        harness.state_mut().execute("view.search", json!({"query": "the", "scope": "everywhere"})).unwrap();
        harness.run_steps(3);
        let rows = sizes(&mut harness);
        assert!(!rows.is_empty());
        for (row, _, size) in rows.iter().filter(|(row, _, _)| row.id != marked) {
            let size = size.unwrap_or_else(|| panic!("row {} says no size", row.id));
            let folder = at(&harness, "messageFolder", row.id);
            assert!(folder.max.x <= size.min.x, "row {}: {folder:?} before {size:?}", row.id);
        }
    }

    /// #273: in a single line, in a list as narrow as it goes, the sender's name stops short of
    /// the size, and a row with every mark, which has no room for both, keeps the name.
    #[test]
    fn in_a_narrow_single_line_the_sender_stops_short_of_the_size() {
        let mut a = app();
        a.ui.list_width = 240.0;
        let ids: Vec<Id> = a.session.rows().iter().map(|row| row.id).collect();
        // Every other row with every mark.
        for id in ids.iter().step_by(2) {
            let m = a.session.mailbox.message_mut(*id).unwrap();
            m.from.name = "Bartholomew Featherstonehaugh".into();
            (m.importance, m.answered) = (Importance::High, true);
            m.attachments.push(mailcraft_model::Attachment::new("a.pdf", "application/pdf", vec![1]));
        }
        a.execute("view.sort", json!({"by": "size", "descending": true})).unwrap();
        a.execute("view.oneLine", json!({"value": true})).unwrap();
        let mut harness = window(a, (760.0, 800.0));
        let rows = drawn(&mut harness);
        assert!(rows.len() > 3);
        let (mut said, mut left_out) = (0, 0);
        for (row, rect) in rows {
            assert!(rect.width() < 260.0, "{rect:?}");
            let sender = at(&harness, "messageSender", row.id);
            if harness.state().hit.rect("messageSize", row.id).is_none() {
                assert!(sender.width() > 0.0, "row {}: the name is drawn", row.id);
                left_out += 1;
            }
            if let Some(size) = harness.state().hit.rect("messageSize", row.id) {
                assert!(sender.max.x <= size.min.x, "row {}: {sender:?} runs into {size:?}", row.id);
                // Never for less than a single line's least room for the name.
                if message(&harness, row.id).answered {
                    assert!(sender.width() >= ONE_LINE_SENDER_MIN - 12.0, "row {}: {sender:?}", row.id);
                }
                said += 1;
            }
        }
        // Some rows have room for it, and some, crowded with marks, haven't.
        assert!(said > 0 && left_out > 0, "{said} said, {left_out} left out");
    }

    // //// Neoffice — the room the message keeps beside the folder pane and the list (`message_room`).
    #[test]
    fn a_message_being_written_or_read_beside_nora_keeps_room() {
        let w = Beside::Writing;
        // Wide: nothing changes, nor does anything when nothing is kept.
        assert_eq!(message_room(1170.0, Some(230.0), 380.0, w), MessageRoom { folders: true, list: true, list_width: None, message: true });
        assert_eq!(
            message_room(400.0, Some(230.0), 380.0, Beside::Nothing),
            MessageRoom { folders: true, list: true, list_width: None, message: true }
        );
        // The folder pane gives way first; the list keeps the person's width while there is room for it.
        assert_eq!(message_room(694.0, Some(230.0), 300.0, w), MessageRoom { folders: false, list: true, list_width: None, message: true });
        // Then the list narrows to what is left beside the message.
        assert_eq!(
            message_room(694.0, None, 380.0, w),
            MessageRoom { folders: false, list: true, list_width: Some(694.0 - WRITING_MIN), message: true }
        );
        // And gives way too, when even its narrowest would leave the message less than it keeps.
        assert_eq!(message_room(560.0, Some(230.0), 380.0, w), MessageRoom { folders: false, list: false, list_width: None, message: true });
        // A message read beside Nora's pane: the same, but the list stays, at 240 at the least.
        let r = Beside::Reading;
        assert_eq!(
            message_room(802.0, Some(230.0), 500.0, r),
            MessageRoom { folders: false, list: true, list_width: Some(802.0 - READING_MIN), message: true }
        );
        assert_eq!(message_room(422.0, Some(230.0), 380.0, r), MessageRoom { folders: false, list: true, list_width: Some(240.0), message: true });
        assert_eq!(message_room(1170.0, Some(230.0), 380.0, r), MessageRoom { folders: true, list: true, list_width: None, message: true });
    }
}
