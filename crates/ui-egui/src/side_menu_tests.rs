// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the tests of the one menu at the left (side_menu.rs).
//! The menu through real frames, in a window whose hosting page has no menu: one menu in place of the module bar, the folder pane and
//! the rows over the list, in every module; each entry shows every mailbox's mail, and its mailboxes a chevron away; what the folder
//! pane did is still done from it (drops, its menus, the order of the mailboxes); hidden, its icons stay. The web desk, which draws
//! the folders in its own menu, has none of it, nor has the program that keeps its mail. And (`--ignored`, with
//! `SIDE_MENU_SHOTS=<folder>`) the window in French, light and dark, to PNG files.

use egui::{PointerButton, vec2};
use mailcraft_model::{FlagStatus, Mailbox, Message, Rgb};

use super::*;
use crate::people_view::testing;

const ADA: &str = "ada@example.org";
const TEAM: &str = "team@example.org";
const CLUB: &str = "club@example.org";

/// The sample's mailbox as a server's (ada@), and two more of the person's: team@ with mail in its Inbox and folders of its own,
/// club@ with nothing yet.
fn mailbox(boxes: usize) -> (Mailbox, Vec<Id>) {
    let mut mb = mailcraft_engine::sample::mailbox(testing::now(), 0);
    let ada = mb.accounts[0].id;
    let first = &mut mb.accounts[0];
    (first.kind, first.email, first.name, first.color) = (mailcraft_model::AccountKind::Jmap, ADA.into(), ADA.into(), Some(Rgb(0x3A, 0x7B, 0xD0)));
    let mut all = vec![ada];
    for (email, color) in [(TEAM, Rgb(0xE0, 0x91, 0x3A)), (CLUB, Rgb(0x4C, 0xA3, 0x5B))].into_iter().take(boxes - 1) {
        let account =
            Account { kind: mailcraft_model::AccountKind::Jmap, email: email.into(), name: email.into(), color: Some(color), ..Default::default() };
        all.push(mb.add_account(account));
    }
    if let Some(team) = all.get(1).copied() {
        let inbox = mb.folder_of_kind(team, FolderKind::Inbox).unwrap();
        let clients = mb.add_folder(team, None, "Chantiers").unwrap();
        mb.add_folder(team, Some(clients), "Toitures").unwrap();
        let now = testing::now();
        for (i, (subject, flag)) in [("Devis pour la toiture", FlagStatus::Flagged), ("Réunion de jeudi", FlagStatus::None)].into_iter().enumerate()
        {
            let when = now - 1_200 - 2_400 * i as i64;
            let from = mailcraft_model::Address::new("Atelier Nord", "atelier@nord.example");
            mb.add_message(Message { folder: inbox, from, subject: subject.into(), date: when, received: when, flag, ..Default::default() }).unwrap();
        }
    }
    (mb, all)
}

fn window(boxes: usize) -> (testing::Window, Vec<Id>) {
    let (mb, accounts) = mailbox(boxes);
    let mut w = testing::window_on(mb, "view.mail");
    w.state_mut().session.keeps_local = false;
    // (As the page's mailboxes are once read: what is flagged is pinned.)
    mailcraft_engine::gathered::pins_as_flags(&mut w.state_mut().session.mailbox);
    w.state_mut().execute("ui.dismissReminder", json!({"all": true})).unwrap();
    w.state_mut().execute("view.readingPane", json!({"value": "over"})).unwrap();
    w.state_mut().execute("folder.select", json!({"kind": "inbox", "account": accounts[0]})).unwrap();
    w.set_size(vec2(1180.0, 800.0));
    w.run_steps(4);
    (w, accounts)
}

fn has(w: &testing::Window, kind: &str, id: u64) -> bool {
    w.state().hit.rect(kind, id).is_some()
}

fn click(w: &mut testing::Window, kind: &str, id: u64) {
    let pos = w.state().hit.rect(kind, id).unwrap_or_else(|| panic!("no {kind} {id} in the window")).center();
    testing::click(w, pos, PointerButton::Primary, 1);
    w.run_steps(3);
}

fn kind_hit(kind: FolderKind) -> u64 {
    FolderKind::STANDARD.iter().position(|k| *k == kind).unwrap() as u64
}

fn folder_of(w: &testing::Window, account: Id, kind: FolderKind) -> Id {
    w.state().session.mailbox.folder_of_kind(account, kind).unwrap()
}

/// Drag from the middle of one thing to another's, as a person does.
fn drag(w: &mut testing::Window, from: (&str, u64), to: (&str, u64)) {
    let at = |w: &testing::Window, (kind, id): (&str, u64)| w.state().hit.rect(kind, id).unwrap_or_else(|| panic!("no {kind} {id}")).center();
    let (start, end) = (at(w, from), at(w, to));
    w.input_mut().events.push(egui::Event::PointerMoved(start));
    w.input_mut().events.push(egui::Event::PointerButton {
        pos: start,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Default::default(),
    });
    w.run_steps(1);
    for i in 1..=6 {
        w.input_mut().events.push(egui::Event::PointerMoved(start.lerp(end, i as f32 / 6.0)));
        w.run_steps(1);
    }
    w.input_mut().events.push(egui::Event::PointerButton { pos: end, button: PointerButton::Primary, pressed: false, modifiers: Default::default() });
    w.run_steps(3);
}

#[test]
fn one_menu_in_place_of_the_bar_of_modules_the_folder_pane_and_the_rows_over_the_list_in_every_module() {
    let (mut w, _) = window(3);
    for module in ["view.mail", "view.calendar", "view.people"] {
        w.state_mut().run(module, json!({})).unwrap();
        w.run_steps(3);
        let menu = w.state().hit.rect("sideMenu", 0).unwrap_or_else(|| panic!("{module}: the menu"));
        // (The window of the tests has a margin of 8 round it.)
        assert_eq!((menu.min.x, menu.min.y, menu.max.y), (8.0, 8.0, 792.0), "{module}: down the whole of the left side");
        for entry in [("allInboxes", 0), ("gathered", Gathered::Flagged as u64), ("sideSettings", 0)] {
            assert!(has(&w, entry.0, entry.1), "{module}: {entry:?}");
        }
        assert!(!has(&w, "folderPane", 0), "{module}");
    }
    // The menu alone chooses the module, and the mail comes back from any.
    click(&mut w, "allInboxes", 0);
    assert!(w.state().session.view.module == Module::Mail && w.state().session.all_inboxes().is_some());
    // The web desk draws its own, and the program that keeps its mail has upstream's.
    w.state_mut().session.keeps_local = true;
    w.run_steps(3);
    assert!(!has(&w, "sideMenu", 0) && has(&w, "folderPane", 0));
}

#[test]
fn an_entry_lists_every_mailboxs_mail_and_its_chevron_each_mailboxs_own() {
    let (mut w, accounts) = window(3);
    // The Inbox shows its mailboxes; the others are folded until they are asked for.
    for a in &accounts {
        assert!(has(&w, "folder", folder_of(&w, *a, FolderKind::Inbox)));
        assert!(!has(&w, "folder", folder_of(&w, *a, FolderKind::Sent)));
    }
    click(&mut w, "unifiedFolder", kind_hit(FolderKind::Sent));
    assert_eq!(unified::of(&w.state().session), Some(FolderKind::Sent));
    click(&mut w, "sideFold", opened_kind(FolderKind::Sent));
    let teams = folder_of(&w, accounts[1], FolderKind::Sent);
    click(&mut w, "folder", teams);
    assert!(unified::of(&w.state().session).is_none() && w.state().session.view.folder == teams);
    // The Inbox folds too, and stays folded.
    click(&mut w, "sideFold", INBOXES);
    assert!(!has(&w, "folder", folder_of(&w, accounts[1], FolderKind::Inbox)));
    let kept = w.state().prefs();
    assert!(kept.collapsed_folders.contains(&INBOXES) && kept.collapsed_folders.contains(&opened_kind(FolderKind::Sent)));
    // What is flagged, wherever it is.
    click(&mut w, "gathered", Gathered::Flagged as u64);
    assert_eq!(w.state().session.gathered(), Some(Gathered::Flagged));
    let rows = w.state_mut().session.rows();
    let flagged = rows.iter().filter_map(|r| w.state().session.mailbox.message(r.id)).all(|m| m.flag == FlagStatus::Flagged);
    assert!(!rows.is_empty() && flagged);
}

#[test]
fn with_one_mailbox_an_entry_is_its_folder_and_the_persons_folders_are_right_there() {
    let (mut w, accounts) = window(1);
    let inbox = folder_of(&w, accounts[0], FolderKind::Inbox);
    assert!(!has(&w, "allInboxes", 0) && has(&w, "folder", inbox));
    let sent = folder_of(&w, accounts[0], FolderKind::Sent);
    click(&mut w, "folder", sent);
    assert_eq!(w.state().session.view.folder, sent);
    let own = w.state().session.mailbox.folders.iter().find(|f| f.kind == FolderKind::Custom && f.parent.is_none()).map(|f| f.id);
    if let Some(own) = own {
        assert!(has(&w, "folder", own) && !has(&w, "folderHeading", accounts[0]));
    }
}

#[test]
fn a_mailboxs_own_folders_are_under_its_name_in_dossiers_with_what_is_under_them() {
    let (mut w, accounts) = window(3);
    let named = |w: &testing::Window, name: &str| w.state().session.mailbox.folders.iter().find(|f| f.name == name).unwrap().id;
    let (works, roofs) = (named(&w, "Chantiers"), named(&w, "Toitures"));
    assert!(has(&w, "folderHeading", accounts[1]) && !has(&w, "folder", works));
    // (A mailbox without a folder of its own has nothing there.)
    assert!(!has(&w, "folderHeading", accounts[2]));
    click(&mut w, "folderHeading", accounts[1]);
    assert!(has(&w, "folder", works) && has(&w, "folder", roofs));
    click(&mut w, "sideFold", works);
    assert!(!has(&w, "folder", roofs));
    // « + » makes a folder of the mailbox in view.
    click(&mut w, "sideNewFolder", 0);
    assert!(matches!(w.state().dialog, Some(crate::dialogs::Dialog::Folder { .. })));
}

#[test]
fn messages_dropped_on_an_entry_go_to_their_own_mailboxs_folder_and_the_mailboxes_change_places() {
    let (mut w, accounts) = window(3);
    let inbox = folder_of(&w, accounts[1], FolderKind::Inbox);
    click(&mut w, "folder", inbox);
    let id = w.state_mut().session.rows()[0].id;
    drag(&mut w, ("message", id), ("unifiedFolder", kind_hit(FolderKind::Deleted)));
    assert_eq!(w.state().session.mailbox.message(id).unwrap().folder, folder_of(&w, accounts[1], FolderKind::Deleted));
    // The last of the three over the first's upper half.
    let first = w.state().hit.rect("sideMailbox", accounts[0]).unwrap();
    assert!(first.is_positive());
    drag(&mut w, ("sideMailbox", accounts[2]), ("sideMailbox", accounts[0]));
    let order: Vec<Id> = w.state().session.mailbox.accounts_in_order().iter().map(|a| a.id).collect();
    assert_ne!(order, accounts, "in another order");
}

#[test]
fn hidden_it_leaves_its_icons_and_comes_back_and_a_narrow_window_has_them_too() {
    let (mut w, _) = window(3);
    let wide = w.state().hit.rect("sideMenu", 0).unwrap().width();
    click(&mut w, "folderPaneHide", 0);
    assert_eq!(w.state().hit.rect("sideMenu", 0).unwrap().width(), STRIP);
    click(&mut w, "unifiedFolder", kind_hit(FolderKind::Sent));
    assert_eq!(unified::of(&w.state().session), Some(FolderKind::Sent));
    click(&mut w, "folderPaneShow", 0);
    assert_eq!(w.state().hit.rect("sideMenu", 0).unwrap().width(), wide);
    w.set_size(vec2(520.0, 800.0));
    w.run_steps(3);
    assert_eq!(w.state().hit.rect("sideMenu", 0).unwrap().width(), STRIP);
}

/// The window as Neodesk has it, with Nora, Synk and its three buttons at the top left, in French, light and dark.
#[test]
#[ignore = "draws to PNG files: SIDE_MENU_SHOTS=<folder> cargo test -p mailcraft-ui-egui --lib -- --ignored side_menu_screens"]
fn side_menu_screens_in_french() {
    let Some(dir) = std::env::var_os("SIDE_MENU_SHOTS").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).expect("the folder");
    let _language = crate::i18n::RestoreLanguage::hold();
    let wanted = std::env::var("SIDE_MENU_ONLY").unwrap_or_default();
    for dark in [true, false] {
        for screen in [
            "40-boite",
            "41-toutes",
            "42-message",
            "43-replie",
            "44-depliee",
            "45-calendrier",
            "46-contacts",
            "47-une-boite",
            "48-nora",
            "49-suivis",
            "50-notes",
            "51-recherche",
            "52-trouves",
            "53-ecrire",
            "54-repondre",
            "55-reglages",
        ] {
            if !wanted.is_empty() && !wanted.split(',').any(|w| screen.starts_with(w)) {
                continue;
            }
            let (mut w, accounts) = window(if screen.starts_with("47") { 1 } else { 3 });
            let app = w.state_mut();
            crate::nora::testing::host(app, &[(ADA, "Ada"), (TEAM, "Team"), (CLUB, "Club")]);
            let synk = json!({"id": "synk", "title": "Synk", "icon": "chatSynk"});
            app.services.modules = Some(crate::host_modules::Modules::new(&[synk], Box::new(|_| {})));
            app.services.window = crate::host_window::HostWindow::new(&json!({"width": 72, "height": 38}), Box::new(|_| {}));
            app.execute("ui.language", json!({"language": "fr"})).unwrap();
            let _ = app.run("ui.theme", json!({"value": if dark { "dark" } else { "light" }}));
            app.ui.sender_images = true;
            app.execute("mail.select", json!({"ids": []})).unwrap();
            w.run_steps(4);
            match &screen[..2] {
                "41" => click(&mut w, "allInboxes", 0),
                "42" => {
                    click(&mut w, "allInboxes", 0);
                    let id = w.state_mut().session.rows()[0].id;
                    click(&mut w, "message", id);
                }
                "43" => click(&mut w, "folderPaneHide", 0),
                "44" => {
                    click(&mut w, "sideFold", opened_kind(FolderKind::Sent));
                    click(&mut w, "folderHeading", accounts[1]);
                }
                "45" => w.state_mut().run("view.calendar", json!({})).map(|_| ()).unwrap(),
                "46" => w.state_mut().run("view.people", json!({})).map(|_| ()).unwrap(),
                "48" => {
                    click(&mut w, "allInboxes", 0);
                    click(&mut w, "sideNora", 0);
                }
                "49" => click(&mut w, "gathered", Gathered::Flagged as u64),
                "51" | "52" => {
                    for query in ["is:unread", "from:priya atlas", "has:attachment"] {
                        w.state_mut().execute("view.recentSearches", json!({"remember": query})).unwrap();
                    }
                    click(&mut w, "allInboxes", 0);
                    click(&mut w, "listSearch", 0);
                    if screen.starts_with("52") {
                        click(&mut w, "searchRecent", 1);
                    }
                }
                "50" => {
                    let _ = w.state_mut().run("view.notes", json!({}));
                }
                "53" => w.state_mut().run("mail.new", json!({"account": accounts[0]})).map(|_| ()).unwrap(),
                "54" => {
                    click(&mut w, "allInboxes", 0);
                    let app = w.state_mut();
                    let id = app.session.rows()[0].id;
                    app.run("mail.reply", json!({"id": id})).unwrap();
                    app.run("ui.composeFormat", json!({"value": true})).unwrap();
                }
                "55" => w.state_mut().run("ui.backstage", json!({"value": true, "page": "options"})).map(|_| ()).unwrap(),
                _ => {}
            }
            w.run_steps(8);
            let image = w.render().expect("drawn");
            image.save(dir.join(format!("{screen}-{}.png", if dark { "sombre" } else { "clair" }))).expect("saved");
        }
    }
}
