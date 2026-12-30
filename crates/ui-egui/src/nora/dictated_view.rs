// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): what the card of a dictation looks like, and its microphone.
//! The microphone and the card of a dictation, as the design system has them (« Dictation: one microphone »): the word beside the
//! microphone, the time in its place on the signal while it listens; bars that follow the voice and a ring that empties in a silence;
//! one line for what went wrong. Only the bars and the ring move.

use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Color32, CornerRadius, Layout, Margin, Rect, Response, RichText, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};

use super::super::look;
use super::{Act, CUT_SAID_MS, Card, LIT_MS, Line, What, act, asking, can_undo, listens, offered, shown, writes};
use crate::theme::{Tokens, medium, regular, semibold};
use crate::{MailApp, now_ms};

/// `--dict-listen-bg` (--signal-400) and the ink on it.
const SIGNAL: Color32 = Color32::from_rgb(0xF5, 0x5D, 0x1A);
const INK: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
/// The pill where there is no field, and the button of a phone.
const PILL_H: f32 = 34.0;
const TOUCH: f32 = 48.0;
const CORNER: u8 = 14;
/// A frame of what moves.
const FRAME: std::time::Duration = std::time::Duration::from_millis(33);

/// The wash behind what was just dictated (`--dict-added`).
pub(super) fn added(t: &Tokens) -> Color32 {
    if t.dark { Color32::from_rgba_unmultiplied(0xF5, 0x5D, 0x1A, 41) } else { Color32::from_rgb(0xFF, 0xEA, 0xE2) }
}

/// What came of drawing the card: what was clicked, and where things are.
#[derive(Default)]
struct Out {
    act: Option<Act>,
    /// It was pressed with the keyboard.
    by_keyboard: bool,
    hits: Vec<(&'static str, Rect)>,
}

impl Out {
    /// `resp`, when it is pressed, asks for `act`, which takes it away: the keyboard that pressed it goes where `act` leads.
    fn asks(&mut self, resp: &Response, act: Act) {
        if resp.clicked() {
            pressed(resp);
            self.by_keyboard = resp.has_focus();
            self.act = Some(act);
        }
    }

    fn hit(&mut self, kind: &'static str, rect: Rect) {
        self.hits.push((kind, rect));
    }
}

/// Where the text of a card, or of Nora's version of it, has the keyboard.
pub(super) fn text_id(card: &Card) -> egui::Id {
    egui::Id::unique(("dictated_text", card.key, card.mine))
}

fn pressed_id() -> egui::Id {
    egui::Id::unique("dictated_pressed")
}

/// A button of a dictation was pressed with the keyboard: it is gone while the words are written or reworked, and a keyboard that
/// nothing has is the message's, where the next Tab and the next Enter would be typed. What holds it meanwhile is kept here
/// (`hold`), until the words are there (`hand_over`).
fn pressed(resp: &Response) {
    if resp.has_focus() {
        resp.ctx.data_mut(|d| d.insert_temp(pressed_id(), Some(resp.id)));
    }
}

/// Whether the keyboard is still where the dictation left it, and not where the person took it.
fn held(ui: &Ui) -> bool {
    let from = ui.ctx().data(|d| d.get_temp::<Option<egui::Id>>(pressed_id()).flatten());
    // (Nothing has it in the frame after: what stands where the button was is no button.)
    from.is_some() && ui.ctx().memory(|m| m.focused().is_none() || m.focused() == from)
}

/// The button that is there meanwhile has the keyboard.
fn hold(ui: &Ui, resp: &Response) {
    if held(ui) && !resp.has_focus() {
        resp.request_focus();
        ui.ctx().data_mut(|d| d.insert_temp(pressed_id(), Some(resp.id)));
    }
}

/// The words that were waited for are there: the keyboard is in them, and their buttons one Tab further.
fn hand_over(ui: &Ui, card: &Card) {
    if held(ui) {
        ui.ctx().memory_mut(|m| m.request_focus(text_id(card)));
    }
    ui.ctx().data_mut(|d| d.remove_temp::<Option<egui::Id>>(pressed_id()));
}

/// The Enter or the space that pressed a button is the button's alone: the message, drawn later in the same frame, may have the
/// keyboard by then, and would type it too.
fn take_key(ui: &Ui) {
    crate::keys::take_enter_out(ui.ctx(), ui.layer_id());
    ui.input_mut(|i| {
        i.events.retain(|e| match e {
            egui::Event::Key { key: egui::Key::Space, pressed: true, .. } => false,
            egui::Event::Text(typed) => typed != " ",
            _ => true,
        });
    });
}

fn clock(app: &MailApp, ui: &Ui) -> (String, bool) {
    let now = ui.input(|i| i.time);
    let voice = &app.nora.dictated.voice;
    let seconds = voice.seconds(now);
    (format!("{}:{:02}", seconds / 60, seconds % 60), voice.nearly_too_long(now))
}

/// The microphone of the message being written, its word beside it: Dictate, or Stop with the time while it listens. `touch`: a
/// phone's, the microphone alone.
pub(crate) fn pill(app: &mut MailApp, ui: &mut Ui, touch: bool) {
    if !offered(app) {
        return;
    }
    let t = Tokens::get(ui.ctx());
    let card = shown(app);
    let listening = card.is_some_and(|card| listens(app, card.key));
    let going_on = card.is_some_and(|card| card.open && card.put.is_none() && !card.said.trim().is_empty());
    let live = listening || (app.nora.dictated.voice.settled() && !card.is_some_and(|card| asking(app, card.key, What::Rework)));
    let word = match (listening, going_on) {
        (true, _) => tl!("Stop"),
        (false, true) => tl!("Continue dictating"),
        (false, false) => tl!("Dictate"),
    };
    let card_key = card.map(|card| card.key);
    let time = clock(app, ui).0;
    let words = if listening { format!("{word} {time}") } else { word.to_string() };
    let ink = match (listening, live) {
        (true, _) => INK,
        (false, true) => t.text,
        (false, false) => t.text_disabled,
    };
    let galley = ui.painter().layout_no_wrap(words, medium(13.0), ink);
    let (size, icon, radius) =
        if touch { (vec2(TOUCH, TOUCH), 22.0, 12.0) } else { (vec2(14.0 + 16.0 + 7.0 + galley.size().x + 14.0, PILL_H), 16.0, PILL_H / 2.0) };
    // (An id of its own: the one a place gives changes when the card comes above it, and the keyboard would be lost.)
    let (_, r) = ui.allocate_space(size);
    let resp = ui.interact(r, egui::Id::unique("dictated_microphone"), if live { Sense::click() } else { Sense::focusable_noninteractive() });
    app.hit.add("dictate", 0, r);
    let hovered = live && (resp.hovered() || resp.has_focus());
    let fill = match (listening, hovered) {
        (true, _) => SIGNAL,
        (false, true) => t.hover,
        (false, false) => Color32::TRANSPARENT,
    };
    let edge = if listening || touch { Stroke::NONE } else { Stroke::new(1.0, t.border_strong) };
    ui.painter().rect(r, radius, fill, edge, egui::StrokeKind::Inside);
    look::focus_ring(ui.painter(), &t, r, radius, &resp);
    let mark = if touch { r.center() } else { pos2(r.min.x + 14.0 + icon / 2.0, r.center().y) };
    if listening {
        // A filled square, 10 of the 24 of the icon's grid.
        ui.painter().rect_filled(Rect::from_center_size(mark, vec2(icon, icon) * (10.0 / 16.0)), 2.0, INK);
    } else {
        crate::icons::paint(ui.painter(), Rect::from_center_size(mark, vec2(icon, icon)), "mic", ink, ink);
    }
    if !touch {
        ui.painter().galley(pos2(mark.x + icon / 2.0 + 7.0, r.center().y - galley.size().y / 2.0), galley, ink);
    }
    let resp = if touch && !listening { resp.on_hover_text(word) } else { resp };
    // (Without the time, which would be read out each second. It keeps the keyboard while the words are written.)
    resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, live, word));
    // (A dictation written down again: the link that asked for it is gone.)
    if card_key.is_some_and(|key| writes(app, key)) {
        hold(ui, &resp);
    }
    if resp.clicked() {
        pressed(&resp);
        act(app, if listening { Act::Stop } else { Act::Speak });
    }
}

/// The card of what was dictated for the message being written: over its foot, or under its subject. `narrow`: a phone's.
pub(crate) fn card(app: &mut MailApp, ui: &mut Ui, narrow: bool) {
    let Some(card) = shown(app) else { return };
    if !offered(app) && card.is_empty() {
        return;
    }
    let (key, listening) = (card.key, listens(app, card.key));
    if listening {
        app.nora.dictated.voice.drawn(ui.ctx());
        app.nora.dictated.drawn = true;
    }
    let t = Tokens::get(ui.ctx());
    let mut out = Out::default();
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        let Some(card) = shown(app) else { return };
        if !card.open {
            kept(app, ui, &t, card, &mut out);
            return;
        }
        ui.add_space(6.0);
        let edge = if listening { SIGNAL } else { t.border };
        // (--surface-sunken, as the theme has it.)
        let frame = egui::Frame::NONE.fill(t.off_hours).stroke(Stroke::new(1.0, edge)).corner_radius(CornerRadius::same(CORNER));
        let inner = frame.inner_margin(Margin::symmetric(14, 12)).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            inside(app, ui, &t, card, narrow, &mut out);
        });
        if listening {
            let ring = Color32::from_rgba_unmultiplied(0xF5, 0x5D, 0x1A, 56);
            let around = inner.response.rect.expand(1.5);
            ui.painter().rect_stroke(around, f32::from(CORNER) + 1.5, Stroke::new(3.0, ring), egui::StrokeKind::Middle);
        }
        out.hit("dictation", inner.response.rect);
        ui.add_space(4.0);
    });
    if listening || writes(app, key) || asking(app, key, What::Rework) {
        ui.ctx().request_repaint_after(FRAME);
    }
    for (kind, rect) in out.hits {
        app.hit.add(kind, 0, rect);
    }
    if let Some(asked) = out.act {
        if !matches!(asked, Act::Edit(_)) {
            take_key(ui);
        }
        // (Put aside with the keyboard: the message has it back.)
        if out.by_keyboard && asked == Act::Aside {
            app.want_body_focus();
        }
        act(app, asked);
        ui.ctx().request_repaint();
    }
}

fn say(ui: &mut Ui, text: &str, font: egui::FontId, color: Color32) -> Response {
    ui.add(egui::Label::new(RichText::new(text).font(font).color(color)).wrap())
}

/// What the card holds, from the state it is in.
fn inside(app: &MailApp, ui: &mut Ui, t: &Tokens, card: &Card, narrow: bool, out: &mut Out) {
    let (listening, writing) = (listens(app, card.key), writes(app, card.key));
    let has_text = !card.said.trim().is_empty();
    let reworking = asking(app, card.key, What::Rework);
    if has_text {
        if app.nora.dictated.voice.settled() && !writing && !reworking {
            hand_over(ui, card);
        }
        head(app, ui, t, card, listening || writing || reworking, out);
        text(ui, t, card, !(listening || writing || reworking), out);
    }
    if listening {
        listening_row(app, ui, t, narrow);
        return;
    }
    if writing {
        ui.horizontal_wrapped(|ui| {
            say(ui, tl!("Writing…"), semibold(13.5), t.text);
            say(ui, tl!("Your text is coming."), regular(12.5), t.text_dim);
        });
        return;
    }
    if reworking {
        ui.horizontal(|ui| {
            let (orb, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            look::orb(ui.painter(), orb, look::tone(t).orb);
            say(ui, tl!("Nora is reworking your text…"), regular(13.0), t.text);
            let stop = link(ui, t, out, tl!("Stop"), "dictateStopRework");
            hold(ui, &stop);
            if stop.clicked() {
                out.act = Some(Act::StopRework);
            }
        });
        return;
    }
    if let Some(line) = &card.line {
        said(ui, t, card, line, !has_text, out);
    }
    if has_text {
        ui.add_space(2.0);
        choices(ui, t, card, narrow, out);
    }
}

/// Its title; with a version of Nora's, which of the two is shown; the way to an older one, and to put it aside.
fn head(app: &MailApp, ui: &mut Ui, t: &Tokens, card: &Card, busy: bool, out: &mut Out) {
    let several = app.nora.dictated.cards.iter().filter(|c| !c.place.closed && c.place.compose == card.place.compose).count() > 1;
    ui.horizontal(|ui| {
        say(ui, tl!("Your dictation"), semibold(13.5), t.text);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if busy {
                return;
            }
            let aside = crate::widgets::icon_button(ui, "close", tl!("Put aside"), 14.0, true);
            aside.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, tl!("Put aside")));
            out.hit("dictateAside", aside.rect);
            out.asks(&aside, Act::Aside);
            if several {
                let previous = link(ui, t, out, tl!("Previous dictation"), "dictatePrevious");
                out.asks(&previous, Act::Previous);
            }
        });
    });
    if card.nora.is_some() {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (mine, words, hit) in [(false, tl!("Nora's version"), "dictateNora"), (true, tl!("My dictation"), "dictateMine")] {
                if segment(ui, t, out, words, card.mine == mine, hit).clicked() && !busy {
                    out.act = Some(Act::Show { mine });
                }
            }
        });
    }
}

/// One of the two versions: the one shown is lit.
fn segment(ui: &mut Ui, t: &Tokens, out: &mut Out, words: &str, on: bool, hit: &'static str) -> Response {
    let color = if on { t.accent_soft_text } else { t.text_dim };
    let galley = ui.painter().layout_no_wrap(words.to_string(), medium(12.5), color);
    let (r, resp) = ui.allocate_exact_size(vec2(galley.size().x + 22.0, 28.0), Sense::click());
    out.hit(hit, r);
    let fill = match (on, resp.hovered() || resp.has_focus()) {
        (true, _) => t.accent_soft,
        (false, true) => t.hover,
        (false, false) => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(r, 14.0, fill);
    look::focus_ring(ui.painter(), t, r, 14.0, &resp);
    ui.painter().galley(r.center() - galley.size() / 2.0, galley, color);
    resp.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, on, words));
    resp
}

/// The text, to be read and corrected.
fn text(ui: &mut Ui, t: &Tokens, card: &Card, live: bool, out: &mut Out) {
    let tallest = (ui.ctx().content_rect().height() * 0.28).clamp(72.0, 240.0);
    let now = now_ms();
    let lit = card.added.filter(|_| card.mine || card.nora.is_none()).filter(|(_, at)| now - at < LIT_MS);
    if let Some((_, at)) = lit {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis((LIT_MS - (now - at)).max(0.0) as u64 + 20));
    }
    let (ink, wash) = (if live { t.text } else { t.text_dim }, added(t));
    let mut layouter = |ui: &Ui, shown: &dyn egui::TextBuffer, width: f32| {
        let shown = shown.as_str();
        let format = |background| TextFormat { font_id: regular(14.0), color: ink, background, line_height: Some(21.0), ..TextFormat::default() };
        let split = lit.map_or(shown.len(), |(from, _)| shown.char_indices().nth(from).map_or(shown.len(), |(at, _)| at));
        let (old, new) = shown.split_at(split);
        let mut job = LayoutJob::default();
        job.wrap.max_width = width;
        job.append(old, 0.0, format(Color32::TRANSPARENT));
        job.append(new, 0.0, format(wash));
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    let mut words = card.text().to_string();
    egui::ScrollArea::vertical().id_salt(("dictated", card.key)).max_height(tallest).show(ui, |ui| {
        let edit = egui::TextEdit::multiline(&mut words)
            .id(text_id(card))
            .frame(egui::Frame::NONE)
            .desired_rows(2)
            .desired_width(f32::INFINITY)
            .interactive(live)
            .layouter(&mut layouter);
        let resp = ui.add(edit);
        resp.widget_info(|| WidgetInfo::text_edit(live, card.text(), &words, tl!("Your dictation")));
        if resp.changed() {
            out.act = Some(Act::Edit(words.clone()));
        }
    });
}

/// It listens: the bars, the ring of a silence, and that it stops by itself.
fn listening_row(app: &MailApp, ui: &mut Ui, t: &Tokens, narrow: bool) {
    let voice = &app.nora.dictated.voice;
    let silence = voice.silence_left();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let (r, _) = ui.allocate_exact_size(vec2(84.0, 28.0), Sense::hover());
        bars(ui, t, r, if silence.is_some() { 0.0 } else { voice.level() });
        if let Some(left) = silence {
            let (r, _) = ui.allocate_exact_size(vec2(20.0, 28.0), Sense::hover());
            ring(ui, t, r.center(), left);
        }
        let (time, late) = clock(app, ui);
        // (The pill beside Send has it; a phone's microphone has no room for it.)
        if narrow || late {
            say(ui, &time, medium(13.5), if late { t.orange } else { t.accent_text });
        }
        say(ui, tl!("Listening…"), semibold(13.5), t.text);
        say(ui, tl!("I stop by myself when you go quiet."), regular(12.5), t.text_dim);
    });
}

/// The bars that follow the voice, flat in a silence.
fn bars(ui: &Ui, t: &Tokens, r: Rect, level: f32) {
    let now = ui.input(|i| i.time) as f32;
    for index in 0..17u8 {
        let x = r.min.x + 2.5 + f32::from(index) * 5.0;
        let wave = (now * 7.0 + f32::from(index) * 1.7).sin().mul_add(0.5, 0.5);
        let height = 3.0 + (r.height() - 3.0) * level.clamp(0.0, 1.0) * wave.mul_add(0.7, 0.3);
        let quiet = if t.dark { t.border_strong } else { Color32::from_rgb(0xBF, 0xB5, 0xA4) };
        let color = if level > 0.04 { SIGNAL } else { quiet };
        ui.painter().rect_filled(Rect::from_center_size(pos2(x, r.center().y), vec2(3.0, height)), 1.5, color);
    }
}

/// The ring that empties before the recording stops by itself: `left` from 1 to 0.
fn ring(ui: &Ui, t: &Tokens, center: egui::Pos2, left: f32) {
    const STEPS: usize = 40;
    let radius = 8.0;
    ui.painter().circle_stroke(center, radius, Stroke::new(2.5, look::tone(t).border));
    let part = left.clamp(0.0, 1.0) * std::f32::consts::TAU;
    let points = (0..=STEPS).map(|i| {
        let a = -std::f32::consts::FRAC_PI_2 + part * i as f32 / STEPS as f32;
        center + radius * vec2(a.cos(), a.sin())
    });
    ui.painter().add(egui::Shape::line(points.collect(), Stroke::new(2.5, SIGNAL)));
}

/// The line of what went wrong, or of why it stopped; `alone`: with no text under it, it has the way out itself.
fn said(ui: &mut Ui, t: &Tokens, card: &Card, line: &Line, alone: bool, out: &mut Out) {
    let mut place = egui::UiBuilder::new();
    if let Some(since) = line.since {
        let left = CUT_SAID_MS - (now_ms() - since);
        if left > 0.0 {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(left as u64 + 20));
        } else {
            // Its place stays: nothing of the card moves under the pointer by itself.
            place = place.invisible();
        }
    }
    let row = |ui: &mut Ui| {
        let color = if line.error { t.red } else { t.accent_text };
        say(ui, &line.text, medium(13.0), color);
        if !line.hint.is_empty() {
            say(ui, line.hint, regular(12.5), t.text_dim);
        }
        if card.tape.is_some() {
            let again = link(ui, t, out, tl!("Try again"), "dictateRetry");
            out.asks(&again, Act::Retry);
        }
        if alone {
            let close = link(ui, t, out, tl!("Close"), "dictateAside");
            out.asks(&close, Act::Aside);
        }
    };
    ui.scope_builder(place, |ui| ui.horizontal_wrapped(row));
}

/// The two choices: Nora's hand on it, or in the message as it reads.
fn choices(ui: &mut Ui, t: &Tokens, card: &Card, narrow: bool, out: &mut Out) {
    let hers = card.nora.is_some() && !card.mine;
    let insert = if hers { tl!("Insert this version") } else { tl!("Insert as is") };
    let rework = if hers { tl!("Rework again") } else { tl!("Rework with Nora") };
    let put = |ui: &mut Ui, out: &mut Out, main: bool| {
        let (words, hit) = if main { (insert, "dictateInsert") } else { (rework, "dictateRework") };
        let resp = choice(ui, t, out, words, main, narrow, hit);
        if resp.clicked() {
            if !main {
                pressed(&resp);
            }
            out.act = Some(if main { Act::Insert } else { Act::Rework });
        }
    };
    if narrow {
        put(ui, out, true);
        put(ui, out, false);
    } else {
        ui.allocate_ui_with_layout(vec2(ui.available_width(), PILL_H), Layout::right_to_left(Align::Center), |ui| {
            put(ui, out, true);
            put(ui, out, false);
        });
    }
}

/// A button of the card: ink for what goes in the message, outlined with Nora's sphere for hers.
fn choice(ui: &mut Ui, t: &Tokens, out: &mut Out, words: &str, main: bool, narrow: bool, hit: &'static str) -> Response {
    let ink = if main { t.on_accent } else { t.text };
    let galley = ui.painter().layout_no_wrap(words.to_string(), medium(13.5), ink);
    let orb = if main { 0.0 } else { 24.0 };
    let own = galley.size().x + orb + 36.0;
    let size = if narrow { vec2(ui.available_width().max(own), TOUCH) } else { vec2(own, PILL_H) };
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    out.hit(hit, r);
    let lit = resp.hovered() || resp.has_focus();
    let (fill, edge) = match (main, lit) {
        (true, false) => (t.accent, Stroke::NONE),
        (true, true) => (t.accent_text, Stroke::NONE),
        (false, lit) => (if lit { t.hover } else { t.surface }, Stroke::new(1.0, t.border_strong)),
    };
    ui.painter().rect(r, r.height() / 2.0, fill, edge, egui::StrokeKind::Inside);
    look::focus_ring(ui.painter(), t, r, r.height() / 2.0, &resp);
    let left = r.center().x - (galley.size().x + orb) / 2.0;
    if !main {
        look::orb(ui.painter(), Rect::from_center_size(pos2(left + 8.0, r.center().y), vec2(16.0, 16.0)), look::tone(t).orb);
    }
    ui.painter().galley(pos2(left + orb, r.center().y - galley.size().y / 2.0), galley, ink);
    resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, words));
    resp
}

/// The one line of a dictation that is in the message, or put aside.
fn kept(app: &MailApp, ui: &mut Ui, t: &Tokens, card: &Card, out: &mut Out) {
    let words = if card.put.is_some() {
        tl!("Dictation inserted. Your original text stays available while this page is open.")
    } else if card.stray {
        tl!("A dictation from a message you closed is kept here.")
    } else {
        tl!("Dictation put aside. It is not in the message.")
    };
    ui.horizontal_wrapped(|ui| {
        say(ui, words, regular(12.5), t.text_dim);
        let review = link(ui, t, out, tl!("Review my dictation"), "dictateReview");
        out.asks(&review, Act::Review);
        if can_undo(app, card) {
            let undo = link(ui, t, out, tl!("Undo"), "dictateUndo");
            out.asks(&undo, Act::Undo);
        }
    });
}

fn link(ui: &mut Ui, t: &Tokens, out: &mut Out, words: &str, hit: &'static str) -> Response {
    let resp = ui.add(egui::Label::new(RichText::new(words).font(medium(12.5)).color(t.text).underline()).sense(Sense::click()));
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    out.hit(hit, resp.rect);
    look::focus_ring(ui.painter(), t, resp.rect.expand2(vec2(3.0, 1.0)), 4.0, &resp);
    resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, words));
    resp
}
