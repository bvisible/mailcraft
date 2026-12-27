// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): « Nouveaux expéditeurs » over the list of variant D.

//! « Nouveaux expéditeurs (N) › » over the Inbox's list of variant D (`super::spark_list`), as Spark has its gatekeeper: the people
//! who wrote to the Inbox in view (every one of « Toutes les boîtes ») in the last [`DAYS`] days and that nothing says the person
//! knows: in neither list of Junk E-mail Options (Safe Senders, Blocked Senders: the account's, `Mailbox::junk_lists`), not one of
//! the contacts, never written to (no message of Sent Items to them here). A click opens their cards: each says who, how many
//! messages and the last subject, with « Accepter » (the sender goes to Safe Senders: `junk.neverBlockSender`), « Accepter @domaine »
//! (the whole domain goes there, for everything one organisation sends: `junk.neverBlockDomain`) and
//! « Bloquer » (to Blocked Senders, their messages to Junk E-mail: `junk.blockSender`). The lists are each mailbox's, which a
//! hosting page's window keeps on its server (kept.rs of the browser build).
//!
//! At the head of the list they stand side by side as Spark's do, each a card with its buttons, and go up with the rows: one click
//! settles a sender and the next takes its place; a click on the heading opens the cards of all of them. Over the list the buttons
//! are quiet (« Accepter » on a neutral fill, « Bloquer » outlined) and the whole domain is behind « … »; in the window they are
//! the design system's (`card_buttons.rs`): « Accepter » in ink, « Bloquer » in the red after a hairline, and under them the two
//! words that reach the whole domain. A domain is a wide thing to put on a list: blocking one
//! always asks first, accepting one asks when the domain is a public mail provider's or one of the person's own (a block of
//! « @gmail.com » would send away everyone who writes from there), and then offers the sender alone.
//! A domain entry of the lists matches that domain only, never its subdomains (`mailcraft_model::JunkLists::verdict`): « Accepter
//! @tm.example.com » leaves « @example.com » to be accepted on its own.
//!
//! Nor someone who wrote before those days or whose mail was answered: they are known already.
//!
//! What the window knows of « never written to » is what Sent Items has here: the newest of it, the window of a JMAP account
//! (`prefs.sync_limit`); someone written to long ago, before that window, is taken for new.

use std::collections::{HashMap, HashSet};

use egui::{Color32, CornerRadius, Frame, Margin, Rect, Sense, Stroke, Ui, pos2, vec2};
use mailcraft_engine::Session;
use mailcraft_model::{Address, FolderKind, Id};
use serde_json::json;

use super::card_buttons::{Kind, button};
use crate::MailApp;
use crate::theme::{Tokens, paint_clipped, regular, semibold};

/// How far back a sender counts as new.
pub(crate) const DAYS: i64 = 14;
/// The cards over the list: their heading's line, a card's size, the gap between two, the room under them, and all of it.
const HEAD_H: f32 = 34.0;
const CARD: egui::Vec2 = egui::vec2(264.0, 128.0);
const CARD_GAP: f32 = 10.0;
pub(super) const HEIGHT: f32 = HEAD_H + CARD.y + 10.0;

/// A sender nothing says the person knows, of one mailbox.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NewSender {
    pub(crate) who: Address,
    pub(crate) account: Id,
    /// Their messages in the Inbox, newest first.
    pub(crate) ids: Vec<Id>,
    pub(crate) subject: String,
}

/// The new senders of the Inboxes in view, the one who wrote last first.
pub(crate) fn of(s: &Session) -> Vec<NewSender> {
    let mb = &s.mailbox;
    let inboxes: Vec<Id> = s
        .all_inboxes()
        .unwrap_or_else(|| vec![s.view.folder])
        .into_iter()
        .filter(|f| mb.folder(*f).is_some_and(|f| f.kind == FolderKind::Inbox))
        .collect();
    if inboxes.is_empty() {
        return Vec::new();
    }
    let since = s.now() - DAYS * 86_400;
    let fold = |email: &str| email.trim().to_lowercase();
    let own: HashSet<String> = mb.accounts.iter().map(|a| fold(&a.email)).filter(|e| !e.is_empty()).collect();
    let contacts: HashSet<String> = mb.contacts.values().flat_map(|c| c.emails.iter().map(|e| fold(&e.value))).collect();
    let sent: HashSet<Id> = mb.folders.iter().filter(|f| f.kind == FolderKind::Sent).map(|f| f.id).collect();
    let written: HashSet<String> = mb
        .messages
        .values()
        .filter(|m| sent.contains(&m.folder))
        .flat_map(|m| m.to.iter().chain(&m.cc).chain(&m.bcc).map(|a| fold(&a.email)))
        .collect();
    // Who wrote before those days, or whose mail was answered, is known too (outside Junk E-mail and Deleted Items).
    let away: HashSet<Id> = mb.folders.iter().filter(|f| matches!(f.kind, FolderKind::Junk | FolderKind::Deleted)).map(|f| f.id).collect();
    let earlier: HashSet<String> = mb
        .messages
        .values()
        .filter(|m| !away.contains(&m.folder) && (m.answered || mailcraft_engine::list::when(m) < since))
        .map(|m| fold(&m.from.email))
        .collect();
    let mut found: HashMap<(Id, String), NewSender> = HashMap::new();
    for inbox in inboxes {
        for m in mb.messages_in(inbox) {
            let email = fold(&m.from.email);
            if m.draft || email.is_empty() || mailcraft_engine::list::when(m) < since {
                continue;
            }
            if own.contains(&email) || contacts.contains(&email) || written.contains(&email) || earlier.contains(&email) {
                continue;
            }
            if mb.junk_lists(m.account).is_some_and(|lists| lists.verdict(&email).is_some()) {
                continue;
            }
            let entry = found.entry((m.account, email)).or_insert_with(|| NewSender {
                who: m.from.clone(),
                account: m.account,
                ids: Vec::new(),
                subject: String::new(),
            });
            entry.ids.push(m.id);
        }
    }
    let mut out: Vec<NewSender> = found.into_values().collect();
    let newest = |id: &Id| mb.message(*id).map(|m| (mailcraft_engine::list::when(m), m.id));
    for sender in &mut out {
        sender.ids.sort_by_key(|id| std::cmp::Reverse(newest(id)));
        if let Some(m) = sender.ids.first().and_then(|id| mb.message(*id)) {
            sender.subject = m.subject.trim().to_string();
            // As they wrote their name last.
            sender.who = m.from.clone();
        }
    }
    out.sort_by_key(|s| std::cmp::Reverse(s.ids.first().and_then(newest)));
    out
}

/// The new senders, worked out once for each state of the mailbox and of the view (`Session::rev`, the folder, the view).
fn cached(app: &MailApp, ui: &Ui) -> std::sync::Arc<Vec<NewSender>> {
    let key = egui::Id::unique("new_senders_of");
    let stamp = (app.session.rev(), app.session.view.folder, app.session.all_inboxes().is_some(), app.session.today().to_days());
    if let Some((was, list)) = ui.data(|d| d.get_temp::<((u64, Id, bool, i64), std::sync::Arc<Vec<NewSender>>)>(key))
        && was == stamp
    {
        return list;
    }
    let list = std::sync::Arc::new(of(&app.session));
    ui.data_mut(|d| d.insert_temp(key, (stamp, list.clone())));
    list
}

/// Whether the band is offered: the list of variant D on an Inbox (or « Toutes les boîtes »), its main view (no open group, no
/// search).
fn offered(app: &MailApp) -> bool {
    super::spark_list(app)
        && app.session.view.search.trim().is_empty()
        && super::bundle::open_group(app.session.view.filter).is_none()
        && app.session.mailbox.folder(app.session.view.folder).is_some_and(|f| f.kind == FolderKind::Inbox)
}

/// Whether the cards are open.
fn open_id() -> egui::Id {
    egui::Id::unique("new_senders_open")
}

/// What a click on a card's button asks: a command on the sender's messages, or a domain's list (which may ask first).
enum Chosen {
    Run(&'static str, Vec<Id>),
    Domain { block: bool, sender: NewSender },
}
/// The names of the buttons of the card over the list, and of those of the window of all the cards.
const CARD_HITS: [&str; 4] = ["newSenderCardAccept", "newSenderCardAcceptDomain", "newSenderCardBlock", "newSenderCardBlockDomain"];
const MODAL_HITS: [&str; 4] = ["newSenderAccept", "newSenderAcceptDomain", "newSenderBlock", "newSenderBlockDomain"];
/// The domains of public mail providers: a list of everyone, not of one organisation.
const PUBLIC_PROVIDERS: &[&str] = &[
    "gmail.com",
    "googlemail.com",
    "outlook.com",
    "hotmail.com",
    "hotmail.fr",
    "live.com",
    "msn.com",
    "yahoo.com",
    "yahoo.fr",
    "icloud.com",
    "me.com",
    "aol.com",
    "proton.me",
    "protonmail.com",
    "gmx.ch",
    "gmx.net",
    "gmx.de",
    "web.de",
    "bluewin.ch",
];
/// A domain put on a list, and the sender's messages it comes from, while the window that asks about it is open.
#[derive(Clone)]
struct Pending {
    block: bool,
    domain: String,
    ids: Vec<Id>,
    account: Id,
}
fn confirm_id() -> egui::Id {
    egui::Id::unique("new_senders_confirm")
}

/// The senders to show over the rows: `None` where the cards are not offered or there is nobody new (the window of all of them
/// closes then: it doesn't open again by itself with the next new sender).
pub(super) fn over_list(app: &MailApp, ui: &mut Ui) -> Option<std::sync::Arc<Vec<NewSender>>> {
    let senders = offered(app).then(|| cached(app, ui)).filter(|s| !s.is_empty());
    if senders.is_none() {
        ui.data_mut(|d| d.insert_temp(open_id(), false));
    }
    senders
}

/// The windows the cards open: every sender's card, and what asks before a domain goes on a list.
pub(super) fn windows(app: &mut MailApp, ui: &mut Ui) {
    if offered(app) && ui.data(|d| d.get_temp::<bool>(open_id())).unwrap_or(false) {
        let senders = cached(app, ui);
        cards(app, ui, &senders);
    }
    confirmation(app, ui);
}

/// « Nouveaux expéditeurs [N] › » in `rect` ([`HEIGHT`] high) at the head of the list, and under it a card for each, side by side:
/// they go left and right, by the wheel, a drag or the round arrow at the end.
pub(super) fn strip(app: &mut MailApp, ui: &mut Ui, rect: Rect, senders: &[NewSender]) {
    let t = Tokens::get(ui.ctx());
    let wide = rect.width() >= super::D_ONE_LINE_MIN - 2.0 * super::D_SIDE_ROOM;
    // (Under the list's name, but in a narrow list.)
    let left = rect.min.x + if wide || rect.width() >= 480.0 { super::done::D_LEAD } else { 10.0 };
    // The heading: quiet, as a day's.
    let y = rect.min.y + HEAD_H / 2.0 + 2.0;
    let p = ui.painter().clone();
    let name = tl!("New senders");
    let count = senders.len().to_string();
    let font = regular(super::D_GROUP_TEXT);
    let name_w = p.layout_no_wrap(name.to_owned(), font.clone(), t.text_dim).size().x;
    let count_w = p.layout_no_wrap(count.clone(), regular(11.5), t.text_dim).size().x + 10.0;
    let head = Rect::from_min_max(pos2(left - 6.0, y - 12.0), pos2(left + name_w + 8.0 + count_w + 18.0, y + 12.0));
    let resp = ui
        .interact(head, ui.scope_id().with("new_senders_head"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tl!("Accept or block them before they come in here"));
    let said = crate::i18n::fmt(tl!("New senders ({count})"), &[("count", &count)]);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &said));
    app.hit.add("newSenders", 0, head);
    let ink = if resp.hovered() { t.text } else { t.text_dim };
    paint_clipped(&p, pos2(left, y), name_w + 2.0, name, font, ink);
    let badge = Rect::from_min_size(pos2(left + name_w + 8.0, y - 8.5), vec2(count_w, 17.0));
    p.rect_filled(badge, CornerRadius::same(4), t.pill_quiet);
    p.text(badge.center(), egui::Align2::CENTER_CENTER, &count, regular(11.5), t.text_dim);
    let c = pos2(badge.max.x + 9.0, y);
    p.line(vec![c + vec2(-2.0, -4.0), c + vec2(2.0, 0.0), c + vec2(-2.0, 4.0)], Stroke::new(1.4, ink));
    if resp.clicked() {
        ui.data_mut(|d| d.insert_temp(open_id(), true));
    }

    // The cards.
    let row = Rect::from_min_max(pos2(left, rect.min.y + HEAD_H), pos2(rect.max.x, rect.min.y + HEAD_H + CARD.y));
    let card_w = CARD.x.min(row.width() - 24.0).max(180.0);
    let step = card_w + CARD_GAP;
    let total = step * senders.len() as f32 - CARD_GAP;
    let mut chosen: Option<Chosen> = None;
    let to = egui::Id::unique("new_senders_scroll_to");
    let mut area = egui::ScrollArea::horizontal()
        .id_salt("new_senders_row")
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
    if let Some(x) = ui.data_mut(|d| d.remove_temp::<f32>(to)) {
        area = area.horizontal_scroll_offset(x);
    }
    let out = ui
        .scope_builder(egui::UiBuilder::new().max_rect(row).id_salt("new_senders_cards_row"), |ui| {
            area.show_viewport(ui, |ui, viewport| {
                let (all, _) = ui.allocate_exact_size(vec2(total.max(1.0), CARD.y), Sense::hover());
                for (i, sender) in senders.iter().enumerate() {
                    let x = step * i as f32;
                    if x + card_w < viewport.min.x || x > viewport.max.x {
                        continue;
                    }
                    let at = Rect::from_min_size(all.min + vec2(x, 0.0), vec2(card_w, CARD.y));
                    if let Some(asked) = strip_card(app, ui, &t, at, sender, i) {
                        chosen = Some(asked);
                    }
                }
            })
        })
        .inner;
    // The arrows, where there is more on that side.
    let (offset, most) = (out.state.clamped_offset().x, (total - row.width()).max(0.0));
    for (forward, wanted) in [(false, offset > 1.0), (true, offset < most - 1.0)] {
        if !wanted {
            continue;
        }
        let c = pos2(if forward { row.max.x - 18.0 } else { row.min.x + 4.0 }, row.center().y);
        let at = Rect::from_center_size(c, vec2(30.0, 30.0));
        let words = if forward { tl!("Next") } else { tl!("Previous") };
        let resp =
            ui.interact(at, ui.scope_id().with(("new_senders_arrow", forward)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words));
        app.hit.add("newSendersArrow", u64::from(forward), at);
        let p = ui.painter();
        p.circle(c, 15.0, if resp.hovered() { t.hover } else { t.menu }, Stroke::new(1.0, t.border));
        let way = if forward { 1.0 } else { -1.0 };
        p.line(vec![c + vec2(-2.0 * way, -4.5), c + vec2(2.5 * way, 0.0), c + vec2(-2.0 * way, 4.5)], Stroke::new(1.6, t.text));
        if resp.clicked() {
            let next = (offset + way * step).clamp(0.0, most);
            ui.data_mut(|d| d.insert_temp(to, next));
            ui.ctx().request_repaint();
        }
    }
    if let Some(chosen) = chosen {
        settle(app, ui, chosen);
    }
}

/// A sender's card of the row over the list, in `at`: their picture, name and address, the last subject, « Accepter », « Bloquer »,
/// and « … » for their whole domain.
fn strip_card(app: &mut MailApp, ui: &mut Ui, t: &Tokens, at: Rect, sender: &NewSender, i: usize) -> Option<Chosen> {
    const PAD: f32 = 12.0;
    let mut chosen = None;
    let p = ui.painter().clone();
    p.rect(at, CornerRadius::same(14), if t.dark { t.menu } else { t.panel }, Stroke::new(1.0, t.border_faint), egui::StrokeKind::Inside);
    app.hit.add("newSenderCard", i as u64, at);
    let picture = at.min + vec2(PAD + 18.0, PAD + 18.0);
    if let Some(m) = sender.ids.first().and_then(|id| app.session.mailbox.message(*id)).cloned() {
        crate::sender_images::avatar(app, ui, picture, 18.0, &m, &sender.who);
    }
    let (x, end) = (picture.x + 18.0 + 10.0, at.max.x - PAD);
    let named = !sender.who.name.trim().is_empty();
    let name_y = if named { picture.y - 8.5 } else { picture.y };
    paint_clipped(&p, pos2(x, name_y), end - x, sender.who.display(), semibold(14.0), t.text);
    if named {
        paint_clipped(&p, pos2(x, picture.y + 9.0), end - x, sender.who.email.trim(), regular(12.0), t.text_dim);
    }
    let y = at.min.y + 66.0;
    crate::icons::paint(&p, Rect::from_center_size(pos2(at.min.x + PAD + 7.0, y), vec2(13.0, 13.0)), "mail", t.text_dim, t.accent);
    let subject = if sender.subject.is_empty() { tl!("(no subject)") } else { sender.subject.as_str() };
    paint_clipped(&p, pos2(at.min.x + PAD + 20.0, y), end - at.min.x - PAD - 20.0, subject, regular(12.5), t.text_dim);

    let foot = Rect::from_min_max(pos2(at.min.x + PAD, at.max.y - PAD - super::card_buttons::HEIGHT), pos2(end, at.max.y - PAD));
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.scope_builder(egui::UiBuilder::new().max_rect(foot).layout(layout).id_salt(("new_sender", sender.account, &sender.who.email)), |ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
        let accept = button(ui, t, Kind::Soft, tl!("Accept"));
        app.hit.add(CARD_HITS[0], i as u64, accept.rect);
        if accept.clicked() {
            chosen = sender.ids.first().map(|id| Chosen::Run("junk.neverBlockSender", vec![*id]));
        }
        let block = button(ui, t, Kind::Quiet, tl!("Block"));
        app.hit.add(CARD_HITS[2], i as u64, block.rect);
        if block.clicked() {
            chosen = Some(Chosen::Run("junk.blockSender", sender.ids.clone()));
        }
        // The whole domain, a step further: it is a wide thing to put on a list.
        let Some(domain) = domain_of(sender) else { return };
        let more = Rect::from_min_size(pos2(foot.max.x - 28.0, foot.center().y - 14.0), vec2(28.0, 28.0));
        let words = tl!("The whole domain");
        let resp = ui.interact(more, ui.scope_id().with("more"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(words);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words));
        app.hit.add("newSenderCardMore", i as u64, more);
        if resp.hovered() {
            ui.painter().rect_filled(more, 8.0, t.hover);
        }
        crate::icons::paint(ui.painter(), Rect::from_center_size(more.center(), vec2(16.0, 16.0)), "more", t.text_dim, t.accent);
        egui::Popup::menu(&resp).show(|ui| {
            for (block, hit, words, tip) in [
                (false, CARD_HITS[1], tl!("Accept @{domain}"), tl!("Accept everyone who writes from this domain")),
                (true, CARD_HITS[3], tl!("Block @{domain}"), tl!("Block everyone who writes from this domain")),
            ] {
                let entry = ui.button(crate::i18n::fmt(words, &[("domain", domain)])).on_hover_text(tip);
                app.hit.add(hit, i as u64, entry.rect);
                if entry.clicked() {
                    chosen = Some(Chosen::Domain { block, sender: sender.clone() });
                    ui.close();
                }
            }
        });
    });
    chosen
}

/// The cards, in a window over the page while they are open: each sender with « Accepter », « Accepter @domaine » and « Bloquer ».
fn cards(app: &mut MailApp, ui: &mut Ui, senders: &[NewSender]) {
    let t = Tokens::get(ui.ctx());
    let ctx = ui.ctx().clone();
    let mut close = false;
    let mut act: Option<Chosen> = None;
    let modal = egui::Modal::new(egui::Id::unique("new_senders_cards"))
        .backdrop_color(Color32::from_black_alpha(110))
        .frame(Frame::new().fill(t.surface).corner_radius(CornerRadius::same(16)).inner_margin(Margin::same(22)))
        .show(&ctx, |ui| {
            ui.set_width(520.0_f32.min(ctx.content_rect().width() - 80.0).max(260.0));
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(tl!("New senders")).font(semibold(18.0)).color(t.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let x = ui.add(egui::Button::new(tl!("Close")).frame(false));
                    app.hit.add("newSendersClose", 0, x.rect);
                    if x.clicked() {
                        close = true;
                    }
                });
            });
            ui.label(
                egui::RichText::new(tl!("They wrote to you in the last two weeks: neither a contact, nor someone you wrote to."))
                    .font(regular(13.0))
                    .color(t.text_dim),
            );
            ui.add_space(8.0);
            egui::ScrollArea::vertical().max_height(ctx.content_rect().height() * 0.6).show(ui, |ui| {
                for (i, sender) in senders.iter().enumerate() {
                    if let Some(chosen) = card(app, ui, &t, sender, i) {
                        act = Some(chosen);
                    }
                }
            });
        });
    if modal.should_close() {
        close = true;
    }
    if let Some(chosen) = act {
        settle(app, ui, chosen);
    }
    if close {
        ui.data_mut(|d| d.insert_temp(open_id(), false));
    }
}

/// A sender's card in the window of all of them: who, how many and the last subject, and the buttons.
fn card(app: &mut MailApp, ui: &mut Ui, t: &Tokens, sender: &NewSender, i: usize) -> Option<Chosen> {
    let mut chosen = None;
    Frame::new().fill(t.surface_sunken).stroke(Stroke::new(1.0, t.border)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::same(12)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            sender_head(app, ui, t, sender);
            ui.add_space(6.0);
            chosen = buttons(app, ui, t, sender, i, MODAL_HITS);
        },
    );
    ui.add_space(8.0);
    chosen
}

/// Who a sender is: their picture, their name and address, how many messages and the last subject.
fn sender_head(app: &mut MailApp, ui: &mut Ui, t: &Tokens, sender: &NewSender) {
    ui.horizontal(|ui| {
        let (picture, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
        if let Some(m) = sender.ids.first().and_then(|id| app.session.mailbox.message(*id)).cloned() {
            crate::sender_images::avatar(app, ui, picture.center(), 17.0, &m, &sender.who);
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let name = sender.who.display().to_string();
            ui.add(egui::Label::new(egui::RichText::new(&name).font(semibold(14.0)).color(t.text)).truncate());
            if !sender.who.name.trim().is_empty() {
                ui.add(egui::Label::new(egui::RichText::new(sender.who.email.trim()).font(regular(12.0)).color(t.text_dim)).truncate());
            }
            let count = tln!(sender.ids.len(), "{n} message", "{n} messages");
            let said = if sender.subject.is_empty() { count } else { format!("{count} · {}", sender.subject) };
            ui.add(egui::Label::new(egui::RichText::new(said).font(regular(12.0)).color(t.text_dim)).truncate());
        });
    });
}

/// The domain of a sender's address, when it has one.
fn domain_of(sender: &NewSender) -> Option<&str> {
    sender.who.email.trim().rsplit_once('@').map(|(_, domain)| domain).filter(|domain| !domain.is_empty())
}

/// A sender's buttons: « Accepter » in ink and « Bloquer » in the red, after a hairline, and under them the two words that reach
/// the whole domain: « Accepter @domaine » and « Bloquer @domaine ». What was clicked. `hit` names them for the tests, `i` their
/// number.
fn buttons(app: &mut MailApp, ui: &mut Ui, t: &Tokens, sender: &NewSender, i: usize, hit: [&'static str; 4]) -> Option<Chosen> {
    let mut chosen = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
        let accept = button(ui, t, Kind::Main, tl!("Accept"));
        app.hit.add(hit[0], i as u64, accept.rect);
        if accept.clicked() {
            chosen = sender.ids.first().map(|id| Chosen::Run("junk.neverBlockSender", vec![*id]));
        }
        // What sends away stands apart, behind a hairline.
        let (line, _) = ui.allocate_exact_size(vec2(1.0, 18.0), Sense::hover());
        ui.painter().line_segment([line.center_top(), line.center_bottom()], Stroke::new(1.0, t.border_strong));
        let block = button(ui, t, Kind::Danger, tl!("Block"));
        app.hit.add(hit[2], i as u64, block.rect);
        if block.clicked() {
            chosen = Some(Chosen::Run("junk.blockSender", sender.ids.clone()));
        }
    });
    if let Some(domain) = domain_of(sender) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
            let label = crate::i18n::fmt(tl!("Accept @{domain}"), &[("domain", domain)]);
            let all = button(ui, t, Kind::Link, &label).on_hover_text(tl!("Accept everyone who writes from this domain"));
            app.hit.add(hit[1], i as u64, all.rect);
            if all.clicked() {
                chosen = Some(Chosen::Domain { block: false, sender: sender.clone() });
            }
            let label = crate::i18n::fmt(tl!("Block @{domain}"), &[("domain", domain)]);
            let all = button(ui, t, Kind::DangerLink, &label).on_hover_text(tl!("Block everyone who writes from this domain"));
            app.hit.add(hit[3], i as u64, all.rect);
            if all.clicked() {
                chosen = Some(Chosen::Domain { block: true, sender: sender.clone() });
            }
        });
    }
    chosen
}

/// Do what a button asked: a command on the sender's messages, or a domain's list, which asks first when it can hurt.
fn settle(app: &mut MailApp, ui: &mut Ui, chosen: Chosen) {
    match chosen {
        Chosen::Run(command, ids) => {
            let _ = app.run(command, json!({"ids": ids}));
        }
        Chosen::Domain { block, sender } => {
            let Some(domain) = domain_of(&sender).map(str::to_owned) else { return };
            let pending = Pending { block, domain, ids: sender.ids.clone(), account: sender.account };
            if block || risky(app, &pending.domain) {
                ui.data_mut(|d| d.insert_temp(confirm_id(), pending));
            } else {
                put_on_list(app, &pending);
            }
        }
    }
}

/// Whether `domain` holds people with nothing to do with one sender: a public mail provider's, or one of the person's own
/// mailboxes' (whose colleagues write from it).
pub(super) fn risky(app: &MailApp, domain: &str) -> bool {
    let domain = domain.trim().to_ascii_lowercase();
    PUBLIC_PROVIDERS.contains(&domain.as_str())
        || app.session.mailbox.accounts.iter().any(|a| a.email.trim().rsplit_once('@').is_some_and(|(_, own)| own.eq_ignore_ascii_case(&domain)))
}

/// Put the pending domain on its list: Safe Senders, or Blocked Senders with the sender's messages sent to Junk E-mail.
fn put_on_list(app: &mut MailApp, pending: &Pending) {
    if pending.block {
        let account = app.session.mailbox.junk_owner(pending.account);
        let entry = format!("@{}", pending.domain);
        let _ = app.run("junk.add", json!({"list": "blocked", "entry": entry, "account": account}));
        let _ = app.run("junk.blockSender", json!({"ids": pending.ids}));
    } else if let Some(id) = pending.ids.first() {
        let _ = app.run("junk.neverBlockDomain", json!({"ids": [id]}));
    }
}

/// What a domain's confirmation answered.
enum Answer {
    Cancel,
    SenderOnly,
    Domain,
}

/// The window that asks before a domain goes on a list: what it does, a warning where the domain is a wide one, and the sender
/// alone as the way out.
fn confirmation(app: &mut MailApp, ui: &mut Ui) {
    let Some(pending) = ui.data(|d| d.get_temp::<Pending>(confirm_id())) else { return };
    let t = Tokens::get(ui.ctx());
    let ctx = ui.ctx().clone();
    let wide = risky(app, &pending.domain);
    let mut answer: Option<Answer> = None;
    let modal = egui::Modal::new(egui::Id::unique("new_senders_domain_confirm"))
        .backdrop_color(Color32::from_black_alpha(110))
        .frame(Frame::new().fill(t.surface).corner_radius(CornerRadius::same(16)).inner_margin(Margin::same(22)))
        .show(&ctx, |ui| {
            ui.set_width(420.0_f32.min(ctx.content_rect().width() - 80.0).max(260.0));
            let title = if pending.block { tl!("Block @{domain}?") } else { tl!("Accept @{domain}?") };
            let title = crate::i18n::fmt(title, &[("domain", &pending.domain)]);
            ui.label(egui::RichText::new(title).font(semibold(17.0)).color(t.text));
            ui.add_space(6.0);
            let said = if pending.block {
                tl!("Everything that comes from this domain will go to Junk E-mail from now on.")
            } else {
                tl!("Everything that comes from this domain will come in here from now on, whoever writes it.")
            };
            ui.add(egui::Label::new(egui::RichText::new(said).font(regular(13.5)).color(t.text_dim)).wrap());
            if wide {
                ui.add_space(8.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(tl!(
                            "This domain is a public mail provider's, or one of your own mailboxes': it holds many people who have nothing to do with this sender."
                        ))
                        .font(semibold(13.0))
                        .color(t.orange),
                    )
                    .wrap(),
                );
            }
            ui.add_space(14.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                let cancel = button(ui, &t, Kind::Quiet, tl!("Cancel"));
                app.hit.add("newSenderConfirmCancel", 0, cancel.rect);
                if cancel.clicked() {
                    answer = Some(Answer::Cancel);
                }
                // On a wide domain the sender alone is the way that carries on; else it is the domain.
                if wide {
                    let alone = button(ui, &t, Kind::Main, tl!("This sender only"));
                    app.hit.add("newSenderConfirmSender", 0, alone.rect);
                    if alone.clicked() {
                        answer = Some(Answer::SenderOnly);
                    }
                }
                let label = crate::i18n::fmt(if pending.block { tl!("Block @{domain}") } else { tl!("Accept @{domain}") }, &[("domain", &pending.domain)]);
                let kind = match (pending.block, wide) {
                    (true, _) => Kind::Danger,
                    (false, true) => Kind::Quiet,
                    (false, false) => Kind::Main,
                };
                let all = button(ui, &t, kind, &label);
                app.hit.add("newSenderConfirmDomain", 0, all.rect);
                if all.clicked() {
                    answer = Some(Answer::Domain);
                }
            });
        });
    if modal.should_close() {
        answer = Some(Answer::Cancel);
    }
    let Some(answer) = answer else { return };
    ui.data_mut(|d| d.remove::<Pending>(confirm_id()));
    match answer {
        Answer::Cancel => {}
        Answer::SenderOnly => {
            let command = if pending.block { "junk.blockSender" } else { "junk.neverBlockSender" };
            let ids = if pending.block { pending.ids.clone() } else { pending.ids.iter().take(1).copied().collect() };
            let _ = app.run(command, json!({"ids": ids}));
        }
        Answer::Domain => put_on_list(app, &pending),
    }
}
