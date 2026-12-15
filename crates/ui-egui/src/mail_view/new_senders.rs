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
//! Over the list the newest of them stands as a card with its buttons, not as a thin band that goes unseen (Spark has cards): one
//! click settles it and the next takes its place; « Voir tout » opens the cards of all of them. Their buttons are the design
//! system's (`card_buttons.rs`): « Accepter » in ink, « Bloquer » in the red after a hairline, and under them the two words that
//! reach the whole domain, « Accepter @domaine » and « Bloquer @domaine ». A domain is a wide thing to put on a list: blocking one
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

use egui::{Color32, CornerRadius, Frame, Margin, Sense, Stroke, Ui, pos2, vec2};
use mailcraft_engine::Session;
use mailcraft_model::{Address, FolderKind, Id};
use serde_json::json;

use super::card_buttons::{Kind, button};
use crate::MailApp;
use crate::theme::{Tokens, paint_clipped, regular, semibold};

/// How far back a sender counts as new.
pub(crate) const DAYS: i64 = 14;
/// The room over and under the card over the list.
const BAND_ROOM: f32 = 8.0;
/// The card over the list: the room left of it, and its title's line.
const CARD_LEFT: f32 = 12.0;
const HEAD_H: f32 = 22.0;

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

/// The card « Nouveaux expéditeurs (N) » over the list, where there are some: the newest of them with its buttons, and « Tout voir »
/// (a click on its title) for the cards of all of them.
pub(super) fn band(app: &mut MailApp, ui: &mut Ui) {
    over_list(app, ui);
    confirmation(app, ui);
}

fn over_list(app: &mut MailApp, ui: &mut Ui) {
    // (Its cards close with it: they don't open again by themselves with the next new sender.)
    if !offered(app) {
        ui.data_mut(|d| d.insert_temp(open_id(), false));
        return;
    }
    let senders = cached(app, ui);
    if senders.is_empty() {
        ui.data_mut(|d| d.insert_temp(open_id(), false));
        return;
    }
    let t = Tokens::get(ui.ctx());
    let mut chosen: Option<Chosen> = None;
    let mut open = false;
    // (Room round the card: left, right of the list's scroll lane, and over and under.)
    let room = egui::Margin {
        left: CARD_LEFT as i8,
        right: (super::lane_width(app) + 8.0).min(100.0) as i8,
        top: (BAND_ROOM / 2.0) as i8,
        bottom: (BAND_ROOM / 2.0) as i8,
    };
    // (A signal's wash: a card to be seen, as Spark's is, not a line among the rows.)
    Frame::new()
        .fill(t.accent_soft)
        .stroke(Stroke::new(1.0, t.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(12))
        .outer_margin(room)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let (head, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HEAD_H), Sense::click());
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            let title = crate::i18n::fmt(tl!("New senders ({count})"), &[("count", &senders.len().to_string())]);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &title));
            app.hit.add("newSenders", 0, head);
            let p = ui.painter();
            let chevron = pos2(head.max.x - 6.0, head.center().y);
            p.line(
                vec![chevron + vec2(-2.5, -5.0), chevron + vec2(2.5, 0.0), chevron + vec2(-2.5, 5.0)],
                Stroke::new(1.6, if resp.hovered() { t.text } else { t.text_dim }),
            );
            let mut right = head.max.x - 20.0;
            if senders.len() > 1 {
                let all = tl!("See all");
                right -= p.text(pos2(right, head.center().y), egui::Align2::RIGHT_CENTER, all, regular(13.0), t.text_dim).width() + 10.0;
            }
            paint_clipped(p, pos2(head.min.x, head.center().y), (right - head.min.x).max(0.0), &title, semibold(14.5), t.text);
            if resp.clicked() {
                open = true;
            }
            ui.add(
                egui::Label::new(egui::RichText::new(tl!("Accept or block them before they come in here")).font(regular(12.5)).color(t.text_dim))
                    .wrap(),
            );
            ui.add_space(8.0);
            if let Some(newest) = senders.first() {
                sender_head(app, ui, &t, newest);
                ui.add_space(8.0);
                chosen = buttons(app, ui, &t, newest, 0, CARD_HITS);
            }
        });
    if open {
        ui.data_mut(|d| d.insert_temp(open_id(), true));
    }
    if let Some(chosen) = chosen {
        settle(app, ui, chosen);
    }
    cards(app, ui, &senders);
}

/// The cards, in a window over the page while they are open: each sender with « Accepter », « Accepter @domaine » and « Bloquer ».
fn cards(app: &mut MailApp, ui: &mut Ui, senders: &[NewSender]) {
    if !ui.data(|d| d.get_temp::<bool>(open_id())).unwrap_or(false) {
        return;
    }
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
