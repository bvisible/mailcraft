// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): a name of the list under a recipient line is taken as the button goes down.

//! egui makes a click of a press only when the button comes up within 0.8 s of going down and within 6 points of there
//! (`InputOptions::max_click_duration`, `max_click_dist`), and it counts that time in frames: a window busy for that long
//! makes a drag of an ordinary click (upstream's #2050, which it settled for the links of a message alone). A name pressed
//! on so in the list under a recipient line was not taken, and nothing said so: the list stayed open, and the line kept the
//! name as it was typed, without an address.
//!
//! So a press on that list ends as it begins: egui is given the button's coming up right after its going down, a click on the
//! name under the pointer whatever comes next (a hand that moves on, a frame that takes long, a list that changes), and the
//! real coming up, whenever it is, is nobody's. Nothing changes for a press anywhere else.
//!
//! To be taken out when egui's `CompletionPopup` takes a suggestion on the press.

use egui::{Context, Event, Id, PointerButton, Rect, ViewportId};

/// The list a window shows, and the pass it was drawn in.
#[derive(Clone, Copy)]
struct Shown {
    list: Rect,
    pass: u64,
}

fn shown(viewport: ViewportId) -> Id {
    Id::unique("neoffice-list-press").with(viewport)
}

/// The list of the recipient line `line` is open in this pass of its window. (With a menu open, the line's own say, a press can
/// be on that, over the list: it stays an ordinary one.)
pub(crate) fn open(ctx: &Context, line: Id) {
    if egui::Popup::is_any_open(ctx) {
        return;
    }
    // (The area egui's `CompletionPopup` draws its list in.)
    let Some(list) = ctx.memory(|m| m.area_rect(line.with("completion_popup"))) else { return };
    let (window, pass) = (shown(ctx.viewport_id()), ctx.cumulative_pass_nr());
    ctx.data_mut(|d| d.insert_temp(window, Shown { list, pass }));
}

/// Have the presses on such a list taken so, in every window.
pub(crate) fn install(ctx: &Context) {
    ctx.add_plugin(ListPress::default());
}

#[derive(Default)]
struct ListPress {
    /// The window whose button is still down from a press on its list: its coming up was given already.
    down: Option<ViewportId>,
}

impl egui::Plugin for ListPress {
    fn debug_name(&self) -> &'static str {
        "neoffice_list_press"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut egui::RawInput) {
        let viewport = input.viewport_id;
        // As the window's last pass left it: a list that closed, or a line that is gone, has no say any more.
        let last = ctx.cumulative_pass_nr_for(viewport);
        let mut list = ctx.data(|d| d.get_temp::<Shown>(shown(viewport))).filter(|s| s.pass.saturating_add(1) >= last).map(|s| s.list);
        let mut events = Vec::with_capacity(input.events.len().saturating_add(1));
        for event in std::mem::take(&mut input.events) {
            match event {
                Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers } => {
                    let on_list = list.take().is_some_and(|list| list.contains(pos));
                    self.down = on_list.then_some(viewport);
                    events.push(event);
                    if on_list {
                        events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers });
                    }
                }
                Event::PointerButton { button: PointerButton::Primary, pressed: false, .. } if self.down == Some(viewport) => self.down = None,
                event => events.push(event),
            }
        }
        input.events = events;
    }
}
