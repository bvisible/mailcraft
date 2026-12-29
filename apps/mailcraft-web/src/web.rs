// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The browser shell: web `Services` (file picker, downloads, storage, JMAP), drag-and-drop and
//! the eframe web runner.

// //// Neoffice — (no `Rc` here: it held upstream's page hook, left out below)

use mailcraft_engine::Session;
use mailcraft_model::Mailbox;
use mailcraft_ui_egui::opening::{Arrival, StoredState, Trouble};
use mailcraft_ui_egui::{Delivered, Inbox, MailApp, Services, UiState, Unread};
use wasm_bindgen::JsCast as _;

use crate::keep::{Keeper, Lease, Opened, State, Store, Unkept, open_stored};
use crate::page;

const MAILBOX_EXTS: &[&str] = &["mailcraft", "json"];
const IMPORT_EXTS: &[&str] = &["eml", "mbox", "mbx", "ics", "ical", "vcf", "vcard"];
const CANVAS_ID: &str = "mailcraft_canvas";
const LOADING_ID: &str = "mailcraft_loading";
/// Where the interface settings live in the browser's storage (the mailbox: `keep.rs`).
use crate::keep::UI_KEY;

thread_local! {
    /// Whether a save may write the mailbox kept in this browser (`keep.rs`); nothing is written
    /// until the stored one has been read.
    static KEEPER: std::cell::RefCell<Keeper> = std::cell::RefCell::new(Keeper::held());
    /// The browser's last answer about the lock (`keep.rs`), whenever it came.
    static LEASE_NOW: std::cell::Cell<Option<Lease>> = const { std::cell::Cell::new(None) };
    /// Whether the window has changes not kept anywhere yet ([`mailcraft_ui_egui::Services::on_dirty`]).
    static UNSAVED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Another mailbox came into the window while the keeper was out of reach: it is behind as
    /// soon as it is reached ([`with_keeper`], [`stored_state`]).
    static SWAP_MISSED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// MailCraft's data was removed from the browser, here or in another tab: the interface settings
    /// are kept no more either (I5 of `keep.rs`).
    static DATA_GONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn start() {
    eframe::WebLogger::init(log::LevelFilter::Info).ok();
    // //// Neoffice — the name the hosting page gives the program (host.rs) is the one every interface string shows.
    if let Some(name) = crate::host::product() {
        mailcraft_ui_egui::i18n::set_product_name(&name);
    }
    wasm_bindgen_futures::spawn_local(async {
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            log::error!("no document");
            return;
        };
        let Some(canvas) = document.get_element_by_id(CANVAS_ID).and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok()) else {
            log::error!("missing <canvas id=\"{CANVAS_ID}\">");
            return;
        };
        // //// Neoffice — (upstream's page hook for JMAP accounts, `jmap.rs`, is left out: a hosting page's mailboxes are read
        // //// Neoffice — by host.rs and run by jmap_services.rs)
        let mut options = eframe::WebOptions::default();
        // //// Neoffice — and a browser whose WebGPU gives no adapter in time starts on WebGL2 at once, rather than waiting
        // //// Neoffice — for an answer that may never come (gpu_probe.rs).
        if (query().contains("webgl") || !crate::gpu_probe::answers().await)
            && let eframe::egui_wgpu::WgpuSetup::CreateNew(create) = &mut options.wgpu_options.wgpu_setup
        {
            create.instance_descriptor.backends = eframe::wgpu::Backends::GL;
        }
        // Ask the device for no more than the graphics chip offers (8192-pixel textures are more
        // than some WebGL2 devices give), as the desktop app does (`graphics.rs`, #2069).
        if let eframe::egui_wgpu::WgpuSetup::CreateNew(create) = &mut options.wgpu_options.wgpu_setup {
            let wanted = std::sync::Arc::clone(&create.device_descriptor);
            create.device_descriptor = std::sync::Arc::new(move |adapter| {
                let mut descriptor = wanted(adapter);
                descriptor.required_limits = descriptor.required_limits.or_worse_values_from(&adapter.limits());
                descriptor
            });
        }
        let result = eframe::WebRunner::new()
            .start(
                canvas,
                options,
                Box::new(move |cc| {
                    if let Some(rs) = &cc.wgpu_render_state {
                        log::info!("mailcraft-web: wgpu backend {:?}", rs.adapter.get_info().backend);
                    }
                    let inbox: Inbox = Inbox::default();
                    // //// Neoffice — the mailboxes a hosting page hands over open by themselves (hosted_app), in place of the
                    // //// Neoffice — mailbox kept in this browser and of the opening screen that reads it.
                    let hosted = crate::host::accounts();
                    let app = if !hosted.is_empty() {
                        // //// Neoffice — and the page asks before it is left while a note's change waits (hosted/leave.rs).
                        crate::hosted::leave::install();
                        // //// Neoffice — the copy of these mailboxes the last visit left in this browser is read first (hosted/cache.rs):
                        // //// Neoffice — the window shows it at once, and its runners bring what changed since. None where the page
                        // //// Neoffice — says `cache: false`; the person's alone (`person`), every other copy deleted.
                        let prefs = stored(UI_KEY).and_then(|text| serde_json::from_str::<UiState>(&text).ok());
                        let key = crate::host::keeps_copy().then(|| crate::hosted::cache::key(crate::host::person().as_deref(), &hosted));
                        if key.is_none() {
                            crate::hosted::cache::forget_all();
                        }
                        // //// Neoffice — the heavy messages the person opened are kept beside the copy, under its key, only where the page
                        // //// Neoffice — names the person (hosted/contents.rs).
                        crate::hosted::contents::set_scope(key.clone().filter(|_| crate::host::person().is_some()));
                        let (tx, rx) = std::sync::mpsc::channel();
                        let (ctx, wake, first_prefs, build_inbox) = (cc.egui_ctx.clone(), cc.egui_ctx.clone(), prefs.clone(), inbox.clone());
                        let (accounts, writes) = (hosted.clone(), key.clone());
                        let build: mailcraft_ui_egui::opening::Build = Box::new(move |arrival| {
                            let kept = arrival.mailbox.accounts.iter().any(|a| a.jmap.is_some()).then_some(arrival.mailbox);
                            let from_copy = kept.is_some();
                            let mut app = hosted_app(&accounts, kept, build_inbox, ctx);
                            // //// Neoffice — a copy whose mailboxes have the state of their mail asks what changed since; one without reads them all.
                            let read_all = from_copy && !crate::hosted::cache::resumes(&app.session.mailbox);
                            match prefs {
                                Some(ui) => app.apply_prefs(ui),
                                None => app.fresh_prefs(),
                            }
                            if let Some(key) = writes {
                                crate::hosted::cache::start(key, app.session.rev(), read_all);
                            }
                            // //// Neoffice — (its mailboxes were added by hosted_app, not by upstream's page hook)
                            app
                        });
                        wasm_bindgen_futures::spawn_local(async move {
                            let began = mailcraft_ui_egui::now_ms();
                            let bytes = match &key {
                                Some(key) => crate::hosted::cache::read(key).await,
                                None => None,
                            };
                            let size = bytes.as_ref().map_or(0, Vec::len);
                            let kept = bytes.and_then(|bytes| crate::hosted::cache::decode(&bytes, &hosted));
                            if kept.is_some() {
                                log::info!(
                                    "mailcraft-web: the copy kept in this browser ({size} bytes) read in {:.0} ms",
                                    mailcraft_ui_egui::now_ms() - began
                                );
                            }
                            let _ = tx.send(Arrival::opened(kept.unwrap_or_else(|| Mailbox::with_local_account("", "")), None));
                            wake.request_repaint();
                        });
                        let opening = mailcraft_ui_egui::opening::Opening::new(rx, Default::default(), build);
                        let locale = web_sys::window().and_then(|w| w.navigator().language());
                        MailApp::opening(opening, first_prefs, locale)
                    } else {
                        // //// Neoffice — upstream's question before leaving with changes not kept (`leave_guard`), for a tab that
                        // //// Neoffice — keeps its mailbox in this browser: a hosting page's asks its own way (hosted/leave.rs, host_dirty.rs).
                        if let Some(window) = web_sys::window() {
                            leave_guard(&window);
                        }
                        let prefs = stored(UI_KEY).and_then(|text| serde_json::from_str::<UiState>(&text).ok());
                        // The window is there at once, and the mailbox is read from the browser's
                        // storage after its first frame (#519): the same opening screen as on the
                        // desktop, which says "Opening…" alone, for the storage says nothing of how far
                        // it has got.
                        let (tx, rx) = std::sync::mpsc::channel();
                        let (ctx, wake, first_prefs, build_inbox) = (cc.egui_ctx.clone(), cc.egui_ctx.clone(), prefs.clone(), inbox.clone());
                        // //// Neoffice — a JMAP account is read by this fork's runner (jmap_services.rs, in `services`), not by
                        // //// Neoffice — upstream's page hook (`jmap.rs`, which this fork leaves out).
                        let build: mailcraft_ui_egui::opening::Build = Box::new(move |arrival| {
                            let mut session = Session::new(arrival.mailbox);
                            // The browser trusts no certification authority for mail (#30): handed in as
                            // none, so that its signers say so, not that they are still being read.
                            session.set_trust_anchors(Vec::<Vec<u8>>::new());
                            // The steps every opening takes (#793).
                            mailcraft_engine::cmd::file::after_opening(&mut session);
                            let mut app = MailApp::new(session, services(build_inbox, ctx.clone()));
                            // A look around keeps nothing: what changes stays unsaved, and leaving asks.
                            app.autosave = !page::is_ephemeral(&query());
                            match prefs {
                                Some(ui) => app.apply_prefs(ui),
                                None => app.fresh_prefs(),
                            }
                            // //// Neoffice — (no page hook's accounts added here: see above)
                            app
                        });
                        // Another tab's save of the mailbox puts this one behind at once (I2 of `keep.rs`).
                        if let Some(window) = web_sys::window() {
                            hear_other_tabs(&window, cc.egui_ctx.clone());
                        }
                        wasm_bindgen_futures::spawn_local(async move {
                            after_a_frame().await;
                            // One tab at a time keeps the mailbox (the browser's Web Locks).
                            let lease = if page::is_ephemeral(&query()) { Lease::Unsupported } else { writer_lease(wake.clone()).await };
                            // //// Neoffice — (no page hook naming accounts: see above)
                            let _ = tx.send(first_mailbox(false, lease));
                            wake.request_repaint();
                        });
                        // The bundled spelling list is parsed after the page has had a frame, the same
                        // deferral as the mailbox, so the first frame does not wait on it.
                        wasm_bindgen_futures::spawn_local(async {
                            after_a_frame().await;
                            let _ = mailcraft_spell::en_us();
                        });
                        let opening = mailcraft_ui_egui::opening::Opening::new(rx, Default::default(), build).with_stored_state(stored_state);
                        let locale = web_sys::window().and_then(|w| w.navigator().language());
                        MailApp::opening(opening, first_prefs, locale)
                    };
                    let saved_ui = serde_json::to_string(&app.prefs()).unwrap_or_default();
                    Ok(Box::new(WebShell { app, inbox, saved_ui, checked: 0.0, reloading: false }))
                }),
            )
            .await;
        if let Some(el) = document.get_element_by_id(LOADING_ID) {
            match result {
                Ok(()) => el.remove(),
                // //// Neoffice — under the name the page that loads it says (index.html): NeoMail, this build being Neoffice's.
                Err(e) => el.set_inner_html(&format!("<p>NeoMail failed to start: {e:?}</p><p>A browser with WebGPU or WebGL2 is required.</p>")),
            }
        }
    });
}

fn query() -> String {
    web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default()
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn stored(key: &str) -> Option<String> {
    storage()?.get_item(key).ok()?
}

/// The browser's storage, for `keep.rs`. One that is missing or can't be read is held (nothing
/// is written; the details go to the log); a full one is the usual failure, said plainly.
struct Web;

impl Store for Web {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        let unreadable = |detail: &dyn std::fmt::Debug| {
            log::error!("the browser's storage couldn't be read: {detail:?}");
            mailcraft_ui_egui::opening::storage_unreadable_text()
        };
        let store = storage().ok_or_else(|| unreadable(&"no localStorage for the page"))?;
        // lean: a lone surrogate in the stored text (MailCraft never writes one) comes back as
        // U+FFFD, in the compare and in a download alike (a UTF-8 file can't hold one either).
        store.get_item(key).map_err(|e| unreadable(&e))
    }
    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        let store = storage().ok_or("this browser has no storage for the page (private window?)")?;
        store
            .set_item(key, value)
            .map_err(|_| "this browser's storage for the page is full; save the mailbox as a file (File › Open & Export)".to_string())
    }
    fn remove(&self, key: &str) -> Result<(), String> {
        let store = storage().ok_or("this browser has no storage for the page (private window?)")?;
        store.remove_item(key).map_err(|_| "the browser refused".to_string())
    }
    fn keys(&self) -> Result<Vec<String>, String> {
        let store = storage().ok_or("this browser has no storage for the page (private window?)")?;
        let count = store.length().map_err(|_| "the browser refused".to_string())?;
        Ok((0..count).filter_map(|n| store.key(n).ok().flatten()).collect())
    }
}

/// File › Info › Remove MailCraft's data from this browser: every key of MailCraft's, and nothing
/// kept from then on. (The sign-ins are in memory only, and go with the page.)
struct BrowserWipe;

impl mailcraft_ui_egui::data_removal::DataWipe for BrowserWipe {
    fn erase(&self, _: Option<&std::path::Path>) -> mailcraft_ui_egui::data_removal::WipeReport {
        use mailcraft_ui_egui::data_removal::{Why, WipeReport};
        let _ = DATA_GONE.try_with(|gone| gone.set(true));
        // (What isn't saved is to go too: leaving doesn't ask about it.)
        let _ = UNSAVED.try_with(|unsaved| unsaved.set(false));
        // A keeper out of reach (never, in one thread) is made anew: the keys go all the same.
        let wiped = KEEPER
            .try_with(|k| k.try_borrow_mut().map(|mut k| crate::keep::wipe(&mut k, &Web)).ok())
            .ok()
            .flatten()
            .unwrap_or_else(|| crate::keep::wipe(&mut Keeper::held(), &Web));
        WipeReport { removed: wiped.removed, failed: wiped.failed.into_iter().map(|(key, why)| (key, Why::Io(why))).collect(), left: Vec::new() }
    }

    fn in_browser(&self) -> bool {
        true
    }
}

/// What the keeper does with `f`; a keeper out of reach (never, in one thread) writes nothing.
fn with_keeper<T>(f: impl FnOnce(&mut Keeper) -> Result<T, Unkept>) -> Result<T, Unkept> {
    KEEPER
        .try_with(|keeper| {
            keeper.try_borrow_mut().map_err(|_| Unkept::Held).and_then(|mut keeper| {
                if SWAP_MISSED.try_with(|missed| missed.replace(false)).unwrap_or(false) {
                    keeper.behind();
                }
                f(&mut keeper)
            })
        })
        .unwrap_or(Err(Unkept::Held))
}

fn sample() -> Mailbox {
    let now = mailcraft_time::now();
    mailcraft_engine::sample::mailbox(now, mailcraft_time::local_offset_minutes(now))
}

/// The mailbox to start with: what the URL asks for, else the one kept in this browser, else the
/// sample (an empty mail program in a browser tab has nothing to show), or an empty one when the
/// page names accounts of its own (`named`), which are added to it. One kept here that can't be
/// read says why before the window carries on with the sample or an empty one, as it always did;
/// it is left as it is until the owner chooses to replace it (`keep.rs`). `lease`: what the
/// browser said of the lock so far (an answer that came since counts instead).
fn first_mailbox(named: bool, lease: Lease) -> Arrival {
    let q = query();
    let lease = LEASE_NOW.try_with(std::cell::Cell::get).ok().flatten().unwrap_or(lease);
    let fresh = || if named { Mailbox::with_local_account("", "") } else { sample() };
    let (mut keeper, arrival) = if page::is_ephemeral(&q) {
        let (keeper, _) = Keeper::open(&Web, true);
        let mailbox = if page::has_flag(&q, "empty") { Mailbox::with_local_account("", "") } else { sample() };
        (keeper, Arrival::opened(mailbox, None))
    } else {
        let (keeper, opened) = open_stored(&Web, |text| mailcraft_engine::io::read_mailbox(text.as_bytes()).map_err(|e| e.to_string()));
        let arrival = match opened {
            Opened::Mailbox(mailbox) => Arrival::opened(mailbox, None),
            Opened::Nothing => Arrival::opened(fresh(), None),
            Opened::Held { why, original } => {
                log::error!("the stored mailbox couldn't be read: {why}");
                Arrival { trouble: Some(Trouble::StoredUnreadable { why, original }), ..Arrival::opened(fresh(), None) }
            }
        };
        (keeper, arrival)
    };
    if matches!(lease, Lease::Elsewhere | Lease::Waiting) {
        log::info!("another tab keeps the mailbox, or the browser hasn't said yet: this one saves nothing ({lease:?})");
    }
    keeper.leased(lease);
    let _ = KEEPER.try_with(|k| k.try_borrow_mut().map(|mut k| *k = keeper));
    arrival
}

/// Resolved once the browser has had a moment to show the page (a frame, as a rule).
async fn after_a_frame() {
    let tick = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 30);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(tick).await;
}

/// Wraps the app to read dropped files asynchronously (browsers can't read them synchronously),
/// feed them through the inbox, and keep the interface settings in the browser's storage.
struct WebShell {
    app: MailApp,
    inbox: Inbox,
    /// The interface settings as last stored.
    saved_ui: String,
    checked: f64,
    /// The data was removed and the page is on its way to a new start.
    reloading: bool,
}

impl eframe::App for WebShell {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dropped = ctx.input_mut(|i| std::mem::take(&mut i.raw.dropped_files));
        for f in dropped {
            let inbox = self.inbox.clone();
            let ctx = ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let name = f.path().file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "dropped".into());
                match f.bytes_async().await {
                    Ok(bytes) => {
                        inbox.lock().unwrap_or_else(|e| e.into_inner()).push(Delivered::dropped(name, bytes));
                        ctx.request_repaint();
                    }
                    Err(e) => log::error!("couldn't read dropped file {name}: {e}"),
                }
            });
        }
        self.app.logic(ctx);
        // //// Neoffice — whether leaving the page now would lose a note's change (hosted/leave.rs).
        crate::hosted::leave::set(self.app.notes_unsent());
        // //// Neoffice — a hosting page's window tells the page that frames it whether closing it now would lose work (host_dirty.rs).
        if !self.app.session.keeps_local {
            // //// Neoffice — and what it keeps on its server between two visits is put, and written when it changes; a change
            // //// Neoffice — the person made that waits to be written is work that leaving would lose (kept.rs).
            crate::kept::frame(&mut self.app);
            // //// Neoffice — and the kind of sender of the Inbox's messages, for the tabs, is asked of the server and put (streams.rs).
            crate::streams::frame(&mut self.app);
            // //// Neoffice — and what « Plus tard » asks of the server is sent, and what the server keeps of it is put (snooze.rs).
            crate::snooze::frame(&mut self.app);
            // //// Neoffice — and the mailboxes are kept in this browser for the next visit, when they changed (hosted/cache.rs).
            crate::hosted::cache::tick(&mut self.app);
            // //// Neoffice — and what the Échanges pane asks of the server is asked, and what came is put (exchanges.rs).
            crate::exchanges::frame(&mut self.app);
            crate::host_dirty::tell(self.app.unsent_work() || crate::kept::pending());
        }
        // //// Neoffice — a page that draws the navigation in its own menu is told where the window is, and its menu's commands are run (host_menu.rs).
        // //// Neoffice — and for modules the page draws itself (host_modules.rs of the window), whose messages it hears.
        if self.app.services.host_menu.is_some() || self.app.services.modules.is_some() {
            crate::host_menu::frame(&mut self.app, ctx);
        }
        open_links(ctx);
        // The data is removed and the owner has read what couldn't be: a page can't quit, so it
        // starts afresh, with nothing of the old one in memory.
        if self.app.data_removed && self.app.quit_requested && !self.reloading {
            self.reloading = true;
            if let Some(window) = web_sys::window() {
                window.set_onbeforeunload(None);
                let _ = window.location().reload();
            }
        }
        // Interface settings: stored when they change, checked every couple of seconds.
        let now = mailcraft_ui_egui::now_ms();
        let gone = self.app.data_removed || DATA_GONE.try_with(std::cell::Cell::get).unwrap_or(false);
        if now - self.checked > 2000.0 && !gone {
            self.checked = now;
            if let Ok(text) = serde_json::to_string(&self.app.prefs())
                && text != self.saved_ui
            {
                if let Some(s) = storage() {
                    let _ = s.set_item(UI_KEY, &text);
                }
                self.saved_ui = text;
            }
        }
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.app.raw_input_hook(raw);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.app.ui(ui);
        open_links(ui.ctx());
    }
}

/// Open the links the window followed in this frame, in place of eframe, which would open them
/// with a handle on this page left in the new one (`window.opener`): in a new tab with
/// `noopener,noreferrer`, and only `http`, `https`, `mailto` and `tel` (`page::web_link`).
fn open_links(ctx: &egui::Context) {
    let links = ctx.output_mut(|o| {
        let mut links = Vec::new();
        o.commands.retain(|c| match c {
            egui::OutputCommand::OpenUrl(open) => {
                links.push((open.url.clone(), open.new_tab));
                false
            }
            _ => true,
        });
        links
    });
    let Some(window) = web_sys::window() else { return };
    for (url, new_tab) in links {
        let Some(url) = page::web_link(&url) else { continue };
        let _ = if new_tab {
            window.open_with_url_and_target_and_features(&url, "_blank", "noopener,noreferrer")
        } else {
            window.open_with_url_and_target(&url, "_self")
        };
    }
}

fn services(inbox: Inbox, ctx: egui::Context) -> Services {
    let language_ctx = ctx.clone();
    let clipboard_ctx = ctx.clone(); // //// Neoffice — (`clipboard`, below.)
    // What the picker delivers comes in apart from what is dropped: it is for what the picker
    // was opened for, and a dropped file never is.
    let picked = Inbox::default();
    let open_inbox = picked.clone();
    // //// Neoffice — an account kept in step with a JMAP server is read through `fetch` (jmap_services.rs), with the credential its owner types; a hosting page's credentials replace these (hosted_app).
    let (jmap_ctx, gate) = (ctx.clone(), crate::jmap_services::Gate::default());
    let no_credentials = std::rc::Rc::new(crate::credentials::NoCredentials);
    // //// Neoffice — the pictures on the web a message links to, through the hosting page when it fetches them (host.rs): a browser tab can't read another site's bytes itself.
    let pictures = crate::host::fetches_urls().then(|| pictures(ctx.clone()));
    // //// Neoffice — Nora, the assistant of the Neoffice server, when the hosting page turns her on (nora.rs); the mailboxes it handed over are named in hosted_app;
    // //// Neoffice — her pane's conversation where its calls can go (`nora::chat`), and the pages of the instance her cards lead to where the page opens them (`nora::opener`).
    let nora = crate::nora::service(ctx.clone()).map(|call| mailcraft_ui_egui::nora::Host {
        call,
        mailboxes: Vec::new(),
        chat: crate::nora::chat(),
        open: crate::nora::opener(),
        // //// Neoffice — « Trier avec Nora » where its calls can go (`nora::sorting`).
        sorting: crate::nora::sorting(),
        // //// Neoffice — the microphone of her pane where a dictation can go (`nora::dictation`).
        dictation: crate::nora::dictation(),
    });
    // Each pick is numbered, so that two for one message are never one batch.
    let picks = std::cell::Cell::new(0u64);
    Services {
        open_async: Some(Box::new(move |purpose: &str, asking: Option<u64>| {
            let inbox = open_inbox.clone();
            let ctx = ctx.clone();
            let picked_for = purpose.to_string();
            let pick = picks.get().wrapping_add(1);
            picks.set(pick);
            let dialog = match purpose {
                "mailbox" => rfd::AsyncFileDialog::new().add_filter("MailCraft mailbox", MAILBOX_EXTS),
                "import" => rfd::AsyncFileDialog::new().add_filter("Mail, calendar and contact files", IMPORT_EXTS),
                // Anything can be attached.
                _ => rfd::AsyncFileDialog::new(),
            };
            // Files to attach may be picked several at once; anything else is one file.
            let many = purpose == "attach";
            wasm_bindgen_futures::spawn_local(async move {
                let picked = if many { dialog.pick_files().await } else { dialog.pick_file().await.map(|f| vec![f]) };
                let Some(files) = picked else {
                    return;
                };
                // Each file as it was picked for: a picker's answer is never taken for another's.
                // Of files to attach, what is read is decided from their sizes before any is
                // read: a page can't hold a pick of large files, and the message being written
                // would go down with it (never crash). A file over the most a message carries,
                // one past the most files of a pick, and every one from the first that would
                // take the pick past the most bytes together are delivered unread, saying why.
                // The one file of any other pick (a mailbox, a file to import) is read whole,
                // whatever its size: those caps are an attachment's, not a mailbox's.
                let plan = if many {
                    let sizes: Vec<u64> = files.iter().map(|f| f.inner().size() as u64).collect();
                    mailcraft_ui_egui::files::reads_of_pick(&sizes)
                } else {
                    vec![None; files.len()]
                };
                let mut read = Vec::with_capacity(files.len());
                for (file, unread) in files.iter().zip(plan) {
                    let name = file.file_name();
                    if let Some(why) = unread {
                        read.push(Delivered::unread(name, why, &picked_for, asking, pick));
                        continue;
                    }
                    read.push(match read_file(file.inner()).await {
                        Ok(bytes) => Delivered::picked(name, bytes, &picked_for, asking, pick),
                        Err(e) => {
                            log::error!("couldn't read picked file {name}: {e}");
                            Delivered::unread(name.clone(), Unread::Failed(e), &picked_for, asking, pick)
                        }
                    });
                }
                inbox.lock().unwrap_or_else(|e| e.into_inner()).extend(read);
                ctx.request_repaint();
            });
        })),
        download: Some(Box::new(download)),
        picked: Some(picked),
        inbox: Some(inbox),
        persist: Some(Box::new(|bytes: &[u8]| keep(bytes, None))),
        data_wipe: Some(Box::new(BrowserWipe)),
        // A look around has nothing kept to replace.
        replace_stored: (!page::is_ephemeral(&query())).then(|| {
            Box::new(|bytes: &[u8], copy: Option<&[u8]>| keep(bytes, Some(copy))) as Box<dyn Fn(&[u8], Option<&[u8]>) -> Result<(), String>>
        }),
        stored_text: (!page::is_ephemeral(&query())).then(|| {
            Box::new(|| Web.get(crate::keep::MAILBOX_KEY).map(|text| text.map(String::into_bytes)))
                as Box<dyn Fn() -> Result<Option<Vec<u8>>, String>>
        }),
        stored_present: (!page::is_ephemeral(&query())).then(|| {
            // (`key in localStorage`: nothing is copied out of it.)
            Box::new(|| storage().is_some_and(|s| js_sys::Reflect::has(&s, &crate::keep::MAILBOX_KEY.into()).unwrap_or(false)))
                as Box<dyn Fn() -> bool>
        }),
        stored_state: Some(Box::new(stored_state)),
        // Another mailbox in the window without the copy, or before this tab kept the stored
        // one: never saved over it without the owner's replace (`Keeper::swapped`).
        stored_swapped: Some(Box::new(|copy: Option<&[u8]>| {
            let copy = copy.map(|copy| crate::keep::fingerprint(&String::from_utf8_lossy(copy)));
            let told = KEEPER.try_with(|k| k.try_borrow_mut().map(|mut k| k.swapped(copy)).is_ok()).unwrap_or(false);
            if !told {
                // Fail closed: behind (nothing saved over what is stored) once it is reached.
                log::warn!("the keeper was busy when another mailbox came in; this tab saves nothing more until replaced");
                let _ = SWAP_MISSED.try_with(|missed| missed.set(true));
            }
        })),
        // Leaving the page with changes not kept asks first (`leave_guard`).
        on_dirty: Some(Box::new(|dirty: bool| {
            let _ = UNSAVED.try_with(|unsaved| unsaved.set(dirty));
        })),
        // //// Neoffice — as above.
        jmap: Some(crate::jmap_services::jmap_service(jmap_ctx.clone(), no_credentials.clone(), gate.clone())),
        jmap_fetch: Some(crate::jmap_services::jmap_fetch_service(jmap_ctx, no_credentials, gate)),
        // //// Neoffice — as above.
        pictures,
        // //// Neoffice — as above.
        nora,
        // The browser's language, for an interface language left on Automatic; and the page says
        // which language it is in (`<html lang>`), for screen readers and the browser's own tools.
        // //// Neoffice — the hosting page's language first (the person's, host.rs), else the browser's.
        // //// Neoffice — the hosting page's language first (the person's, host.rs), else the browser's.
        system_locale: crate::host::language().or_else(|| web_sys::window().and_then(|w| w.navigator().language())),
        // The same language's region (`en-GB`) is the one English dates are written for (#978).
        system_time_locale: web_sys::window().and_then(|w| w.navigator().language()),
        spelling: Some(Box::new(mailcraft_ui_egui::spelling::BundledChecker)),
        on_language: Some(Box::new(move |code: &str| {
            let root = web_sys::window().and_then(|w| w.document()).and_then(|d| d.document_element());
            if let Some(root) = root {
                let _ = root.set_attribute("lang", code);
            }
            if let Some(file) = page::face_for(code) {
                load_face(&language_ctx, file);
            }
        })),
        // //// Neoffice — what a paste carries as HTML, for the message being written (paste.rs, neoffice-maintenance#1705):
        // //// without it a formatted text pasted in the browser kept its text alone; and what a menu's Paste has it read.
        clipboard: crate::paste::board(clipboard_ctx),
        ..Default::default()
    }
}

// //// Neoffice — the largest picture taken from the hosting page, the reading pane's own limit.
const MAX_PICTURE_BYTES: usize = 8 * 1024 * 1024;

// //// Neoffice — the pictures service of a page that fetches them (host.rs `fetch_url`).
/// One picture through the hosting page: its bytes, or why there are none, on the channel the reading pane looks at,
/// and the window woken when they come. The reading pane decides what is asked for and when (only on the owner's
/// say-so, a few at a time), and looks at what comes as warily as at an attachment.
// //// Neoffice — (upstream's v0.18.0 also says whether the program may keep the bytes; a hosting page's tab keeps none.)
fn pictures(ctx: egui::Context) -> Box<dyn Fn(String, bool) -> std::sync::mpsc::Receiver<Result<Vec<u8>, String>>> {
    Box::new(move |url: String, _keep: bool| {
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let answer = crate::host::fetch_url(&url, MAX_PICTURE_BYTES).await.unwrap_or_else(|| Err("the page fetches no pictures".into()));
            // The reading pane may have stopped waiting (the message left the screen): nothing to tell then.
            let _ = tx.send(answer);
            ctx.request_repaint();
        });
        rx
    })
}

// //// Neoffice — the mail program of a hosting page: the mailboxes it handed over, kept in step with their JMAP servers with its credentials, and nothing kept between visits.
/// The mail program of a hosting page (host.rs): the mailboxes it handed over and nothing else, no sample. Their
/// mail is their servers', read again at each visit; their credentials are the page's, in this tab's memory
/// only, and renewed by it. Nothing of them is kept in this browser: only the interface settings are.
// //// Neoffice — the mailboxes as the last visit left them in this browser (`kept`, hosted/cache.rs) when they are these, else set up anew.
fn hosted_app(accounts: &[crate::host::HostAccount], kept: Option<Mailbox>, inbox: Inbox, ctx: egui::Context) -> MailApp {
    let mut session = crate::hosted::hosted_session(accounts, kept);
    for a in accounts {
        let Some(id) = crate::hosted::account_of(&session, &a.email) else { continue };
        // Its signature, as the page gives it, with a company's logo by its bytes: new messages, replies and forwards
        // start with it (page_signature.rs).
        crate::page_signature::set_up(&mut session, id, &a.email, &a.signature);
    }
    // What set the page's mailboxes up is no change of the owner's: nothing to undo.
    session.forget_history();
    // //// Neoffice — as the opening of a mailbox kept in this browser does (upstream's): the browser trusts no certification authority
    // //// Neoffice — for mail (#30), and the steps every opening takes (#793).
    session.set_trust_anchors(Vec::<Vec<u8>>::new());
    mailcraft_engine::cmd::file::after_opening(&mut session);
    // A clock of 24 hours, but for a page in English.
    if crate::host::language().is_some_and(|tag| !tag.to_ascii_lowercase().starts_with("en")) {
        session.prefs.twelve_hour = false;
    }
    let mut services = services(inbox, ctx.clone());
    // //// Neoffice — File › Signatures links to where the page's site writes these mailboxes' signatures (hosted_signatures.rs of the window).
    services.signatures_home = crate::host::signatures();
    // //// Neoffice — and opens the page's own signature builder over the window when the page has one (window.mailcraftSignaturesOpen of the desk's NeoMail page).
    services.signatures_open = crate::host::signatures_open();
    // //// Neoffice — File › Info's Settings of a mailbox opens where the page's site sets it up, and the page says where they are all listed (hosted_accounts.rs of the window).
    services.account_settings = accounts.iter().filter_map(|a| Some((a.email.to_lowercase(), crate::hosted::settings_page(a)?))).collect();
    services.accounts_home = crate::hosted::accounts_home(crate::host::accounts_home(), accounts);
    let credentials = std::rc::Rc::new(crate::host::HostCredentials::new(accounts));
    // //// Neoffice — a mailbox turned down is asked again once the page gave a new credential (jmap_job.rs of the window).
    services.jmap_renewals = credentials.renewals();
    // //// Neoffice — the rules, categories, signatures and lists these mailboxes' server keeps are read now, and put when they come (kept.rs).
    crate::kept::start(&session.mailbox, accounts, credentials.clone(), ctx.clone());
    // //// Neoffice — the kind of sender of these mailboxes' Inbox messages is asked of their server for the window's tabs (streams.rs).
    crate::streams::start(accounts, credentials.clone(), ctx.clone());
    // //// Neoffice — « Plus tard » of these mailboxes is kept by their server, which brings each message back at its time (snooze.rs).
    crate::snooze::start(accounts, credentials.clone(), ctx.clone());
    // //// Neoffice — the Échanges pane asks the server of these mailboxes who their senders are and what was said with them (exchanges.rs).
    crate::exchanges::start(accounts, credentials.clone(), ctx.clone());
    // //// Neoffice — the round of a row shows its sender's domain's icon where the server finds one (sender_icons.rs).
    services.sender_images = crate::sender_icons::service(accounts, credentials.clone(), ctx.clone());
    let gate = crate::jmap_services::Gate::default();
    // //// Neoffice — a message of these mailboxes goes to Nora by its id on the server, never its text, and their style can be learnt there (nora.rs); each mailbox by the name of the server's account for it, which is not its address once that changed.
    if let Some(nora) = &mut services.nora {
        nora.mailboxes = accounts.iter().map(crate::nora::handed_mailbox).collect();
    }
    // //// Neoffice — a page that draws the navigation in its own menu (host.rs `chrome`): no module bar nor folder pane, and the mailboxes it handed over, in its order, for what it is told and what its menu asks (host_menu.rs).
    if crate::host::menu() {
        let mailboxes = accounts.iter().map(|a| mailcraft_ui_egui::host_menu::Handed { email: a.email.clone(), name: a.name.clone() }).collect();
        services.host_menu = Some(mailcraft_ui_egui::host_menu::Menu::new(mailboxes));
        crate::host_menu::listen(ctx.clone());
    }
    // //// Neoffice — a page that takes a message to share in its team chat (host.rs `share`): Share in Synk and Chat in Synk hand it the message of one of these mailboxes, by its mailbox and its id on the server (host_share.rs of the window).
    // //// Neoffice — modules the page draws itself (host.rs `modules`): their buttons in the module bar, the window's place left them, and the page's messages heard (host_modules.rs of the window).
    let modules = crate::host::modules();
    if !modules.is_empty() {
        services.modules = Some(mailcraft_ui_egui::host_modules::Modules::new(&modules, Box::new(crate::host_menu::tell)));
        if services.host_menu.is_none() {
            crate::host_menu::listen(ctx.clone());
        }
    }
    // //// Neoffice — a page whose window has no title bar (host.rs `lights`): the window's top is ours but for its buttons' corner, and the page is told what of it moves the window (host_window.rs of the window).
    services.window =
        crate::host::lights().and_then(|lights| mailcraft_ui_egui::host_window::HostWindow::new(&lights, Box::new(crate::host_menu::tell)));
    if crate::host::share() {
        services.share = Some(mailcraft_ui_egui::host_share::Share {
            mailboxes: accounts.iter().map(|a| a.email.clone()).collect(),
            // //// Neoffice — the page is told what host_share.rs makes of a click (a share, a chat), as it is.
            post: Box::new(crate::host_menu::tell),
        });
    }
    // //// Neoffice — a page that takes a message as a task between colleagues (host.rs `tasks`): Give as a Task hands it the message of one of these mailboxes, by its mailbox and its id on the server (host_tasks.rs of the window).
    if crate::host::tasks() {
        services.tasks = Some(mailcraft_ui_egui::host_tasks::Tasks {
            mailboxes: accounts.iter().map(|a| a.email.clone()).collect(),
            post: Box::new(crate::host_menu::tell),
        });
    }
    // //// Neoffice — a page that does things with an attachment (host.rs `attachments`): Save to Drive…, Send to Scanned Documents and Open in its editor name an attachment of one of these mailboxes to it, by its message's mailbox and server id and what identifies the file (host_attachments.rs of the window).
    let offered = crate::host::attachments();
    if !offered.is_empty() {
        services.attachments = Some(mailcraft_ui_egui::host_attachments::Attachments {
            mailboxes: accounts.iter().map(|a| a.email.clone()).collect(),
            actions: offered,
            // //// Neoffice — the extensions the page's editors open at once (« Ouvrir dans NeoGrille »), when it says.
            editors: crate::host::editors(),
            post: Box::new(crate::host_menu::tell),
        });
    }
    // //// Neoffice — their mail, their downloads and their calendars, read with the page's credentials through the page's one gate, and nothing of them kept between visits (hosted.rs).
    let runners = crate::hosted::Runners {
        jmap: crate::jmap_services::jmap_service(ctx.clone(), credentials.clone(), gate.clone()),
        // //// Neoffice — a message fetched is looked for first among the heavy ones kept in this browser (hosted/contents.rs).
        jmap_fetch: crate::jmap_services::hosted_fetch_service(ctx.clone(), credentials.clone(), gate.clone()),
        jmap_pim: crate::jmap_services::jmap_pim_service(ctx, credentials, gate),
    };
    crate::hosted::hosted_window(session, services, runners)
}

/// Fetch the face `file` (next to the page) once, and put it behind the window's fonts: for the
/// script of an interface language the browser has no system face for (`page::face_for`, #1010).
/// Nothing is fetched for any other language, so the page stays as small as it was. Until it
/// arrives, the text is drawn with empty boxes for the letters it lacks. A failure is logged and
/// not retried until `on_language` next fires, which is when the language changes (away from
/// Georgian and back); nothing retries by itself.
fn load_face(ctx: &egui::Context, file: &'static str) {
    thread_local!(static REQUESTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if REQUESTED.replace(true) {
        return;
    }
    let ctx = ctx.clone();
    wasm_bindgen_futures::spawn_local(async move {
        match fetch_face(file).await {
            Ok(bytes) => {
                // Possible lost update: `fonts.rs::install` also reads the definitions and
                // sets them back; if both land before egui applies fonts, the later one wins and
                // drops the other's faces.
                let fonts = ctx.fonts(|f| f.definitions().clone());
                match mailcraft_ui_egui::theme::with_extra_face(fonts, "NotoSansGeorgian", bytes) {
                    Some(fonts) => {
                        ctx.set_fonts(fonts);
                        ctx.request_repaint();
                    }
                    None => {
                        log::error!("{file} is not a font");
                        REQUESTED.set(false);
                    }
                }
            }
            Err(e) => {
                log::error!("couldn't fetch {file}: {e}");
                REQUESTED.set(false);
            }
        }
    });
}

/// The bytes of `file`, fetched from beside `index.html`; an error names what failed (no window,
/// the request, an HTTP status other than success, a body over 1 MB, or reading the body).
async fn fetch_face(file: &str) -> Result<Vec<u8>, String> {
    let js = |e: wasm_bindgen::JsValue| format!("{e:?}");
    let window = web_sys::window().ok_or("no window")?;
    let response: web_sys::Response =
        wasm_bindgen_futures::JsFuture::from(window.fetch_with_str(file)).await.map_err(js)?.dyn_into().map_err(|_| "not a response")?;
    if !response.ok() {
        return Err(format!("HTTP {}", response.status()));
    }
    let declared = response.headers().get("content-length").map_err(js)?.and_then(|v| v.parse::<u64>().ok());
    if declared.is_some_and(|n| !page::face_size_ok(n)) {
        return Err("larger than the face cap".into());
    }
    // Read in chunks and stop at the cap: a body without Content-Length is never held whole.
    let reader: web_sys::ReadableStreamDefaultReader =
        response.body().ok_or("no body")?.get_reader().dyn_into().map_err(|_| "not a stream reader")?;
    let mut bytes = Vec::new();
    loop {
        let chunk = wasm_bindgen_futures::JsFuture::from(reader.read()).await.map_err(js)?;
        if js_sys::Reflect::get(&chunk, &"done".into()).map_err(js)?.as_bool().unwrap_or(true) {
            break;
        }
        let part: js_sys::Uint8Array = js_sys::Reflect::get(&chunk, &"value".into()).map_err(js)?.dyn_into().map_err(|_| "not bytes")?;
        if !page::face_size_ok((bytes.len() + part.length() as usize) as u64) {
            let _ = reader.cancel();
            return Err("larger than the face cap".into());
        }
        bytes.extend_from_slice(&part.to_vec());
    }
    Ok(bytes)
}

/// A picked file's bytes, as the browser gives them: a read that fails (the file moved or changed
/// since it was picked) is an error, never a stop of the page.
async fn read_file(file: &web_sys::File) -> Result<Vec<u8>, String> {
    let buffer = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await.map_err(|e| format!("{e:?}"))?;
    Ok(js_sys::Uint8Array::new(&buffer).to_vec())
}

/// Keep the mailbox in the browser's storage when the page may (`keep.rs`); `replace`: the owner
/// chose to write it over what is stored, which must still be the copy downloaded first (`None`:
/// nothing was stored).
fn keep(bytes: &[u8], replace: Option<Option<&[u8]>>) -> Result<(), String> {
    use mailcraft_ui_egui::opening as said;
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let expected = replace.map(|copy| copy.map(|copy| crate::keep::fingerprint(&String::from_utf8_lossy(copy))));
    with_keeper(|keeper| match expected {
        Some(expected) => keeper.replace(&Web, text, expected),
        None => keeper.save(&Web, text),
    })
    .map_err(|unkept| match unkept {
        Unkept::LookAround => said::look_around_text(),
        Unkept::Held => said::stored_held_text(),
        Unkept::Behind => said::stored_overtaken_text(),
        Unkept::Unreadable => said::replace_refused_text(StoredState::Unreadable),
        Unkept::Elsewhere if expected.is_some() => said::replace_refused_text(StoredState::Elsewhere),
        Unkept::Waiting if expected.is_some() => said::replace_refused_text(StoredState::Waiting),
        Unkept::Elsewhere => said::unkept_text(StoredState::Elsewhere).unwrap_or_default(),
        Unkept::Waiting => said::unkept_text(StoredState::Waiting).unwrap_or_default(),
        Unkept::NothingToReplace => said::nothing_to_replace_text(),
        Unkept::Changed if expected.flatten().is_none() => said::copy_needed_text(),
        Unkept::Changed => said::stored_changed_text(),
        Unkept::Failed(why) => why,
    })
}

/// Where the page stands with the stored mailbox, for the window; one out of reach is held.
fn stored_state() -> StoredState {
    let missed = SWAP_MISSED.try_with(std::cell::Cell::get).unwrap_or(false);
    match KEEPER.try_with(|k| k.try_borrow().ok().map(|k| k.state())).ok().flatten() {
        Some(State::Kept) if missed => StoredState::Behind,
        Some(State::Kept | State::LookAround) => StoredState::Kept,
        Some(State::Held) => StoredState::Held,
        Some(State::Unreadable) | None => StoredState::Unreadable,
        Some(State::Behind) => StoredState::Behind,
        Some(State::Elsewhere) => StoredState::Elsewhere,
        Some(State::Waiting) => StoredState::Waiting,
    }
}

/// Ask before the page goes while changes aren't kept ([`UNSAVED`]): the browser's own question.
fn leave_guard(window: &web_sys::Window) {
    let guard = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::BeforeUnloadEvent)>::new(|event: web_sys::BeforeUnloadEvent| {
        if UNSAVED.try_with(std::cell::Cell::get).unwrap_or(false) {
            event.prevent_default();
            // (Older browsers ask only for a text that isn't empty; none shows it.)
            event.set_return_value("MailCraft has changes that aren't kept.");
        }
    });
    window.set_onbeforeunload(Some(guard.as_ref().unchecked_ref()));
    // (The page's for as long as it is open.)
    guard.forget();
}

/// Name of the lock the tab that keeps the mailbox holds.
const LEASE: &str = "mailcraft.mailbox.v1.writer";

/// `navigator.locks.request(LEASE, {ifAvailable}, cb)`: `answer(true)` once this tab holds the
/// lock, which it does until the page goes (by a promise that never settles), `answer(false)` when
/// another holds it (only with `if_available`; without, the request waits for it). `refused`: a
/// request the browser turned down later (a page without the right to them), when `answer` is
/// never called. `false`: no Web Locks here, or the request was refused at once.
// lean: the glue between the browser and `keep.rs` has no automated test (the keeper's rules and
// the start, `open_stored` and `Keeper::leased`, are tested on the host, `keep_tests.rs`); it is
// checked by hand in headless Chrome with two tabs and a refused or silent lock request.
fn request_lease(if_available: bool, answer: impl FnOnce(bool) + 'static, refused: impl FnOnce() + 'static) -> bool {
    let held = wasm_bindgen::closure::Closure::once_into_js(move |lock: wasm_bindgen::JsValue| -> wasm_bindgen::JsValue {
        let granted = !lock.is_null() && !lock.is_undefined();
        answer(granted);
        if granted { js_sys::Promise::new(&mut |_, _| {}).into() } else { wasm_bindgen::JsValue::UNDEFINED }
    });
    let request = || -> Option<js_sys::Promise> {
        let navigator = web_sys::window()?.navigator();
        let locks = js_sys::Reflect::get(&navigator, &"locks".into()).ok().filter(|v| v.is_object())?;
        let request: js_sys::Function = js_sys::Reflect::get(&locks, &"request".into()).ok()?.dyn_into().ok()?;
        let options = js_sys::Object::new();
        js_sys::Reflect::set(&options, &"ifAvailable".into(), &if_available.into()).ok()?;
        request.call3(&locks, &LEASE.into(), &options, &held).ok()?.dyn_into().ok()
    };
    let Some(requested) = request() else { return false };
    let refused = wasm_bindgen::closure::Closure::once_into_js(move |why: wasm_bindgen::JsValue| {
        log::warn!("the browser refused its lock: {why:?}");
        refused();
    });
    let _ = js_sys::Reflect::get(&requested, &"catch".into())
        .ok()
        .and_then(|catch| catch.dyn_into::<js_sys::Function>().ok())
        .map(|catch| catch.call1(&requested, &refused));
    true
}

/// The browser's answer about the lock, whenever it comes: kept for the start
/// ([`first_mailbox`]), and the keeper told at once.
fn lease_answered(lease: Lease, ctx: &egui::Context) {
    let _ = LEASE_NOW.try_with(|now| now.set(Some(lease)));
    let _ = KEEPER.try_with(|k| {
        k.try_borrow_mut().map(|mut k| match lease {
            Lease::Granted => k.granted(&Web),
            Lease::Unsupported => k.unsupported(),
            Lease::Elsewhere | Lease::Waiting => k.leased(lease),
        })
    });
    ctx.request_repaint();
}

/// Whether this tab keeps the mailbox: the lock asked for without waiting for it. Another tab's
/// lock queues a request that waits for it (granted once that tab is closed). The page never
/// waits long: with no answer within a moment it opens [`Lease::Waiting`], writing and replacing
/// nothing until the answer comes. A browser without Web Locks, or one that refuses the request,
/// is [`Lease::Unsupported`]: the compare before each save guards it then (`keep.rs`).
async fn writer_lease(ctx: egui::Context) -> Lease {
    let asked = js_sys::Promise::new(&mut |resolve, _| {
        // (A promise settles once: whichever comes first lets the page go on.)
        let go_on = |resolve: &js_sys::Function| {
            let resolve = resolve.clone();
            move || {
                let _ = resolve.call1(&wasm_bindgen::JsValue::NULL, &wasm_bindgen::JsValue::UNDEFINED);
            }
        };
        let (answered, refused) = (go_on(&resolve), go_on(&resolve));
        let (heard, turned_down) = (ctx.clone(), ctx.clone());
        let asked = request_lease(
            true,
            move |granted| {
                if granted {
                    lease_answered(Lease::Granted, &heard);
                } else {
                    lease_answered(Lease::Elsewhere, &heard);
                    // Wait for the lock: once the other tab is closed this one may replace the
                    // stored mailbox (or reload to open it here). A refusal now leaves it waiting.
                    let later = heard.clone();
                    request_lease(
                        false,
                        move |granted| {
                            if granted {
                                lease_answered(Lease::Granted, &later)
                            }
                        },
                        || {},
                    );
                }
                answered();
            },
            move || {
                lease_answered(Lease::Unsupported, &turned_down);
                refused();
            },
        );
        if !asked {
            let _ = LEASE_NOW.try_with(|now| now.set(Some(Lease::Unsupported)));
            go_on(&resolve)();
            return;
        }
        let give_up = wasm_bindgen::closure::Closure::once_into_js(go_on(&resolve));
        let _ = web_sys::window().map(|w| w.set_timeout_with_callback_and_timeout_and_arguments_0(give_up.unchecked_ref(), 2000));
    });
    let _ = wasm_bindgen_futures::JsFuture::from(asked).await;
    LEASE_NOW.try_with(std::cell::Cell::get).ok().flatten().unwrap_or(Lease::Waiting)
}

/// Another tab's save of the mailbox (the `storage` event, which only other tabs get): this one is
/// behind from now on when what is stored really changed (`Keeper::heard`), and the window says so.
fn hear_other_tabs(window: &web_sys::Window, ctx: egui::Context) {
    let heard = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::StorageEvent)>::new(move |event: web_sys::StorageEvent| {
        if crate::keep::settings_gone(event.key().as_deref(), event.new_value().as_deref()) {
            let _ = DATA_GONE.try_with(|gone| gone.set(true));
        }
        // (No key: the whole storage was cleared.)
        if event.key().is_none_or(|key| key == crate::keep::MAILBOX_KEY) {
            let _ = KEEPER.try_with(|k| k.try_borrow_mut().map(|mut k| k.heard(&Web)));
            ctx.request_repaint();
        }
    });
    let _ = window.add_event_listener_with_callback("storage", heard.as_ref().unchecked_ref());
    // (The page's for as long as it is open.)
    heard.forget();
}

/// Trigger a browser download of `bytes` named after the last component of `path`.
fn download(path: &str, bytes: &[u8]) -> Result<(), String> {
    let js = |e: wasm_bindgen::JsValue| format!("{e:?}");
    let name = std::path::Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "download".into());
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime_for(&name));
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts).map_err(js)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(js)?;
    let a: web_sys::HtmlAnchorElement = document.create_element("a").map_err(js)?.dyn_into().map_err(|_| "not an anchor")?;
    a.set_href(&url);
    a.set_download(&name);
    a.style().set_property("display", "none").map_err(js)?;
    let body = document.body().ok_or("no body")?;
    body.append_child(&a).map_err(js)?;
    a.click();
    a.remove();
    // Revoke after the click has been dispatched; the download keeps its own reference.
    let revoke = wasm_bindgen::closure::Closure::once_into_js(move || {
        web_sys::Url::revoke_object_url(&url).ok();
    });
    window.set_timeout_with_callback_and_timeout_and_arguments_0(revoke.unchecked_ref(), 10_000).map_err(js)?;
    Ok(())
}

fn mime_for(name: &str) -> &'static str {
    match name.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() {
        Some("eml") => "message/rfc822",
        Some("mbox") => "application/mbox",
        Some("ics") => "text/calendar",
        Some("vcf") => "text/vcard",
        Some("mailcraft" | "json") => "application/json",
        Some("txt") => "text/plain",
        Some("csv") => "text/csv",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("pdf") => "application/pdf",
        _ => "application/octet-stream",
    }
}
