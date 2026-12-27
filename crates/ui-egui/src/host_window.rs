// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the top of a window a hosting page leaves to NeoMail (Neodesk's on a Mac).

//! Neodesk's window has no title bar of the system's: on a Mac its three buttons stand over the page. A page that leaves the
//! window's top to NeoMail says how much room they take there (`lights: {width, height}`), and the side menu keeps it clear
//! (side_menu.rs). A canvas can't be told what moves the window: NeoMail tells the page where its top is free ([`DRAG_TYPE`],
//! rectangles in CSS pixels, at each change; none while something stands over the window), and the page lays what moves the window
//! there alone.

use egui::{Order, Rect};
use serde_json::{Value, json};

use crate::MailApp;

/// What the window tells the page (`type`), with `drag`, the rectangles that move the window.
pub const DRAG_TYPE: &str = "mailcraft:window";
/// The most room a page may say its buttons take.
const MAX_LIGHTS: egui::Vec2 = egui::Vec2::new(200.0, 60.0);

/// The window's top, as the page left it.
pub struct HostWindow {
    pub lights: egui::Vec2,
    told: Option<Value>,
    /// Tell the page (apps/mailcraft-web/src/host_menu.rs, `tell`).
    pub post: Box<dyn Fn(&Value)>,
}

impl HostWindow {
    /// `lights` as the page handed it: `{width, height}` in CSS pixels, both above nothing. `None` for anything else.
    pub fn new(lights: &Value, post: Box<dyn Fn(&Value)>) -> Option<HostWindow> {
        let side = |name: &str, most: f32| {
            let n = lights.get(name).and_then(Value::as_f64).filter(|n| n.is_finite() && *n > 0.0)?;
            Some((n as f32).min(most))
        };
        Some(HostWindow { lights: egui::vec2(side("width", MAX_LIGHTS.x)?, side("height", MAX_LIGHTS.y)?), told: None, post })
    }
}

/// The height at the very top of a head that moves the window from one side to the other: nothing is drawn in it.
const EDGE: f32 = 8.0;

/// In the head `head` drawn at the top of the window, what moves it: the row above all that is in it, and between its parts, from
/// `from` to `to`. Nothing where the head isn't at the top (a message under the list, a bar over it).
pub(crate) fn head(app: &mut MailApp, ctx: &egui::Context, head: Rect, from: f32, to: f32) {
    if app.services.window.is_none() || head.min.y > ctx.content_rect().min.y + 2.0 * EDGE {
        return;
    }
    let free = [
        Rect::from_min_max(head.min, egui::pos2(head.max.x, head.min.y + EDGE)),
        Rect::from_min_max(egui::pos2(from + 8.0, head.min.y + EDGE), egui::pos2(to - 8.0, head.max.y - 4.0)),
    ];
    app.window_drag.extend(free.into_iter().filter(|r| r.is_positive()));
}

/// Once the window is laid out: what moves it, gathered while it was drawn (`MailApp::window_drag`), to the page at each change.
pub(crate) fn settle(app: &mut MailApp, ctx: &egui::Context) {
    let free = std::mem::take(&mut app.window_drag);
    let over = ctx.memory(|m| {
        let shown = m.areas().visible_layer_ids();
        shown.iter().any(|layer| layer.order == Order::Foreground || (layer.order == Order::Middle && *layer != crate::nora::ask_bar::layer()))
    });
    let zoom = ctx.zoom_factor();
    let Some(window) = app.services.window.as_mut() else { return };
    let css = |r: &Rect| {
        json!({
            "x": (r.min.x * zoom).round(),
            "y": (r.min.y * zoom).round(),
            "width": (r.width() * zoom).round(),
            "height": (r.height() * zoom).round(),
        })
    };
    let drag: Vec<Value> = if over { Vec::new() } else { free.iter().filter(|r| r.width() >= 1.0 && r.height() >= 1.0).map(css).collect() };
    let message = json!({"type": DRAG_TYPE, "drag": drag});
    if window.told.as_ref() != Some(&message) {
        (window.post)(&message);
        window.told = Some(message);
    }
}

#[cfg(test)]
#[path = "host_window_tests.rs"]
mod tests;
