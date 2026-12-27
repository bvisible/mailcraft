// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the one menu at the left of a window whose hosting page has none (Neodesk's).

//! Spark's window has one menu, down the whole of its left side, and nothing over it (Jérémy, 2026-12-27: « exactement la même
//! chose »). Where a hosting page has no menu of its own ([`on`]: NeoMail in Neodesk; the web desk draws the folders in its own, and
//! is left as it is), it stands in place of upstream's module bar and folder pane, in every module:
//!
//! - the Inbox, every mailbox's together (`view.allInboxes`), and under it each mailbox with what it has unread; then Calendar, what
//!   the page draws itself (Synk, host_modules.rs), Contacts, Notes;
//! - what is flagged, Drafts, Sent, Trash, each every mailbox's together (`view.gathered`, `view.allAccounts`), each mailbox's own a
//!   chevron away; the Outbox only while something waits in it;
//! - « Dossiers »: the Archives, the junk, what was put away for later, the favourites and saved searches, then each mailbox's own
//!   folders;
//! - at its foot Nora, with the number of her questions, and the settings.
//!
//! Hidden (`view.folderPane`) it leaves a strip of its icons. With one mailbox each entry is that mailbox's folder.
//!
//! A row of a folder does what the folder pane's does (`folder_acts`, `heading_menu`: a drop of messages, its menu), and is known by
//! the same names to the tests and the control channel (`folder`, `folderHeading`, `allInboxes`, `module`, `hostModule`).

use mailcraft_engine::gathered::Gathered;
use mailcraft_engine::unified;

use super::*;
use crate::theme::semibold;

/// The row at the top, as high as the strip of a Mac window its three buttons stand in: they do, at its left, where the hosting page
/// leaves the window's top to it (`Services::window`).
pub(crate) const TOP: f32 = 38.0;
/// How wide the menu may be, and the strip it leaves when it is hidden.
const WIDTHS: std::ops::RangeInclusive<f32> = 216.0..=380.0;
pub(crate) const STRIP: f32 = 72.0;
/// The least the rest of the window keeps beside the menu: narrower, the strip stands there.
const BESIDE: f32 = 340.0;

const ROW: f32 = 30.0;
const ROW_ROUND: f32 = 8.0;
/// Where a row's background starts and ends, and in it its icon's centre, its name, and the end of its count.
const ROW_LEFT: f32 = 24.0;
const ROW_RIGHT: f32 = 10.0;
const ICON_X: f32 = 42.0;
const ICON: f32 = 18.0;
const NAME_X: f32 = 61.0;
const COUNT_END: f32 = 20.0;
/// How much further in what is under an entry starts, and a folder under another.
const UNDER: f32 = 24.0;
const DEEPER: f32 = 14.0;
/// Where an entry's chevron is, left of its background.
const FOLD_X: f32 = 13.0;
const NAME: f32 = 13.5;
const SMALL: f32 = 12.0;
const AVATAR: f32 = 8.0;
const GAP: f32 = 14.0;

/// What folds, beside the folders' ids and the accounts' in `UiState::collapsed_folders`, from the top of the numbers down as
/// upstream's two headings are: the Inbox's mailboxes and « Dossiers », open until they are folded; and, there while they are open,
/// what is folded until it is asked for: the mailboxes of Drafts, Sent and the rest, and each mailbox's own folders.
const INBOXES: Id = Id::MAX - 2;
const FOLDERS_BELOW: Id = Id::MAX - 3;
fn opened_kind(kind: FolderKind) -> Id {
    Id::MAX - 10 - FolderKind::STANDARD.iter().position(|k| *k == kind).unwrap_or(FolderKind::STANDARD.len()) as Id
}
const OPENED_LATER: Id = Id::MAX - 30;
fn opened_account(account: Id) -> Id {
    (Id::MAX - 1_000).saturating_sub(account)
}

/// Whether the window has this menu: a hosting page's tab whose page draws none, and which upstream's rows were not asked back
/// for (`ui.fullChrome`).
pub(crate) fn on(app: &MailApp) -> bool {
    !app.session.keeps_local && app.services.host_menu.is_none() && !app.ui.full_chrome
}

/// What the menu calls each mailbox's folder of `kind` together.
pub(crate) fn kind_name(kind: FolderKind) -> &'static str {
    match kind {
        FolderKind::Inbox => crate::i18n::current().folder(FolderKind::Inbox.default_name()),
        FolderKind::Drafts => crate::i18n::current().folder(FolderKind::Drafts.default_name()),
        FolderKind::Sent => tlc!("menu", "Sent"),
        FolderKind::Deleted => tlc!("menu", "Trash"),
        FolderKind::Archive => crate::i18n::current().folder(FolderKind::Archive.default_name()),
        FolderKind::Junk => tlc!("menu", "Junk"),
        FolderKind::Outbox => crate::i18n::current().folder(FolderKind::Outbox.default_name()),
        FolderKind::Custom => tl!("Folders"),
    }
}

/// And a list gathered from every mailbox.
pub(crate) fn gathered_name(gathered: Gathered) -> &'static str {
    match gathered {
        Gathered::Flagged => tlc!("menu", "Flagged"),
        Gathered::Snoozed => tlc!("snooze", "Later"),
    }
}

/// What a row leads with.
#[derive(Clone, Copy)]
enum Mark<'a> {
    Icon(&'a str),
    /// A mailbox: its initials, ringed in its colour.
    Account(&'a Account),
}

struct Row<'a> {
    mark: Mark<'a>,
    name: &'a str,
    count: usize,
    selected: bool,
    /// How far in it starts.
    indent: f32,
    /// What it folds, and whether that shows.
    fold: Option<(Id, bool)>,
    drags: bool,
}

impl<'a> Row<'a> {
    fn new(mark: Mark<'a>, name: &'a str) -> Row<'a> {
        Row { mark, name, count: 0, selected: false, indent: 0.0, fold: None, drags: false }
    }
}

/// A row as it was drawn: its place across the menu, its background, and what was done to it.
struct Drawn {
    whole: Rect,
    row: Rect,
    resp: egui::Response,
}

fn number(count: Count) -> usize {
    match count {
        Count::Nothing => 0,
        Count::Unread(n) | Count::Total(n) => n,
    }
}

/// How a row lies on the menu: chosen, under the pointer, or neither.
fn backdrop(t: &Tokens, selected: bool, resp: &egui::Response) -> Color32 {
    if selected {
        t.hover
    } else if resp.hovered() || resp.has_focus() {
        t.nav.lerp_to_gamma(t.hover, 0.55)
    } else {
        Color32::TRANSPARENT
    }
}

fn mark_at(ui: &Ui, t: &Tokens, center: Pos2, mark: Mark<'_>, selected: bool) {
    match mark {
        Mark::Icon(icon) => {
            let ink = if selected { t.text } else { t.icon };
            icons::paint(ui.painter(), Rect::from_center_size(center, vec2(ICON, ICON)), icon, ink, ink);
        }
        Mark::Account(a) => {
            crate::widgets::avatar(ui, center, AVATAR, &a.address());
            let ring = a.color.map_or_else(|| crate::theme::avatar_color(&a.email, t), crate::theme::c32);
            ui.painter().circle_stroke(center, AVATAR + 1.5, Stroke::new(1.5, ring));
        }
    }
}

/// Draw a row across the menu, and its chevron, which folds alone.
fn row(app: &mut MailApp, ui: &mut Ui, salt: impl std::hash::Hash + std::fmt::Debug, look: &Row<'_>) -> Drawn {
    let t = Tokens::get(ui.ctx());
    let (whole, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let row = Rect::from_min_max(pos2(whole.min.x + ROW_LEFT, whole.min.y + 0.5), pos2(whole.max.x - ROW_RIGHT, whole.max.y - 0.5));
    let id = ui.scope_id().with(("side_menu", salt));
    let resp = ui.interact(row, id, if look.drags { Sense::click_and_drag() } else { Sense::click() });
    ui.painter().rect_filled(row, ROW_ROUND, backdrop(&t, look.selected, &resp));
    if resp.has_focus() {
        ui.painter().rect_stroke(row, ROW_ROUND, Stroke::new(1.5, t.accent), egui::StrokeKind::Inside);
    }
    let y = whole.center().y;
    let x = whole.min.x + look.indent;
    mark_at(ui, &t, pos2(x + ICON_X, y), look.mark, look.selected);
    let mut end = whole.max.x - COUNT_END;
    if look.count > 0 {
        let galley = ui.painter().layout_no_wrap(look.count.to_string(), regular(SMALL), t.text_dim);
        end -= galley.size().x;
        ui.painter().galley(pos2(end, y - galley.size().y / 2.0), galley, t.text_dim);
        end -= 8.0;
    }
    let font = if look.selected { semibold(NAME) } else { regular(NAME) };
    paint_clipped(ui.painter(), pos2(x + NAME_X, y), (end - x - NAME_X).max(0.0), look.name, font, t.text);
    let said = if look.count > 0 { format!("{}, {}", look.name, look.count) } else { look.name.to_string() };
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::TreeItem, true, look.selected, &said));
    if let Some((what, open)) = look.fold {
        // An entry's is outside its background; under one, it stands before the icon.
        let at = if look.indent > 0.0 { pos2(x + ICON_X - 17.0, y) } else { pos2(x + FOLD_X, y) };
        let hit = Rect::from_center_size(at, vec2(if look.indent > 0.0 { 15.0 } else { 20.0 }, ROW));
        let fold = ui.interact(hit, id.with("fold"), Sense::click());
        chevron(ui.painter(), at, 3.75, open, if fold.hovered() { t.text } else { t.text_dim });
        app.hit.add("sideFold", what, hit);
        fold.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, look.name));
        ui.ctx().accesskit_node_builder(resp.id, |node| node.set_expanded(open));
        if fold.clicked() {
            let _ = app.execute("ui.toggleFolder", json!({"id": what}));
        }
    }
    Drawn { whole, row, resp }
}

/// A heading: small grey words, what folds under them, and at its end (`add`) a plus.
fn section(app: &mut MailApp, ui: &mut Ui, id: Id, name: &str, add: Option<&str>) -> (bool, bool) {
    let t = Tokens::get(ui.ctx());
    ui.add_space(GAP);
    let (whole, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    let resp = ui.interact(whole, ui.scope_id().with(("side_section", id)), Sense::click());
    app.hit.add("sideSection", id, whole);
    let open = !app.ui.collapsed_folders.contains(&id);
    let y = whole.center().y;
    chevron(ui.painter(), pos2(whole.min.x + FOLD_X, y), 3.75, open, if resp.hovered() { t.text } else { t.text_dim });
    let end = whole.max.x - COUNT_END - 20.0;
    paint_clipped(ui.painter(), pos2(whole.min.x + 33.0, y), end - whole.min.x - 33.0, name, regular(SMALL), t.text_dim);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    ui.ctx().accesskit_node_builder(resp.id, |node| node.set_expanded(open));
    let mut added = false;
    if let Some(tip) = add {
        let r = Rect::from_center_size(pos2(whole.max.x - COUNT_END - 2.0, y), vec2(22.0, 22.0));
        let plus = ui.interact(r, ui.scope_id().with(("side_section_add", id)), Sense::click());
        app.hit.add("sideNewFolder", 0, r);
        if plus.hovered() {
            ui.painter().rect_filled(r, 6.0, t.hover);
        }
        let ink = Stroke::new(1.4, if plus.hovered() { t.text } else { t.text_dim });
        ui.painter().line_segment([r.center() - vec2(4.0, 0.0), r.center() + vec2(4.0, 0.0)], ink);
        ui.painter().line_segment([r.center() - vec2(0.0, 4.0), r.center() + vec2(0.0, 4.0)], ink);
        added = crate::widgets::tip(plus, tip).clicked();
    }
    if resp.clicked() && !added {
        let _ = app.execute("ui.toggleFolder", json!({"id": id}));
    }
    (open, added)
}

/// What the menu shows this frame, read once.
struct Seen {
    counts: std::sync::Arc<mailcraft_engine::counts::FolderCounts>,
    snoozed: Vec<Id>,
    folded: Vec<Id>,
    /// Mail is in front, and nothing of the page's over it.
    mail: bool,
    /// The folder in view, while the list is that folder's alone.
    folder: Option<Id>,
    all_inboxes: bool,
    unified: Option<FolderKind>,
    gathered: Option<Gathered>,
}

impl Seen {
    fn read(app: &mut MailApp) -> Seen {
        let counts = app.session.folder_counts();
        let s = &app.session;
        let mail = s.view.module == Module::Mail && !crate::host_modules::shown(app);
        let (all_inboxes, unified, gathered) = (s.all_inboxes().is_some(), unified::of(s), s.gathered());
        let gmail = mailcraft_engine::gmail::in_view(s).is_some() && !s.view.gmail_tabs;
        let alone = mail && !all_inboxes && unified.is_none() && gathered.is_none() && !gmail;
        Seen {
            counts,
            snoozed: crate::snooze_hosted::folders(s),
            folded: app.ui.collapsed_folders.clone(),
            mail,
            folder: alone.then_some(s.view.folder),
            all_inboxes: mail && all_inboxes,
            unified: unified.filter(|_| mail),
            gathered: gathered.filter(|_| mail),
        }
    }

    fn count(&self, f: &Folder) -> usize {
        number(shown_count(&self.counts, f, &self.snoozed))
    }

    /// Whether what is folded until it is asked for (`opened_kind` and the like) shows.
    fn opened(&self, id: Id) -> bool {
        self.folded.contains(&id)
    }
}

/// The row of folder `f`, which does all that the folder pane's does.
fn folder(app: &mut MailApp, ui: &mut Ui, seen: &Seen, f: &Folder, look: Row<'_>, favorite: bool) -> Drawn {
    let look = Row { count: look.count.max(seen.count(f)), selected: seen.folder == Some(f.id), ..look };
    let drawn = row(app, ui, (if favorite { "fav" } else { "tree" }, f.id, look.indent > 0.0), &look);
    app.hit.add("folder", f.id, drawn.whole);
    if drawn.resp.clicked() {
        let _ = app.run("folder.select", json!({"id": f.id}));
    }
    let children = look.fold.is_some_and(|(id, _)| id == f.id);
    folder_acts(app, ui, f, 0, children, favorite, drawn.whole, drawn.row, &drawn.resp);
    drawn
}

/// Messages let go over the entry of every mailbox's folder of `kind`: each goes to its own mailbox's.
fn drop_on_kind(app: &mut MailApp, ui: &Ui, drawn: &Drawn, kind: FolderKind) {
    let sorted = |app: &MailApp, ids: &[Id]| -> Vec<(Id, Vec<Id>)> {
        let mb = &app.session.mailbox;
        let folders = unified::folders(mb, kind);
        let to = |account: Id| folders.iter().copied().find(|f| mb.folder(*f).is_some_and(|f| f.account == account));
        let mut out: Vec<(Id, Vec<Id>)> = Vec::new();
        for id in ids {
            let Some(folder) = mb.message(*id).and_then(|m| to(m.account)) else { continue };
            match out.iter_mut().find(|(f, _)| *f == folder) {
                Some((_, ids)) => ids.push(*id),
                None => out.push((folder, vec![*id])),
            }
        }
        out.into_iter().map(|(f, ids)| (f, crate::drag_pointer::movable(mb, &ids, f))).filter(|(_, ids)| !ids.is_empty()).collect()
    };
    if let Some(drag) = drawn.resp.dnd_hover_payload::<crate::mail_view::MessageDrag>() {
        let takes = !sorted(app, &drag.0).is_empty();
        crate::drag_pointer::note_folder(ui.ctx(), takes);
        if takes {
            let t = Tokens::get(ui.ctx());
            ui.painter().rect_stroke(drawn.row, ROW_ROUND, Stroke::new(1.5, t.accent), egui::StrokeKind::Inside);
        }
    }
    if egui::DragAndDrop::has_payload_of_type::<crate::mail_view::MessageDrag>(ui.ctx())
        && let Some(drag) = drawn.resp.dnd_release_payload::<crate::mail_view::MessageDrag>()
    {
        let command = if crate::drag_pointer::copying(ui.ctx()) { "mail.copy" } else { "mail.move" };
        for (folder, ids) in sorted(app, &drag.0) {
            let _ = app.run(command, json!({"ids": ids, "folder": folder}));
        }
    }
}

/// The entry of every mailbox's folder of `kind`, and under it, while it is unfolded, each mailbox's own.
fn kind_entry(app: &mut MailApp, ui: &mut Ui, seen: &Seen, kind: FolderKind) {
    let folders: Vec<Folder> =
        unified::folders(&app.session.mailbox, kind).into_iter().filter_map(|id| app.session.mailbox.folder(id).cloned()).collect();
    let name = kind_name(kind);
    let icon = Mark::Icon(kind_icon(kind));
    match folders.as_slice() {
        [] => {}
        [one] => {
            folder(app, ui, seen, one, Row::new(icon, name), false);
        }
        many => {
            let opened = seen.opened(opened_kind(kind));
            let under = !opened && many.iter().any(|f| seen.folder == Some(f.id));
            let look = Row {
                count: many.iter().map(|f| seen.count(f)).sum(),
                selected: seen.unified == Some(kind) || under,
                fold: Some((opened_kind(kind), opened)),
                ..Row::new(icon, name)
            };
            let drawn = row(app, ui, ("kind", kind.code()), &look);
            app.hit.add("unifiedFolder", FolderKind::STANDARD.iter().position(|k| *k == kind).unwrap_or(0) as Id, drawn.whole);
            if drawn.resp.clicked() {
                let _ = app.run("view.allAccounts", json!({"kind": kind.code()}));
            }
            drop_on_kind(app, ui, &drawn, kind);
            if opened {
                mailboxes(app, ui, seen, many);
            }
        }
    }
}

/// Each of `folders` as its mailbox's, a level in.
fn mailboxes(app: &mut MailApp, ui: &mut Ui, seen: &Seen, folders: &[Folder]) {
    for f in folders {
        let Some(a) = app.session.mailbox.account(f.account).cloned() else { continue };
        let name = heading_name(app, &a);
        folder(app, ui, seen, f, Row { indent: UNDER, ..Row::new(Mark::Account(&a), &name) }, false);
    }
}

/// The Inbox: every mailbox's, and each under it, dragged up or down to put the mailboxes in another order.
fn inbox(app: &mut MailApp, ui: &mut Ui, seen: &Seen) {
    let inboxes: Vec<Folder> =
        unified::folders(&app.session.mailbox, FolderKind::Inbox).into_iter().filter_map(|id| app.session.mailbox.folder(id).cloned()).collect();
    let name = kind_name(FolderKind::Inbox);
    let [first, _, ..] = inboxes.as_slice() else {
        if let Some(f) = inboxes.first() {
            folder(app, ui, seen, f, Row::new(Mark::Icon("inbox"), name), false);
            categories(app, ui, seen, f);
        }
        return;
    };
    let open = !seen.folded.contains(&INBOXES);
    let under = !open && inboxes.iter().any(|f| seen.folder == Some(f.id));
    let look = Row {
        count: crate::mail_view::header::all_unread(app),
        selected: seen.all_inboxes || seen.unified == Some(FolderKind::Inbox) || under,
        fold: Some((INBOXES, open)),
        ..Row::new(Mark::Icon("inbox"), name)
    };
    let drawn = row(app, ui, "all_inboxes", &look);
    app.hit.add("allInboxes", 0, drawn.whole);
    if drawn.resp.clicked() {
        // (With one Inbox of the person's own beside those they share, it is that one.)
        let _ = if crate::mail_view::header::all_offered(app) {
            app.run("view.allInboxes", json!({}))
        } else {
            app.run("folder.select", json!({"id": first.id}))
        };
    }
    drop_on_kind(app, ui, &drawn, FolderKind::Inbox);
    if !open {
        return;
    }
    let own = owners(&app.session.mailbox);
    let mut blocks: Vec<Block> = Vec::new();
    for f in &inboxes {
        let Some(a) = app.session.mailbox.account(f.account).cloned() else { continue };
        let drags = own.len() > 1 && own.contains(&a.id);
        let top = ui.cursor().min.y;
        if drags {
            blocks.push(Block { account: a.id, top, line: top });
        }
        let name = heading_name(app, &a);
        let drawn = folder(app, ui, seen, f, Row { indent: UNDER, drags, ..Row::new(Mark::Account(&a), &name) }, false);
        app.hit.add("sideMailbox", a.id, drawn.whole);
        if drags {
            drawn.resp.dnd_set_drag_payload(AccountDrag(a.id));
        }
        categories(app, ui, seen, f);
    }
    let end = ui.cursor().min.y;
    account_drop(app, ui, &blocks, end);
}

/// Gmail's categories under a Gmail account's Inbox (#911), as the folder pane has them.
fn categories(app: &mut MailApp, ui: &mut Ui, seen: &Seen, inbox: &Folder) {
    if app.session.view.gmail_tabs || !mailcraft_engine::gmail::listed_under(&mut app.session, inbox.id) {
        return;
    }
    let now = mailcraft_engine::gmail::in_view(&app.session).filter(|_| seen.mail && app.session.view.folder == inbox.id);
    for category in GmailCategory::ALL {
        gmail_row(app, ui, inbox.id, 6, category, seen.counts.gmail(inbox.id, category).unread, now == Some(category));
    }
}

/// The entry of a module of the window's own.
fn module(app: &mut MailApp, ui: &mut Ui, m: Module, icon: &str, id: &'static str) {
    let selected = switch_active(&app.session, m, id) && !crate::host_modules::shown(app);
    let name = tl!(switch_label(m, id));
    let drawn = row(app, ui, ("module", id), &Row { selected, ..Row::new(Mark::Icon(icon), name) });
    app.hit.add("module", switch_id(m, id), drawn.whole);
    takes_messages(app, ui, m, &drawn);
    let keys = crate::widgets::shortcut_text(app, id);
    if crate::widgets::tip(drawn.resp, format!("{name} ({keys})")).clicked() {
        let _ = app.run(id, json!({}));
    }
}

/// Messages let go over Calendar, Tasks or Contacts are taken there (#873).
fn takes_messages(app: &mut MailApp, ui: &Ui, m: Module, drawn: &Drawn) {
    if dropped_as(m).is_none() {
        return;
    }
    if drawn.resp.dnd_hover_payload::<crate::mail_view::MessageDrag>().is_some() {
        crate::drag_pointer::note_folder(ui.ctx(), true);
        app.hit.add("moduleDrop", m as u64, drawn.whole);
        let t = Tokens::get(ui.ctx());
        ui.painter().rect_stroke(drawn.row, ROW_ROUND, Stroke::new(1.5, t.accent), egui::StrokeKind::Inside);
    }
    if egui::DragAndDrop::has_payload_of_type::<crate::mail_view::MessageDrag>(ui.ctx())
        && let Some(drag) = drawn.resp.dnd_release_payload::<crate::mail_view::MessageDrag>()
    {
        drop_on_module(app, m, &drag.0);
    }
}

/// A module the hosting page draws (host_modules.rs): Synk.
fn host_modules(app: &mut MailApp, ui: &mut Ui) {
    for (index, module) in crate::host_modules::listed(app).into_iter().enumerate() {
        let modules = app.services.modules.as_ref();
        let selected = modules.and_then(|m| m.shown.as_deref()) == Some(module.id.as_str());
        let badge = modules.and_then(|m| m.badge(&module.id)).and_then(|b| b.trim_end_matches('+').parse().ok()).unwrap_or(0);
        let drawn = row(app, ui, ("host", index), &Row { selected, count: badge, ..Row::new(Mark::Icon(&module.icon), &module.title) });
        app.hit.add("hostModule", index as u64, drawn.whole);
        if drawn.resp.clicked() {
            crate::host_modules::show(app, &module.id);
        }
    }
}

/// The flagged mail, or what was put away for later, of every mailbox.
fn gathered(app: &mut MailApp, ui: &mut Ui, seen: &Seen, what: Gathered) {
    let folders = app.session.folders_of(what);
    if folders.is_empty() {
        return;
    }
    let (icon, name) = match what {
        Gathered::Flagged => ("pin", gathered_name(what)),
        Gathered::Snoozed => ("clock", gathered_name(what)),
    };
    let selected = seen.gathered == Some(what);
    if what == Gathered::Snoozed {
        let folders: Vec<Folder> = folders.into_iter().filter_map(|id| app.session.mailbox.folder(id).cloned()).collect();
        if let [one] = folders.as_slice() {
            folder(app, ui, seen, one, Row::new(Mark::Icon(icon), name), false);
            return;
        }
        let opened = seen.opened(OPENED_LATER);
        let selected = selected || (!opened && folders.iter().any(|f| seen.folder == Some(f.id)));
        let count = folders.iter().map(|f| seen.count(f)).sum();
        let look = Row { selected, count, fold: Some((OPENED_LATER, opened)), ..Row::new(Mark::Icon(icon), name) };
        if gathered_row(app, ui, what, &look) && opened {
            mailboxes(app, ui, seen, &folders);
        }
        return;
    }
    let count = app.session.gathered_count(what);
    gathered_row(app, ui, what, &Row { selected, count, ..Row::new(Mark::Icon(icon), name) });
}

fn gathered_row(app: &mut MailApp, ui: &mut Ui, what: Gathered, look: &Row<'_>) -> bool {
    let drawn = row(app, ui, ("gathered", what.code()), look);
    app.hit.add("gathered", what as u64, drawn.whole);
    if drawn.resp.clicked() {
        let _ = app.run("view.gathered", json!({"value": what.code()}));
    }
    true
}

/// A mailbox's own folders: those of the person, without the ones that have an entry of their own above (an Inbox's subfolders take
/// its place, one of the others is there while something is filed under it).
fn own_folders(app: &MailApp, account: Id, folded: &[Id], snoozed: &[Id]) -> Vec<(Folder, usize, bool)> {
    let tree = trees(&app.session.mailbox, |a| a == account, snoozed).remove(&account).unwrap_or_default();
    let has_entry = |f: &Folder| snoozed.contains(&f.id) || (f.kind != FolderKind::Custom && f.parent.is_none());
    let empty = Vec::new();
    let mut top: Vec<&Folder> = Vec::new();
    for f in tree.get(&None).unwrap_or(&empty) {
        let under = tree.get(&Some(f.id)).unwrap_or(&empty);
        if f.kind == FolderKind::Inbox && f.parent.is_none() {
            top.extend(under.iter().copied());
        } else if !has_entry(f) || !under.is_empty() {
            top.push(f);
        }
    }
    let mut out = Vec::new();
    for f in top {
        if out.len() >= MAX_ROWS {
            break;
        }
        let children = tree.get(&Some(f.id)).is_some_and(|under| !under.is_empty());
        out.push((f.clone(), 0, children));
        if children && !folded.contains(&f.id) {
            list_under(&tree, folded, Some(f.id), 1, &mut out);
        }
    }
    out
}

fn own_rows(app: &mut MailApp, ui: &mut Ui, seen: &Seen, rows: &[(Folder, usize, bool)], from: f32) {
    let hidden = unread_under_folded(&app.session.mailbox, &seen.counts, &seen.folded);
    for (f, depth, children) in rows {
        // (A row out of sight takes its place and is not drawn, as in the folder pane.)
        let (top, clip) = (ui.cursor().min.y, ui.clip_rect());
        if top > clip.max.y || top + ROW < clip.min.y {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
            app.hit.add("folder", f.id, r);
            continue;
        }
        let name = folder_name(f).to_string();
        let indent = from + (*depth).min(MAX_INDENT_DEPTH) as f32 * DEEPER;
        let count = seen.count(f) + if seen.folded.contains(&f.id) { hidden.get(&f.id).copied().unwrap_or(0) } else { 0 };
        let fold = children.then(|| (f.id, !seen.folded.contains(&f.id)));
        folder(app, ui, seen, f, Row { indent, count, fold, ..Row::new(Mark::Icon(kind_icon(f.kind)), &name) }, false);
    }
}

/// « Dossiers », and all that is under it.
fn folders(app: &mut MailApp, ui: &mut Ui, seen: &Seen) {
    let (open, add) = section(app, ui, FOLDERS_BELOW, tl!("Folders"), Some(tl!("New Folder")));
    if add {
        // (Of the mailbox in view, at its top level.)
        let _ = app.run("ui.dialog", json!({"name": "folder", "mode": "new", "parent": null}));
    }
    if !open {
        return;
    }
    kind_entry(app, ui, seen, FolderKind::Archive);
    kind_entry(app, ui, seen, FolderKind::Junk);
    gathered(app, ui, seen, Gathered::Snoozed);
    let favorites: Vec<Folder> = mailcraft_engine::cmd::folder::favorites(&app.session)
        .into_iter()
        .filter_map(|id| app.session.mailbox.folder(id).cloned())
        .filter(|f| f.kind == FolderKind::Custom && !seen.snoozed.contains(&f.id))
        .collect();
    for f in &favorites {
        let name = result_folder_label(&app.session.mailbox, f);
        folder(app, ui, seen, f, Row::new(Mark::Icon("star"), &name), true);
    }
    saved_searches(app, ui);
    let accounts: Vec<Account> = app.session.mailbox.pane_order().into_iter().cloned().collect();
    let mut lists: Vec<(Account, Vec<(Folder, usize, bool)>)> = Vec::new();
    for a in accounts {
        let rows = own_folders(app, a.id, &seen.folded, &seen.snoozed);
        if !rows.is_empty() {
            lists.push((a, rows));
        }
    }
    if app.session.mailbox.accounts.len() < 2 {
        for (_, rows) in &lists {
            own_rows(app, ui, seen, rows, 0.0);
        }
        return;
    }
    let unread = unread_by_account(&app.session.mailbox, &seen.counts, |_| true);
    for (a, rows) in &lists {
        let opened = seen.opened(opened_account(a.id));
        let shown = rows.iter().any(|(f, ..)| seen.folder == Some(f.id));
        // Folded: what these folders have unread (the Inbox's own is beside the Inbox).
        let inbox: usize = app.session.mailbox.folder_of_kind(a.id, FolderKind::Inbox).map_or(0, |f| seen.counts.unread(f));
        let count = if opened { 0 } else { unread.get(&a.id).copied().unwrap_or(0).saturating_sub(inbox) };
        let name = heading_name(app, a);
        let look = Row { selected: shown && !opened, count, fold: Some((opened_account(a.id), opened)), ..Row::new(Mark::Account(a), &name) };
        let drawn = row(app, ui, ("account", a.id), &look);
        app.hit.add("folderHeading", a.id, drawn.whole);
        if drawn.resp.clicked() {
            let _ = app.execute("ui.toggleFolder", json!({"id": opened_account(a.id)}));
        }
        heading_menu(app, a.id, false, &drawn.resp);
        if opened {
            own_rows(app, ui, seen, rows, UNDER);
        }
    }
}

/// The searches saved from Advanced Search.
fn saved_searches(app: &mut MailApp, ui: &mut Ui) {
    let saved = app.session.mailbox.search_favorites.clone();
    let query = app.session.view.search.clone();
    let scope = crate::chrome::scope_code(app.session.view.scope);
    let folder = app.session.view.folder;
    let exact = saved.iter().any(|fav| saved_search_exact(fav, &query, scope, folder));
    for fav in &saved {
        let selected = saved_search_on(fav, &query, scope, folder, exact);
        let drawn = row(app, ui, ("search", fav.id), &Row { selected, ..Row::new(Mark::Icon("search"), &fav.name) });
        app.hit.add("searchFavorite", fav.id, drawn.whole);
        search_favorite_acts(app, fav, &drawn.resp);
    }
}

/// What waits to be sent, while something does.
fn outbox(app: &mut MailApp, ui: &mut Ui, seen: &Seen) {
    let waiting: Vec<Folder> =
        app.session.mailbox.folders.iter().filter(|f| f.kind == FolderKind::Outbox && seen.counts.total(f.id) > 0).cloned().collect();
    for f in &waiting {
        let name = result_folder_label(&app.session.mailbox, f);
        folder(app, ui, seen, f, Row::new(Mark::Icon("outbox"), &name), false);
    }
}

/// A bare button of the menu's top row.
fn top_button(ui: &Ui, center: Pos2, icon: &str, lit: bool, tip: &str) -> (Rect, bool) {
    let t = Tokens::get(ui.ctx());
    let r = Rect::from_center_size(center, vec2(26.0, 26.0));
    let resp = ui.interact(r, ui.scope_id().with(("side_top", icon)), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 6.0, if resp.is_pointer_button_down_on() { t.pressed } else { t.hover });
    }
    let ink = if lit { t.accent_text } else { t.icon };
    icons::paint(ui.painter(), Rect::from_center_size(center, vec2(16.0, 16.0)), icon, ink, ink);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tip));
    (r, crate::widgets::tip(resp, tip).clicked())
}

fn sync_tip(app: &MailApp) -> &'static str {
    if app.syncing() { tl!("Sending and receiving…") } else { tl!("Send/Receive All Folders") }
}

/// The row at the top of the menu: at its right, send and receive, and the button that hides the menu; the rest moves the window.
fn top(app: &mut MailApp, ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), TOP), Sense::hover());
    let y = r.center().y;
    let (hide, hidden) = top_button(ui, pos2(r.max.x - 23.0, y), "folderPane", false, tl!("Hide the menu"));
    app.hit.add("folderPaneHide", 0, hide);
    if hidden {
        let _ = app.run("view.folderPane", json!({"value": false}));
    }
    let (sync, asked) = top_button(ui, pos2(r.max.x - 53.0, y), "sync", app.syncing(), sync_tip(app));
    app.hit.add("sideSync", 0, sync);
    if asked {
        let _ = app.run("ui.sync", json!({}));
    }
    app.window_drag.push(Rect::from_min_max(r.min, pos2(sync.min.x - 4.0, r.max.y)));
}

/// The account whose settings the foot opens: the one in view, else the person's first.
fn mine(app: &MailApp) -> Option<Account> {
    let s = &app.session;
    s.mailbox.folder(s.view.folder).and_then(|f| s.mailbox.account(f.account)).or(s.mailbox.default_account()).cloned()
}

fn ask_nora(app: &mut MailApp, questions: usize) {
    let _ = app.run(if questions > 0 { "ui.noraQuestions" } else { "ui.noraAssistant" }, json!({}));
}

/// The foot: Nora, with the number of her questions, and the settings.
fn foot(app: &mut MailApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    ui.painter().hline(ui.max_rect().x_range(), ui.max_rect().min.y + 0.5, Stroke::new(1.0, t.border));
    ui.add_space(7.0);
    if crate::nora::assist::available(app) {
        let questions = crate::nora::sorting_view::questions_count(app);
        let selected = crate::nora::assist::shown(app);
        let drawn = row(app, ui, "nora", &Row { selected, count: questions, ..Row::new(Mark::Icon(""), tl!("Nora")) });
        let orb = Rect::from_center_size(pos2(drawn.whole.min.x + ICON_X, drawn.whole.center().y), vec2(20.0, 20.0));
        crate::nora::ask_bar::orb(ui, orb);
        app.hit.add("sideNora", 0, drawn.whole);
        let tip = if questions > 0 { tln!(questions, "Nora has {n} question", "Nora has {n} questions") } else { tl!("Ask Nora").to_string() };
        if crate::widgets::tip(drawn.resp, tip).clicked() {
            ask_nora(app, questions);
        }
    }
    let me = mine(app);
    let mark = me.as_ref().map_or(Mark::Icon("settings"), Mark::Account);
    let drawn = row(app, ui, "settings", &Row { selected: app.ui.backstage, ..Row::new(mark, tl!("Settings")) });
    app.hit.add("sideSettings", 0, drawn.whole);
    let tip = me.as_ref().map(|a| a.address().full()).unwrap_or_default();
    let resp = if tip.is_empty() { drawn.resp } else { crate::widgets::tip(drawn.resp, tip) };
    if resp.clicked() {
        let _ = app.run("ui.backstage", json!({"value": true, "page": "options"}));
    }
    ui.add_space(7.0);
}

fn foot_height(app: &MailApp) -> f32 {
    14.0 + if crate::nora::assist::available(app) { 2.0 * ROW } else { ROW }
}

/// How wide the menu is in a window `room` wide.
fn width(app: &MailApp, room: f32) -> f32 {
    if hidden(app, room) { STRIP } else { app.ui.side_menu_width.clamp(*WIDTHS.start(), *WIDTHS.end()) }
}

fn hidden(app: &MailApp, room: f32) -> bool {
    !app.session.view.folder_pane || room - WIDTHS.start() < BESIDE
}

/// The menu, down the whole of the window's left side, or its strip while it is hidden.
pub(crate) fn show(app: &mut MailApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let room = ui.available_width();
    if hidden(app, room) {
        return strip(app, ui);
    }
    let kept = width(app, room);
    crate::mail_view::restore_pane_width(ui, "side_menu", kept);
    let panel = egui::Panel::left("side_menu")
        .default_size(kept)
        .size_range(WIDTHS)
        .resizable(true)
        .show_separator_line(false)
        .frame(egui::Frame::NONE.fill(t.nav));
    let shown = panel.show(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        top(app, ui);
        let foot_h = foot_height(app);
        egui::Panel::bottom("side_menu_foot")
            .exact_size(foot_h)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(t.nav))
            .show(ui, |ui| foot(app, ui));
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let seen = Seen::read(app);
            ui.add_space(8.0);
            inbox(app, ui, &seen);
            for (m, icon, id) in offered_modules(&app.session) {
                if m == Module::Mail {
                    continue;
                }
                module(app, ui, m, icon, id);
                if m == Module::Calendar {
                    host_modules(app, ui);
                }
            }
            ui.add_space(GAP);
            gathered(app, ui, &seen, Gathered::Flagged);
            kind_entry(app, ui, &seen, FolderKind::Drafts);
            outbox(app, ui, &seen);
            kind_entry(app, ui, &seen, FolderKind::Sent);
            kind_entry(app, ui, &seen, FolderKind::Deleted);
            folders(app, ui, &seen);
            drag_edge_scroll(ui);
            ui.add_space(12.0);
        });
        drag_ghost(app, ui);
    });
    let drawn = shown.response.rect;
    app.hit.add("sideMenu", 0, drawn);
    crate::mail_view::keep_pane_width(ui, "side_menu", &mut app.ui.side_menu_width, drawn.width());
}

/// An icon of the strip, centred in it, with a dot while its entry has something new.
fn strip_icon(ui: &mut Ui, salt: impl std::hash::Hash + std::fmt::Debug, icon: &str, name: &str, selected: bool, new: bool) -> Drawn {
    let t = Tokens::get(ui.ctx());
    let (whole, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
    let row = Rect::from_center_size(whole.center(), vec2(40.0, 34.0));
    let resp = ui.interact(row, ui.scope_id().with(("side_strip", salt)), Sense::click());
    ui.painter().rect_filled(row, ROW_ROUND, backdrop(&t, selected, &resp));
    if !icon.is_empty() {
        mark_at(ui, &t, whole.center(), Mark::Icon(icon), selected);
    }
    if new {
        ui.painter().circle_filled(whole.center() + vec2(10.0, -9.0), 3.0, t.accent);
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::TreeItem, true, selected, name));
    Drawn { whole, row, resp: crate::widgets::tip(resp, name) }
}

/// What is left of the menu while it is hidden: its icons.
fn strip(app: &mut MailApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let shown =
        egui::Panel::left("side_menu_strip").exact_size(STRIP).resizable(false).show_separator_line(false).frame(egui::Frame::NONE.fill(t.nav)).show(
            ui,
            |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                // (Under the window's three buttons, where they stand there.)
                if app.services.window.is_some() {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), TOP), Sense::hover());
                    app.window_drag.push(r);
                } else {
                    ui.add_space(6.0);
                }
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
                let (button, asked) = top_button(ui, r.center(), "folderPane", false, tl!("Show the menu"));
                app.hit.add("folderPaneShow", 0, button);
                if asked {
                    let _ = app.run("view.folderPane", json!({"value": true}));
                }
                strip_foot(app, ui);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        strip_rows(app, ui);
                    });
            },
        );
    app.hit.add("sideMenu", 0, shown.response.rect);
}

fn strip_foot(app: &mut MailApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let nora = crate::nora::assist::available(app);
    egui::Panel::bottom("side_menu_strip_foot")
        .exact_size(if nora { 86.0 } else { 50.0 })
        .resizable(false)
        .show_separator_line(false)
        .frame(egui::Frame::NONE.fill(t.nav))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.add_space(6.0);
            if nora {
                let questions = crate::nora::sorting_view::questions_count(app);
                let drawn = strip_icon(ui, "nora", "", tl!("Nora"), crate::nora::assist::shown(app), questions > 0);
                crate::nora::ask_bar::orb(ui, Rect::from_center_size(drawn.whole.center(), vec2(22.0, 22.0)));
                app.hit.add("sideNora", 0, drawn.whole);
                if drawn.resp.clicked() {
                    ask_nora(app, questions);
                }
            }
            let me = mine(app);
            let drawn = strip_icon(ui, "settings", if me.is_some() { "" } else { "settings" }, tl!("Settings"), app.ui.backstage, false);
            if let Some(a) = &me {
                mark_at(ui, &t, drawn.whole.center(), Mark::Account(a), false);
            }
            app.hit.add("sideSettings", 0, drawn.whole);
            if drawn.resp.clicked() {
                let _ = app.run("ui.backstage", json!({"value": true, "page": "options"}));
            }
        });
}

fn strip_rows(app: &mut MailApp, ui: &mut Ui) {
    let seen = Seen::read(app);
    ui.add_space(8.0);
    let inboxes = unified::folders(&app.session.mailbox, FolderKind::Inbox);
    let inbox = seen.all_inboxes || seen.unified == Some(FolderKind::Inbox) || seen.folder.is_some_and(|f| inboxes.contains(&f));
    let unread = crate::mail_view::header::all_unread(app) > 0;
    let drawn = strip_icon(ui, "inbox", "inbox", kind_name(FolderKind::Inbox), inbox, unread);
    app.hit.add("allInboxes", 0, drawn.whole);
    drop_on_kind(app, ui, &drawn, FolderKind::Inbox);
    if drawn.resp.clicked() {
        let _ = if crate::mail_view::header::all_offered(app) {
            app.run("view.allInboxes", json!({}))
        } else {
            app.run("folder.select", json!({"id": inboxes.first()}))
        };
    }
    for (m, icon, id) in offered_modules(&app.session) {
        if m == Module::Mail {
            continue;
        }
        let selected = switch_active(&app.session, m, id) && !crate::host_modules::shown(app);
        let drawn = strip_icon(ui, id, icon, tl!(switch_label(m, id)), selected, false);
        app.hit.add("module", switch_id(m, id), drawn.whole);
        takes_messages(app, ui, m, &drawn);
        if drawn.resp.clicked() {
            let _ = app.run(id, json!({}));
        }
        if m == Module::Calendar {
            for (index, module) in crate::host_modules::listed(app).into_iter().enumerate() {
                let modules = app.services.modules.as_ref();
                let selected = modules.and_then(|m| m.shown.as_deref()) == Some(module.id.as_str());
                let new = modules.is_some_and(|m| m.badge(&module.id).is_some());
                let drawn = strip_icon(ui, ("host", index), &module.icon, &module.title, selected, new);
                app.hit.add("hostModule", index as u64, drawn.whole);
                if drawn.resp.clicked() {
                    crate::host_modules::show(app, &module.id);
                }
            }
        }
    }
    ui.add_space(GAP);
    strip_gathered(app, ui, &seen, Gathered::Flagged, "pin");
    for kind in [FolderKind::Drafts, FolderKind::Sent, FolderKind::Deleted, FolderKind::Archive, FolderKind::Junk] {
        if kind == FolderKind::Archive {
            ui.add_space(GAP);
        }
        let folders = unified::folders(&app.session.mailbox, kind);
        let Some(first) = folders.first().copied() else { continue };
        let selected = seen.unified == Some(kind) || seen.folder.is_some_and(|f| folders.contains(&f));
        let drawn = strip_icon(ui, ("kind", kind.code()), kind_icon(kind), kind_name(kind), selected, false);
        app.hit.add("unifiedFolder", FolderKind::STANDARD.iter().position(|k| *k == kind).unwrap_or(0) as Id, drawn.whole);
        drop_on_kind(app, ui, &drawn, kind);
        if drawn.resp.clicked() {
            let _ = if folders.len() > 1 {
                app.run("view.allAccounts", json!({"kind": kind.code()}))
            } else {
                app.run("folder.select", json!({"id": first}))
            };
        }
    }
    strip_gathered(app, ui, &seen, Gathered::Snoozed, "clock");
    drag_edge_scroll(ui);
}

fn strip_gathered(app: &mut MailApp, ui: &mut Ui, seen: &Seen, what: Gathered, icon: &str) {
    if app.session.folders_of(what).is_empty() {
        return;
    }
    let drawn = strip_icon(ui, ("gathered", what.code()), icon, gathered_name(what), seen.gathered == Some(what), false);
    app.hit.add("gathered", what as u64, drawn.whole);
    if drawn.resp.clicked() {
        let _ = app.run("view.gathered", json!({"value": what.code()}));
    }
}

#[cfg(test)]
#[path = "side_menu_tests.rs"]
mod side_tests;
