// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the list of variant D (Spark's) in a hosting page's tab, through real frames.
//! In a hosting page's tab the list is variant D's: a short header (the view's name and its menu, under it the arrangement and
//! whose mail it is, on the right « Afficher les traités », the search and a new message), no row of « Trier avec Nora » nor
//! arrangement in words; « Toutes les boîtes » first of the Favourites, the Inboxes of every mailbox of the person's own together,
//! each row with its mailbox's colour, its gestures on each message's own mailbox. The program that keeps its mail keeps
//! upstream's list. And (`--ignored`, with `VARIANT_D_SHOTS=<folder>`) every state drawn in French, light and dark, to PNG files.

use egui::PointerButton;
use egui_kittest::kittest::Queryable as _;
use mailcraft_model::{Account, AccountKind, Address, FolderKind, Id, Mailbox, Message, Rgb};
use serde_json::json;

use crate::people_view::testing;

const ADA: &str = "ada@example.org";
const TEAM: &str = "team@example.org";

/// The sample's mailbox as a server's (ada@), beside a second one of the person's (team@) with mail of its own in its Inbox, each
/// with its colour.
fn mailbox() -> (Mailbox, Id, Id) {
    let mut mb = mailcraft_engine::sample::mailbox(testing::now(), 0);
    let ada = mb.accounts[0].id;
    let first = &mut mb.accounts[0];
    first.kind = AccountKind::Jmap;
    first.email = ADA.into();
    first.name = ADA.into();
    first.color = Some(Rgb(0xD0, 0x47, 0x3A));
    let team = mb.add_account(Account {
        kind: AccountKind::Jmap,
        email: TEAM.into(),
        name: TEAM.into(),
        color: Some(Rgb(0xE0, 0x91, 0x3A)),
        ..Default::default()
    });
    let inbox = mb.folder_of_kind(team, FolderKind::Inbox).unwrap();
    mb.add_folder(team, None, "Chantiers").unwrap();
    let now = testing::now();
    for (i, (who, email, subject, read)) in [
        ("Service Exemple", "support@service.example", "[Nouvelle réponse] #0051 — Changement d'adresse", false),
        ("Atelier Nord", "atelier@nord.example", "Devis pour la toiture", false),
        ("Marc Dupont", "marc@dupont.example", "Réunion de jeudi", true),
    ]
    .into_iter()
    .enumerate()
    {
        let when = now - 1_200 - 2_400 * i as i64;
        let body = mailcraft_model::Body { text: format!("{subject} : le détail suit."), html: None };
        let m = Message {
            folder: inbox,
            from: Address::new(who, email),
            subject: subject.into(),
            date: when,
            received: when,
            read,
            body,
            ..Default::default()
        };
        mb.add_message(m).unwrap();
    }
    (mb, ada, team)
}

/// The window on the two mailboxes, as a hosting page's tab shows it (`hosted`), Ada's Inbox in view.
fn window(hosted: bool) -> (testing::Window, Id, Id) {
    let (mb, ada, team) = mailbox();
    let mut w = testing::window_on(mb, "view.mail");
    w.state_mut().session.keeps_local = !hosted;
    if hosted {
        // (As the page's mailboxes are once read: what is flagged is pinned.)
        mailcraft_engine::gathered::pins_as_flags(&mut w.state_mut().session.mailbox);
    }
    // (The panel over the list: what opens in the list's place has its own tests below.)
    w.state_mut().ui.reading_in_pane = true;
    w.state_mut().execute("ui.dismissReminder", json!({"all": true})).unwrap();
    w.state_mut().execute("folder.select", json!({"kind": "inbox", "account": ada})).unwrap();
    w.run_steps(3);
    (w, ada, team)
}

/// [`window`] where the hosting page draws the menu, as the web desk does (`host_menu`).
fn beside_the_pages_menu() -> (testing::Window, Id, Id) {
    let (mut w, ada, team) = window(true);
    w.state_mut().services.host_menu = Some(crate::host_menu::Menu::default());
    w.run_steps(3);
    (w, ada, team)
}

fn has(w: &testing::Window, kind: &str, id: u64) -> bool {
    w.state().hit.rect(kind, id).is_some()
}

/// Bring the panel of what was marked done to all its rows, by the tick beside the read switch.
fn see_all(w: &mut testing::Window) {
    if !w.state().done.open {
        click(w, "doneChip", 0);
    }
    assert!(w.state().done.open, "the tick opened the panel");
}

fn click(w: &mut testing::Window, kind: &str, id: u64) {
    let pos = w.state().hit.rect(kind, id).unwrap_or_else(|| panic!("no {kind} {id} in the window")).center();
    testing::click(w, pos, PointerButton::Primary, 1);
    w.run_steps(3);
}

fn hover(w: &mut testing::Window, kind: &str, id: u64) {
    let pos = w.state().hit.rect(kind, id).unwrap_or_else(|| panic!("no {kind} {id} in the window")).center();
    w.hover_at(pos);
    w.run_steps(3);
}

fn shows(w: &testing::Window, label: &str) -> bool {
    use egui_kittest::kittest::Queryable as _;
    w.query_all_by_label_contains(label).next().is_some()
}

/// The rows the window drew.
fn drawn(w: &mut testing::Window) -> Vec<Id> {
    let rows = w.state_mut().session.rows();
    rows.iter().filter(|row| w.state().hit.rect("message", row.id).is_some()).map(|row| row.id).collect()
}

fn account_of(w: &testing::Window, id: Id) -> Id {
    w.state().session.mailbox.message(id).unwrap().account
}

fn folder_of(w: &testing::Window, id: Id) -> (Id, FolderKind) {
    let s = &w.state().session;
    let m = s.mailbox.message(id).unwrap();
    (m.account, s.mailbox.folder(m.folder).unwrap().kind)
}

#[test]
fn the_header_is_one_row_with_the_views_name_whose_mail_it_is_and_show_done_search_and_new() {
    let (mut w, _, _) = window(true);
    // The name, under it the arrangement and the mailbox; no tabs All and Unread, no arrangement in words with its arrow, no
    // row of « Trier avec Nora ».
    assert!(has(&w, "listViewName", 0) && has(&w, "listSort", 0));
    assert!(!has(&w, "listSort", 1) && !has(&w, "listTab", 0) && !has(&w, "noraSort", 0));
    assert!(shows(&w, "By Date · ada@"));
    for button in ["listShowDone", "listSearch", "listNew"] {
        assert!(has(&w, button, 0), "{button}");
    }
    // The search gives its box the keyboard; the pencil opens a new message.
    click(&mut w, "listSearch", 0);
    assert!(w.ctx.memory(|m| m.focused().is_some()), "the search box has the keyboard");
    // (It takes the header's place, and Escape gives it back: light_chrome.rs.)
    testing::key(&mut w, egui::Key::Escape);
    w.run_steps(4);
    click(&mut w, "listNew", 0);
    assert!(w.state().session.compose.is_some(), "a new message");
}

#[test]
fn show_done_is_offered_in_an_inbox_only_and_the_desktop_keeps_upstreams_header() {
    let (mut w, ada, _) = window(true);
    w.state_mut().execute("folder.select", json!({"kind": "sent", "account": ada})).unwrap();
    w.run_steps(3);
    assert!(!has(&w, "listShowDone", 0) && has(&w, "listSearch", 0));
    let (w, _, _) = window(false);
    assert!(has(&w, "listTab", 0) && has(&w, "listSort", 1), "upstream's tabs and arrow");
    assert!(!has(&w, "listViewName", 0) && !has(&w, "listShowDone", 0) && !has(&w, "allInboxes", 0));
}

#[test]
fn all_inboxes_is_first_of_the_favourites_and_lists_every_inbox_with_its_mailboxs_colour() {
    let (mut w, ada, team) = window(true);
    // (The folder pane, the rows over the mail being asked back: the one menu's Inbox is in side_menu_tests.rs.)
    w.state_mut().ui.full_chrome = true;
    w.run_steps(3);
    assert!(has(&w, "allInboxes", 0), "first of the Favourites");
    let alone = drawn(&mut w);
    assert!(alone.iter().all(|id| account_of(&w, *id) == ada));
    assert!(alone.iter().all(|id| !has(&w, "messageAccountColor", *id)), "one mailbox: no colour");
    click(&mut w, "allInboxes", 0);
    assert!(w.state().session.all_inboxes().is_some());
    let listed = drawn(&mut w);
    assert!(listed.iter().any(|id| account_of(&w, *id) == team) && listed.iter().any(|id| account_of(&w, *id) == ada));
    assert!(listed.iter().all(|id| has(&w, "messageAccountColor", *id)), "each row its mailbox's colour");
    assert!(shows(&w, "All Inboxes"));
    assert!(shows(&w, "By Date · ada@ and team@"));
    // The unread mail of both Inboxes, beside its name in the Favourites.
    let unread = crate::mail_view::header::all_unread(w.state_mut());
    let counts = w.state_mut().session.folder_counts();
    let s = &w.state().session;
    let both = counts.unread(s.mailbox.folder_of_kind(ada, FolderKind::Inbox).unwrap())
        + counts.unread(s.mailbox.folder_of_kind(team, FolderKind::Inbox).unwrap());
    assert!(unread > 0 && unread == both);
    assert!(shows(&w, &unread.to_string()));
    // A folder picked in the pane leaves it.
    let team_inbox = w.state().session.mailbox.folder_of_kind(team, FolderKind::Inbox).unwrap();
    click(&mut w, "folder", team_inbox);
    assert!(w.state().session.all_inboxes().is_none());
    assert!(drawn(&mut w).iter().all(|id| account_of(&w, *id) == team));
}

#[test]
fn the_views_menu_picks_all_inboxes_or_an_inbox() {
    let (mut w, _, team) = beside_the_pages_menu();
    click(&mut w, "listViewName", 0);
    assert!(shows(&w, "All Inboxes ("), "with its unread mail");
    assert!(shows(&w, "— team@"));
    use egui_kittest::kittest::Queryable as _;
    w.get_by_label_contains("— team@").click();
    w.run_steps(3);
    let team_inbox = w.state().session.mailbox.folder_of_kind(team, FolderKind::Inbox).unwrap();
    assert_eq!(w.state().session.view.folder, team_inbox);
    click(&mut w, "listViewName", 0);
    w.get_by_label_contains("All Inboxes (").click();
    w.run_steps(3);
    assert!(w.state().session.all_inboxes().is_some());
    // The arrangement's menu, under the name: the sort, the filters, Select All.
    click(&mut w, "listSort", 0);
    for label in ["By Date", "Reverse Sort", "Unread", "Select All"] {
        assert!(shows(&w, label), "{label}");
    }
}

#[test]
fn in_all_inboxes_done_and_the_quick_actions_act_on_each_messages_own_mailbox() {
    let (mut w, ada, team) = window(true);
    click(&mut w, "allInboxes", 0);
    let listed = drawn(&mut w);
    let t = *listed.iter().find(|id| account_of(&w, **id) == team).unwrap();
    let a = *listed.iter().find(|id| account_of(&w, **id) == ada).unwrap();
    // « Traité » on a row of each: in its own mailbox's Archive.
    for id in [t, a] {
        hover(&mut w, "message", id);
        click(&mut w, "doneRound", id);
    }
    assert_eq!(folder_of(&w, t), (team, FolderKind::Archive));
    assert_eq!(folder_of(&w, a), (ada, FolderKind::Archive));
    // « Afficher les traités »: both, from both Archives, put back each in its own Inbox.
    click(&mut w, "listShowDone", 0);
    assert!(has(&w, "doneListed", t) && has(&w, "doneListed", a));
    click(&mut w, "doneListed", t);
    assert_eq!(folder_of(&w, t), (team, FolderKind::Inbox));
    click(&mut w, "listShowDone", 1);
    // Delete from the quick actions: its own mailbox's Deleted Items.
    hover(&mut w, "message", t);
    click(&mut w, "doneQuickDelete", t);
    assert_eq!(folder_of(&w, t), (team, FolderKind::Deleted));
    // A day's round: each of the day's in its own mailbox's Archive.
    let rows = w.state_mut().session.rows();
    let of_both = |i: usize| {
        let ids = super::done::group_ids(&rows, i);
        ids.iter().any(|id| account_of(&w, *id) == team) && ids.iter().any(|id| account_of(&w, *id) == ada)
    };
    let first = (0..rows.len()).find(|i| rows[*i].group.is_some() && of_both(*i)).expect("a day of both");
    let ids = super::done::group_ids(&rows, first);
    hover(&mut w, "doneGroup", first as u64);
    click(&mut w, "doneGroup", first as u64);
    for id in ids {
        assert_eq!(folder_of(&w, id), (account_of(&w, id), FolderKind::Archive), "{id}");
    }
}

#[test]
fn in_all_inboxes_a_rows_move_offers_its_own_mailboxs_folders() {
    let (mut w, ada, team) = window(true);
    click(&mut w, "allInboxes", 0);
    let listed = drawn(&mut w);
    let t = *listed.iter().find(|id| account_of(&w, **id) == team).unwrap();
    let a = *listed.iter().find(|id| account_of(&w, **id) == ada).unwrap();
    hover(&mut w, "message", t);
    click(&mut w, "doneQuickMove", t);
    assert!(shows(&w, "Chantiers"), "team@'s own folder");
    use egui_kittest::kittest::Queryable as _;
    w.get_by_label("Chantiers").click();
    w.run_steps(3);
    let chantiers = w.state().session.mailbox.folders.iter().find(|f| f.name == "Chantiers").unwrap().id;
    assert_eq!(w.state().session.mailbox.message(t).unwrap().folder, chantiers);
    // Ada's row: Ada's folders, not team@'s.
    w.hover_at(egui::pos2(1.0, 1.0));
    w.run_steps(3);
    hover(&mut w, "message", a);
    click(&mut w, "doneQuickMove", a);
    assert!(!shows(&w, "Chantiers") && shows(&w, "Projects"));
}

/// The window on the two mailboxes with Ada's Inbox's mail said by kind of sender: two notifications and two newsletters, the rest
/// a person's. Their ids, notifications then newsletters.
fn by_kind() -> (testing::Window, Vec<Id>, Vec<Id>) {
    let (mut w, ada, _) = window(true);
    let inbox = w.state().session.mailbox.folder_of_kind(ada, FolderKind::Inbox).unwrap();
    let mut ids: Vec<Id> = w.state().session.mailbox.messages_in(inbox).filter(|m| !m.draft).map(|m| m.id).collect();
    ids.sort_unstable();
    let (notes, letters) = (ids[..2].to_vec(), ids[2..4].to_vec());
    let said: Vec<serde_json::Value> = ids
        .iter()
        .map(|id| {
            let stream = if notes.contains(id) {
                "notification"
            } else if letters.contains(id) {
                "newsletter"
            } else {
                "person"
            };
            json!({"id": id, "stream": stream})
        })
        .collect();
    w.state_mut().execute("mail.setStreams", json!({"streams": said})).unwrap();
    w.state_mut().execute("folder.select", json!({"id": inbox})).unwrap();
    w.run_steps(3);
    (w, notes, letters)
}

/// Principal of `by_kind` with its mail dated: today a person's mail newer than both groups' newest (`late`) and one
/// older (`early`), the notifications' newest and the newsletters' newest in between; the rest two days before.
fn by_kind_dated() -> (testing::Window, Id, Id) {
    let (mut w, notes, letters) = by_kind();
    let rows = w.state_mut().session.rows();
    let mb = &w.state().session.mailbox;
    let people: Vec<Id> = rows.iter().filter(|r| r.bundle.is_none() && !mb.message(r.id).unwrap().pinned).map(|r| r.id).collect();
    let now = testing::now();
    let (late, early) = (people[0], people[1]);
    let mut dates = vec![(late, now - 60), (early, now - 7_200), (notes[0], now - 600), (letters[0], now - 900)];
    dates.extend([notes[1], letters[1]].into_iter().chain(people[2..].iter().copied()).map(|id| (id, now - 2 * 86_400)));
    for (id, at) in dates {
        let m = w.state_mut().session.mailbox.message_mut(id).unwrap();
        m.date = at;
        m.received = at;
    }
    // (The list built again from them.)
    w.state_mut().session.mailbox_changed();
    w.run_steps(3);
    (w, late, early)
}

/// Where the rows of Principal are drawn, top to bottom: `message` rows by id, groups as 1 and 2 (`bundle`).
fn drawn_in_order(w: &mut testing::Window, late: Id, early: Id) -> Vec<&'static str> {
    let mut at: Vec<(f32, &'static str)> =
        [("message", late, "late"), ("message", early, "early"), ("bundle", 1, "notifications"), ("bundle", 2, "newsletters")]
            .into_iter()
            .filter_map(|(kind, id, name)| w.state().hit.rect(kind, id).map(|r| (r.min.y, name)))
            .collect();
    at.sort_by(|a, b| a.0.total_cmp(&b.0));
    at.into_iter().map(|(_, name)| name).collect()
}

#[test]
fn principals_groups_are_at_the_foot_of_their_day_below_its_mail_notifications_first() {
    let (mut w, late, early) = by_kind_dated();
    // The rows: today's mail (the newer and the older), then the notifications, then the newsletters, then the days before.
    let rows = w.state_mut().session.rows();
    let mb = &w.state().session.mailbox;
    let rows: Vec<_> = rows.iter().filter(|r| r.bundle.is_some() || !mb.message(r.id).unwrap().pinned).cloned().collect();
    let order: Vec<String> = rows
        .iter()
        .take(4)
        .map(|r| match r.bundle {
            Some(stream) => format!("{stream:?}"),
            None if r.id == late => "late".into(),
            None if r.id == early => "early".into(),
            None => format!("{}", r.id),
        })
        .collect();
    assert_eq!(order, ["late", "early", "Notification", "Newsletter"]);
    assert!(rows[0].group.is_some() && rows[1..4].iter().all(|r| r.group.is_none()), "one heading for the day, the groups under it");
    assert!(rows[4].group.is_some(), "the day before starts after them");
    // On screen, in two lines (the list beside the reading pane)…
    assert_eq!(drawn_in_order(&mut w, late, early), ["late", "early", "notifications", "newsletters"]);
    // …in one line (the list in the whole width)…
    w.state_mut().execute("view.readingPane", json!({"value": "off"})).unwrap();
    w.run_steps(4);
    assert!(w.state().hit.rect("message", late).unwrap().height() < 60.0, "one line");
    assert_eq!(drawn_in_order(&mut w, late, early), ["late", "early", "notifications", "newsletters"]);
    // …with « Afficher les traités »…
    click(&mut w, "listShowDone", 0);
    assert_eq!(drawn_in_order(&mut w, late, early), ["late", "early", "notifications", "newsletters"]);
    click(&mut w, "listShowDone", 1);
    // …and in « Toutes les boîtes ».
    click(&mut w, "allInboxes", 0);
    assert!(w.state().session.all_inboxes().is_some());
    let order = drawn_in_order(&mut w, late, early);
    assert_eq!(&order[order.len() - 2..], ["notifications", "newsletters"], "{order:?}");
    assert!(order.contains(&"late") && order.contains(&"early"));
}

#[test]
fn groups_of_different_days_are_each_at_the_foot_of_their_own_day() {
    let (mut w, notes, letters) = by_kind();
    let rows = w.state_mut().session.rows();
    let mb = &w.state().session.mailbox;
    let people: Vec<Id> = rows.iter().filter(|r| r.bundle.is_none() && !mb.message(r.id).unwrap().pinned).map(|r| r.id).collect();
    let now = testing::now();
    // Today a person's mail and the newsletters' newest; yesterday the notifications' newest, alone; the rest three days before.
    let mut dates = vec![(people[0], now - 60), (letters[0], now - 600), (notes[0], now - 86_400)];
    dates.extend([notes[1], letters[1]].into_iter().chain(people[1..].iter().copied()).map(|id| (id, now - 3 * 86_400)));
    for (id, at) in dates {
        let m = w.state_mut().session.mailbox.message_mut(id).unwrap();
        m.date = at;
        m.received = at;
    }
    w.state_mut().session.mailbox_changed();
    w.run_steps(3);
    let rows = w.state_mut().session.rows();
    let mb = &w.state().session.mailbox;
    let rows: Vec<_> = rows.iter().filter(|r| r.bundle.is_some() || !mb.message(r.id).unwrap().pinned).cloned().collect();
    let said: Vec<(String, Option<String>)> = rows
        .iter()
        .take(4)
        .map(|r| {
            (
                r.bundle.map_or_else(|| if r.id == people[0] { "person".to_string() } else { "older".to_string() }, |b| format!("{b:?}")),
                r.group.clone(),
            )
        })
        .collect();
    assert_eq!(
        said,
        [
            ("person".to_string(), Some("Today".to_string())),
            ("Newsletter".to_string(), None),
            ("Notification".to_string(), Some("Yesterday".to_string())),
            ("older".to_string(), said[3].1.clone()),
        ]
    );
    assert!(said[3].1.is_some() && said[3].1.as_deref() != Some("Yesterday"), "the day before that starts after them");
}

#[test]
fn principal_has_its_groups_where_their_newest_is_and_a_group_opens_as_its_tab_did() {
    let (mut w, notes, letters) = by_kind();
    assert_eq!(w.state().session.view.filter, mailcraft_engine::Filter::Main);
    // No tabs: two rows of groups, each with all of its mail, and none of it in a row of its own.
    assert!(!has(&w, "listTab", 0));
    let rows = w.state_mut().session.rows();
    for (stream, ids) in [(mailcraft_model::Stream::Notification, &notes), (mailcraft_model::Stream::Newsletter, &letters)] {
        let row = rows.iter().find(|r| r.bundle == Some(stream)).expect("the group's row");
        let mut members = row.members.clone();
        members.sort_unstable();
        assert_eq!(&members, ids);
        assert!(!row.conversation(), "a group is no conversation");
    }
    assert!(has(&w, "bundle", 1) && has(&w, "bundle", 2));
    for id in notes.iter().chain(&letters) {
        assert!(!has(&w, "message", *id), "{id} in its group's row only");
    }
    // A group opens as its tab did: its mail alone, the header « ← | ✓ » with its name.
    click(&mut w, "bundle", 1);
    assert_eq!(w.state().session.view.filter, mailcraft_engine::Filter::Notifications);
    assert!(has(&w, "groupBack", 0) && has(&w, "groupAllDone", 0) && !has(&w, "listViewName", 0));
    assert!(shows(&w, "Notifications") && shows(&w, "2 · "));
    let mut listed = drawn(&mut w);
    listed.sort_unstable();
    assert_eq!(listed, notes);
    click(&mut w, "groupBack", 0);
    assert_eq!(w.state().session.view.filter, mailcraft_engine::Filter::Main);
}

#[test]
fn a_group_done_at_once_is_in_the_section_joined_by_its_rail_and_comes_back_with_undo_all() {
    let (mut w, notes, letters) = by_kind();
    // From the group's row: its round marks all of it done.
    hover(&mut w, "bundle", 2);
    let newest = w.state_mut().session.rows().iter().find(|r| r.bundle == Some(mailcraft_model::Stream::Newsletter)).unwrap().id;
    click(&mut w, "doneRound", newest);
    for id in &letters {
        assert_eq!(folder_of(&w, *id).1, FolderKind::Archive, "{id}");
    }
    assert!(!has(&w, "bundle", 2), "the group is gone with its mail");
    // From the open group: « ✓ ».
    click(&mut w, "bundle", 1);
    click(&mut w, "groupAllDone", 0);
    see_all(&mut w);
    for id in &notes {
        assert_eq!(folder_of(&w, *id).1, FolderKind::Archive, "{id}");
        assert!(has(&w, "doneUndo", *id), "in the section, its own group's");
    }
    for id in &letters {
        assert!(!has(&w, "doneUndo", *id), "not another group's");
    }
    assert!(has(&w, "doneSection", 0) && has(&w, "doneUndoAll", 0));
    // One back with its round, then all of them.
    click(&mut w, "doneUndo", notes[0]);
    assert_eq!(folder_of(&w, notes[0]).1, FolderKind::Inbox);
    click(&mut w, "groupBack", 0);
    click(&mut w, "doneUndoAll", 0);
    for id in notes.iter().chain(&letters) {
        assert_eq!(folder_of(&w, *id).1, FolderKind::Inbox, "{id}");
    }
    assert!(w.state().done.items.is_empty());
}

#[test]
fn the_keys_step_past_a_group_and_select_all_leaves_it_out() {
    let (mut w, notes, letters) = by_kind();
    let rows = w.state_mut().session.rows();
    let at = rows.iter().position(|r| r.bundle.is_some()).expect("a group");
    assert!(at > 0, "a message's row before the group");
    // From the row before it, Down lands past the groups; Up comes back over them.
    let before = rows[at - 1].id;
    w.state_mut().run("mail.select", json!({"id": before})).unwrap();
    let mut seen = Vec::new();
    for _ in 0..3 {
        w.state_mut().run("mail.next", json!({})).unwrap();
        seen.push(w.state().session.sel.messages.clone());
    }
    for picked in &seen {
        assert!(picked.iter().all(|id| !notes.contains(id) && !letters.contains(id)), "{picked:?}");
    }
    w.state_mut().run("mail.selectAll", json!({})).unwrap();
    let all = w.state().session.sel.messages.clone();
    assert!(!all.is_empty() && all.iter().all(|id| !notes.contains(id) && !letters.contains(id)));
    // An agent's list says which row is a group, with all it stands for.
    let listed = w.state_mut().run("mail.list", json!({})).unwrap();
    let group = listed["messages"].as_array().unwrap().iter().find(|m| m["bundle"] == json!("notification")).expect("the group");
    assert_eq!(group["members"].as_array().unwrap().len(), notes.len());
}

#[test]
fn undo_all_in_an_open_group_puts_back_that_groups_alone() {
    let (mut w, notes, letters) = by_kind();
    click(&mut w, "bundle", 2);
    click(&mut w, "groupAllDone", 0);
    click(&mut w, "groupBack", 0);
    click(&mut w, "bundle", 1);
    click(&mut w, "groupAllDone", 0);
    for id in notes.iter().chain(&letters) {
        assert_eq!(folder_of(&w, *id).1, FolderKind::Archive, "{id}");
    }
    see_all(&mut w);
    click(&mut w, "doneUndoAll", 0);
    for id in &notes {
        assert_eq!(folder_of(&w, *id).1, FolderKind::Inbox, "{id}");
    }
    for id in &letters {
        assert_eq!(folder_of(&w, *id).1, FolderKind::Archive, "{id}: the other group's stays done");
    }
    assert_eq!(w.state().done.items.len(), letters.len());
}

#[test]
fn a_wide_list_has_a_row_of_one_line_a_narrow_one_of_two() {
    let (mut w, _, _) = window(true);
    let first = drawn(&mut w)[0];
    let narrow = w.state().hit.rect("message", first).unwrap().height();
    assert!(narrow > 60.0, "two lines and a preview beside the reading pane: {narrow}");
    w.state_mut().execute("view.readingPane", json!({"value": "off"})).unwrap();
    w.run_steps(3);
    let first = drawn(&mut w)[0];
    let wide = w.state().hit.rect("message", first).unwrap().height();
    assert!((wide - 42.0).abs() < 0.5, "one line in the whole width: {wide}");
    // Its picture, its sender, its subject and preview, its time on that one line.
    let sender = w.state().hit.rect("messageSender", first).unwrap();
    let row = w.state().hit.rect("message", first).unwrap();
    assert!((sender.center().y - row.center().y).abs() < 1.0);
}

#[test]
fn new_senders_are_those_nothing_says_the_person_knows_and_accept_and_block_write_their_lists() {
    let (mut w, ada, team) = window(true);
    click(&mut w, "allInboxes", 0);
    let senders = super::new_senders::of(&w.state().session);
    let emails: Vec<String> = senders.iter().map(|s| s.who.email.clone()).collect();
    // The three who wrote to team@ today are new; a contact or someone written to isn't.
    for email in ["support@service.example", "atelier@nord.example", "marc@dupont.example"] {
        assert!(emails.iter().any(|e| e == email), "{email} in {emails:?}");
    }
    let known: Vec<String> = w.state().session.mailbox.contacts.values().flat_map(|c| c.emails.iter().map(|e| e.value.to_lowercase())).collect();
    assert!(emails.iter().all(|e| !known.contains(&e.to_lowercase())), "no contact");
    assert!(senders.iter().all(|s| s.account == ada || s.account == team));
    // The band, its cards.
    assert!(has(&w, "newSenders", 0));
    click(&mut w, "newSenders", 0);
    let at = |w: &testing::Window, email: &str| super::new_senders::of(&w.state().session).iter().position(|s| s.who.email == email).unwrap() as u64;
    let accept = at(&w, "support@service.example");
    click(&mut w, "newSenderAccept", accept);
    click(&mut w, "newSenderConfirmSender", 0);
    let lists = w.state_mut().execute("junk.list", json!({"account": team})).unwrap();
    assert!(lists["safe"].as_array().unwrap().iter().any(|e| e == "support@service.example"), "{lists}");
    let block = at(&w, "atelier@nord.example");
    let blocked: Vec<Id> = super::new_senders::of(&w.state().session)[block as usize].ids.clone();
    click(&mut w, "newSenderBlock", block);
    click(&mut w, "newSenderConfirmSender", 0);
    let lists = w.state_mut().execute("junk.list", json!({"account": team})).unwrap();
    assert!(lists["blocked"].as_array().unwrap().iter().any(|e| e == "atelier@nord.example"), "{lists}");
    for id in blocked {
        assert_eq!(folder_of(&w, id), (team, FolderKind::Junk));
    }
    let left: Vec<String> = super::new_senders::of(&w.state().session).iter().map(|s| s.who.email.clone()).collect();
    assert!(!left.iter().any(|e| e == "support@service.example" || e == "atelier@nord.example"), "{left:?}");
    // The last one handled, the cards close with the band, and a new sender later doesn't open them by itself.
    let marc = at(&w, "marc@dupont.example");
    click(&mut w, "newSenderAccept", marc);
    click(&mut w, "newSenderConfirmSender", 0);
    let rest: Vec<u64> = (0..super::new_senders::of(&w.state().session).len() as u64).collect();
    for _ in rest {
        click(&mut w, "newSenderAccept", 0);
        if has(&w, "newSenderConfirmSender", 0) {
            click(&mut w, "newSenderConfirmSender", 0);
        }
    }
    assert!(!has(&w, "newSenders", 0) && !has(&w, "newSendersClose", 0));
    let inbox = w.state().session.mailbox.folder_of_kind(team, FolderKind::Inbox).unwrap();
    let when = testing::now() - 60;
    let m = Message {
        folder: inbox,
        from: Address::new("Nouvelle Cliente", "cliente@neuve.example"),
        subject: "Bonjour".into(),
        date: when,
        received: when,
        ..Default::default()
    };
    let new = w.state_mut().session.mailbox.add_message(m).unwrap();
    // (A change through a command, as mail coming in is: the list's caches follow `Session::rev`.)
    w.state_mut().run("mail.markRead", json!({"ids": [new]})).unwrap();
    w.run_steps(3);
    assert!(has(&w, "newSenders", 0) && !has(&w, "newSendersClose", 0), "the band, its cards closed");
    // Someone written to is no new sender.
    let sent = w.state().session.mailbox.folder_of_kind(team, FolderKind::Sent).unwrap();
    let to_marc =
        Message { folder: sent, to: vec![Address::new("Marc Dupont", "marc@dupont.example")], subject: "Re: jeudi".into(), ..Default::default() };
    w.state_mut().session.mailbox.add_message(to_marc).unwrap();
    assert!(!super::new_senders::of(&w.state().session).iter().any(|s| s.who.email == "marc@dupont.example"));
}

#[test]
fn the_card_over_the_list_has_two_buttons_and_accepting_asks_for_the_whole_domain() {
    let (mut w, ada, _team) = window(true);
    click(&mut w, "allInboxes", 0);
    // Two more messages from one domain, never written to: accepting the domain takes in the second sender as well as the first.
    let inbox = w.state().session.mailbox.folder_of_kind(ada, FolderKind::Inbox).unwrap();
    let when = testing::now() - 90;
    let mut added = Vec::new();
    for (i, email) in ["facturation@hosting.example", "support@mail.hosting.example"].into_iter().enumerate() {
        let m = Message {
            folder: inbox,
            from: Address::new("Hosting", email),
            subject: "Your invoice".into(),
            date: when - i as i64,
            received: when - i as i64,
            ..Default::default()
        };
        added.push(w.state_mut().session.mailbox.add_message(m).unwrap());
    }
    // (A change through a command, as mail coming in is: the list's caches follow `Session::rev`.)
    w.state_mut().run("mail.markRead", json!({"ids": [added[1]]})).unwrap();
    w.run_steps(3);
    // The card stands at the top of the list (over its first row), with its two buttons, and no window is open.
    let card = w.state().hit.rect("newSenders", 0).expect("the card's title");
    assert!(!has(&w, "newSendersClose", 0), "the window of all the cards stays closed");
    for kind in ["newSenderCardAccept", "newSenderCardBlock"] {
        let b = w.state().hit.rect(kind, 0).unwrap_or_else(|| panic!("no {kind} on the card"));
        assert!(b.min.y > card.min.y && b.height() > 10.0, "{kind} {b:?} under the title {card:?}");
    }
    let first_row = drawn(&mut w).first().and_then(|id| w.state().hit.rect("message", *id)).expect("a row");
    let button = w.state().hit.rect("newSenderCardBlock", 0).unwrap();
    assert!(button.max.y <= first_row.min.y + 0.5, "the card ends before the rows: {button:?} {first_row:?}");
    // The newest sender is the one on the card.
    let newest = super::new_senders::of(&w.state().session)[0].who.email.clone();
    assert_eq!(newest, "facturation@hosting.example");
    click(&mut w, "newSenderCardAccept", 0);
    assert!(junk_list(&mut w, ada, "safe").is_empty(), "asked first");
    click(&mut w, "newSenderConfirmDomain", 0);
    let lists = w.state_mut().execute("junk.list", json!({"account": ada})).unwrap();
    assert!(lists["safe"].as_array().unwrap().iter().any(|e| e == "@*.hosting.example"), "{lists}");
    // Both of the domain's senders are known now, and nobody was blocked.
    let left: Vec<String> = super::new_senders::of(&w.state().session).iter().map(|s| s.who.email.clone()).collect();
    assert!(!left.iter().any(|e| e.ends_with("hosting.example")), "{left:?}");
    assert!(lists["blocked"].as_array().unwrap().is_empty(), "{lists}");
    // « Cet expéditeur seulement » takes in the one address.
    let (email, account) = {
        let n = &super::new_senders::of(&w.state().session)[0];
        (n.who.email.clone(), n.account)
    };
    click(&mut w, "newSenderCardAccept", 0);
    click(&mut w, "newSenderConfirmSender", 0);
    let lists = w.state_mut().execute("junk.list", json!({"account": account})).unwrap();
    assert!(lists["safe"].as_array().unwrap().iter().any(|e| *e == email.as_str()), "{lists}");
    let domain = email.split('@').nth(1).unwrap_or("");
    assert!(!lists["safe"].as_array().unwrap().iter().any(|e| e.as_str().is_some_and(|e| e.starts_with('@') && e.ends_with(domain))), "{lists}");
}

#[test]
fn the_window_of_all_the_cards_asks_for_the_domain_too_and_opens_from_the_card() {
    let (mut w, _ada, _team) = window(true);
    click(&mut w, "allInboxes", 0);
    click(&mut w, "newSenders", 0);
    assert!(has(&w, "newSendersClose", 0));
    let all = super::new_senders::of(&w.state().session);
    assert!(all.len() >= 3);
    let target = all.iter().position(|s| s.who.email == "atelier@nord.example").unwrap();
    click(&mut w, "newSenderAccept", target as u64);
    click(&mut w, "newSenderConfirmDomain", 0);
    let lists = w.state_mut().execute("junk.list", json!({"account": all[target].account})).unwrap();
    assert!(lists["safe"].as_array().unwrap().iter().any(|e| e == "@*.nord.example"), "{lists}");
    assert!(!super::new_senders::of(&w.state().session).iter().any(|s| s.who.email == "atelier@nord.example"));
}

/// A first message from `email` in Ada's Inbox, the newest of all: its sender is the card's.
fn new_sender_at(w: &mut testing::Window, ada: Id, email: &str) -> Id {
    let inbox = w.state().session.mailbox.folder_of_kind(ada, FolderKind::Inbox).unwrap();
    let when = testing::now() - 30;
    let m = Message { folder: inbox, from: Address::new("Pat", email), subject: "Hello".into(), date: when, received: when, ..Default::default() };
    let id = w.state_mut().session.mailbox.add_message(m).unwrap();
    // (A change through a command, as mail coming in is: the list's caches follow `Session::rev`.)
    w.state_mut().run("mail.markRead", json!({"ids": [id]})).unwrap();
    w.run_steps(3);
    assert_eq!(super::new_senders::of(&w.state().session)[0].who.email, email, "its sender is the newest");
    id
}

/// What Ada's list of `list` ("safe" or "blocked") holds.
fn junk_list(w: &mut testing::Window, ada: Id, list: &str) -> Vec<String> {
    let lists = w.state_mut().execute("junk.list", json!({"account": ada})).unwrap();
    // (A list nothing was put in yet is `null`.)
    lists[list].as_array().map(|all| all.iter().filter_map(|e| e.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

#[test]
fn a_domain_is_accepted_once_for_a_sender_whose_address_changes_each_time() {
    let (mut w, ada, _team) = window(true);
    new_sender_at(&mut w, ada, "no-reply-a1b2@mail.hosting.example");
    click(&mut w, "newSenderCardAccept", 0);
    assert!(has(&w, "newSenderConfirmDomain", 0) && has(&w, "newSenderConfirmSender", 0) && has(&w, "newSenderConfirmCancel", 0));
    // « Annuler »: nothing is kept, the card is still there.
    click(&mut w, "newSenderConfirmCancel", 0);
    assert!(!has(&w, "newSenderConfirmDomain", 0) && has(&w, "newSenderCardAccept", 0));
    assert!(junk_list(&mut w, ada, "safe").is_empty());
    click(&mut w, "newSenderCardAccept", 0);
    click(&mut w, "newSenderConfirmDomain", 0);
    assert_eq!(junk_list(&mut w, ada, "safe"), ["@*.hosting.example"], "the organisation's domain, not the server it writes from");
    // The next ones are nobody new, from that server, another of its own or the domain itself.
    let inbox = w.state().session.mailbox.folder_of_kind(ada, FolderKind::Inbox).unwrap();
    let when = testing::now() - 10;
    for email in ["no-reply-c3d4@mail.hosting.example", "team@email.hosting.example", "hello@hosting.example"] {
        let m =
            Message { folder: inbox, from: Address::new("Pat", email), subject: "Sign in".into(), date: when, received: when, ..Default::default() };
        w.state_mut().session.mailbox.add_message(m).unwrap();
    }
    assert!(!super::new_senders::of(&w.state().session).iter().any(|s| s.who.email.ends_with("hosting.example")));
}

#[test]
fn a_public_provider_s_domain_is_never_asked_about() {
    for (block, list) in [(false, "safe"), (true, "blocked")] {
        for email in
            ["pat@gmail.com", "pat@hotmail.com", "pat@hotmail.ch", "pat@Outlook.fr", "pat@yahoo.fr", "pat@icloud.com", "pat@gmx.ch", "pat@bluewin.ch"]
        {
            let (mut w, ada, _team) = window(true);
            let id = new_sender_at(&mut w, ada, email);
            click(&mut w, if block { "newSenderCardBlock" } else { "newSenderCardAccept" }, 0);
            assert!(!has(&w, "newSenderConfirmDomain", 0) && !has(&w, "newSenderConfirmCancel", 0), "{email}: no question");
            assert_eq!(junk_list(&mut w, ada, list), [email.to_lowercase()], "the address alone");
            assert_eq!(folder_of(&w, id).1, if block { FolderKind::Junk } else { FolderKind::Inbox }, "{email}");
        }
    }
}

#[test]
fn blocking_asks_too_and_a_blocked_domain_sends_its_mail_to_junk() {
    let (mut w, ada, _team) = window(true);
    let other = new_sender_at(&mut w, ada, "sales@hosting.example");
    let id = new_sender_at(&mut w, ada, "billing@news.hosting.example");
    click(&mut w, "newSenderCardBlock", 0);
    assert!(has(&w, "newSenderConfirmDomain", 0) && has(&w, "newSenderConfirmSender", 0));
    assert!(junk_list(&mut w, ada, "blocked").is_empty(), "nothing before the answer");
    assert_eq!(folder_of(&w, id).1, FolderKind::Inbox);
    click(&mut w, "newSenderConfirmDomain", 0);
    let blocked = junk_list(&mut w, ada, "blocked");
    assert!(blocked.iter().any(|e| e == "@*.hosting.example"), "{blocked:?}");
    // The domain's other new sender goes with this one: their card would go, and their message would stay.
    assert_eq!((folder_of(&w, id).1, folder_of(&w, other).1), (FolderKind::Junk, FolderKind::Junk));
    // The sender alone: the address, not the domain.
    let id = new_sender_at(&mut w, ada, "promo@other.example");
    click(&mut w, "newSenderCardBlock", 0);
    click(&mut w, "newSenderConfirmSender", 0);
    let blocked = junk_list(&mut w, ada, "blocked");
    assert!(blocked.iter().any(|e| e == "promo@other.example") && !blocked.iter().any(|e| e.ends_with("*.other.example")), "{blocked:?}");
    assert_eq!(folder_of(&w, id).1, FolderKind::Junk);
}

#[test]
fn one_s_own_domain_can_be_accepted_whole_and_never_blocked_whole() {
    let (mut w, ada, _team) = window(true);
    // (Ada's own mailbox is at example.org.)
    new_sender_at(&mut w, ada, "colleague@example.org");
    click(&mut w, "newSenderCardAccept", 0);
    assert!(has(&w, "newSenderConfirmDomain", 0), "colleagues, all at once");
    click(&mut w, "newSenderConfirmCancel", 0);
    click(&mut w, "newSenderCardBlock", 0);
    assert!(!has(&w, "newSenderConfirmDomain", 0));
    assert_eq!(junk_list(&mut w, ada, "blocked"), ["colleague@example.org"]);
}

#[test]
fn the_panel_over_the_list_has_a_done_button_that_marks_the_message_done_and_shuts_the_panel() {
    let (mut w, _ada, _team) = window(true);
    w.state_mut().execute("view.readingPane", json!({"value": "over"})).unwrap();
    w.run_steps(4);
    let first = drawn(&mut w)[0];
    click(&mut w, "message", first);
    w.run_steps(8);
    let panel = w.state().hit.rect("readingPane", 0).expect("the panel");
    let button = w.state().hit.rect("readingDone", first).expect("« Traité » among the actions");
    assert!(panel.contains(button.center()), "{button:?} in {panel:?}");
    click(&mut w, "readingDone", first);
    w.run_steps(6);
    assert_eq!(folder_of(&w, first).1, FolderKind::Archive, "archived");
    assert_eq!(w.state().done.items.iter().map(|i| i.id).collect::<Vec<_>>(), [first], "and kept as done");
    assert!(!has(&w, "readingPane", 0), "the panel is shut and the list is back");
    assert!(has(&w, "doneSection", 0), "what was done can be undone from the line over the list");
    // Not where the window keeps its mail: there it is not offered.
    let (mut local, _, _) = window(false);
    let first = drawn(&mut local)[0];
    click(&mut local, "message", first);
    local.run_steps(8);
    assert!(!has(&local, "readingDone", first), "no « Traité » where the window keeps its own mail");
}

#[test]
fn the_mark_of_a_row_stands_on_the_middle_of_its_picture_not_on_the_senders_line() {
    let _language = crate::i18n::RestoreLanguage::hold();
    // A list 320 wide: rows of two lines, a picture before the name.
    let rows = narrow_list(320.0, false, false, None);
    for (i, r) in rows.iter().enumerate() {
        let round = r.round.unwrap_or_else(|| panic!("{i}: a picture in a list 320 wide"));
        let dot = r.dot.unwrap_or_else(|| panic!("{i}: the unread dot"));
        let done = r.done.unwrap_or_else(|| panic!("{i}: « Traité » under the pointer"));
        assert!((dot.center().y - round.center().y).abs() < 1.0, "{i}: the dot {dot:?} on the picture {round:?}");
        assert!((done.center().y - round.center().y).abs() < 1.0, "{i}: the round {done:?} on the picture {round:?}");
        // (Not on the sender's line, which is higher.)
        assert!(done.center().y > r.sender.center().y + 3.0, "{i}: the round {done:?} lower than the name {:?}", r.sender);
    }
}

#[test]
fn a_hosted_tab_reads_the_message_in_a_panel_over_the_list_and_the_panel_closes() {
    let (mut w, _ada, _team) = window(true);
    w.state_mut().execute("view.readingPane", json!({"value": "over"})).unwrap();
    w.state_mut().execute("mail.select", json!({"id": 0, "copy": false, "extend": false, "range": false})).ok();
    w.run_steps(4);
    // Nothing selected: no pane beside the list and no panel, the list has the whole width.
    assert!(!has(&w, "readingPane", 0), "no panel with nothing to read");
    let list_alone = w.state().hit.rect("mailList", 0).expect("the list");
    let beside = {
        let (mut r, _, _) = window(true);
        r.state_mut().execute("view.readingPane", json!({"value": "right"})).unwrap();
        r.run_steps(4);
        r.state().hit.rect("mailList", 0).expect("the list beside a pane")
    };
    assert!(list_alone.width() > beside.width() + 200.0, "{list_alone:?} against {beside:?}");
    // A click on a row: the panel comes over the right of the list, which keeps its width.
    let first = drawn(&mut w)[0];
    click(&mut w, "message", first);
    w.run_steps(8);
    let panel = w.state().hit.rect("readingPane", 0).expect("the panel");
    let list = w.state().hit.rect("mailList", 0).unwrap();
    assert_eq!(list, list_alone, "the list keeps its room under the panel");
    assert!((panel.max.x - list.max.x).abs() < 1.0 && panel.min.x > list.min.x + 100.0, "{panel:?} over {list:?}");
    assert!(has(&w, "readingOverClose", 0));
    assert_eq!(w.state().session.reading(), Some(first));
    // Its cross shuts it; the message stays selected.
    click(&mut w, "readingOverClose", 0);
    w.run_steps(4);
    assert!(!has(&w, "readingPane", 0) && !has(&w, "readingOverClose", 0), "shut");
    assert_eq!(w.state().session.reading(), Some(first), "still the selected message");
    // A click on its row reads it again; Escape shuts it.
    click(&mut w, "message", first);
    w.run_steps(8);
    assert!(has(&w, "readingPane", 0), "the row asks for it again");
    testing::key(&mut w, egui::Key::Escape);
    w.run_steps(4);
    assert!(!has(&w, "readingPane", 0), "Escape shuts the panel");
    // Another message opens it again, as it opens for any row.
    let second = drawn(&mut w).into_iter().find(|id| *id != first).unwrap();
    click(&mut w, "message", second);
    w.run_steps(8);
    assert!(has(&w, "readingPane", 0) && w.state().session.reading() == Some(second));
}

#[test]
fn the_history_stands_inside_the_panel_over_the_list_at_its_right_and_not_at_the_windows() {
    let (mut w, _ada, _team) = window(true);
    w.set_size(egui::vec2(2000.0, 900.0));
    w.state_mut().execute("view.readingPane", json!({"value": "over"})).unwrap();
    w.run_steps(4);
    let first = drawn(&mut w)[0];
    click(&mut w, "message", first);
    w.run_steps(8);
    // Open with the message (the window is wide): inside the panel, at its right, and nothing of it at the window's edge.
    assert!(w.state().exchanges.open, "the history opens by itself with the message, as beside it");
    let panel = w.state().hit.rect("readingPane", 0).expect("the panel");
    let history = w.state().hit.rect("exchangesPane", 0).expect("the history");
    // (Its frame's line is a point beyond the panel's own.)
    assert!(history.min.x >= panel.min.x && history.max.x <= panel.max.x + 1.5 && history.max.y <= panel.max.y + 1.5, "{history:?} in {panel:?}");
    assert!((history.max.x - panel.max.x).abs() < 1.5, "at the panel's right: {history:?} {panel:?}");
    assert!((history.height() - panel.height()).abs() < 2.5, "over its whole height: {history:?} {panel:?}");
    assert!(history.min.x > panel.min.x + 380.0, "the message keeps its room: {history:?} {panel:?}");
    let list = w.state().hit.rect("mailList", 0).unwrap();
    assert!(panel.min.x > list.min.x + 100.0, "a strip of the list stays to click in: {panel:?} over {list:?}");
    // The panel shut: the history goes with it, and nothing stands at the window's right.
    click(&mut w, "readingOverClose", 0);
    w.run_steps(4);
    assert!(!has(&w, "readingPane", 0) && !has(&w, "exchangesPane", 0));
    // The pane at the right keeps the history at the window's right edge, as it has.
    w.state_mut().execute("view.readingPane", json!({"value": "right"})).unwrap();
    w.run_steps(6);
    let at_right = w.state().hit.rect("exchangesPane", 0).expect("the history beside the message");
    let list = w.state().hit.rect("mailList", 0).unwrap();
    assert!(at_right.min.x > list.max.x, "{at_right:?} beside {list:?}");
}

#[test]
fn a_hosted_tab_starts_on_the_panel_over_the_list_once_and_keeps_what_the_person_chose_after() {
    use mailcraft_engine::Pane;
    let started = |hosted: bool, saved: Pane, flag: bool| {
        let (mut w, _, _) = window(hosted);
        let mut ui = crate::UiState::default();
        ui.view.reading_pane = saved;
        ui.reading_over_started = flag;
        w.state_mut().apply_prefs(ui);
        (w.state().session.view.reading_pane, w.state().ui.reading_over_started)
    };
    // A first run of a hosted tab, and one that had the pane at the right: the panel over the list, said once.
    assert_eq!(started(true, Pane::Right, false), (Pane::Over, true));
    // Someone who chose the bottom or none keeps it; so does one who came back to the right once it was said.
    assert_eq!(started(true, Pane::Bottom, false), (Pane::Bottom, true));
    assert_eq!(started(true, Pane::Off, false), (Pane::Off, true));
    assert_eq!(started(true, Pane::Right, true), (Pane::Right, true));
    // The desktop program keeps what it has always had.
    assert_eq!(started(false, Pane::Right, false), (Pane::Right, false));
    // A saved panel over the list comes back as it was.
    assert_eq!(started(true, Pane::Over, true), (Pane::Over, true));
}

/// A hosted tab as a person has it the first time: the message in the list's place, no rows over the list.
fn spark_window() -> testing::Window {
    let (mut w, _, _) = window(true);
    w.state_mut().ui.reading_in_pane = false;
    w.state_mut().execute("view.readingPane", json!({"value": "over"})).unwrap();
    w.state_mut().execute("mail.select", json!({"ids": []})).unwrap();
    w.run_steps(4);
    w
}

fn read(w: &testing::Window, id: Id) -> bool {
    w.state().session.mailbox.message(id).unwrap().read
}

#[test]
fn a_message_opens_in_the_lists_place_and_the_list_comes_back() {
    let mut w = spark_window();
    let list = w.state().hit.rect("mailList", 0).expect("the list");
    let ids = drawn(&mut w);
    click(&mut w, "message", ids[0]);
    w.run_steps(4);
    let page = w.state().hit.rect("readingPane", 0).expect("the message");
    assert!((page.width() - list.width()).abs() < 1.0 && !has(&w, "mailList", 0), "{page:?} in the place of {list:?}");
    // The message alone: the history waits for its button.
    assert!(!w.state().exchanges.open);
    click(&mut w, "exchangesButton", ids[0]);
    assert!(has(&w, "exchangesPane", 0));
    click(&mut w, "exchangesButton", ids[0]);
    // The one after it, then back by the arrow; Escape does the same.
    click(&mut w, "readingNext", 0);
    let next = w.state().session.reading().unwrap();
    assert!(next != ids[0] && has(&w, "readingPane", 0));
    click(&mut w, "readingOverClose", 0);
    assert!(has(&w, "mailList", 0) && !has(&w, "readingPane", 0));
    click(&mut w, "message", ids[0]);
    testing::key(&mut w, egui::Key::Escape);
    w.run_steps(3);
    assert!(has(&w, "mailList", 0) && !has(&w, "readingPane", 0));
}

#[test]
fn the_arrows_move_in_the_list_and_open_nor_read_anything_enter_opens_and_space_opens_in_the_panel_once() {
    let mut w = spark_window();
    let ids = drawn(&mut w);
    for id in &ids {
        w.state_mut().execute("mail.markUnread", json!({"id": id})).unwrap();
    }
    click(&mut w, "message", ids[0]);
    testing::key(&mut w, egui::Key::Escape);
    w.run_steps(3);
    testing::key(&mut w, egui::Key::ArrowDown);
    w.run_steps(3);
    let at = w.state().session.reading().unwrap();
    assert!(at != ids[0] && !has(&w, "readingPane", 0), "a row of the list, not opened");
    assert!(!read(&w, at), "nor read");
    testing::key(&mut w, egui::Key::Enter);
    w.run_steps(4);
    assert!(has(&w, "readingPane", 0) && !has(&w, "mailList", 0) && read(&w, at));
    testing::key(&mut w, egui::Key::Escape);
    w.run_steps(3);
    testing::key(&mut w, egui::Key::Space);
    w.run_steps(8);
    assert!(has(&w, "readingPane", 0) && has(&w, "mailList", 0), "in the panel, over the list");
    testing::key(&mut w, egui::Key::Escape);
    w.run_steps(3);
    click(&mut w, "message", at);
    assert!(has(&w, "readingPane", 0) && !has(&w, "mailList", 0), "that once only");
}

#[test]
fn the_panel_is_one_button_away_and_remembered() {
    let mut w = spark_window();
    let ids = drawn(&mut w);
    click(&mut w, "message", ids[0]);
    click(&mut w, "readingPlace", 0);
    w.run_steps(8);
    assert!(has(&w, "readingPane", 0) && has(&w, "mailList", 0) && w.state().ui.reading_in_pane);
    click(&mut w, "readingOverClose", 0);
    click(&mut w, "message", ids[0]);
    w.run_steps(8);
    assert!(has(&w, "mailList", 0), "kept");
    click(&mut w, "readingPlace", 0);
    w.run_steps(4);
    assert!(!has(&w, "mailList", 0) && !w.state().ui.reading_in_pane);
}

#[test]
fn done_goes_to_the_next_message_in_the_lists_place_and_leaves_the_next_unread_in_the_panel() {
    let mut w = spark_window();
    let ids = drawn(&mut w);
    click(&mut w, "message", ids[0]);
    click(&mut w, "readingDone", ids[0]);
    w.run_steps(4);
    let next = w.state().session.reading().unwrap();
    assert!(next != ids[0] && has(&w, "readingPane", 0) && has(&w, "doneSection", 0), "the next one, and the way back");
    // In the panel, the list is back and what it goes to stays as it was.
    let mut w = spark_window();
    w.state_mut().ui.reading_in_pane = true;
    let ids = drawn(&mut w);
    for id in &ids {
        w.state_mut().execute("mail.markUnread", json!({"id": id})).unwrap();
    }
    click(&mut w, "message", ids[0]);
    w.run_steps(8);
    click(&mut w, "readingDone", ids[0]);
    w.run_steps(4);
    assert!(!has(&w, "readingPane", 0));
    let next = w.state().session.reading().unwrap();
    assert!(!read(&w, next), "not shown, not read");
}

#[test]
fn a_reply_is_written_where_the_message_was_and_the_list_keeps_its_width() {
    for in_pane in [false, true] {
        let mut w = spark_window();
        w.state_mut().ui.reading_in_pane = in_pane;
        w.run_steps(2);
        let list = w.state().hit.rect("mailList", 0).unwrap();
        let ids = drawn(&mut w);
        click(&mut w, "message", ids[0]);
        w.run_steps(8);
        w.state_mut().run("mail.reply", json!({})).unwrap();
        w.run_steps(4);
        assert!(w.state().session.compose.is_some());
        let place = w.state().hit.rect("readingPane", 0).expect("the reply");
        if in_pane {
            let under = w.state().hit.rect("mailList", 0).expect("the list under it");
            assert!((under.width() - list.width()).abs() < 1.0 && place.min.x > under.min.x + 100.0, "{under:?} {place:?}");
        } else {
            assert!(!has(&w, "mailList", 0) && (place.width() - list.width()).abs() < 1.0);
        }
        w.state_mut().execute("compose.discard", json!({"confirmed": true})).unwrap();
        w.run_steps(6);
        assert!(has(&w, "readingPane", 0) && w.state().session.reading() == Some(ids[0]), "the message again");
    }
}

/// Found on a real tab on 2026-12-27: the menu went to the folder, and the reply hid it.
#[test]
fn a_folder_asked_for_while_a_reply_is_written_in_the_lists_place_shows_beside_it() {
    let mut w = spark_window();
    let ids = drawn(&mut w);
    click(&mut w, "message", ids[0]);
    w.run_steps(4);
    w.state_mut().run("mail.reply", json!({})).unwrap();
    w.run_steps(4);
    assert!(!has(&w, "mailList", 0));
    w.state_mut().run("folder.select", json!({"kind": "drafts"})).unwrap();
    w.run_steps(4);
    let (list, reply) = (w.state().hit.rect("mailList", 0).expect("the folder"), w.state().hit.rect("readingPane", 0).expect("the reply"));
    assert!(w.state().session.compose.is_some() && reply.min.x > list.min.x + 100.0, "{list:?} {reply:?}");
    // The next one written has the list's place again.
    w.state_mut().execute("compose.discard", json!({"confirmed": true})).unwrap();
    w.state_mut().run("mail.new", json!({})).unwrap();
    w.run_steps(4);
    assert!(!has(&w, "mailList", 0));
}

/// Found on a phone on 2026-12-27: « Réagir » went out of the window.
#[test]
fn the_buttons_under_a_message_stay_in_a_phones_window() {
    let mut w = spark_window();
    w.set_size(egui::vec2(390.0, 1400.0));
    w.run_steps(4);
    let ids = drawn(&mut w);
    w.state_mut().run("mail.select", json!({"id": ids[0]})).unwrap();
    w.run_steps(6);
    let react = w.state().hit.rect("react", ids[0]).expect("React");
    assert!(react.max.x <= 390.0, "{react:?}");
}

#[test]
fn mail_in_a_hosted_tab_has_no_rows_over_the_list_until_they_are_asked_for() {
    let mut w = spark_window();
    let top = w.state().hit.rect("mailList", 0).unwrap().min.y;
    assert!(top < 12.0, "the list starts at the top: {top}");
    assert!(!has(&w, "searchBox", 0) && !has(&w, "ribbonSearch", 0));
    // The search takes the list's place (search_page.rs), and gives it back.
    let ids = drawn(&mut w);
    click(&mut w, "listSearch", 0);
    assert!(has(&w, "searchBox", 0) && has(&w, "searchBack", 0) && !has(&w, "listViewName", 0) && !has(&w, "message", ids[0]));
    testing::key(&mut w, egui::Key::Escape);
    w.run_steps(4);
    assert!(!has(&w, "searchBox", 0) && has(&w, "listViewName", 0));
    // The menu of the list's name brings the rows back, and « … » where the page draws the menu.
    assert!(!has(&w, "listMore", 0));
    click(&mut w, "listViewName", 0);
    assert!(shows(&w, "Show the Tabs and the Ribbon"));
    testing::key(&mut w, egui::Key::Escape);
    let (mut beside, _, _) = beside_the_pages_menu();
    click(&mut beside, "listMore", 0);
    assert!(shows(&beside, "Show the Tabs and the Ribbon"));
    w.state_mut().run("ui.fullChrome", json!({"value": true})).unwrap();
    w.run_steps(4);
    assert!(has(&w, "searchBox", 0) && has(&w, "ribbonSearch", 0));
    // The calendar goes without them too (light_heads.rs); the desktop keeps them.
    let mut w = spark_window();
    w.state_mut().execute("view.calendar", json!({})).unwrap();
    w.run_steps(4);
    assert!(!has(&w, "ribbonSearch", 0) && has(&w, "calendarNew", 0));
    let (desktop, _, _) = window(false);
    assert!(has(&desktop, "ribbonSearch", 0) && !has(&desktop, "listMore", 0));
}

/// A group of Principal's row drawn alone, `width` wide (a narrow list beside Nora's pane), French: its count's and its chevron's
/// rectangles, and its name's.
fn narrow_group(width: f32, dark: bool, shot: Option<&std::path::Path>) -> (egui::Rect, egui::Rect, egui::Rect) {
    // (The caller holds the language's lock.)
    let (mut w, _, _) = by_kind();
    w.state_mut().execute("ui.language", json!({"language": "fr"})).unwrap();
    let _ = w.state_mut().run("ui.theme", json!({"value": if dark { "dark" } else { "light" }}));
    w.run_steps(3);
    let rows = w.state_mut().session.rows();
    let row = rows.iter().find(|r| r.bundle == Some(mailcraft_model::Stream::Notification)).unwrap().clone();
    let mut app = std::mem::replace(w.state_mut(), crate::MailApp::new(mailcraft_engine::Session::empty(), crate::Services::default()));
    app.hit = Default::default();
    // (Styled again in the new window: its fonts and its theme.)
    app.styled = false;
    app.applied_theme = None;
    let mut h =
        egui_kittest::Harness::builder().with_accessibility_check(false).allow_missing_glyphs().with_size(egui::vec2(width, 60.0)).build_ui_state(
            move |ui, app: &mut crate::MailApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                let t = crate::theme::Tokens::get(&ctx);
                ui.painter().rect_filled(ui.max_rect(), 0.0, t.surface);
                let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 72.0), egui::Sense::hover());
                super::bundle::row(app, ui, &row, rect, false);
            },
            app,
        );
    h.run_steps(3);
    if let Some(path) = shot {
        h.render().expect("drawn").save(path).expect("saved");
    }
    let hit = |kind: &str| h.state().hit.rect(kind, 1).unwrap_or_else(|| panic!("no {kind}"));
    let row_rect = h.state().hit.rect("bundle", 1).unwrap();
    let count = hit("bundleCount");
    let chevron = hit("bundleChevron");
    (count, chevron, row_rect)
}

#[test]
fn a_groups_count_and_chevron_keep_their_room_in_a_narrow_list() {
    let _language = crate::i18n::RestoreLanguage::hold();
    for width in [200.0, 230.0, 300.0, 600.0] {
        let (count, chevron, row) = narrow_group(width, false, None);
        assert!(count.max.x + 2.0 <= chevron.min.x, "{width}: the count {count:?} before the chevron {chevron:?}");
        assert!(chevron.max.x <= row.max.x, "{width}");
    }
}

/// Every state of the list of variant D in French, light and dark, to PNG files in `VARIANT_D_SHOTS`: the Inbox at rest, a row
/// under the pointer, a day's title under the pointer, the view's menu, « Toutes les boîtes », « Afficher les traités » (Nora's bar
/// and what she proposes: nora/ask_bar_tests.rs).
#[test]
#[ignore = "draws to PNG files: VARIANT_D_SHOTS=<folder> cargo test -p mailcraft-ui-egui --lib -- --ignored variant_d_screens"]
fn variant_d_screens_in_french() {
    let Some(dir) = std::env::var_os("VARIANT_D_SHOTS").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).expect("the folder");
    let _language = crate::i18n::RestoreLanguage::hold();
    for dark in [false, true] {
        for screen in [
            "1-boite",
            "2-ligne-survolee",
            "3-jour-survole",
            "4-menu-de-la-vue",
            "5-toutes-les-boites",
            "6-traites-affiches",
            "11-groupes-de-principal",
            "12-groupe-ouvert-traites",
            "13-une-ligne",
            "18-nouveaux-expediteurs",
            "19-groupe-etroit-230",
            "20-volet-superpose-liste",
            "21-volet-superpose-message",
            "22-traite-panneau",
            "23-traites-liste",
            "24-bloquer-domaine",
            "25-accepter-domaine",
            "30-liste",
            "31-page",
            "32-reponse-page",
            "33-reponse-volet",
            "34-menu",
            "35-recherche",
            "36-volet",
            "37-page-etroite",
            "38-menu-message",
        ] {
            if screen.starts_with("19") {
                let name = format!("{screen}-{}.png", if dark { "sombre" } else { "clair" });
                narrow_group(230.0, dark, Some(&dir.join(name)));
                continue;
            }
            let (mut w, _, _) = if screen.starts_with("11") || screen.starts_with("12") {
                let (w, _, _) = by_kind();
                (w, 0, 0)
            } else if screen.starts_with("34") {
                // (« … » stands over the list where the hosting page draws the menu.)
                beside_the_pages_menu()
            } else {
                window(true)
            };
            w.state_mut().execute("ui.language", json!({"language": "fr"})).unwrap();
            let _ = w.state_mut().run("ui.theme", json!({"value": if dark { "dark" } else { "light" }}));
            w.state_mut().ui.sender_images = true;
            w.run_steps(4);
            match screen {
                "2-ligne-survolee" => {
                    let id = drawn(&mut w)[1];
                    hover(&mut w, "message", id);
                }
                "3-jour-survole" => {
                    let rows = w.state_mut().session.rows();
                    let first = rows.iter().position(|r| r.group.is_some()).unwrap_or(0);
                    hover(&mut w, "doneGroup", first as u64);
                }
                "4-menu-de-la-vue" => click(&mut w, "listViewName", 0),
                "5-toutes-les-boites" => click(&mut w, "allInboxes", 0),
                "6-traites-affiches" => {
                    click(&mut w, "allInboxes", 0);
                    let id = drawn(&mut w)[0];
                    hover(&mut w, "message", id);
                    click(&mut w, "doneRound", id);
                    click(&mut w, "listShowDone", 0);
                }
                "12-groupe-ouvert-traites" => {
                    click(&mut w, "bundle", 1);
                    let id = drawn(&mut w)[0];
                    hover(&mut w, "message", id);
                    click(&mut w, "doneRound", id);
                }
                "18-nouveaux-expediteurs" => {
                    click(&mut w, "allInboxes", 0);
                    click(&mut w, "newSenders", 0);
                }
                "20-volet-superpose-liste" => {
                    w.state_mut().execute("view.readingPane", json!({"value": "over"})).unwrap();
                }
                "21-volet-superpose-message" => {
                    w.state_mut().execute("view.readingPane", json!({"value": "over"})).unwrap();
                    w.run_steps(3);
                    let id = drawn(&mut w)[0];
                    click(&mut w, "message", id);
                    w.run_steps(6);
                }
                "22-traite-panneau" => {
                    let id = drawn(&mut w)[0];
                    hover(&mut w, "message", id);
                    click(&mut w, "doneRound", id);
                }
                "23-traites-liste" => {
                    let ids: Vec<Id> = drawn(&mut w).into_iter().take(3).collect();
                    assert!(crate::mail_view::done::mark(w.state_mut(), &ids));
                    w.run_steps(3);
                    click(&mut w, "doneChip", 0);
                }
                "24-bloquer-domaine" => {
                    click(&mut w, "allInboxes", 0);
                    click(&mut w, "newSenderCardBlock", 0);
                }
                "25-accepter-domaine" => {
                    click(&mut w, "allInboxes", 0);
                    click(&mut w, "newSenderCardAccept", 0);
                }
                _ if screen.starts_with('3') && screen.len() > 6 && screen.as_bytes()[1].is_ascii_digit() => {
                    w.set_size(egui::vec2(if screen.contains("etroite") { 720.0 } else { 1280.0 }, 860.0));
                    w.state_mut().ui.reading_in_pane = screen.contains("volet");
                    w.state_mut().execute("view.readingPane", json!({"value": "over"})).unwrap();
                    w.state_mut().execute("mail.select", json!({"ids": []})).unwrap();
                    w.run_steps(4);
                    match screen {
                        "34-menu" => click(&mut w, "listMore", 0),
                        "35-recherche" => click(&mut w, "listSearch", 0),
                        "30-liste" => {}
                        _ => {
                            let id = drawn(&mut w)[0];
                            click(&mut w, "message", id);
                            w.run_steps(8);
                            if screen.contains("menu") {
                                click(&mut w, "readingMore", 0);
                            }
                            if screen.contains("reponse") {
                                w.state_mut().run("mail.reply", json!({})).unwrap();
                            }
                        }
                    }
                }
                "13-une-ligne" => {
                    w.state_mut().execute("view.readingPane", json!({"value": "off"})).unwrap();
                    click(&mut w, "allInboxes", 0);
                }
                _ => {}
            }
            w.run_steps(4);
            let image = w.render().expect("drawn");
            image.save(dir.join(format!("{screen}-{}.png", if dark { "sombre" } else { "clair" }))).expect("saved");
        }
    }
}

/// The window `width` × 900 on the two mailboxes, as a hosting page's tab (`hosted`) or the desktop shows it, Ada's Inbox in view and
/// its first message read.
fn reading_at(width: f32, hosted: bool) -> testing::Window {
    let (mut w, _, _) = window(hosted);
    w.set_size(egui::vec2(width, 900.0));
    w.run_steps(3);
    let first = drawn(&mut w)[0];
    click(&mut w, "message", first);
    w.run_steps(3);
    w
}

/// Whether the Échanges pane stands, and then whether the list, the message and it each keep their room: the list's rows end before
/// the message's room, which keeps what a web message is laid out in, and the pane is inside the window.
fn pane_beside(w: &mut testing::Window, width: f32) -> bool {
    let Some(pane) = w.state().hit.rect("exchangesPane", 0) else { return false };
    let first = drawn(w)[0];
    let row = w.state().hit.rect("message", first).unwrap();
    assert!(pane.max.x <= width + 0.5, "{width}: the pane {pane:?} inside the window");
    assert!(pane.min.x - row.max.x >= crate::exchanges::READING_COMFORT - 1.0, "{width}: the message keeps its room between {row:?} and {pane:?}");
    true
}

#[test]
fn in_a_wide_tab_the_exchanges_open_by_themselves_and_go_when_it_narrows_or_the_person_closes_them() {
    // Only where the list, the message at a comfortable width and the pane all have room: not at 1280 nor 1440 (with the folder
    // pane), at 1920.
    for width in [1280.0, 1440.0] {
        let mut w = reading_at(width, true);
        assert!(!w.state().exchanges.open && !pane_beside(&mut w, width), "{width}: no room for it");
        let read = w.state().session.sel.focus().unwrap();
        assert!(has(&w, "exchangesStrip", read) || has(&w, "exchangesButton", read), "{width}: « Afficher l'historique » is there");
    }
    let mut w = reading_at(1920.0, true);
    assert!(w.state().exchanges.open && pane_beside(&mut w, 1920.0), "open by itself, beside the message");
    // It follows the message read.
    let second = drawn(&mut w)[1];
    click(&mut w, "message", second);
    assert!(w.state().exchanges.open && pane_beside(&mut w, 1920.0));
    // Narrower: it goes, and comes back when the room does.
    w.set_size(egui::vec2(1280.0, 900.0));
    w.run_steps(4);
    assert!(!w.state().exchanges.open);
    w.set_size(egui::vec2(1920.0, 900.0));
    w.run_steps(4);
    assert!(w.state().exchanges.open);
    // Closed by the person: closed it stays, at any width and after any message, until they open it again.
    w.state_mut().run("ui.exchanges", json!({"open": false})).unwrap();
    w.run_steps(3);
    assert!(!w.state().exchanges.open && w.state().ui.exchanges_declined, "the choice is kept with the settings");
    let first = drawn(&mut w)[0];
    click(&mut w, "message", first);
    assert!(!w.state().exchanges.open);
    let prefs = w.state().prefs();
    assert!(prefs.exchanges_declined, "kept between visits");
    w.state_mut().run("ui.exchanges", json!({"open": true})).unwrap();
    w.run_steps(3);
    assert!(w.state().exchanges.open && !w.state().ui.exchanges_declined);
    // Nothing read: an open pane of its own goes.
    w.state_mut().run("ui.exchanges", json!({"open": false})).unwrap();
    w.state_mut().ui.exchanges_declined = false;
    w.run_steps(3);
    assert!(w.state().exchanges.open, "open by itself again");
    w.state_mut().execute("mail.select", json!({"ids": []})).unwrap();
    w.run_steps(3);
    assert!(!w.state().exchanges.open, "nothing read");
    // The desktop keeps it closed until it is asked for.
    let w = reading_at(1920.0, false);
    assert!(!w.state().exchanges.open);
}

#[test]
fn in_a_hosting_pages_tab_every_row_has_its_round_clear_of_its_one_mark() {
    for hosted in [true, false] {
        let (mut w, _, _) = window(hosted);
        let rows = drawn(&mut w);
        assert!(!rows.is_empty());
        for id in &rows {
            let round = w.state().hit.rect("messageRound", *id);
            assert_eq!(round.is_some(), hosted, "{id}: a round in a hosting page's tab only (the desktop keeps upstream's switch)");
        }
        if !hosted {
            continue;
        }
        // The unread dot, and the round of « Traité » under the pointer, stand in the lead column, clear of it.
        let unread = rows.iter().copied().find(|id| has(&w, "messageDot", *id)).expect("an unread row");
        let round = w.state().hit.rect("messageRound", unread).unwrap();
        assert!(w.state().hit.rect("messageDot", unread).unwrap().max.x < round.min.x);
        hover(&mut w, "message", unread);
        let done = w.state().hit.rect("doneRound", unread).expect("« Traité » under the pointer");
        assert!(done.max.x <= round.min.x, "{done:?} clear of {round:?}");
        assert!(w.state().hit.rect("messageSender", unread).unwrap().min.x >= round.max.x, "the sender after it");
    }
}

/// A logo for the captures: a red square with a white bar, as a PNG.
fn logo() -> Vec<u8> {
    let mut image = image::RgbaImage::from_pixel(64, 64, image::Rgba([0xD0, 0x47, 0x3A, 255]));
    for x in 14..50 {
        for y in 28..36 {
            image.put_pixel(x, y, image::Rgba([255, 255, 255, 255]));
        }
    }
    let mut out = std::io::Cursor::new(Vec::new());
    image.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

/// The four changes of the batch in French, light and dark, to PNG files in `NEOMAIL_BATCH_SHOTS`: the groups at the foot of their
/// day, the rounds of a hosting page's tab (initials, a known sender's logo), the Échanges pane by itself at 1920 and not at 1440.
#[test]
#[ignore = "draws to PNG files: NEOMAIL_BATCH_SHOTS=<folder> cargo test -p mailcraft-ui-egui --lib -- --ignored batch_screens"]
fn batch_screens_in_french() {
    let Some(dir) = std::env::var_os("NEOMAIL_BATCH_SHOTS").map(std::path::PathBuf::from) else { return };
    let _language = crate::i18n::RestoreLanguage::hold();
    for dark in [false, true] {
        for screen in ["a-groupes-en-bas-du-jour", "b-ronds-et-logo", "c-echanges-1920", "d-echanges-1440", "e-echanges-1280"] {
            let mut w = match screen {
                "a-groupes-en-bas-du-jour" => by_kind_dated().0,
                "c-echanges-1920" => reading_at(1920.0, true),
                "d-echanges-1440" => reading_at(1440.0, true),
                "e-echanges-1280" => reading_at(1280.0, true),
                _ => window(true).0,
            };
            w.state_mut().execute("ui.language", json!({"language": "fr"})).unwrap();
            let _ = w.state_mut().run("ui.theme", json!({"value": if dark { "dark" } else { "light" }}));
            if screen == "b-ronds-et-logo" {
                // A sender the person knows, whose domain's site has an icon: the server's answer, here at once.
                let contact = mailcraft_model::Contact {
                    display_name: "Service Exemple".into(),
                    emails: vec![mailcraft_model::Labeled::new("work", "support@service.example")],
                    ..Default::default()
                };
                w.state_mut().session.mailbox.add_contact(contact);
                w.state_mut().session.mailbox_changed();
                w.state_mut().services.sender_images = Some(Box::new(|domain: String, _| {
                    let (tx, rx) = std::sync::mpsc::channel();
                    let _ = tx.send(if domain == "service.example" { Ok(logo()) } else { Err("none".into()) });
                    rx
                }));
                click(&mut w, "allInboxes", 0);
            }
            w.run_steps(8);
            let image = w.render().expect("drawn");
            image.save(dir.join(format!("{screen}-{}.png", if dark { "sombre" } else { "clair" }))).expect("saved");
        }
    }
}

/// What a row of the list shows at its left: its round (none in a narrow list), its sender's name, its one mark (the unread dot) and,
/// under the pointer, the round of « Traité »; and the row.
struct Left {
    row: egui::Rect,
    round: Option<egui::Rect>,
    sender: egui::Rect,
    dot: Option<egui::Rect>,
    /// The ring of its mailbox's colour round the round, or the stripe down its left edge where there is none.
    stripe: Option<egui::Rect>,
    done: Option<egui::Rect>,
}

/// The list of a hosting page's tab drawn alone, `width` wide (its rows of two lines), French: Ada's Inbox (« Toutes les boîtes »
/// where `all`), with unread mail from « Ventes » and from a long name at its top; those two rows' left (`Left`), « Traité » with the
/// pointer over each.
fn narrow_list(width: f32, dark: bool, all: bool, shot: Option<&std::path::Path>) -> Vec<Left> {
    let (mut w, _, _) = window(true);
    if all {
        click(&mut w, "allInboxes", 0);
    }
    let rows = w.state_mut().session.rows();
    let mb = &w.state().session.mailbox;
    let mut ids: Vec<Id> = rows.iter().filter(|r| r.bundle.is_none() && !mb.message(r.id).unwrap().pinned).map(|r| r.id).collect();
    ids.truncate(2);
    let now = testing::now();
    for (i, (id, (name, address))) in ids
        .iter()
        .zip([("Ventes", "ventes@shop.example"), ("Ventes et administration des ventes internationales", "admin@ventes.example")])
        .enumerate()
    {
        let m = w.state_mut().session.mailbox.message_mut(*id).unwrap();
        m.from = Address::new(name, address);
        m.read = false;
        m.subject = "Question sur la commande".into();
        m.date = now - 60 - i as i64 * 60;
        m.received = m.date;
    }
    // Everyone who wrote is known: this measures the rows' left, and « Nouveaux expéditeurs » would stand over them (its card is as
    // tall as a few rows in a window 420 high).
    let senders: std::collections::BTreeSet<(String, String)> =
        w.state().session.mailbox.messages.values().map(|m| (m.from.name.clone(), m.from.email.clone())).collect();
    for (name, address) in senders {
        let contact =
            mailcraft_model::Contact { display_name: name, emails: vec![mailcraft_model::Labeled::new("work", address)], ..Default::default() };
        w.state_mut().session.mailbox.add_contact(contact);
    }
    w.state_mut().session.mailbox_changed();
    w.state_mut().execute("ui.language", json!({"language": "fr"})).unwrap();
    let _ = w.state_mut().run("ui.theme", json!({"value": if dark { "dark" } else { "light" }}));
    w.run_steps(3);
    let mut app = std::mem::replace(w.state_mut(), crate::MailApp::new(mailcraft_engine::Session::empty(), crate::Services::default()));
    app.hit = Default::default();
    // (Styled again in the new window: its fonts and its theme. With the scroll bar's lane, as Linux and Windows have it: the same
    // rows on every system.)
    app.styled = false;
    app.applied_theme = None;
    app.overlay_scroll_bars = false;
    let mut h = egui_kittest::Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size(egui::vec2(width, 420.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, app: &mut crate::MailApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.hit.clear();
                let t = crate::theme::Tokens::get(&ctx);
                ui.painter().rect_filled(ui.max_rect(), 0.0, t.surface);
                super::list(app, ui);
            },
            app,
        );
    h.run_steps(4);
    if let Some(path) = shot {
        h.render().expect("drawn").save(path).expect("saved");
    }
    // (All but « Traité » before the pointer is over a row: its dot turns into that round, and its quick actions take its right.)
    let mut left: Vec<Left> = ids
        .iter()
        .map(|id| {
            let hit = |kind: &str| h.state().hit.rect(kind, *id);
            let row = hit("message").unwrap_or_else(|| panic!("{width}: row {id}"));
            Left {
                row,
                round: hit("messageRound"),
                sender: hit("messageSender").unwrap(),
                dot: hit("messageDot"),
                stripe: hit("messageAccountColor"),
                done: None,
            }
        })
        .collect();
    for (id, l) in ids.iter().zip(&mut left) {
        h.hover_at(l.row.center());
        h.run_steps(4);
        l.done = h.state().hit.rect("doneRound", *id);
    }
    left
}

#[test]
fn in_a_narrow_list_the_round_gives_its_room_back_to_the_name_and_the_one_mark_stays() {
    let _language = crate::i18n::RestoreLanguage::hold();
    for width in [220.0, 260.0, 320.0] {
        let rows = narrow_list(width, false, false, None);
        for (i, r) in rows.iter().enumerate() {
            let lead = r.row.min.x + super::done::D_LEAD;
            // The one mark: the unread dot, and under the pointer the round of « Traité », in the lead column at every width.
            assert!(r.dot.is_some_and(|d| d.max.x <= lead + 0.5), "{width} {i}: the unread dot in the lead column: {:?}", r.dot);
            assert!(r.done.is_some_and(|d| d.max.x <= lead + 0.5), "{width} {i}: « Traité » in the lead column: {:?}", r.done);
            match r.round {
                // A list about 300 wide and more: the round, after the lead column, the name after it.
                Some(round) => {
                    assert!(width >= 300.0, "{width} {i}: no round in a list this narrow");
                    assert!(round.min.x >= lead - 0.5 && r.sender.min.x >= round.max.x, "{width} {i}: {round:?} {:?}", r.sender);
                }
                // Narrower: the name starts where the round would have.
                None => {
                    assert!(width < 300.0, "{width} {i}: the round where there is room for it");
                    assert!((r.sender.min.x - lead).abs() < 1.0, "{width} {i}: the name at once after the lead column: {:?}", r.sender);
                }
            }
        }
        // More than a first letter of « Ventes » and of the long name.
        assert!(rows[0].sender.width() >= 30.0, "{width}: « Ventes » {:?}", rows[0].sender);
        assert!(rows[1].sender.width() >= 30.0, "{width}: the long name {:?}", rows[1].sender);
        // In « Toutes les boîtes », the mailbox's colour: a ring round the round, else the stripe down the row's left edge.
        for r in narrow_list(width, false, true, None) {
            let stripe = r.stripe.expect("its mailbox's colour");
            match r.round {
                Some(round) => assert!(stripe.contains(round.center()), "{width}: the ring {stripe:?} round {round:?}"),
                None => assert!(stripe.width() <= 4.0 && (stripe.min.x - r.row.min.x).abs() < 2.0, "{width}: the stripe {stripe:?}"),
            }
        }
    }
}

/// The narrow list at 220 and at 320, French, light and dark, to PNG files in `NEOMAIL_BATCH_SHOTS`.
#[test]
#[ignore = "draws to PNG files: NEOMAIL_BATCH_SHOTS=<folder> cargo test -p mailcraft-ui-egui --lib -- --ignored narrow_list_screens"]
fn narrow_list_screens_in_french() {
    let Some(dir) = std::env::var_os("NEOMAIL_BATCH_SHOTS").map(std::path::PathBuf::from) else { return };
    let _language = crate::i18n::RestoreLanguage::hold();
    for dark in [false, true] {
        for width in [220.0, 260.0, 320.0] {
            let name = format!("g-liste-{width}-{}.png", if dark { "sombre" } else { "clair" });
            narrow_list(width, dark, false, Some(&dir.join(name)));
        }
    }
}

/// Where neither a preview nor the ribbon's tab Attachments follows it, a click on an attachment says what can be done with it:
/// the head of a message read as a page gets the pointer, though it scrolls with the body.
#[test]
fn a_click_on_an_attachment_opens_its_menu() {
    let mut w = spark_window();
    let files = |app: &crate::MailApp, id: Id| app.session.mailbox.message(id).and_then(|m| m.attachments.iter().position(|a| !a.inline));
    let id = drawn(&mut w).into_iter().find(|id| files(w.state(), *id).is_some()).expect("a message with a file");
    let index = files(w.state(), id).unwrap();
    w.state_mut().run("mail.select", json!({"id": id})).unwrap();
    w.run_steps(6);
    assert!(w.query_all_by_label_contains("Save As").next().is_none());
    click(&mut w, "attachment", crate::reading::attachment_key(id, index));
    w.run_steps(3);
    assert!(w.query_all_by_label_contains("Save As").next().is_some(), "its menu");
    // Again: it goes.
    click(&mut w, "attachment", crate::reading::attachment_key(id, index));
    w.run_steps(3);
    assert!(w.query_all_by_label_contains("Save As").next().is_none());
}
