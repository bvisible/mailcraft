// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the mailboxes a hosting page hands MailCraft (maintenance#1630).

//! The mailboxes a hosting page hands MailCraft, so that it opens them without a form or a password.
//!
//! The page (Neoffice's `/neomail` in the desk, or Neodesk's window, which frame the browser build) sets, before
//! MailCraft starts:
//!
//! ```js
//! window.mailcraftJmap = { accounts: [{
//!   email: "jane@example.com",   // the mailbox, MailCraft's account key
//!   name: "Jane Doe",            // the name on sent mail
//!   session: "https://…",        // its JMAP session URL
//!   account: "jane@example.com", // optional: the name of the server's account for it, which Nora names it by
//!                                // when the session URL's query has no `account`; else `email` (nora.rs)
//!   username: "jane@example.com",
//!   secret: "<token>",           // kept in this tab's memory only, never stored
//!   scheme: "bearer",            // or "basic"
//!   signature: { html: "…", text: "…",   // optional: the mailbox's signature in Neoffice
//!     logo: { data: "<base64>", name: "logo.png", alt: "…", width: 120 },  // a company's logo, by its bytes
//!     layout: "pictureLeft",             // where it goes: "pictureLeft" or "pictureAbove"
//!     pictures: [{ data, name, alt, width, lead: true }, …],  // or every picture in reading order, the first one
//!                                        // beside or above the words when `lead` (then `logo` is not read); one
//!                                        // that is a link says where it leads: `href: "https://…"` (a banner)
//!     placed_html: "…" }                 // with `pictures`: `html` without any of them, nor a link they leave
//!                                        // holding nothing; read in place of `html` when MailCraft takes some of
//!                                        // them (`html` stays for the builds that place one picture)
//!   settings: "https://…",       // optional: where the site sets it up (its servers, its password): File › Info's
//!                                // Settings opens it; else, on Neoffice's facade, its Webmail Account (hosted.rs)
//! }], language: "fr",           // the person's language: MailCraft draws in it for « System default »
//!   product: "NeoMail",          // the name the person reads, shown wherever MailCraft names itself
//!   signatures: "https://…",     // where the site writes these mailboxes' signatures: File › Signatures links there
//!   accounts_home: "https://…",  // optional: where the site lists these mailboxes, to add or change one: File › Info
//!                                // links there (else, on Neoffice's facade, its Webmail Accounts: hosted.rs)
//!   chrome: "menu",              // optional: the page draws MailCraft's navigation in its own menu (below)
//!   share: true,                 // optional: the page takes a message to share in its team chat (below)
//!   tasks: true,                 // optional: the page takes a message as a task between colleagues (below)
//!   attachments: ["drive", "scan", "edit"],  // optional: what the page does with an attachment (below)
//!   modules: [{ id: "synk", title: "Synk", icon: "chatSynk" }],  // optional: modules the page draws (below)
//!   lights: { width: 72, height: 38 } };  // optional: the window's top is MailCraft's, but for this corner (below)
//! ```
//!
//! **A page that takes a message to share in its team chat** (`share: true`, Neoffice's desk, whose chat is Synk):
//! Share in Synk, in the Respond group of Mail's Home tab and in a message's context menu, posts to `window.parent`, on
//! MailCraft's own origin, for the message in the reading pane of a mailbox the page handed over that its server has
//! (mailcraft_ui_egui::host_share):
//!
//! ```js
//! { type: "mailcraft:share", account: "ada@example.org", email: "<its id on the server>" }
//! ```
//!
//! Only on the person's click, and nothing of the message but its id: the page asks where to share it, and its server
//! reads the message itself, under its own rules of who may. Absent or anything but `true`, nothing is offered.
//!
//! The same page gets **Chat in Synk** too (a menu button beside Share in Synk, and two entries of the context menu):
//! with the sender of the message in the reading pane, or with everyone of it, on the same messages and the same
//! terms; the page opens the conversation with those of them who use its chat (its server reads the addresses):
//!
//! ```js
//! { type: "mailcraft:chat", account: "ada@example.org", email: "<its id on the server>", who: "sender" }  // or "all"
//! ```
//!
//! **A page that takes a message as a task between colleagues** (`tasks: true`, Neoffice's desk, whose tasks open in a
//! drawer beside the message): Give as a Task, in the Respond group of Mail's Home tab and in a message's context menu,
//! posts the same way, for the same messages (mailcraft_ui_egui::host_tasks):
//!
//! ```js
//! { type: "mailcraft:task", account: "ada@example.org", email: "<its id on the server>" }
//! ```
//!
//! Only on the person's click, and nothing of the message but its id: the page opens its tasks on it, and its server
//! reads the message itself. Absent or anything but `true`, nothing is offered.
//!
//! **A page that does things with an attachment** (`attachments`, a list among `"drive"`, `"scan"` and `"edit"`;
//! Neoffice's desk, which lists what the person may do there): an attachment's menu in the reading pane offers, after
//! Save As, Save to Drive… (`"drive"`: the page asks for a folder of its Drive and saves the file there), Send to Scanned
//! Documents (`"scan"`, for a PDF or a picture only) and Open in NeoDoc, NeoGrille, NeoPrés or NeoPDF (`"edit"`, for a
//! `.docx`, `.xlsx`, `.pptx` or `.pdf` only: the page saves it in its Drive and opens it in that editor), for an
//! attachment of a message of a mailbox the page handed over that its server has (mailcraft_ui_egui::host_attachments).
//! A click posts, as above:
//!
//! ```js
//! { type: "mailcraft:attachment", action: "drive",       // or "scan", "edit"
//!   account: "ada@example.org", email: "<its id on the server>",
//!   attachment: { index: 1, count: 3, name: "Invoice 118.pdf", size: 12700, mime: "application/pdf", cid: "" } }
//! ```
//!
//! `attachment` is what MailCraft knows of the file, never its bytes: its rank among the message's attachments as
//! MailCraft counts them (the pictures of the text among them, an attached message one file) and how many it counts,
//! its name as the message gives it, its size in bytes, its type and its Content-ID (without angle brackets, empty when
//! it has none). The page's server reads the message itself and finds the file by what identifies it, the rank only
//! telling apart files that are otherwise alike, and only when it counts as many. A word MailCraft doesn't know is left
//! out; absent, or a list of none of them, nothing is offered.
//!
//! **A page that draws modules of its own** (`modules`, Neodesk's NeoMail window, which draws Synk, its chat: at most
//! four, each an `id` of lower-case letters, digits and hyphens, a `title`, an `icon` among MailCraft's own or its
//! chat icon; mailcraft_ui_egui::host_modules): each has a button in the module bar after Calendar's. Chosen,
//! MailCraft keeps its title bar, its module bar and its status bar and leaves the rest of its page empty, and tells
//! the page, at each change, where that is in CSS pixels of its own page, or that the page has nothing to draw there
//! (`rect: null`) while something of MailCraft's stands over it (a dialog, a menu, Backstage), or that its own module
//! is back (`id: null`). With the place comes MailCraft's look (`look`: light or dark, the colours of its palette as
//! `#rrggbb`, its interface font), for the page to draw its module as MailCraft draws its own; told again when it
//! changes. The page gives a button its badge, and may bring its module into view (a conversation it opens there);
//! MailCraft takes them from `window.parent` on its own origin only:
//!
//! ```js
//! { type: "mailcraft:module", id: "synk", rect: { x: 48, y: 38, width: 1132, height: 732 },
//!   look: { dark: true, font: "Inter", colors: { canvas: "#0f161f", panel: "#141414", accent: "#58b8fe", … } } }
//! { type: "mailcraft:module", id: "synk", rect: null }                // something of MailCraft's over its place
//! { type: "mailcraft:module", id: null, rect: null }                  // MailCraft's own module back
//! { type: "mailcraft:module-badge", id: "synk", badge: 3 }            // from the page: a number, a short text, or null
//! { type: "mailcraft:module-show", id: "synk" }                       // from the page: its module into view
//! ```
//!
//! **A page whose window has no title bar** (`lights`, Neodesk's NeoMail window on a Mac: the room, in CSS pixels, that the
//! system's three buttons take over the page's top left corner): MailCraft keeps that corner clear and its own window goes up to
//! the top (mailcraft_ui_egui::host_window). It tells the page, at each change, what of its top is free, in CSS pixels of its own
//! page, for the page to lay there what moves the window; nothing is while something of MailCraft's stands over it:
//!
//! ```js
//! { type: "mailcraft:window", drag: [{ x: 0, y: 0, width: 194, height: 38 }, …] }
//! ```
//!
//! **A page that draws the navigation in its own menu** (`chrome: "menu"`, Neoffice's desk at `/app/neomail`; absent
//! or anything else, MailCraft draws everything as it always does, as in Neodesk): MailCraft draws no module bar and,
//! in Mail, no folder pane, not even its strip, so that the message list starts at the left edge; the ribbon with its
//! search box, the list, the reading pane, the side panes of Calendar, People and Notes and every shortcut stay
//! (mailcraft_ui_egui::host_menu, host_menu.rs). It posts to `window.parent`, on its own origin (`location.origin`,
//! never `"*"`), and to nobody when it is not framed:
//!
//! ```js
//! { type: "mailcraft:ready", version: "0.5.2+8b7972c" }  // once, when it has started and read the handover
//! { type: "mailcraft:state",                              // after it, then at each change: at most every 250 ms,
//!   module: "mail",                                       //   never twice the same; "calendar", "people", "notes"
//!   account: "ada@example.org",   // the mailbox shown in Mail, or null (another one, a search of every mailbox)
//!   folder: "F-inbox-id",         // its folder shown, by its server's id, or null (a search shows what it found)
//!   favorites: [{ account, folder, name, unread }],      // the Favourites of these mailboxes, as the pane lists them
//!   accounts: [{ email, name,     // the mailboxes handed over, in the page's order (no other: none added by hand),
//!     unread,                     //   as the page wrote them; the unread mail of the Inbox
//!     folders: [{ id, name, role, parent, unread, selectable, count }] }],  // every folder, in the pane's order
//!   views: ["mail", "calendar", "people", "notes"] }     // the views offered here, in MailCraft's order
//! ```
//!
//! A folder's `name` is the one MailCraft shows (a special folder's in the interface's language), its `role` one of
//! `inbox`, `sent`, `drafts`, `archive`, `spam`, `trash`, `outbox` or null, its `parent` its parent's `id` or null,
//! `unread` the unread messages MailCraft knows of (not the server's count), `count` the number MailCraft's pane shows
//! beside it, by the pane's own rule (`{ value, kind: "unread" }` for most folders, `{ value, kind: "total" }` for
//! Drafts, Outbox and Junk Email, whose every message the pane counts in brackets, or null when the pane shows none:
//! the page shows this one, so that its menu and the pane never disagree), and `id` its server's id, or `local:<n>`
//! for a folder only MailCraft has so far (an Outbox, one made here the server is yet to hear of). `views` has
//! `notes` only where Notes are offered (where `view.notes` is not refused). Nothing else
//! leaves: no message, no address but the mailboxes' own, no token. The page drives MailCraft by posting to the
//! frame, on its own origin:
//!
//! ```js
//! { type: "mailcraft:command", id: 7, name: "folder.select", params: { account: "ada@example.org", folder: "F-inbox-id" } }
//! ```
//!
//! and only these, each run as MailCraft's own button or box runs it: `view.mail`, `view.calendar`, `view.people`,
//! `view.notes` (refused where Notes are not offered), `mail.new` (from the mailbox shown), all with `{}`;
//! `folder.select` with `{ account, folder }` (a mailbox the page handed over, any case, and a folder's `id` from the
//! state); `search` with `{ query }` (what the search box does with what is typed: Mail in front, empty text
//! searches for nothing); `message.open` with `{ account, id }` (a mailbox the page handed over and an email's id on
//! its server, a JMAP id: Mail in front, the message's folder shown and the message selected and in the reading pane,
//! as a click in the list does; one MailCraft hasn't got yet, a link from a notification, is read from its server
//! first by its id alone, and the answer waits for it, 30 seconds at most: refused when the server hasn't got it, when
//! it didn't come in time, or with what went wrong). Any other name, a parameter it doesn't take, or an `id` that is
//! neither a number nor a text of 64 characters at most is refused. Each command is answered:
//!
//! ```js
//! { type: "mailcraft:command-done", id: 7, ok: true }
//! { type: "mailcraft:command-done", id: 7, ok: false, error: "<why, in the interface's language>" }
//! ```
//!
//! A message is taken only from `window.parent`, on MailCraft's own origin (`event.source === window.parent &&
//! event.origin === location.origin`); anything else, a message that is no command, or one over 64 KiB, is ignored.
//!
//! When the server refuses a token (it expired, or died with the session that asked for it), MailCraft calls
//! `window.mailcraftJmapRenew()` if the page has it: a promise of `{ accounts: [...] }` with new secrets, as above; the
//! mailbox then signs in again, once. An answer that leaves a mailbox out means the page gives it no more: the mailbox
//! asks for a reload. No answer (a promise that fails, gives no `accounts`, or doesn't settle within 20 seconds), or one
//! that names the mailbox without a secret, is asked again a few seconds later, three times (renewal.rs,
//! jmap_services.rs). A page without the function has no renewal to give: the mailbox asks for a reload at once.
//!
//! A page that can fetch what a browser tab may not read itself (another site's bytes: `/neomail` asks its server,
//! Neodesk its own process) offers `window.mailcraftFetchUrl(url)`, a promise of `{ status, contentType, bytes }`
//! (`bytes` a `Uint8Array`), or one that fails with the reason in its message: the pictures a message links to, once
//! the person asked to see them, are then fetched through it. A page without it has no pictures from the web.
//!
//! The person signed in to the page may be named in the address, as for the document editors (`?author=Jeanne%20Muster`).
//!
//! It is read on this page, or on the page that frames it when that one is of the same origin (reading another
//! origin's window throws, which reads as nothing). Nothing secret travels in the address. With host accounts,
//! MailCraft keeps no secret between visits: the interface settings, and a copy of the mailboxes as the last visit left
//! them for the person the page names (`person: "jane@example.com"`, optional), in the browser's IndexedDB, unless the
//! page says `cache: false` (hosted/cache.rs). A page that signs the person out deletes it:
//! `indexedDB.deleteDatabase("neomail")`.
// Read by the start of the browser shell (web.rs), the pictures through the page too (`fetch_url`); the name of the
// person signed in (`author`) waits for the step that uses it.
#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use mailcraft_jmap::Auth;
use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::credentials::{Credentials, Renewal};
use crate::renewal;

/// The most mailboxes taken from the page.
const MAX_ACCOUNTS: u32 = 20;
/// How long the page has to answer a renewal, in milliseconds: one that doesn't settle is no answer.
const RENEW_WAIT_MS: i32 = 20_000;
/// What the timer of a renewal resolves with, told from any answer of the page.
const TIMED_OUT: &str = "mailcraft:renew-timed-out";
/// The longest name of the signed-in person taken from the address.
const MAX_AUTHOR_CHARS: usize = 128;
/// The longest text of a signature taken from the page (its HTML: page_signature.rs, `MAX_SIGNATURE_HTML`).
const MAX_SIGNATURE_TEXT: usize = 10_000;

/// A mailbox the page handed over (hosted.rs, built everywhere so that what reads it is tested natively).
pub use crate::hosted::HostAccount;

pub(crate) fn get(target: &JsValue, key: &str) -> Option<JsValue> {
    js_sys::Reflect::get(target, &JsValue::from_str(key)).ok().filter(|value| !value.is_undefined() && !value.is_null())
}

fn text(target: &JsValue, key: &str) -> String {
    get(target, key).and_then(|v| v.as_string()).map(|s| s.trim().to_string()).unwrap_or_default()
}

/// The page itself, then the page that frames it when it is of the same origin (Nora's way through the page is
/// looked for there too, nora.rs).
pub(crate) fn windows() -> Vec<JsValue> {
    let Some(window) = web_sys::window() else { return Vec::new() };
    let own = JsValue::from(window.clone());
    let mut all = vec![own.clone()];
    if let Ok(Some(parent)) = window.parent() {
        let parent = JsValue::from(parent);
        // A top page is its own parent; another origin's `document` can't be read.
        if parent != own && get(&parent, "document").is_some() {
            all.push(parent);
        }
    }
    all
}

fn handed() -> Option<JsValue> {
    windows().iter().find_map(|w| get(w, "mailcraftJmap").filter(JsValue::is_object))
}

/// The mailboxes handed over, the incomplete ones left out (at most 20). Empty when the page hands none: MailCraft is
/// then the program it is without a page.
pub fn accounts() -> Vec<HostAccount> {
    handed().map(|host| parse(&host, true)).unwrap_or_default()
}

/// The hosting page's answer to `mailcraftJmapRenew()`.
pub struct Renewed {
    /// The complete mailboxes it gives, with their new secrets.
    pub accounts: Vec<HostAccount>,
    /// Every address it names (lower case), complete or not: one named without a secret has none to give yet.
    pub named: Vec<String>,
}

/// The page's `window.mailcraftJmapRenew`, and the window it belongs to.
fn renewal() -> Option<(JsValue, js_sys::Function)> {
    windows().into_iter().find_map(|w| {
        let f = get(&w, "mailcraftJmapRenew").filter(JsValue::is_function)?;
        Some((w, js_sys::Function::from(f)))
    })
}

/// Whether the hosting page can renew tokens at all (`window.mailcraftJmapRenew`).
pub fn can_renew() -> bool {
    renewal().is_some()
}

/// New tokens for the mailboxes from the hosting page's `window.mailcraftJmapRenew()`, when the server refused the ones
/// it had given: the page's answer, which may leave mailboxes out, or name none. `None` when there is no answer: the
/// page offers no such function, its promise fails or doesn't settle within [`RENEW_WAIT_MS`], or it gives no `accounts`.
pub async fn renew() -> Option<Renewed> {
    let (window, renew) = renewal()?;
    let promise = renew.call0(&window).ok()?;
    // A page that never answers (a request of its own that hangs) must not hold the mailbox up for good.
    let timer = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_1(&resolve, RENEW_WAIT_MS, &JsValue::from_str(TIMED_OUT));
        }
    });
    let raced = js_sys::Promise::race(&js_sys::Array::of2(&js_sys::Promise::resolve(&promise), &timer));
    let answer = JsFuture::from(raced).await.ok()?;
    if answer.as_string().as_deref() == Some(TIMED_OUT) {
        return None;
    }
    let list = get(&answer, "accounts").filter(js_sys::Array::is_array)?;
    let named = js_sys::Array::from(&list)
        .iter()
        .take(MAX_ACCOUNTS as usize)
        .map(|item| text(&item, "email").to_lowercase())
        .filter(|e| e.contains('@'))
        .collect();
    // A renewal brings new secrets only: the signatures it hands again are not read.
    Some(Renewed { accounts: parse(&answer, false), named })
}

/// The page's `window.mailcraftFetchUrl`, and the window it belongs to.
fn url_fetcher() -> Option<(JsValue, js_sys::Function)> {
    windows().into_iter().find_map(|w| {
        let f = get(&w, "mailcraftFetchUrl").filter(JsValue::is_function)?;
        Some((w, js_sys::Function::from(f)))
    })
}

/// Whether the hosting page fetches pictures on the web for MailCraft (`window.mailcraftFetchUrl`): a browser tab
/// can't read another site's bytes by itself.
pub fn fetches_urls() -> bool {
    url_fetcher().is_some()
}

/// A picture a message links to, fetched by the hosting page's `window.mailcraftFetchUrl(url)` for a window that may
/// not reach other sites itself: its bytes when the page got it (status 2xx, at most `max` bytes), else why not (a
/// promise that fails says why in its message). `None` when the page offers no such function.
pub async fn fetch_url(url: &str, max: usize) -> Option<Result<Vec<u8>, String>> {
    let (window, fetch) = url_fetcher()?;
    Some(fetched(&window, &fetch, url, max).await)
}

async fn fetched(window: &JsValue, fetch: &js_sys::Function, url: &str, max: usize) -> Result<Vec<u8>, String> {
    let promise = fetch.call1(window, &JsValue::from_str(url)).map_err(|e| reason(&e))?;
    let answer = JsFuture::from(js_sys::Promise::resolve(&promise)).await.map_err(|e| reason(&e))?;
    match get(&answer, "status").and_then(|s| s.as_f64()).filter(|s| (0.0..1000.0).contains(s)).map(|s| s as u16) {
        Some(status) if (200..300).contains(&status) => {}
        Some(status) => return Err(format!("HTTP {status}")),
        None => return Err("the page could not fetch it".into()),
    }
    // Viewed as bytes whatever they are (a Uint8Array or an ArrayBuffer of any window: `instanceof` fails from one window
    // to another), and measured before they are copied in.
    let bytes = get(&answer, "bytes").filter(JsValue::is_object).ok_or("the page gave no picture")?;
    let bytes = js_sys::Uint8Array::new(&bytes);
    if bytes.length() == 0 {
        return Err("the page gave no picture".into());
    }
    if usize::try_from(bytes.length()).unwrap_or(usize::MAX) > max {
        return Err(format!("the picture is larger than {max} bytes"));
    }
    Ok(bytes.to_vec())
}

fn reason(error: &JsValue) -> String {
    error.as_string().or_else(|| error.dyn_ref::<js_sys::Error>().map(|e| String::from(e.message()))).unwrap_or_else(|| format!("{error:?}"))
}

/// The name of the person signed in to the hosting page, from the address (`?author=Jeanne%20Muster`), as the document
/// editors read it: trimmed, at most 128 characters; `None` when there is none.
pub fn author() -> Option<String> {
    let name: String = query_param("author")?.trim().chars().take(MAX_AUTHOR_CHARS).collect();
    let name = name.trim_end().to_string();
    (!name.is_empty()).then_some(name)
}

/// A `?key=value` of the page's address, decoded as a form is (`+` is a space).
fn query_param(key: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&search).ok()?.get(key)
}

/// The complete mailboxes of `{ accounts: [...] }` (at most 20, each address once), with their signatures when
/// `signatures` (not for a renewal, which brings new secrets only).
fn parse(host: &JsValue, signatures: bool) -> Vec<HostAccount> {
    let Some(list) = get(host, "accounts").filter(js_sys::Array::is_array) else { return Vec::new() };
    let mut out: Vec<HostAccount> = Vec::new();
    for item in js_sys::Array::from(&list).iter().take(MAX_ACCOUNTS as usize) {
        let signature = get(&item, "signature").filter(|_| signatures).map(|given| signature(&given)).unwrap_or_default();
        let account = HostAccount {
            email: text(&item, "email"),
            name: text(&item, "name"),
            session: text(&item, "session"),
            account: text(&item, "account"),
            username: text(&item, "username"),
            secret: text(&item, "secret"),
            bearer: text(&item, "scheme").eq_ignore_ascii_case("bearer"),
            signature,
            // A mailbox shared with the person, as the page says (Nora asks before she writes in it).
            shared: get(&item, "shared").and_then(|v| v.as_bool()) == Some(true),
            // Where the page's site sets it up (File › Info's Settings, hosted.rs `settings_page`).
            settings: text(&item, "settings"),
        };
        if complete(&account) && !out.iter().any(|a| a.email.eq_ignore_ascii_case(&account.email)) {
            out.push(account);
        }
    }
    out
}

// //// Neoffice — the page's own signature builder, opened in place from File › Signatures (hosted_signatures.rs of the window).
/// How the page opens its signature builder over MailCraft (`mailcraftSignaturesOpen()`, on the page or on the page of
/// the same origin that frames it: the desk's NeoMail page of Neoffice); `None` when it has none, and File › Signatures
/// then opens the address where its site writes the signatures ([`signatures`]) in a new tab.
pub fn signatures_open() -> Option<Box<dyn Fn()>> {
    let (owner, open) = windows()
        .into_iter()
        .find_map(|w| get(&w, "mailcraftSignaturesOpen").filter(JsValue::is_function).map(|f| (w, js_sys::Function::from(f))))?;
    Some(Box::new(move || {
        if open.call0(&owner).is_err() {
            log::warn!("the page's signature builder couldn't be opened");
        }
    }))
}

/// The signature a page gives a mailbox: its HTML (`placed_html` beside the pictures MailCraft takes, else `html`) and
/// its text within their lengths, and a company's logo by its bytes with its place, as far as MailCraft takes them
/// (page_signature.rs).
fn signature(given: &JsValue) -> crate::page_signature::PageSignature {
    use crate::page_signature::{MAX_PAGE_PICTURES, PagePicture, PageSignature, layout, link, picture, taken_html};
    let taken = |given: &JsValue| -> Option<PagePicture> {
        let width = get(given, "width").and_then(|v| v.as_f64());
        picture(&text(given, "data"), &text(given, "name"), &text(given, "alt"), width)
    };
    let logo = get(given, "logo").and_then(|logo| taken(&logo));
    // Every picture in the order it is read, from a page that gives them: the first one beside or above the words
    // when it says so (`lead`), and where one that is a link leads (`href`).
    let pictures: Vec<PagePicture> = get(given, "pictures")
        .filter(js_sys::Array::is_array)
        .map(|list| {
            js_sys::Array::from(&list)
                .iter()
                .take(MAX_PAGE_PICTURES)
                .filter_map(|item| {
                    let lead = get(&item, "lead").and_then(|v| v.as_bool()).unwrap_or(false);
                    taken(&item).map(|p| PagePicture { lead, href: link(&text(&item, "href")), ..p })
                })
                .collect()
        })
        .unwrap_or_default();
    let placed = logo.is_some() || pictures.first().is_some_and(|p| p.lead);
    // The HTML without the pictures MailCraft puts in itself, when it takes some of them: else it would show each a
    // second time by its description (the banner's as linked words).
    let html_of = |key: &str| get(given, key).and_then(|v| v.as_string());
    PageSignature {
        // //// Neoffice — a company's signature as the page writes it, sent as it is (page_signature.rs, `written`).
        written: html_of("written_html").filter(|h| h.len() <= mailcraft_model::signature::MAX_HTML).unwrap_or_default(),
        html: taken_html(html_of("html"), html_of("placed_html"), &pictures),
        text: text(given, "text").chars().take(MAX_SIGNATURE_TEXT).collect(),
        layout: if placed { layout(&text(given, "layout")) } else { String::new() },
        logo,
        pictures,
    }
}

/// A mailbox MailCraft can open: an address, an `https` session (or plain `http` to this computer alone, the
/// workshop's stand-in server: hosted.rs) and a secret.
fn complete(a: &HostAccount) -> bool {
    a.email.contains('@') && crate::hosted::session_allowed(&a.session) && !a.secret.is_empty()
}

/// The product's name the person reads (Neoffice's "NeoMail"), if the page gives one.
pub fn product() -> Option<String> {
    Some(text(&handed()?, "product")).filter(|name| !name.is_empty() && name.chars().count() <= 40)
}

// //// Neoffice — whose the window is, and whether its mailboxes may be kept in this browser between visits (hosted/cache.rs).
/// The person signed in to the page, as it names them (`person`: their address or their id on the site), if it does: the
/// copy of the mailboxes kept in this browser is theirs alone.
pub fn person() -> Option<String> {
    Some(text(&handed()?, "person")).filter(|who| !who.trim().is_empty() && who.chars().count() <= 320)
}

/// Whether the page lets the window keep its mailboxes in this browser between visits: unless it says `cache: false`.
pub fn keeps_copy() -> bool {
    handed().and_then(|host| get(&host, "cache")).and_then(|v| v.as_bool()) != Some(false)
}

/// The language of the person the page is for (a tag such as `fr` or `de-CH`), if it says one.
pub fn language() -> Option<String> {
    Some(text(&handed()?, "language")).filter(|tag| !tag.is_empty() && tag.len() <= 35)
}

/// Whether the page draws MailCraft's navigation in its own menu (`chrome: "menu"`): anything else, or nothing, is no.
pub fn menu() -> bool {
    handed().is_some_and(|host| text(&host, "chrome") == "menu")
}

/// Whether the page takes a message to share in its team chat (`share: true`): anything else, or nothing, is no.
pub fn share() -> bool {
    handed().and_then(|host| get(&host, "share")).and_then(|share| share.as_bool()) == Some(true)
}

/// Whether the page takes a message as a task between colleagues (`tasks: true`): anything else, or nothing, is no.
pub fn tasks() -> bool {
    handed().and_then(|host| get(&host, "tasks")).and_then(|tasks| tasks.as_bool()) == Some(true)
}

// //// Neoffice — a page that does things with an attachment (`attachments`): what it offers, read as the window knows it (host_attachments.rs of the window).
/// What the page does with an attachment (`attachments: ["drive", "scan", "edit"]`), each once, in the window's order:
/// a word the window doesn't know, or anything that isn't a list of words, is left out.
pub fn attachments() -> Vec<mailcraft_ui_egui::host_attachments::Action> {
    let Some(list) = handed().and_then(|host| get(&host, "attachments")).filter(js_sys::Array::is_array) else { return Vec::new() };
    let words: Vec<String> = js_sys::Array::from(&list).iter().take(8).filter_map(|word| word.as_string()).collect();
    mailcraft_ui_egui::host_attachments::actions(&words)
}

/// The extensions the page's editors open at once (`editors`: lower-case words such as `"xlsx"`, `"csv"`), for
/// « Ouvrir dans NeoGrille » (host_attachments.rs `opener`); `None` where it doesn't say, an array of anything else read
/// as saying none.
pub fn editors() -> Option<Vec<String>> {
    let list = handed().and_then(|host| get(&host, "editors"))?;
    if !js_sys::Array::is_array(&list) {
        return None;
    }
    let list = js_sys::Array::from(&list);
    let words = list.iter().take(32).filter_map(|word| word.as_string());
    Some(
        words
            .filter(|word| (1..=8).contains(&word.len()) && word.chars().all(|c| c.is_ascii_alphanumeric()))
            .map(|w| w.to_ascii_lowercase())
            .collect(),
    )
}

// //// Neoffice — the modules a page draws itself, in the window's place (Neodesk's Synk: host_modules.rs of the window).
/// The modules the page draws itself (`modules`: `[{id, title, icon?}]`), as JSON for the window to sort out
/// (mailcraft_ui_egui::host_modules::Modules::new); none when it hands none.
pub fn modules() -> Vec<serde_json::Value> {
    let Some(list) = handed().and_then(|host| get(&host, "modules")) else { return Vec::new() };
    js_sys::JSON::stringify(&list)
        .ok()
        .and_then(|text| text.as_string())
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|value| value.as_array().cloned())
        .unwrap_or_default()
}

// //// Neoffice — the window's top a page leaves to MailCraft (Neodesk's on a Mac: host_window.rs of the window).
/// The room the page's own buttons take at the window's top left (`lights`: `{width, height}`), as JSON for the window to sort out
/// (mailcraft_ui_egui::host_window::HostWindow::new); none when it hands none.
pub fn lights() -> Option<serde_json::Value> {
    let lights = handed().and_then(|host| get(&host, "lights"))?;
    serde_json::from_str(&js_sys::JSON::stringify(&lights).ok()?.as_string()?).ok()
}

/// Where the page's site writes the signatures of the mailboxes it hands over, if it says: File › Signatures links
/// there (hosted.rs says which addresses are taken).
pub fn signatures() -> Option<String> {
    Some(text(&handed()?, "signatures")).filter(|address| crate::hosted::signatures_home_allowed(address))
}

/// Where the page's site lists the mailboxes it hands over, if it says (`accounts_home`): File › Info links there
/// (hosted.rs `accounts_home` says which addresses are taken, and what stands in for one the page doesn't give).
pub fn accounts_home() -> Option<String> {
    Some(text(&handed()?, "accounts_home")).filter(|address| !address.is_empty())
}

/// What each mailbox signs in with: its address (lower case) → (secret, Bearer rather than Basic).
pub fn secrets(accounts: &[HostAccount]) -> HashMap<String, (String, bool)> {
    accounts.iter().map(|a| (a.email.to_lowercase(), (a.secret.clone(), a.bearer))).collect()
}

/// The credentials of the mailboxes the page handed over, in this tab's memory only, renewed by the page when a
/// server refuses one (`mailcraftJmapRenew`).
pub struct HostCredentials {
    /// Address (lower case) → (secret, Bearer rather than Basic).
    secrets: RefCell<HashMap<String, (String, bool)>>,
    /// Address (lower case) → the login name a password goes with.
    usernames: HashMap<String, String>,
    /// Address (lower case) → the address of the session resource of the server the page handed the mailbox over on:
    /// its credential opens that server and no other.
    sessions: HashMap<String, String>,
    /// How many times the page gave a new credential, for the window ([`mailcraft_ui_egui::Services::jmap_renewals`]).
    renewals: Arc<AtomicU64>,
}

impl HostCredentials {
    pub fn new(accounts: &[HostAccount]) -> HostCredentials {
        HostCredentials {
            secrets: RefCell::new(secrets(accounts)),
            usernames: accounts.iter().map(|a| (a.email.to_lowercase(), a.username.clone())).collect(),
            sessions: accounts.iter().map(|a| (a.email.to_lowercase(), a.session.trim().to_string())).collect(),
            renewals: Default::default(),
        }
    }

    /// The count of the credentials the page gave anew.
    pub fn renewals(&self) -> Arc<AtomicU64> {
        self.renewals.clone()
    }
}

impl Credentials for HostCredentials {
    fn opens(&self, email: &str, session: &str) -> bool {
        self.sessions.get(&email.to_lowercase()).is_some_and(|handed| handed == session.trim())
    }

    fn auth(&self, email: &str) -> Option<Auth> {
        let email = email.to_lowercase();
        let (secret, bearer) = self.secrets.borrow().get(&email).cloned()?;
        if bearer {
            return Some(Auth::bearer(secret));
        }
        // A login name the page left empty: the address, as JMAP servers sign their users in.
        let user = self.usernames.get(&email).filter(|u| !u.is_empty()).cloned().unwrap_or_else(|| email.clone());
        Some(Auth::basic(user, secret))
    }

    async fn renew(&self, email: &str) -> Renewal {
        let email = email.to_lowercase();
        // A page that has no renewal to give: only reloading it gives the mailbox a token again.
        if !can_renew() {
            return Renewal::Reload;
        }
        // Nothing is borrowed while the page answers: a Send/Receive and a download may ask at the same time, and each
        // takes in what the page answered it.
        let answer = renew().await.map(|renewed| renewal::Answer { given: secrets(&renewed.accounts), named: renewed.named });
        if let Some(answer) = &answer {
            renewal::merge(&mut self.secrets.borrow_mut(), answer);
        }
        // The job that asks is the one the answer is for: there is no other start of it to see to (renewal::next's
        // generations are for a runner that keeps its mailboxes waiting).
        match renewal::next(answer.as_ref(), &email, 0, Some(0), 0, 1) {
            renewal::Next::SignIn => self.auth(&email).map_or(Renewal::Reload, |auth| {
                self.renewals.fetch_add(1, Ordering::Relaxed);
                Renewal::Given(auth)
            }),
            renewal::Next::AskLater => Renewal::Later,
            renewal::Next::Reload | renewal::Next::Skip => Renewal::Reload,
        }
    }
}
