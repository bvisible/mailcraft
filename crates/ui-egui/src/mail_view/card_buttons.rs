// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the buttons of the cards over the list (new senders, what was marked done).

//! The buttons of the cards over the list, drawn as the design system draws a button: one main button in ink (the ink of the
//! text on the paper, flipped in the dark), the others quiet (a hairline, no fill), what sends away in the red, and the links
//! under a card's buttons as plain words. A control's corner is 10 points, as the design system's default control.

use egui::{Align2, Color32, CornerRadius, Response, Sense, Stroke, StrokeKind, Ui, vec2};

use crate::theme::{Tokens, regular, semibold};

/// A button's height, and the room it keeps each side of its words.
pub(super) const HEIGHT: f32 = 30.0;
const PAD: f32 = 14.0;
/// A control's corner.
const RADIUS: u8 = 10;
/// A link's height and the room each side of its words.
const LINK_HEIGHT: f32 = 24.0;
const LINK_PAD: f32 = 4.0;

/// What a button is for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// The action that carries on: ink on the paper. One by card.
    Main,
    /// The action that carries on where many cards stand side by side: a neutral fill, so that none shouts.
    Soft,
    /// Any other: a hairline, no fill.
    Quiet,
    /// What sends away (to Junk E-mail): the red, a tint under the pointer.
    Danger,
    /// Words under the buttons that do more than the button does (the domain's): the ink, underlined under the pointer.
    Link,
    /// A [`Kind::Link`] that sends away.
    DangerLink,
}

/// A button with `label`; the response says when it was clicked.
pub(super) fn button(ui: &mut Ui, t: &Tokens, kind: Kind, label: &str) -> Response {
    let link = matches!(kind, Kind::Link | Kind::DangerLink);
    let font = if link { regular(12.5) } else { semibold(13.0) };
    let words = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), t.text);
    let (pad, height) = if link { (LINK_PAD, LINK_HEIGHT) } else { (PAD, HEIGHT) };
    let (rect, resp) = ui.allocate_exact_size(vec2(words.size().x + 2.0 * pad, height), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    let (fill, stroke, ink) = match kind {
        Kind::Main => {
            let fill = if pressed {
                t.text.gamma_multiply(0.72)
            } else if hovered {
                t.text.gamma_multiply(0.86)
            } else {
                t.text
            };
            (fill, Stroke::NONE, t.surface)
        }
        Kind::Soft => (if hovered { t.pressed } else { t.pill_quiet }, Stroke::NONE, t.text),
        Kind::Quiet => (if hovered { t.hover } else { Color32::TRANSPARENT }, Stroke::new(1.0, t.border_strong), t.text),
        Kind::Danger => (if hovered { t.red.gamma_multiply(0.12) } else { Color32::TRANSPARENT }, Stroke::NONE, t.red),
        Kind::Link => (Color32::TRANSPARENT, Stroke::NONE, t.text),
        Kind::DangerLink => (Color32::TRANSPARENT, Stroke::NONE, t.red),
    };
    let p = ui.painter();
    if !link {
        p.rect(rect, CornerRadius::same(RADIUS), fill, stroke, StrokeKind::Inside);
    }
    p.text(rect.center(), Align2::CENTER_CENTER, label, font, ink);
    if link && hovered {
        let y = rect.center().y + words.size().y / 2.0;
        p.line_segment([egui::pos2(rect.min.x + pad, y), egui::pos2(rect.max.x - pad, y)], Stroke::new(1.0, ink));
    }
    if resp.has_focus() {
        p.rect_stroke(rect.expand(2.0), CornerRadius::same(RADIUS + 2), Stroke::new(1.5, t.focus_ring), StrokeKind::Outside);
    }
    resp
}
