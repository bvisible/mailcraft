// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): a signature saved by itself while it is typed.

#![allow(clippy::unwrap_used)]

use serde_json::{Value, json};

use crate::Session;

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.run(id, &params).unwrap()
}

/// A session with "Work" ("Avery Quinn") open in File › Signatures, the caret at its end, made after another step of the history.
fn editing() -> Session {
    let mut s = Session::at(crate::sample::mailbox(NOW, 0), NOW, 0);
    run(&mut s, "signature.set", json!({"name": "Work", "text": "Avery Quinn"}));
    run(&mut s, "signature.open", json!({"name": "Work"}));
    run(&mut s, "compose.select", json!({"from": 11}));
    s
}

fn kept(s: &Session) -> String {
    s.mailbox.signature("Work").unwrap().plain()
}

fn typed(s: &Session) -> String {
    s.signature_edit.as_ref().unwrap().body.text().to_plain()
}

#[test]
fn what_is_typed_in_turns_is_one_step_to_undo() {
    let mut s = editing();
    run(&mut s, "compose.type", json!({"text": ", Lumen"}));
    let step = s.save_signature_alone(false).unwrap();
    assert_eq!(kept(&s), "Avery Quinn, Lumen");
    run(&mut s, "compose.type", json!({"text": " Studio"}));
    assert_eq!(s.undo_steps_moved(), step, "typing moves nothing in the history");
    s.save_signature_alone(true).unwrap();
    assert_eq!(kept(&s), "Avery Quinn, Lumen Studio");
    // Open as it was, with the undo of its text.
    let open = s.signature_edit.as_ref().unwrap();
    assert!(!open.dirty);
    run(&mut s, "compose.undo", json!({}));
    assert_ne!(typed(&s), "Avery Quinn, Lumen Studio");
    run(&mut s, "signature.close", json!({"discard": true}));
    // One Undo takes back both.
    assert_eq!(s.undo_label(), Some("Save Signature"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(kept(&s), "Avery Quinn");
    assert_ne!(s.undo_label(), Some("Save Signature"));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(kept(&s), "Avery Quinn, Lumen Studio");
}

#[test]
fn a_save_that_goes_on_from_none_is_a_step_of_its_own() {
    let mut s = editing();
    for text in ["!", "?"] {
        run(&mut s, "compose.type", json!({"text": text}));
        s.save_signature_alone(false).unwrap();
    }
    run(&mut s, "signature.close", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(kept(&s), "Avery Quinn!");
}

/// Save lets go of a picture the text no longer holds: done by itself, a moment after the picture was deleted by mistake, that
/// would leave its place empty once the deletion is undone.
#[test]
fn a_picture_deleted_and_brought_back_after_a_save_by_itself_is_whole() {
    let mut s = editing();
    let png = mailcraft_charset::base64::STANDARD.encode(b"\x89PNG\r\n\x1a\nIHDR....");
    run(&mut s, "signature.picture.add", json!({"data": png, "file": "logo.png", "at": 0}));
    let step = s.save_signature_alone(false).unwrap();
    assert_eq!(s.mailbox.signature("Work").unwrap().pictures().len(), 1);
    run(&mut s, "compose.delete", json!({"from": 0, "to": 1}));
    s.save_signature_alone(s.undo_steps_moved() == step).unwrap();
    assert_eq!(s.mailbox.signature("Work").unwrap().pictures().len(), 0, "what is kept doesn't carry it");
    run(&mut s, "compose.undo", json!({}));
    s.save_signature_alone(true).unwrap();
    let kept = s.mailbox.signature("Work").unwrap();
    assert_eq!((kept.pictures().len(), kept.body().pictures().len()), (1, 1));
}

#[test]
fn nothing_open_is_refused() {
    let mut s = editing();
    s.signature_edit = None;
    assert!(s.save_signature_alone(false).is_err());
}
