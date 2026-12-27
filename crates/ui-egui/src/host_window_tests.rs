// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the window's top a hosting page leaves to NeoMail (host_window.rs).

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::HostWindow;
use crate::people_view::testing;

#[test]
fn the_page_says_how_much_room_its_buttons_take_and_nothing_else_is_taken_for_it() {
    let post = || Box::new(|_: &Value| {});
    let window = HostWindow::new(&json!({"width": 72, "height": 38}), post()).unwrap();
    assert_eq!(window.lights, egui::vec2(72.0, 38.0));
    assert_eq!(HostWindow::new(&json!({"width": 1e9, "height": 1e9}), post()).unwrap().lights, super::MAX_LIGHTS);
    for bad in
        [json!(null), json!({}), json!({"width": 72}), json!({"width": -1, "height": 38}), json!({"width": "72", "height": 38}), json!([72, 38])]
    {
        assert!(HostWindow::new(&bad, post()).is_none(), "{bad}");
    }
}

#[test]
fn the_free_part_of_the_top_moves_the_window_and_none_of_it_while_a_dialog_is_up() {
    let mut w = testing::window("view.mail");
    w.state_mut().session.keeps_local = false;
    w.state_mut().execute("ui.dismissReminder", json!({"all": true})).unwrap();
    let told: Rc<RefCell<Vec<Value>>> = Rc::default();
    let to = told.clone();
    w.state_mut().services.window = HostWindow::new(&json!({"width": 72, "height": 38}), Box::new(move |m| to.borrow_mut().push(m.clone())));
    w.run_steps(4);
    let first = told.borrow().last().cloned().unwrap();
    assert_eq!(first["type"], json!(super::DRAG_TYPE));
    let rects = first["drag"].as_array().unwrap().clone();
    // (The test's window has a margin of 8 all round.)
    assert!(rects.iter().any(|r| r["x"] == json!(8.0) && r["y"] == json!(8.0) && r["height"] == json!(38.0)), "over the menu: {rects:?}");
    assert!(rects.iter().any(|r| r["x"].as_f64().unwrap() > 260.0), "over the list: {rects:?}");
    // The buttons in that row are the window's own: what moves it stops before them.
    let sync = w.state().hit.rect("sideSync", 0).unwrap();
    assert!(rects.iter().all(
        |r| r["x"].as_f64().unwrap() + r["width"].as_f64().unwrap() <= f64::from(sync.min.x) || r["x"].as_f64().unwrap() > f64::from(sync.max.x)
    ));
    let before = told.borrow().len();
    w.run_steps(4);
    assert_eq!(told.borrow().len(), before, "told once");
    w.state_mut().run("ui.dialog", json!({"name": "folder", "mode": "new", "parent": null})).unwrap();
    w.run_steps(4);
    assert_eq!(told.borrow().last().unwrap()["drag"], json!([]));
}
