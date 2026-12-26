// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent)
//! Insert Picture of File › Signatures where the picker gives the file and not its path (the browser), and a file dropped on that
//! page there: into the signature open, as in the desktop window, and what is refused is said on the page.

use std::sync::{Arc, Mutex};

use mailcraft_engine::Session;
use serde_json::json;

use super::drain_inbox;
use crate::{Delivered, MailApp, Services, Unread};

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;

fn logo() -> Vec<u8> {
    use image::ImageEncoder as _;
    let rgb: Vec<u8> = (0..60 * 20).flat_map(|i: u32| [(i % 251) as u8, 90, 160]).collect();
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out).write_image(&rgb, 60, 20, image::ExtendedColorType::Rgb8).unwrap();
    out
}

/// What the picker was asked for.
type Asked = Arc<Mutex<Vec<(String, Option<u64>)>>>;

/// File › Signatures with "Standard" open, in a window whose picker answers later, as the browser's; a message is written behind it.
fn page() -> (MailApp, Asked) {
    let asked = Asked::default();
    let seen = asked.clone();
    let services = Services {
        open_async: Some(Box::new(move |purpose, asking| seen.lock().unwrap().push((purpose.to_string(), asking)))),
        picked: Some(Default::default()),
        inbox: Some(Default::default()),
        ..Services::default()
    };
    let mut app = MailApp::new(Session::at(mailcraft_engine::sample::mailbox(NOW, 0), NOW, 0), services);
    app.autosave = false;
    app.execute("mail.new", json!({})).unwrap();
    app.execute("ui.backstage", json!({"value": true, "page": "signatures"})).unwrap();
    app.execute("signature.open", json!({"name": "Standard"})).unwrap();
    app.signatures_shown = true;
    (app, asked)
}

fn deliver(app: &mut MailApp, picked: bool, file: Delivered) {
    let inbox = if picked { &app.services.picked } else { &app.services.inbox };
    inbox.as_ref().unwrap().lock().unwrap().push(file);
    drain_inbox(app);
}

fn pictures(app: &MailApp) -> usize {
    app.session.signature_edit.as_ref().unwrap().body.text().pictures().len()
}

/// Red on 26.12.2026: the file went to Import, which takes no picture; the signature had none and nothing was said.
#[test]
fn a_picture_picked_in_the_browser_goes_into_the_signature() {
    let (mut app, asked) = page();
    app.run("signature.picture.add", json!({})).unwrap();
    let (purpose, asking) = asked.lock().unwrap().pop().unwrap();
    deliver(&mut app, true, Delivered::picked("logo.png".into(), logo(), &purpose, asking, 1));
    assert_eq!(pictures(&app), 1);
    let edit = app.session.signature_edit.as_ref().unwrap();
    assert_eq!((edit.dirty, edit.signature.pictures()[0].name.as_str()), (true, "logo.png"));
    assert!(app.ui.backstage, "File stays open on the signature");
    assert_eq!(app.signature_note, None);
    assert!(app.session.compose.as_ref().unwrap().attachments.is_empty());
}

#[test]
fn a_file_the_signature_wont_take_is_said_on_its_page() {
    let (mut app, _) = page();
    let what = |app: &MailApp| app.signature_note.clone().filter(|n| n.error).map(|n| n.text).unwrap_or_default();
    deliver(&mut app, true, Delivered::picked("logo.svg".into(), b"<svg/>".to_vec(), "picture", None, 1));
    assert!(what(&app).contains("PNG, JPEG or GIF"), "{:?}", app.signature_note);
    deliver(&mut app, true, Delivered::unread("logo.png".into(), Unread::Failed("gone".into()), "picture", None, 2));
    assert!(what(&app).contains("logo.png") && what(&app).contains("gone"), "{:?}", app.signature_note);
    assert!(app.ui.backstage && pictures(&app) == 0);
}

/// Red on 26.12.2026: it was attached to the message written behind File, or went to Import.
#[test]
fn a_picture_dropped_on_the_signatures_page_goes_into_the_signature() {
    let (mut app, _) = page();
    deliver(&mut app, false, Delivered::dropped("logo.png".into(), logo()));
    assert_eq!(pictures(&app), 1);
    assert!(app.ui.backstage && app.session.compose.as_ref().unwrap().attachments.is_empty());
    // Elsewhere it goes where it went.
    app.signatures_shown = false;
    app.execute("signature.close", json!({"discard": true})).unwrap();
    app.ui.backstage = false;
    deliver(&mut app, false, Delivered::dropped("logo.png".into(), logo()));
    let message = app.session.compose.as_ref().unwrap();
    assert!(message.attachments.len() + message.body.text().pictures().len() == 1);
}
