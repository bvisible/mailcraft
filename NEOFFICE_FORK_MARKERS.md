<!-- //// Neoffice — added file (no upstream equivalent) -->
# Neoffice fork markers

This is Neoffice's fork of [UCSLabs/mailcraft](https://github.com/UCSLabs/mailcraft) (formerly UCS-Care-Group). Its only branch,
`version-15`, is what Neoffice publishes. Every change to upstream's files carries a comment that starts with four slashes
after the language's comment opener and says why (`// //// Neoffice — …` in Rust, `# //// Neoffice — …` in TOML and YAML,
`<!-- //// Neoffice — … -->` in Markdown), so that `grep -rn "////"` maps the whole divergence at the next upstream merge.
A file this fork adds says so in its first lines. `.github/workflows/neoffice-markers.yml` checks it on every push.

## Base of the divergence

- `04be4d3` (upstream's tag v0.19.0, 2026-12-24, 998 commits after v0.18.0: a Digital signature is said only of what the reading
  pane shows (GHSA-fq73-px8r-vrp4, GHSA-pmw2-38rr-fqq9, GHSA-hjjv-cgj7-696q: `signed_as_shown_tests.rs`, `signed_whole_tests.rs`);
  a renewed or remembered Microsoft sign-in never reaches an own identity provider (GHSA-pcvw-p8q8-7gc3, GHSA-m8gv-9w82-whgj:
  `job_sign_in.rs`, `own_provider_revoke_tests.rs`); an Exchange server's folder list is refused as soon as it is too long
  (GHSA-fghx-m92g-m73c); the mailbox file kept encrypted (#3159), secrets overwritten in memory (`model::secret::Secret`), the
  Folders view (#2727), Highlight Unread (#2817), a table's cells typed in (#2984), several postal addresses of a contact (#3036),
  to-dos in the calendar (#2839), large mailboxes (#2594)), merged into `version-15` on 2026-12-24 with conflicts in 57 files, the
  catalogues among them. None of the six fixes met a change of the fork's in the code that holds it. Where upstream's change meets the
  fork's: the fork's JMAP run stays the one built (upstream's `jmap_mail.rs`, web `jmap` and `push`, desktop `jmap_runner` and its new
  `jmap_push` are left out), and its jobs carry their password or token as a `Secret` too (`jmap_job.rs`, `jmap_pictures.rs`,
  `jmap_pim.rs`). The Folders button of the module bar has number 5, the fork's Notes having 4 (`nav::switch_id`). A picture that is a
  link and a plain text's link are upstream's now, the fork's copies of them gone (`mime-model` and `model`, `rich.rs`). Unread
  messages marked by a bar stay out of the fork's list (variant D, `mail_view.rs`). In a hosting page's tab (`Session::keeps_local`
  false): no encryption of the mailbox, no Folders view, no Highlight Unread (`kept_here::V019_REFUSED`, refused whoever asks), nor the
  Dock's count and Sign Out Everywhere (`host_later::V019_NOT_HERE`). The seal of a Digital signature there: a tab trusts no
  certification authority and imports no key, so it says Verified only of an OpenPGP key that came with a message and whose
  fingerprint the person compared in that visit; `engine/src/hosted_signature_tests.rs` holds what v0.19.0 fixed there, through the
  fork's own JMAP fetch. Tests: `ui-egui/src/hosted_018_tests.rs` (v0.19.0's with v0.18.0's). The catalogues were taken as
  upstream's, then `cargo xtask i18n`; the fork's two new sentences are in its own French, German, Italian, Spanish and Dutch
  (`po/neoffice/`, Haiku). What came before it:
- `b7136c8` (upstream's tag v0.18.0, 2026-12-14, 2090 commits after v0.16.0, v0.17.0 and v0.17.1 among them: S/MIME and
  OpenPGP Sign, Encrypt and Digital Signatures (#30, `signing.rs`, `encrypting.rs`, `decrypt.rs`); delivery receipts; saved
  searches in Favorites; the list in columns (#344) and groups that collapse (#929); To-Do List; Message Details; SVG pictures;
  Clean Up › Senders; printing and Save as PDF; reading marked after a delay; the start view (#1400); CalDAV and CardDAV
  servers; upstream's JMAP calendars, push, encrypted storage and pictures by the server), merged into `version-15` on
  2026-12-14 with conflicts in 87 files, the catalogues among them. Where upstream's change meets the fork's: the fork's JMAP
  run stays the one built (`crates/jmap` left out, the engine's `cmd/jmap_*.rs` the fork's, upstream's ui `jmap_mail.rs`,
  web `jmap`, `fetch`, `jmap_rules` and `push`, and desktop `jmap_runner` not built, with their tests); ported into it: a
  server that says nothing of the read state says nothing (#1783), nor of attachments (#575), a folder name that was cleaned
  says so (#454), a meeting answered before the server's calendar showed it is there once (#1072, `jmap_pim.rs` calls
  `merge_answered_copies`). Its calendars stay read and written by `jmap_pim.rs`, its new mail by the page's own streams
  (upstream's event source is that run's, not built), and `Services::jmap_pictures` (#1524) is never set, as no encrypted
  storage is read. A JMAP account signs and encrypts nothing: a message asked to be either (moved in from another account)
  is held and never handed to the run, so it never goes in the clear (`jmap_send::hold_protected`,
  `signing_tests.rs`, `jmap_sending_tests.rs`). Upstream's engine now takes a JMAP account's calendars for read-only
  (#1072, #1090: theirs are never written); the fork writes them, so that assumption is undone where it decides something
  (`cmd/remote.rs`: the calendar new events go to, `acts_itself`, `settle_calendars`, a calendar that can't be changed;
  `cmd/calendar/invitation.rs`: invitations are answered there, and their occurrences found), while a meeting is still
  forwarded by mail (`forwards_itself`). Since upstream's v0.17.0 a JMAP account's password is held in memory alone (no
  build of this fork keeps one). The reading header is upstream's, with its labeled buttons, the fork's own
  (exchanges, Nora, « Plus tard ») placed once before them (`reading.rs`, `fork_buttons_room`). The message rows take
  upstream's columns, fold and layers inside the fork's variant D (`mail_view.rs`). In a hosting page's tab
  (`Session::keeps_local` false): no Sign nor Encrypt, no delivery receipt, no saved search, no list in columns nor group
  that collapses, no To-Do List, no sign-in applications, no default account to choose (`kept_here::V018_REFUSED`, refused
  whoever asks; `host_later` out of Search Commands and the ribbon, the menus and File left without them), upstream's
  desktop fetch commands out of Search Commands (`V018_HOST_SIDE`), no start view, and no bar over an Encrypted message
  (nothing of its bytes is kept). Tests: `ui-egui/src/hosted_018_tests.rs`. What came before it:
- `acc15a9` (upstream's tag v0.16.0, 2026-11-29, 894 commits after v0.15.0: a table pasted or reopened in a message keeps
  hidden what the reading pane hides (GHSA-f55q-xcgx-8vpx, `crates/html/src/blocks.rs`, `grid.rs`); agents, search, rules and the
  list read the text the pane shows (GHSA-xh67-66vf-wmp6, `Message::shown_text`, `cargo xtask text-part`); the browser build keeps
  the mailbox it stores one tab at a time and never overwrites one it can't read (GHSA-v5j8-p5jq-pjgv, `apps/mailcraft-web/src/keep.rs`);
  contacts folders, Move to Contacts Folder and Microsoft and JMAP contacts kept in step both ways (#1917, #1068, `contact_sync.rs`,
  `contacts_remote.rs`); All Accounts (#625, `unified.rs`); offline US English spelling (#1797, `crates/spell`); Classic Light and a
  12- or 24-hour clock (#1203, #1800); Undo Send up to two minutes (#1799); rules on words in the header (#566); signatures from a
  file (#1878); an Exchange server account's online archive and address list (#1818, #1393); the UCS Labs mark in About (#1959)),
  merged into `version-15` on 2026-12-01 with conflicts in 60 files, the catalogues among them. Where upstream's change meets the
  fork's: the fork's JMAP run stays the one built (`crates/jmap` is still left out, `cmd/jmap_mail.rs` whole, its request carries no
  `contacts`): a JMAP account's contacts are those of its server's address books, read and written by the fork's own run
  (`remote_contacts`, `book.rs`, `crates/jmap-fork`), merged its way (`remote::merge_contacts` hands any other account's to
  upstream's `contacts_remote::merge_contacts`); the fork's changes waiting for those books are `Mailbox::book_changes`
  (`bookChanges`, upstream's `contact_changes` being its folders') and its commands `sync.bookChanges` and `sync.applyBookChanges`
  (upstream took `sync.contactChanges`); People's commands run both (a contact's book, then upstream's folder: `people.rs`),
  upstream's `drop_gone_folders` is left unused (its JMAP run's). Upstream's CLI test `tests/jmap_contacts.rs`, of its own JMAP
  client, gives way to the fork's file of the same name. « Toutes les boîtes » (`Session::all_inboxes`) and upstream's All Accounts
  (`unified`) both list several folders: the list looks in the first that is in view (`list::view_folders`), Mark All as Read marks
  its folders, and the rest of a conversation is added per account of the folders listed (the fork's `elsewhere`). The rule in
  words, the card buttons' widths and the default categories' names are upstream's now (#1821, #1841), which said them as the
  fork did (`rule_words.rs` gone, its tests kept against `forms::rules::describe`). The status bar is upstream's (`Tokens::scoped`)
  with the fork's lines put back; the Neoffice look's tokens take Light's shape (`theme/neoffice.rs`); the ribbon's new fields
  are `pub`, as the fork writes its controls whole. A contact of a JMAP book is left alone by upstream's notes
  (`contacts_remote::note_contact`, which would take it, in no folder of upstream's, for one kept on this computer and forget its
  server) and by its repair (`Mailbox::repair_contact_folders`); its categories stay here whatever its book's rights. The mail
  server a JMAP account's Neoffice server names is believed as a stamping provider is (`auth_results.rs`
  `from_named_jmap_server`: the topmost `Authentication-Results` with exactly its id), since upstream's `above_intake` refuses a
  verdict written under the server's own hop, which is where Stalwart writes its own. Nora's pane reads what the reading pane shows
  (`Message::shown_text`, `nora/observe.rs`, `nora/flow.rs`; GHSA-xh67 in the fork's own reader, tested), and the fork's other
  `body` reads are listed in `xtask/text-part-readers.txt`. In a hosting page's tab (`Session::keeps_local` false): no contacts
  folder nor Move to Contacts Folder, no All Accounts (« Toutes les boîtes » is its own), no spelling nor F7 (`kept_here`
  `CONTACT_FOLDERS`, `ALL_ACCOUNTS`, `SPELLING`, refused whoever asks; `host_later::V016_NOT_HERE` out of Search Commands, with
  Replace and Download the Stored Mailbox, signature files and the spelling options); no wait before sending over 30 seconds
  (`kept_here::wait_refusal`), no Classic Light nor a clock that the next visit would set again (`backstage.rs`, `ui.theme`); the
  window has none of upstream's keeper of the mailbox stored in the browser (`hosted.rs` `hosted_window`: its services are none, so
  two tabs each read their server) and no File tab for a signature. The UCS Labs logo and "Made by UCS Labs" are out of About, and
  `assets/trademarks/` out of the tree, as TRADEMARKS.md asks of a changed version (its line naming the trademarks stays).
  GHSA-f55q is held by the fork's `cmd/hidden_table_hosted_tests.rs` too (a table pasted in a hosting page's tab, the draft again
  and what is sent; a draft's own table), red on `35f9e06`; the rest by `ui-egui/src/hosted_016_tests.rs`, `hosted_words_tests.rs`
  (People's card and form now), `kept_tests.rs` (a rule on the header, which a v0.15.0 window keeps aside) and `nora/assist_tests.rs`.
  What came before it:
- `448ad7a` (upstream's tag v0.15.0, 2026-11-22, 474 commits after v0.14.0: a reply or forward quotes only what the reading pane
  shows (GHSA-fj8q-crrw-7mxc: `crates/html/src/quote.rs` over `blocks::seen`, `Session::read_at`, `ReadIn`); every string and error
  an agent gets through MCP framed as untrusted (GHSA-78v3-fvm2-qhjx); attachments opened on Linux and the BSDs by the desktop's type
  (GHSA-2669-rh8f-mcw8); rules with exceptions, people, words, sizes, days, copies, flags and desktop alerts (#566); every installed
  font in the Font menu (#1493) and a picture's size in a message (#1310); spelling by the system's dictionaries on Windows and macOS
  (#954); several appointments copied, cut, pasted or deleted together (#1663, `cmd/calendar/selection.rs`); folders and Favorites in
  the owner's order (#1514); several lists unsubscribed from at once (#1207); a message list easier to read (#1657), an accent of
  one's own (#1737), Paste Text Only (#1721), recipients by how often they were written to (#1776), Send Again (#1747, #1748),
  a filtering gateway's `Authentication-Results` (#1568), renamed categories on a Microsoft account's server (#851), undo of server
  calendars (#1674)), merged into `version-15` on 2026-11-24 with conflicts in 45 files, the catalogues among them. Where upstream's
  change meets the fork's: the fork's JMAP run stays the one built (`cmd/jmap_mail.rs`, `jmap_down.rs`, `jmap_sending_tests.rs` whole;
  a piece is looked at with upstream's `Down::took_anything`; its client says what a listing cut of the recipients, the subject or
  the categories, `GraphMessage::cut` and `categories_cut`, which upstream's rules read; a run asks for no renaming of a category);
  no new mail of a JMAP account is put through the rules, as upstream's neither does, and a rule that copies a JMAP account's mail
  is refused (`kept_here::rule_refusal`, `COPY_JMAP`; upstream's test of one is left out, marked). `crates/mcp/src/tools.rs` is
  upstream's whole again: it frames everything, so the fork's lists of notes' commands and keys went. In a hosting page's tab
  (`Session::keeps_local` false): the order of folders and Favorites is neither drawn nor run (`kept_here::ORDERED`, `order_refusal`,
  `nav.rs` `movable`: no drag, no Move Up and Move Down), nor Shade Rows (`SHADED`, `own_list_refusal`); the list (variant D) keeps its
  lines, its sender in ink and no band (`mail_view.rs`), over upstream's layers and inks; a colour of one's own never reaches the design
  system's look (`ThemeChoice::palette`); a rule shows no desktop alert and flags with no due day (`rule_refusal`; the builder offers
  neither, nor a copy, and says when the rule runs, `forms.rs` `Offers`); the rules the page's server keeps carry their exceptions as a
  condition an older window can't read, so that none acts without them (`apps/mailcraft-web/src/kept.rs` `EXCEPT`), and a copy's
  folder as a move's; a list asked to unsubscribe the person by mail is not asked twice (`unsubscribe::asked_already`, and
  `Unsubscribing::asked` before its copy is in Sent Items), the question showing the word that is sent, not its translation; Review
  shows no Spelling where the host has no dictionary (`host_later::ribbon`); Paste Text Only names, in a browser, the key that does
  it there (`text_menu.rs`). What is pasted into a calendar whose
  server keeps only the basics is held to them (`fits_plain` in `selection.rs`). The body's keys (`own_keys`, `input_order`) sit over
  upstream's spelling and input-method state, and the macOS Edit menu's input (`edit_keys_for_main`) goes through `input_order::split`
  as the rest. A refused command is said by upstream's `refusal_said`, with the fork's reading (`run_words`) in it. GHSA-fj8q is held by
  the fork's own tests, red on `ff37550`: `cmd/hidden_quote_hosted_tests.rs` (every way a hosted answer quotes, the draft again and what
  is sent) and `nora/assist_tests.rs` (the reply Nora opens). Upstream's catalogues were taken, then `cargo xtask i18n`; the thirteen
  texts with no French were translated into the fork's French, German, Italian, Spanish and Dutch (`po/neoffice/`, Haiku), and none of
  the fork's translations was lost (compared before and after). Since the merge (2026-11-24): nothing of a hosting page's calendar is
  kept "on this computer" (`crates/engine/src/cmd/hosted_calendar.rs`: an event a JMAP server calls otherwise with the same `uid` is
  the one that is here, `same_by_uid`; what a server refuses, or takes and doesn't list, stays in its calendar `unsent`, hooked in
  `remote.rs` by `page`; `bring_home` empties the calendars a window of before left; no calendar of the mailbox's own is made,
  `kept_here::OWN_CALENDARS`), and nothing drawn there names a computer or Outlook (`ui-egui/src/hosted_words_tests.rs` reads all that is
  painted); the Favorites of a Microsoft account and removing a mailbox are refused there; a rule is said in the interface's language,
  whole (`ui-egui/src/rule_words.rs`, held to upstream's English), and kept by its mailbox's address (`kept.rs`); a `List-Unsubscribe`
  in encoded-words is read (`model/src/unsubscribe.rs` `unworded`), and the text a list asks for is in the question. What came before it:
- `979953f` (upstream's tag v0.14.0, 2026-11-19, 1,087 commits after v0.13.0: Send Later, Delay Delivery and Undo Send (#950,
  `cmd/send_later.rs`); follow-up reminders and "remind me if nobody replies" (#948, `cmd/followup.rs`); React, a message answered
  with one emoji (#1544, RFC 9078, `cmd/react.rs`); Unsubscribe, by one click, by mail or on the list's page (#1207, RFC 8058);
  warnings before sending (a recipient that looks like a contact, outsiders who see one another, #509) and senders who pose as a
  brand (#1208); the files of a `winmail.dat` (TNEF, `crates/tnef`, #1307); pictures behind a table, a cell or the message, the
  message's own only (#601); SPF, DKIM and DMARC said to agents (#1472); an IMAP account's other sender addresses and the From
  line (#797); picture attachments shown as pictures and the bar of attachments (#834); messages dropped on the module bar
  (#873); swipe actions in the message list (#1616); subscribed calendars on the web (#209), CalDAV and CardDAV (`crates/dav`),
  a Microsoft account's categories kept in step (#661) and an Exchange account's address list (#1262), on the desktop; Save
  Message As as it was received (#1561); Hungarian, Polish, Czech and Georgian as previews), merged into `version-15` on
  2026-11-20 with conflicts in 40 files, the catalogues among them. Where upstream's change meets the fork's: the fork's JMAP run
  stays the one built (`cmd/jmap_mail.rs` and its tests whole; upstream's `graph_down::sweep` takes the start of a device's
  window, which a JMAP run has not: `None`, as an Exchange account's run passes); what waits for its Send time, upstream's
  Undo Send's wait among it, is not offered to a JMAP run before its time (`jmap_send::sends`, as `waiting_to_go` leaves it out;
  upstream's test of it reads the fork's request); a reaction and an unsubscribe by mail go from a JMAP account where the host
  runs the fork's run (`Session::sends_mail_of`, `react.rs`, `unsubscribe.rs`), through its Outbox and its guard against a
  second send. In a hosting page's tab (`Session::keeps_local` false), which keeps nothing between visits: Send Later, Delay
  Delivery, the follow-up reminders and the calendars subscribed to on the web are neither drawn nor run (`kept_here::later_refusal`, `LATER`, refused in
  `Session::run_here` whoever asks; `crates/ui-egui/src/host_later.rs`: the arrow beside Send, Delay Delivery and the Follow Up
  of the message being written, Add Reminder, Change Send Time, Search Commands, their windows), Undo Send stays; a list that
  gives an address to write to is unsubscribed from by mail rather than by one click, which the browser can't post
  (`unsubscribe::hosted_way`, the window's question saying the same); Move and Copy to Folder offer the one mailbox of the
  message (upstream's every account, #451, would offer folders the fork's JMAP run refuses, `ACROSS_JMAP`), and in « Toutes les
  boîtes » that of the message acted on (`ribbon::folder_rows_of`, `folder_menu_of`, over upstream's `FolderScope`); a contact's
  picture in People (#1364) is its site's icon, as a sender's, under the tab's own switch (`sender_images::contact_picture`).
  Upstream's bar of attachments (`file_item`, a chip or a picture) carries the fork's « Ouvrir dans NeoGrille » between the file
  and its `▾`; the rail keys `module` and `moduleDrop` by the module, which modules are offered varying (`nav.rs`); upstream's
  sticky notes of a .pst file in the categories' rename are the fork's `pst_notes` (`mailbox.rs`, `category_tests.rs`);
  upstream's undo tells its events' servers again (`tell_events_again`) after the fork's notes are kept in step; Nora's band
  sits at the fields' label width, which upstream now works out (`label_width`); the priority senders' rows take no swipe
  (`priority.rs`); upstream's own face for React leaves the fork's `emoji` icon to Synk's chat. Nora's pane refuses every family
  of the window's commands by name (`nora/assist.rs` `REFUSED_FAMILIES`: `category.`, `junk.`, `keys.` and the rest added, a
  test over the whole registry). Upstream's catalogues were taken, then `cargo xtask i18n`; the eight texts with no French
  (the fork's .pst notes under their names, Save Message As, a signature) were translated into the fork's French, German,
  Italian, Spanish and Dutch (`po/neoffice/`, Haiku), and none of the fork's translations was lost (compared before and
  after). What came before it:
- `240d1d4` (upstream's tag v0.13.0, 2026-11-15, 513 commits after v0.12.0: new mail at once on IMAP accounts through IDLE and
  a Send/Receive that passes over IMAP folders whose STATUS is unchanged (#276); a JMAP account's changes and mail sent by
  upstream's own engine and client (#1074) and the JMAP types in a crate of their own (`crates/jmap-types`, #1236); Snooze in
  the engine (#949, `mail.snooze`, the Snoozed folder; not on the ribbon yet, and refused for a JMAP account's server mail);
  the dark theme in neutral greys, the blue greys kept as a choice (#1242, #1384, `DarkStyle`); the switch between the modules
  at the foot of the pane on the left (#1174); the MIME reader on its own types with `crates/mime-model` between it and the
  mailbox (#1235); the Send/Receive round, the calendar, fetch, To Do, rules, automatic replies and sending decisions moved
  from the window into the engine (`sync_driver`, `Session::driver`, MB1.3 to MB1.10) and the host crate (`crates/host`);
  Gmail labels (#1153); imports that skip what is there (#1401); memory (#1340); a mailbox file whose long headers go beside
  it (format 4); Romanian and Simplified Chinese; the Android app's shell), merged into `version-15` on 2026-11-15 with
  conflicts in 48 files. The fork's JMAP run stays the one built: the engine's JMAP files are the fork's whole
  (`cmd/jmap_mail.rs`, `cmd/jmap_down.rs`, `cmd/jmap_up.rs` and their tests, upstream's #1074 versions left out), upstream's
  client `crates/jmap` is left out of the workspace (`exclude` in `Cargo.toml`: its sending is built on upstream's `SendUp`,
  the fork's request carries `JmapSend`), and upstream's window run with it (no `ask_for_jmap_send`, `jmap_send_pressed`,
  `push_again_soon`, `jmap_send_asks`, `jmap_made`, marked where they were); a JMAP account sends where the host runs the
  fork's run (`Session::sends_mail_of`, the words `NOT_SENDING_YET` kept as the fork's), and a message held after a lost
  answer is said as any account's (`graph_send::hold_unanswered`: the fork files its copy in Sent unmarked). Upstream's
  `Mailbox::on_jmap_server` and `stays_out_of` are taken, but a folder of the account made here takes the move (the fork
  makes it on the server first) and another account's folder gets the fork's `ACROSS_JMAP`; the folder guards stay off.
  `crates/jmap-fork` reads and writes messages through `crates/mime-model`, as upstream's client does. The fork's pieces of
  the window's scheduling follow it into the engine: a busy JMAP server is left out of the push look and of the round
  (`jmap_calm`, `driver.round`), its run (`jmap_rx`) keeps the window looking, a JMAP calendar is taken in by
  `Session::take_in_calendar` (`jmap_pim.rs`), the calendars ticked in a hosting page's tab are put back in
  `take_in_calendar_list` (no longer for tests alone), and a JMAP fetch is taken in by the fork's `cmd::jmap_fetch` from the
  engine's `sync_driver::fetch::apply_fetch`. In a hosting page's tab the mark is Neoffice's (upstream's app icon on the
  desktop, `chrome.rs`; `host_mark.rs` paints Neoffice's alone), the look the design system's whatever dark style
  (`theme.rs`), and the modules stay in the rail down the window's edge (`nav::foot_in_use`, `offered_modules`). Upstream's
  compose bar that lays itself out by its room replaces the fork's narrow-bar fix; `mailcraft_time::Stopwatch` (#1337, the
  same panic) replaces the fork's `stopwatch.rs`; the desktop's calendar runs moved into the host crate, and the fork's test
  clock in `apps/mailcraft/src/main.rs` with them. The catalogues were taken as upstream's, then `cargo xtask i18n`; the 120
  texts new in it with no French were translated into the fork's French, German, Italian and Spanish (`po/neoffice/`, Haiku);
  Romanian and Simplified Chinese have no catalogue of the fork's yet. What came before it:
- `92eb10c` (upstream's tag v0.12.0, 2026-11-12, 816 commits after v0.10.0: Digital signatures of S/MIME and OpenPGP mail checked in the
  reading pane, and File › Options › Security for the certificates and keys (#30: `crates/smime`, `crates/openpgp`, `crates/assuan`,
  `security.rs`, `own_keys.rs`, `keys.*`); the .pst import with its calendar items, tasks, notes and journal (#815: `crates/pst`,
  `import_pst.rs`); Gmail's categories as folders or tabs (#911: `gmail.rs`, `gmail_tabs.rs`); conversations by the server's own thread (#795:
  `ThreadIndex`, `ServerMessage::thread`, `cmd/thread_ids.rs`, `Message::thread_key` and `conversation_among` gone); account colours (#893);
  attachment previews with a local program, off by default (#1053); Help › Report a Problem sending to the makers (#956); an account's place in
  the folder pane (#702, `account.move`); what a run sends marked as being sent before it leaves, so that a lost answer holds the message
  instead of sending it again (AU3-26: `sending.rs`, `jobs.rs`, `Message::sending`); Empty Folder and large selections in one pass (#1037:
  `mailbox_bulk.rs`); rules kept on a Microsoft account's server (`rules.*`); the DAV model (`crates/dav`)), merged into `version-15` on
  2026-11-12 with conflicts in 45 files, the catalogues among them. The places where upstream's change meets the fork's are marked:
  `Mailbox::pst_notes`, `PstNote` (`pst_note.rs`) and the commands `pstNotes.list`, `pstNotes.get` (`cmd/pst_items.rs`) are upstream's sticky
  notes of a .pst file (`notes`, `Note`, `notes.list`, `notes.get` of upstream), renamed because the fork's Notes module has those names and
  keeps them (`note.rs`, `cmd/notes.rs`); `queue_graph_delete_in` (`mailbox_bulk.rs`) carries the fork's JMAP deletes (a JMAP account's server
  destroys the message, one with no id there waits for the window that names it) in upstream's one-pass removal; `jmap-fork` asks `threadId` of
  each email, fills `ServerMessage::thread` and asks the threads of mail listed before (`JmapMailRequest::threads`, `mail.rs`, `threads_tests.rs`,
  `cmd/jmap_mail.rs`, `cmd/thread_ids.rs`), the stand-in naming a thread as upstream's does; `sending.rs` hands the fork's JMAP run
  (`jmap_job.rs`, `jmap_rx`) as it hands the others, and `jmap_send::send_done` clears the mark (`jobs.rs` calls off `jmap_rx` and what the run
  knew with the other runs); `ui-egui/src/jmap_mail.rs`, `jmap_mail_tests.rs`, `apps/mailcraft/src/jmap_mail_flow.rs` and upstream's `MailRun::Jmap`
  stay out, as before, and `job_replacement_tests.rs` takes the fork's run; the menus that grey when their command can't run are upstream's
  (`usable`, `submenu`, `menu_tooltip`), the fork's categorize menus being greyed through them (`menu_refusal`); the Categorize menus and the forms take
  the list of the item's account (`categories_of`), the contact form's rows following what its address book keeps; the browser's start (`web.rs`)
  keeps `hosted_app` and takes upstream's steps of an opening (no trusted authorities for mail, `after_opening`, `fresh_prefs`); `sync_problems`
  holds upstream's `Text`, read through `problem_line` and then `run_words`; the owner's yes to an agent is bound to what the question showed (`agent/bind.rs`), which names what the fork's owner-asked commands act on (`Object::Note` for a note written on a server, deleted or opened on the web, and `people.new`, `people.edit`, `people.fromMessage` for a contact of a server's address book); the MCP frame of untrusted text holds the fork's notes (`mcp/tools.rs`, `notes.list`, `notes.get`) and upstream's sticky notes (`pstNotes.*`). In a tab whose mailboxes a hosting page handed over (nothing kept
  between visits) the .pst import, Import a Folder of Mailboxes and the Public keys are refused and greyed with the reason (`kept_here.rs`:
  `import_refusal`, `keys_refusal`), a card's keys are not a server address book's (`remote_contacts::unkept`), Help › Report a Problem
  can't send to the makers whatever host the window has (`report_problem.rs`; the browser build has no runner for it, and the desktop's has
  one only when built with the project's relay), and attachment previews and the keys of the system need a host the browser build does not
  have. The catalogues were taken as upstream's, then `cargo xtask i18n` and the fork's own catalogues followed the reworded texts. What came before it:
- `6e02c20` (upstream's tag v0.10.0, 2026-11-02, 188 commits after v0.9.0: writing several messages at once, each in a window of
  its own or in the reading pane (#286: `windows/compose_window`, `Session::all_composing`, `pane_compose`); the new look, four
  accents and high contrast (#703); Exchange server accounts as a preview, no longer behind `MAILCRAFT_EWS` (#252: `Session::ews`
  and `ews_mail::can_queue_mail` are gone, `AccountKind::sends_mail` says it); automatic replies of a Microsoft account (#692,
  `auto_replies`); Work Offline (`send_receive::after`, `MailApp::offline`); View zoom, recent searches, tighter spacing and Change
  View; Resend, Reply and Delete, Find and Replace, View Source; Dutch; a window that stays quick over a large mailbox (#731:
  `counts.rs`, `Session::folder_counts`); an agent can't touch a message the owner has typed in (#577) and an id named wrongly
  is refused instead of becoming the selection (#553: `p::id_strict`, `p::message_strict`); an HTML signature shown as it goes
  out (#614); the ribbon folds into the room it has (#709, #712, `ribbon/fit.rs`)), merged into `version-15` on 2026-11-02 with
  conflicts in 24 files besides the catalogues. The places where upstream's change meets the fork's are marked:
  `Session::sends_mail_of` is `AccountKind::sends_mail` and a JMAP account's where the host runs it (the test of the Exchange
  switch went with the switch); `Services` takes `graph_auto_replies` and keeps the fork's `jmap`/`jmap_fetch` (`jmap_job.rs`), upstream's
  (`jmap_mail.rs`) staying out, and `unconfirmed.rs` holds both; `cmd::account::unpushed` counts a Microsoft or Exchange server
  account's as `graph_mail` does and a JMAP account's as `jmap_mail` (the fork's) does; `nav::tallies` is gone and
  `nav::shown_count` takes the engine's `FolderCounts`, the one rule the folder pane and a hosting page's menu share (`host_menu::state`
  reads `Session::fresh_counts` and counts once only when none is fresh); upstream's `action_bar` and `header` in `compose.rs` carry
  the fork's narrow-bar icons, the state cut to the room left, and Nora's band under the subject; `run` keeps the guard against a
  message going out with a field of Nora's empty before upstream's `pane_compose`; Nora's keyboard goes back through `want_body_focus`;
  `ribbon::describe_tab` builds the Notes Home tab and adds Nora's, Share in Synk and the diagnostics groups before `fit::prioritise`;
  a message row keeps the box that ticks it beside upstream's tighter spacing (`lift`); the `view.*` commands are `.reads()` as
  upstream has them, `view.tasks` keeping its `.when(kept_here)`; the fork's thread-local language of the tests is gone for upstream's
  `RestoreLanguage` lock, which the tests that change the language hold (`run_words` tests, `nav_tests`); a JMAP account's draft is
  saved by the five-minute timer like every kind of account's (the test now says an IMAP account's is kept in Drafts here). The
  catalogues were merged entry by entry (a script over the three stages, then `cargo xtask i18n`). What came before it:
- `0009470` (upstream's tag v0.9.0, 2026-10-30: three commits after `4bef0a9`, a one-file mailbox of any size read as a
  stream (#649, #664), a picture another thread keeps still found on Windows (#665), and the release notes and version
  (#669)), merged into `version-15` on 2026-10-31 without a conflict. What came before it:
- `4bef0a9` (upstream `main` on 2026-10-30 in the evening, 106 commits after v0.8.2: Exchange server accounts over Exchange Web
  Services, behind `MAILCRAFT_EWS=1` (#252, E1 to E8: `crates/ews`, Autodiscover, NTLM, the desktop's runner, set-up and
  File › Info pages, tried against Grommunio); a message's style sheet styles it, newsletters follow the pane's width, table
  cells sit where the message puts them, designed mail keeps its buttons side by side (#596 to #599, #639, #640); a conversation
  opens in the message list (#503); a message moved or copied into another account goes onto that account's server (#451,
  #561, #610); an Undo takes back only what its step changed (#605); an IMAP account's Outbox sends only what was queued with
  Send (#607); a locked credential store no longer freezes the window, the remembered sign-ins being read on a thread (#613,
  `secret_read.rs`); agents name the messages they act on (#620); Save As, Insert Link, IMAP mail with unreadable characters,
  the reading pane's header and the search box's caret (#649, #636, #650, #630, #652)), merged into `version-15` on 2026-10-30.
  The fork's JMAP run stays the one built, as at `caad611`, and the places where the two meet are marked: upstream's Exchange
  intake takes its limits and helpers by name from `cmd/jmap_down.rs`, so the fork's own `jmap_down.rs` carries them in a marked
  block at its end; `Session::sends_mail_of` says what upstream's `can_queue_mail` says (an Exchange server account sends with its
  switch on) and the JMAP run besides; `cmd/account.rs` takes upstream's match on the kind with the fork's JMAP arm
  (`account/jmap.rs`) and lists a JMAP account's server whole; the window has no `MailRun::Jmap` (the fork's run is `jmap_rx`) and
  `Services::can_run` knows the Exchange runner; the moves, copies and deletions of `Mailbox` keep the fork's refusal for a JMAP
  account in front of upstream's new places (`placed_into`, `sends_from`) and its delete asks `own` as upstream's does; Undo
  keeps the server's mail of a JMAP account in step as well as an Exchange server account's; the dialog that deletes for good
  says nothing of an Exchange server account's server, as upstream has it. `GraphMessage::draft` is an `Option` upstream
  (#611): the fork's JMAP client says `Some(marks.draft)`, a JMAP server always telling. `STAYS_LOCAL` is gone with the
  refusal it worded (a move into a Microsoft account is made now), and so is its line in `i18n/run_words.rs`. The catalogues
  were merged entry by entry (`cargo xtask i18n` then rewrote them). `ui-egui/src/jmap_mail_tests.rs` stays out, with the rest of
  upstream's reading run.
- `caad611` (upstream's v0.8.2, 2026-10-28, 90 commits since v0.8.0: M6 4/6 and 5/6, this fork's PRs 4 and 5, the
  window's JMAP run and the browser build reading JMAP over `fetch` (#415, #439); Safe Senders and Blocked Senders per
  account (#516, #504); pictures written into a message (#533, #547); an .eml opened to read without filing it (#515);
  Advanced Search and searching Subfolders (#329, #493); server certificates checked by the operating system's verifier
  (#501); Tasks kept in step with Microsoft To Do (#248); Forward as Attachment and of several messages (#315, #360);
  merged duplicate contacts (#506); security batches AU2; Dutch; the opening screen (#519); `link` and `names`, L0),
  merged into `version-15` on 2026-10-28. Upstream's JMAP code reads mail only: its window run (`jmap_mail.rs` of the
  window) says "nothing made here goes up yet", its client (`crates/jmap`) sends nothing and keeps no calendar, contact
  or note, and its browser host (`jmap.rs`, `jmap_rules.rs`, its `fetch.rs`) hands over a typed secret. The fork's
  (`jmap_job.rs`, `crates/jmap-fork`, `jmap_services.rs`, `host.rs`, its `fetch.rs`) also sends, tells the server of the
  changes made here, files drafts and keeps calendars, contacts and notes, and serves the hosting page's mailboxes and
  tokens; reading and writing are one run there. So the fork's run stays the one built and upstream's are left out:
  `crates/ui-egui/src/jmap_mail.rs` and its tests, `apps/mailcraft-web/src/jmap.rs`, `jmap_rules.rs` and its tests,
  upstream's `apps/mailcraft-web/src/fetch.rs` (the fork's transport is `browser_fetch.rs`, declared as `fetch` in `main.rs`), the desktop's `jmap_mail_flow.rs` and
  the command line's `tests/jmap_loopback.rs` (tests of upstream's client and window run); `MailRun::Jmap` is not a
  variant here (the fork's run is `jmap_rx`, called off and let go when another mailbox opens, as upstream's is), and the
  `Services` fields `jmap`, `jmap_fetch`, `jmap_host_credentials` and `jmap_renewals` (`ask_renewed_again`) are the fork's. What is the same work is upstream's:
  the dispatch of a fetch by account kind (`graph_fetch.rs`: `Way`, `hand_over`, `take_in`, with the fork's JMAP request
  and intake plugged in, marked), the check of whose answer a JMAP result is, its server included (`receiving` in
  `cmd/jmap_mail.rs`, used by the fork's intake of a run and of messages fetched whole, `cmd/jmap_fetch.rs`; the fork's
  client now names the server of its answers, `session`, so the check holds), the name a JMAP secret is kept under (`MailApp::secret_key`: the
  session address and whether it is a bearer token; the fork's test says so), and the refusal reading moved into
  `say_refused` (the fork's run_words reading in it, marked). The convergence of the run itself comes when upstream's
  JMAP writes (PR 6 on). `xtask/src/layers_tests.rs` (upstream moved the tests out) carries the fork's two layer tests,
  marked. Nora's pane stays on craft-libs `1ff4e9a`.
- Before it: `a32c8b0` (upstream's v0.8.0, 2026-10-24 at night: the engine's commands for a JMAP account, what a run reads and
  what it brings taken in (M6 3/6, #389, from this fork's PR 3); a JMAP server's folders kept as they are until changes
  go up (#411); tests in files of their own and `cargo xtask test-files` (#394); People and Tasks arranged by categories
  (#327); sender images in the message list (#363); Folder Properties (#314); a shared mailbox's calendars, read,
  written, opened by address and moved between (#70 cal 1 to 5); rules, forwarding and automatic replies kept on the
  server (#395); Escape and Enter only for what is on top (#393); SASL PLAIN for IMAP (#375); tokio 1.53.3), merged into
  `version-15` on 2026-10-25. Where upstream's engine now does what the fork's does with `crates/jmap-fork`, the fork
  keeps its own for now (the convergence comes after the PR series): the engine's JMAP files are the fork's whole
  (`cmd/jmap_down.rs`, `cmd/jmap_mail.rs` and their tests `cmd/jmap_mail_tests.rs`, `cmd/jmap_sending_tests.rs`, and
  the fork's registrations in `cmd/mod.rs`); upstream's JMAP account helpers of `cmd/account.rs` (`jmap_server`,
  `jmap_shown`) give way to the fork's `cmd/account/jmap.rs` (marked); upstream's `apps/mailcraft-cli/tests/jmap_mail.rs`,
  a test of upstream's client with the engine, is removed, since the command line takes the fork's client under that
  name (its `tests/jmap_list.rs` and `tests/jmap_fetch.rs` test the same path); `crates/model/src/sync/jmap_tests.rs` is
  the fork's (upstream's tests and the fork's). Upstream's engine keeps a JMAP account's mail where its server has it
  until its moves go up (`Mailbox::stays_on_server`, M6 4/6 on): the fork's engine sends a JMAP account's moves and
  deletions up already (`cmd/jmap_up.rs`), so that guard says nothing here (marked, back to upstream's line at the
  convergence); a discarded JMAP draft is destroyed on the server by the fork's queue (`compose.rs`, marked). The guards
  of a server's folders (#411) stay: the fork's client doesn't rename or move them either. With no account named, a
  Send/Receive still takes an account a run is always made for before a JMAP account, whose run the fork's engine makes
  only where the host runs it (`Session::jmap_runs`, a marked line of `request` in `cmd/account.rs`). Upstream's rule that
  an account turns into a JMAP account or out of one only by being removed and added again (as the fork's PR 3 has it)
  is taken, and the fork's test of a kind change says so (`cmd/account/tests.rs`). The fork's JMAP calendars give
  upstream's new `CalendarsDownload::refused` empty (#70 cal 4). A fingerprint of a mailbox
  opened from a file is upstream's, with the JMAP server in it (`unconfirmed.rs`; the fork's test and upstream's). The
  fork's own files that had inline tests are listed in `xtask/inline-tests.txt` (a marked block), as upstream lists its
  older ones. Nora's pane takes craft-libs `1ff4e9a` (a long action of Nora's is no frozen page).
- Before it: `1a04d46` (upstream `main` on 2026-10-24 in the morning, after the 0.7.0 release: egui and eframe 0.37 (#362); the
  message list arranged by categories (#357); a calendar's owner and rights in the model (#70 cal 1, #380); remembered
  sign-ins bound to the servers they go to, a mailbox opened from a file unconfirmed until its servers are, `.mailcraft`
  attachments saved and never opened, more launchable kinds blocked, the agent's gate asking before deletes and undo
  (C1, batches 4 to 7, #328 to #341); MailCraft's own quit on macOS, without craft-libs (#353); each message's size on
  the server (#300); Messages from Sender (#301); the only account removable (#313)), merged into `version-15` on
  2026-10-24. The fork keeps craft-libs for Nora's pane alone (Neoffice's fork, `craft-nora` and `craft-nora-ui`,
  whose panel builds on egui 0.36 for the editors and 0.37 here). A JMAP account (the fork's) has no IMAP or SMTP
  server: its remembered password is bound to its JMAP server's session address instead (a marked branch of
  `MailApp::secret_key`, test `a_password_is_kept_for_the_jmap_server_it_goes_to`). The fork's own window code moved to
  0.37's names (`Id::unique`, `Ui::scope_id`, `Role`), and its kittest harnesses keep the old checks, as upstream's do
  (`with_accessibility_check(false)`, `allow_missing_glyphs()`).
- Before it: `1ace451` (upstream `main` on 2026-10-22 in the afternoon: `mailcraft-jmap` in `crates/jmap`, the JMAP client this
  fork offered upstream, its core written afresh in a clean room (M6 2/6, #278); messages arranged by size (#273); an
  account's local copy wiped when it goes, and File › Info › Remove MailCraft's Data from This Computer (#177); a search
  box in Move to Folder and the other folder menus (#74); padding, margins, lines, rounded corners and line height from
  a message's inline styles (#71); Show in Groups and a single-line message list (#214); New Appointment, Meeting or All
  Day Event from a right-click on a picked range of the calendar (#261); a Microsoft account's Send/Receive made
  quicker and its Inbox checked every minute (#276, #305, #306); Report a Problem (#304); the macOS menu bar and its
  floating scroll bars (#253)), merged into `version-15` on 2026-10-22. Upstream's `crates/jmap` is upstream's whole:
  its core (addresses, HTTP without I/O, the session and its client, ids, what is hidden of a server's words) is not
  the one this fork's JMAP client was written over, and that client also sends, tells a server of the changes made
  here and keeps calendars, contacts and notes, which upstream's crate doesn't yet. So the fork's client, as it was in
  `crates/jmap`, is now the fork's own crate `crates/jmap-fork` (`mailcraft-jmap-fork`, layer 3 beside upstream's,
  a marked line of `xtask/src/layers.rs`), and the apps take it under the name `mailcraft-jmap` (a marked line of the
  workspace's `Cargo.toml`), until its parts are written over upstream's crate; upstream's is built and tested as a
  member of the workspace and used by nothing of the fork's. Report a Problem goes where Copy Diagnostics went: not in
  a hosting page's tab (`host_diagnostics.rs`).
- Before it: `8ec913a` (upstream `main` on 2026-10-21 at noon: 0.6.0; the interface in French, German, Spanish and Italian by
  upstream's own catalogues, the crate `mailcraft-i18n` with its `.po` files in `crates/i18n/po/`, the `tl!`, `tlc!`
  and `tln!` macros, `cargo xtask i18n` and its `--check`, the dates written by `crates/ui-egui/src/dates.rs` and the
  language followed by the week and the clock (`MailApp::apply_language`, `Services::system_locale`, #255, #258, #259,
  #260, #263); the engine's refusals said in the interface's language (`CmdError::Said`); inline widths and centring
  in a message's HTML (#275); Calendar › View with the four views (#239); signature pictures over the cap made smaller
  (#270); the appointment's window in dark mode (#266); the rest of a new shared mailbox no longer holding up the
  owner's (#70)), merged into `version-15` on 2026-10-21. The fork's own interface catalogue (`fr.tsv`, its lookup in
  `crates/ui-egui/src/i18n/catalog.rs` and `interface_strings.rs`, its Options row "Language" and its `ui.language`
  command) gave way to upstream's: there is one Language row and one `ui.language`, upstream's; the fork's texts are
  written with upstream's macros and extracted by upstream's `cargo xtask i18n`, so `messages.pot` and the four
  catalogues it writes hold them too (`crates/i18n/po/`, listed below), and their French is in the fork's own
  catalogue `crates/i18n/po/neoffice/fr.po`, read over upstream's French (`crates/i18n/build.rs`, `OVERLAYS`;
  `Catalogue::overlaid` in `crates/i18n/src/lib.rs`). A text both have keeps upstream's French; the fork's catalogue
  holds the fork's own texts, the texts the window looks up from a table of its own that upstream's catalogue lacks,
  and one choice of the fork's: a numeric date day first with dots, as in Switzerland (`21.10.2026`, its entry in
  that catalogue and the marked line in `crates/i18n/src/date.rs`). The fork's `DateWords` and `QuoteWords` gave way
  to upstream's `dates` and catalogues (the header over a quoted original, the calendar's titles); 24-hour time and
  the week from Monday follow the language as upstream has it. The fork's tests now say what upstream's engine says
  (`CmdError::Said` where they expected `CmdError::Failed`).
- Before it: `3f9cf26` (upstream `main` on 2026-10-20 in the evening: a JMAP account in the model, M6, upstream's own shape of what
  this fork had there (`AccountKind::Jmap`, `JmapServer`, `sync/jmap.rs`, the answered and forwarded marks of a
  `ServerMessage`); an account of a kind this version doesn't know kept as its file has it, `AccountKind::Unknown`; shared
  mailboxes out of testing, with moves and copies between a shared mailbox and its owner's mailbox and File › Signatures
  listing them, #70; reminder windows on the main window's theme; a CodeQL workflow; README and roadmap documents), merged
  into `version-15`. Where upstream now has what the fork had, the fork takes upstream's text and keeps only what it adds,
  marked: `crates/model/src/jmap_server.rs` is upstream's whole, and `crates/model/src/sync/jmap.rs` is upstream's with the
  sending and the drafts of a JMAP account on top (`JmapSend`, `JmapDraftUp`, `JmapDraftDone`, `unwanted`); neither is the
  fork's own file any more. Upstream's M6 guards ("nothing is sent from a JMAP account yet", "no Send/Receive is made of a
  JMAP account until the engine has its commands") give way where this fork has those commands: `AccountKind::sends_mail`
  is true for a JMAP account, `sync.request` hands a JMAP account to its JMAP run (`sync.jmapRequest`), the window takes a
  JMAP account into its Send/Receive where the host gives it a JMAP runner (`Services::can_run`), and upstream's tests of
  those guards (`crates/engine/src/cmd/jmap_sending_tests.rs`, `cmd/calendar/invitation.rs`, `crates/ui-egui/src/tests.rs`)
  say what this fork does instead. The guards themselves stay, for a build or a caller that can't run one (the command
  line's `sync`, `sync_request`).
- Before it: `73cbee4` (upstream `main` on 2026-10-20 in the morning: SPDX lines in every Rust file and the `cargo xtask spdx`
  check, one pinned Rust version for CI, the Scorecard and reproducible-build workflows, and the two roadmap documents); the
  fork's own Rust files got their SPDX lines by `cargo xtask spdx --fix` in the commit after that merge. Then `d7db890`
  (0.5.2, the desktop alerts, the project's new Microsoft registration, About ▸ Testers, and the governance documents),
  `ed2bd41` (upstream `main` on 2026-10-19 in the evening: 0.5.1, the security review fixes and the fuzz targets), and
  `d33985a` (upstream `main` on 2026-10-19: v0.5.0 and the contributor licence agreement), where the fork was created.

## What the fork adds

- `.github/workflows/neoffice-markers.yml`: the marker check above.
- `.github/workflows/neoffice-ci.yml`: upstream's gate (`cargo xtask ci`, then `cargo xtask deny`) in one job on a GitHub
  runner, a `cargo check` of the web app for wasm32, which `cargo xtask wasm` leaves out, and a clippy pass over the same
  build that refuses a call of what the browser lacks (`std::time::Instant::now`, `SystemTime::now`, a thread, a blocking wait:
  `.github/clippy-wasm/clippy.toml`, read by that pass alone through `CLIPPY_CONF_DIR`). Upstream's 0.12.0 took the time with
  `Instant::now()` in `poll_sync`, at every frame, and its browser build panicked at the first one ("time not implemented on
  this platform"): `ui-egui/src/stopwatch.rs` reads the browser's clock there, in `poll_sync` and in the read of a meeting's
  message (`reading/invitation.rs`, the same call since 0.10.0). Upstream's own workflows are disabled on this fork.
- `.github/workflows/neoffice-web.yml`: the browser build by upstream's packaging script, kept as an artifact or published
  as a release (`web-<version>-<short sha>`).
- `crates/jmap-fork/` (`mailcraft-jmap-fork`, layer 3, taken by the apps under the name `mailcraft-jmap`): this fork's
  JMAP client (RFC 8620 and 8621) without sockets or browser APIs, so that mail can be read over HTTPS in the browser,
  where IMAP and SMTP can't go: an async client over an `Http` trait, the address helpers, `sync_mail` (an account's
  mailboxes and the newest messages of each, for the engine, after the changes made here have been told to the server
  with `Email/set`), the raw octets of a message, fetched by its email id (`fetch`), the sending of what waits in an
  account's Outbox and the filing of its drafts on the server (`send`, with a run's part of it in `mail/outgoing`), and
  an in-process server for the tests of the crates that sit on it (the `stand-in` feature). It was `crates/jmap` until
  upstream took its own there (#278, see the base above); its files are as they were, but for the crate's name and the
  `counted` of a listed folder that upstream's model now asks for (#276). Its parts move over upstream's crate one by
  one, each offered upstream as it goes, and the crate goes when the last has.
- Nora, the assistant of the Neoffice server, when a page that hosts the browser build reaches her (nothing of her
  anywhere else): `crates/ui-egui/src/nora.rs` and `nora/` (her answers read as a stranger's bytes, what she is given,
  seven window commands `ui.nora*` that agents may never run, her band under the subject of a message being written,
  her button in the reading pane and her translation in place of a message's body, her place in the ribbon), and
  the browser's way to her in `apps/mailcraft-web/src/nora.rs` and `nora_origin.rs`. The marked hunks are in
  `crates/ui-egui/src/lib.rs` (the module, the host's field of `Services`, the commands, the window's state, the poll
  once a frame), `reading.rs`, `compose.rs`, `ribbon.rs`, `icons.rs`, `crates/engine/src/agent.rs`,
  `apps/mailcraft-web/src/main.rs` and `web.rs`; her French lines are in `crates/i18n/po/neoffice/fr.po`. The rules:
  only the methods Neodesk's shell lets through (its `NORA_METHODS` and `NORA_CHAT_METHODS`, `desktop/src/editors/mail.js`)
  are called; a message of a mailbox the page handed over goes by its id on the server, never its text, the sample mailbox's by its text, any other mailbox not at all; a mailbox of
  the page is named by the name of the server's account for it (the page's `account`, else the `account` of its
  session's address, else its address), which is not its address once that changed; the origin of
  her calls never comes from the address, but for a loopback page naming a loopback origin (the workshop's stand-in
  server), and the page's CSRF token goes to the page's own origin only; a hosting page that makes the calls itself
  offers `window.mailcraftNoraCall`; every call ends (195 s in the browser, 200 s in the window); what she writes
  goes into the composer as one step Undo takes back, and nothing she writes is sent.
- Nora's pane (`crates/ui-egui/src/nora/assist.rs`, what she reads of the window in `nora/observe.rs`, tests in
  `nora/assist_tests.rs`): a conversation with her at the right of the window, opened by `ui.noraAssistant` (Ask Nora,
  in her menus and in the Nora group of a message being written), on the client core and panel the editors take from
  Neoffice's craft-libs fork (`craft-nora`, `craft-nora-ui`, at a revision that knows `AppKind::Mail`, the cards and links
  of a conversation, Nora's Markdown and the appointment cards; the workspace's `Cargo.toml`, `crates/ui-egui/Cargo.toml`
  and `deny.toml`, which lets that fork's git source in). Its calls are the seven of Nora's conversation
  (`nora::CHAT_METHODS`: craft-nora's five, and the two doors that answer the person's own cards), only where the host
  takes them (`Host::chat`: the page's own `fetch`, or a host that sets `window.mailcraftNoraChat`, as Neodesk's NeoMail
  window does since 1.3.0); a card's Open and a link of a reply open a page of the instance through the page
  (`window.mailcraftNoraOpen`, `Host::open`). A write into a message of a mailbox the page says is shared with the
  person (`shared`, `PageMailbox::shared`) waits for their click on a card of the pane that names it. What she reads is the window's own: the
  message being read and its conversation, the message being written, its selection (data, read by the server's guard
  before any model); what she writes goes into the message being written only (at the caret, at its top, after or over
  the owner's text, into the reply she opens or a new message), one step Undo takes back; her conversation's policy
  refuses the window's own command families and the pane every other command, a save, a batch and a page; nothing is
  sent; what she is refused is said in the interface's language. Marked hunks: `crates/ui-egui/src/lib.rs` (the command,
  the pane drawn before the module's central panel), `crates/engine/src/agent.rs` (`ui.noraAssistant` is never an
  agent's), `apps/mailcraft-web/src/nora.rs` and `web.rs`, and `crates/ui-egui/src/compose.rs` (in a narrow window, or
  beside her pane, Attach, Save draft and Discard are their icons, and the message's state is cut to the room left
  rather than drawn over them). Since craft-libs `32473870` (the revision the four editors pin, 2026-11-13) the panel draws
  itself in the Neoffice design system's look (the paper, ink, Karla and Forum, her sphere, the line that says what she is
  doing, in mail's words) with its own head and close button (`closable`): the pane's own title and colours are gone, the
  recipes (`nora/recipes.rs`) stand in place of the panel's hint under its greeting, in its colours and families. Its
  words are in `crates/i18n/po/neoffice/` in the five languages (`assist_tests.rs` holds them there). The panel's microphone
  is on where the host carries a recording to `nora.api.stt.transcribe` (`Host::dictation`: `apps/mailcraft-web/src/nora.rs`
  makes the form for the page's own `fetch`, a host with `mailcraftNoraCall` says `mailcraftNoraDictation`), over her
  conversation only; since craft-libs `018334d4` the pane lets it go when it closes or shows something else (`nora/assist.rs`). Since craft-libs `4876ba6e` the panel offers New conversation over the flow of « Trier avec Nora », which it
  draws in the empty conversation (`new_leaves_page`): it leaves the flow and her questions for a new conversation, as does
  the New conversation of her questions' head (`nora/sorting_view.rs`). Where the window is too narrow for the list at its
  width (240 to 380), the pane at its own and a readable message (380), below 1090 with the widths a window starts with,
  the pane stands in the place of the message being read, as Spark has it, and the message comes back when it closes or
  the window widens; a message being written stays beside it (`mail_view.rs`: `pane_in_message_place`, `reading_at_right`,
  `Beside::Pane`, `MessageRoom::message`, and the hits `folderPane`, `mailList` and `readingPane` of what stands beside
  what; tests in `nora/pane_tests.rs`). What she wrote that could go into no message (nothing being written, a shared mailbox
  the person said no for, a tab in the background: craft-libs `e07da9ac`, `take_unplayed`) stays in the pane, on a card that says
  why, with the text to read, copy or put in a message (`nora/unwritten.rs`, tests in `nora/unwritten_tests.rs`); a message or a
  reply she opens while the person is writing another opens beside it, theirs untouched and one click away, and waits behind
  it while they type; a refusal is said to the person without her commands' names (craft-libs `8f393d60`,
  `with_refusal_words`).
- `crates/ui-egui/src/nora/dictated.rs` and `nora/dictated_view.rs` (tests in `nora/dictated_tests.rs`) — a message dictated: the
  microphone beside Send (in a window with the ribbon, in Nora's row under the subject), offered where the host carries a recording
  to `nora.api.stt.transcribe`. What was said is never written in the message by itself: it stands on a card over the message's
  actions, to read, to have reworked by Nora (« improve », the recipe of her row) and to insert, one step Undo takes back, at the
  caret of the owner's own text. The dictation is kept beside her version and after it was inserted, as long as the page is open;
  a Send waits while a dictation is neither inserted nor put aside, and leaving the page asks. The microphone is craft-nora-ui's
  (`Voice`, craft-libs `ceebfd10`), which stops by itself after 3 s of silence. Marked hunks: `lib.rs` (Send held back, a message
  that goes), `keys.rs` (Escape), `compose/editor.rs` (what was just inserted is lit), `compose/light.rs` and
  `ribbon/compose_row.rs` (the foot: a phone's has the signature and the text's format behind « … »).
- In a hosting page's tab (nothing kept here, `Session::keeps_local` false): the mark at the top left of the title bar is
  Neoffice's icon (`crates/ui-egui/src/host_mark.rs`, the hunk in `chrome.rs`), `assets/neoffice/neoffice-icon-64.png`,
  the design system's `assets/logo/favicon.png` (`bvisible/neoffice-design-system`) copied byte for byte, and the browser
  build's tab icon (`apps/mailcraft-web/index.html`); MailCraft's tile stays on the desktop. The module bar draws no greyed
  Notes and Journal there (`nav.rs`): upstream keeps them for a .pst file's items, which have no view yet and which such a
  tab never imports, beside the server's Notes. A server whose session lacks the Inbox tabs' capability
  (`https://neoffice.me/jmap/neomail-stream`) is said once in the console (`apps/mailcraft-web/src/streams.rs`).
- In a hosting page's tab the whole window takes the Neoffice design system's look, in light and dark
  (`crates/ui-egui/src/theme/neoffice.rs`: `tokens/colors.css`, `:root` and `.theme-dark`, the values Nora's pane takes in
  craft-nora-ui `look.rs`): the warm paper (dark: the espresso), white sheets (dark: `--surface-card`), the sand ramp for
  text, borders, hovers; every action ink (dark: the bright paper), the signal only as a field and a gesture (what is
  chosen, a count, today, a selected row's edge, the focus ring, selected text), never the upstream blue. Marked hunks:
  `ThemeChoice::neoffice` and its palette in `theme.rs` (with high contrast, upstream's in graphite: the design system has
  no ramp at 7:1), set from `Session::keeps_local` in `lib.rs`; `Tokens::light_of` for a message shown on a light page
  in the dark theme (`reading/layout.rs`); no accent swatches in File › Options there (`backstage.rs`). Nora's pills and
  cards take the signal's tint (`nora/look.rs`). The contrast pairs of upstream's looks hold for it
  (`theme_contrast_tests.rs`, `theme_choice_tests.rs`). Upstream's looks stay the desktop's.
- A hosting page's mailboxes as the last visit left them, kept in the browser's IndexedDB (`apps/mailcraft-web/src/hosted/
  cache.rs`, tests in `cache_tests.rs`): read first as the window starts, through upstream's opening screen (the marked
  hunks of `web.rs`), so that the list shows at once and the runners bring what changed since the state the copy holds
  (below; a copy without one has its first Send/Receive read every mailbox, `cache::resumes`); written every 15 seconds
  while the mailbox changes. The person's alone (the page's `person`, host.rs; every other copy of the browser deleted at
  start), only when it holds exactly the mailboxes handed over (`hosted::hosted_session`), within 48 MB: the texts and HTML
  of the newest up to 12 MB (`TEXTS`, the rest headers and preview), the files of the most recently opened up to 24 MB
  (`BODIES`; a heavy message past it keeps its text, its files fetched again when it is opened, `Message::files_on_server`,
  ranked by `Message::opened_at`, both marked fields of `crates/model/src/message.rs`), a heavier copy leaving out files
  then the oldest texts, never the lot at once; the drafts the server has (not one that waits to go up, nor the Outbox);
  none where the page says `cache: false`. `web-sys`'s IndexedDB features in `Cargo.toml`.
- The heavy messages a person opened (1 MB and more), kept whole beside that copy in a store of their own, `contents`, of the
  same database, now at version 2 (`apps/mailcraft-web/src/hosted/contents.rs`, tests in `contents_tests.rs`): 256 MB at
  most and half of what the browser still has, the least recently opened going first; read by the runner of a fetch before
  the server is asked (`jmap_services::hosted_fetch_service`, a marked line of `web.rs`), so that a message past the copy's
  bounds is not downloaded again at each opening. Under the copy's key, only where the page names the person.
- A run of a JMAP account that starts by itself asks what changed since the state the last whole run left (`Email/changes`,
  RFC 8620 §5.2): `Mailbox/get`, `Email/changes`, and `Email/get` of the created and of the updated by back-references in
  one request when nothing changed, rather than a request or two for each mailbox (`crates/jmap-fork/src/mail/changes.rs`,
  tests in `changes_tests.rs`; the stand-in's journal in `standin/changes.rs`; the request and the intake in
  `crates/engine/src/cmd/jmap_mail.rs`, the emails gone in `jmap_down::take_destroyed`). Marked hunks of
  `crates/model/src/sync/jmap.rs` (`JmapMailState`, `JMAP_STATE_UNKNOWN`, `MAX_JMAP_STATE`, `JmapMailRequest::email_state`,
  `JmapMailResult::email_state` and `destroyed`, and `absorb`) and of `crates/model/src/mailbox.rs` (`Mailbox::jmap_states`).
  The server can't say: every window is read, and a new state left; it has no such method: the windows of the run's scope,
  and the state forgotten. The owner's own Send/Receive reads every window, as before. Upstream's JMAP run reads its windows.
- « Traité » as Spark has it, in the Inbox of a hosting page's tab (`crates/ui-egui/src/mail_view/done.rs`, tests in
  `done_tests.rs`; `MailApp::done` in `lib.rs`): done is archived (`mail.archive`; upstream has no other notion of done
  nor of a group dealt with at once). A row under the pointer shows its round at its left (a click marks it done) and
  Spark's quick actions on its right (read or unread, pin, flag, move, delete: those the window has) in place of
  upstream's two; each group's heading has its round (the whole group done); « Marqués comme traités (N) » above the
  list keeps what was marked done today, with « Annuler » for each and « Tout annuler ». A host keeps it between visits
  (`MailApp::done_items`, `MailApp::set_done_items`): the web build writes each mailbox's to the Neoffice server
  (`apps/mailcraft-web/src/kept.rs`, the fourth part of `NeomailSettings`, `done`: by Message-ID, the last week's, 200 at
  most) and puts back at the next visit those whose message is in the account's Archive. In the list of variant D
  (below) the round is in the lead column, in the unread dot's place under the pointer, and a day's title has its round
  there too; a message « Afficher les traités » lists as done wears it full, and a click puts it back in its account's
  Inbox (`done::listed_done_round`). In the Neoffice look the unread dot is the signal.
- The signatures a person makes in a hosting page's tab (File › Signatures) are kept on its server between visits
  (neoffice-maintenance#3596), the fifth part of `NeomailSettings`: `signatures`, the person's (the window has one list for all its
  mailboxes), answered only when asked for by name and written apart from the other parts, `signaturesState`, the state they are at,
  and `signatureChoice`, what each mailbox starts its messages with. `apps/mailcraft-web/src/kept_signatures.rs` tells them from the
  page's (the company's, named after the mailbox's address, made again at every visit and never written; one the person changed is
  theirs) and merges two windows' by name; kept.rs reads, puts and writes them, and says whether they are kept
  (`MailApp::hosted_signatures`), which `crates/ui-egui/src/hosted_signatures.rs` tells the person. Upstream keeps them on the
  computer, as this fork does in a window that keeps its mailbox. A signature with changes not saved is unsent work (`unsent.rs`).
  In such a tab it is saved by itself a moment after the last key (`hosted_signatures::save_typed`, and the engine's
  `signature_alone.rs`: one step to undo, the text's own undo and pictures left as they were) and written at once: upstream saves
  it when another is chosen or File is left, and the page around the tab can hide it or close it without either. Beside Save, in
  any window: a text too long to be saved says so (upstream says it in the status bar, which File hides).
- File › Signatures, in marked lines of upstream's files, each to drop when upstream has it: the browser's Insert Picture and a
  picture dropped on the page go into the signature (`files.rs` `delivered_one`: they went to Import, and nothing was said); a
  refusal is shown in the interface's language (`signatures::refuse`, and the rows of `signature.rs` in `i18n::run_words`) and
  goes once the HTML is valid; HTML over the limit is refused and no longer cut without a word.
- What's New (`help.whatsNew`) in a hosting page's tab opens Neoffice's novelties in its public manual (`help::NOVELTIES`, a second
  address `send_receive::after_owner` lets the window open), not the project's release page; and File › Options there names no
  computer for the clock's zone (`backstage.rs`), nor Outlook.com among the free mail services (`sender_images.rs`).
- « Classer dans » (neoffice-maintenance#3142), a person's choice of tab for a message of the Inbox in a hosting page's tab,
  kept by the mailbox's server for its sender (frappe_webmail's `mailcraft_stream`, `NeomailStream/set` under
  `https://neoffice.me/jmap/neomail-stream`, offered where the account's capability says `correct: true`); upstream has no
  tabs. The engine's `cmd/stream_correct.rs` (tests in `stream_correct_tests.rs`): `mail.correctStream` puts the messages
  under the tab at once, alone, and asks the server (`Session::hosted_stream`, a marked field of `session.rs`; no step of the
  history); with `sender` (the person's yes to the offer « Faire de même pour les prochains e-mails de … ? », as Gmail asks),
  their senders' others in that Inbox too, and the server keeps the choice for each sender; `mail.streamCorrected` takes its
  answer, `mail.offerStreamCorrection` says which mailboxes take it; the three are refused to an agent (marked lines of `agent.rs`): what a person chose is what the
  server's model learns from. The web build's `apps/mailcraft-web/src/streams.rs` reads `correct` from the capability and
  sends the choices. The window's `crates/ui-egui/src/stream_correct.rs` (tests in `stream_correct_tests.rs`): « Classer
  dans » in the message's menu (`mail_view.rs`) and in the Home tab's Tags group (`Menu::StreamTab`, marked lines of
  `ribbon.rs`), the offer as the line above Nora's bar, where the offer after a ⚡ is (`nora/ask_bar.rs`: `Close::StreamOffer`,
  `drawn`, and the line's words kept shorter, « → Notifications »; `nora/sorting.rs`: `Intent::StreamSender`; marked lines),
  its fallback bar above the list where that line is not drawn (a marked line of `mail_view.rs`), and what a server refused
  said (`lib.rs`); `nora.rs` opens its `testing` module to the crate for the tests.
- « Plus tard » (upstream's Snooze, #949) in a hosting page's tab, kept by the mailbox's server, which brings the message
  back at its time even with every window closed (frappe_webmail's `neomail_snooze`, `NeomailSnooze/get` and `/set` under
  `https://neoffice.me/jmap/neomail-snooze`). Upstream refuses a JMAP server's mail (`JMAP_NOT_YET`): kept so on the
  desktop. The engine's `cmd/snooze_hosted.rs` (tests in `snooze_hosted_tests.rs`): `mail.snooze` and `mail.unsnooze` of
  such a mailbox ask its server (`Session::hosted_snooze`, a marked field of `session.rs`; marked hooks in `snooze.rs`),
  the message lying at once where it goes here, marked
  `Snooze::placing` (a marked field of `crates/model/src/mailbox_snooze.rs`, with `Snooze::failed`) so that no move of it
  goes up (`jmap_up.rs`); neither is a step of the history (`Session::unrecorded`, marked lines of `session.rs`'s run: the
  server keeps what was done); `mail.snoozeAnswered` and `mail.setSnoozes` take in the server's answers and records. The
  web build's `apps/mailcraft-web/src/snooze.rs` (tests in `snooze_tests.rs`, marked lines of `main.rs` and `web.rs`) asks
  and reads the server. The window's `crates/ui-egui/src/snooze_hosted.rs` (tests in `snooze_hosted_tests.rs`): the clock
  among a row's quick actions in the Inbox and in the « Plus tard » folder (`done.rs`), beside the actions of the message
  being read (a marked line of `reading.rs`), « Plus tard » in the message's menu (`mail_view.rs`) and in the Home tab's
  Tags group (`Menu::Snooze`, marked lines of `ribbon.rs`), the window of times of the tab's own key, Mod+Shift+L (marked
  lines of `keys.rs` and `lib.rs`; upstream's Snooze has no key), and the time each message of the folder comes back on
  its row (marked lines of `mail_view.rs`). The fork's JMAP stand-in keeps « Plus tard » as the server does when
  `MAILCRAFT_STANDIN_SNOOZE=1` (`crates/jmap-fork/src/standin/snooze.rs`), for a browser to try it.
- The message list of a hosting page's tab as Spark has it, variant D of the NeoMail design (15.11; `mail_view::spark_list`,
  `mail_view/header.rs`, `nora/ask_bar.rs`, tests in `mail_view/variant_d_tests.rs`, `nora/ask_bar_tests.rs`,
  `crates/engine/src/all_inboxes_tests.rs`); the desktop keeps upstream's list. One mark at a row's left, in a lead column of
  40: the unread dot, the round of « Traité » under the pointer; no box to tick (a click selects, ⌘/Ctrl and Shift add,
  Select All in the arrangement's menu and Ctrl+A). A short header of one row: the view's name with ▾ (« Toutes les
  boîtes » or an Inbox), under it the arrangement and whose mail it is (« Par date · ada@ et team@ », a click opens the
  arrangement's menu that upstream's header had on its right), on the right « Afficher les traités » (an Inbox's), the
  search (`ui.focusSearch`) and a new message; no row of « Trier avec Nora ». Days' titles 36 high. A row is one line
  of 48 where the list is 720 wide or more (`D_ONE_LINE_MIN`: the picture, the sender in a column of 30 %, the subject and
  the preview, the time), two lines and a preview below. No tabs by kind of sender: in Principal (`Filter::Main`, by date,
  no search) the Inbox's notifications and its newsletters are each a row where their newest is (`list::Row::bundle`,
  `list::bundles`, `bundle_row` in `crates/engine/src/list.rs`; `mail_view/bundle.rs`): the group's mark, its name and
  count, its senders with theirs, a chevron; a click opens it as its tab did (`view.filter`), its round marks it all done,
  and a day's round leaves it out (`done::group_ids`). An open group's header is « ← | ✓ » (back to Principal, the whole
  group done), its name and « 24 · Toutes les boîtes ». « Marqués comme traités (N) » there is a day's title with « Tout
  annuler » and the newest five done as rows, their full rounds (a click puts one back) joined by a rail
  (`done::section_d`), an open group's own alone. « Prioritaire » at the head of Principal (`mail_view/priority.rs`, tests
  in `nora/priority_tests.rs`): what waits for the person's answer according to Nora (`nora.api.v2.mail_sorting.priority`,
  read for each mailbox in view when the list shows it, again at once after a ⚡ and a minute at the earliest after a
  « Traité » or new mail in its Inbox: `sorting::priority_looks`), of which the list shows what is in the Inbox here and not
  answered (`$answered`), the newest three, « Afficher tout (N) », each with its reason under the pointer; each keeps its row
  in the list too. A row's ⚡ (its quick actions) puts it in or out (`priority_set`); the server's 417 for mail Nora hasn't
  read is said in the status bar; a search's results have the Inbox's quick actions too, the ⚡ of an Inbox's message among
  them, its mailbox's « Prioritaire » read for them (`priority::searched`, `bolt_of`, `done::quick_offered`). Both methods
  are in `nora::SORTING_METHODS`, the web transport's closed list.
  « Nouveaux expéditeurs (N) › » over the list (`mail_view/new_senders.rs`): who wrote to the Inbox(es) in view in the last
  14 days, in neither Junk E-mail list of the account, not a contact, never written to (Sent Items here: the newest of it,
  a JMAP account's window); their cards say who, how many and the last subject, « Accepter » (`junk.neverBlockSender`) and
  « Bloquer » (`junk.blockSender`, their mail to Junk E-mail), lists a hosting page's window keeps on its server (kept.rs).
  In a narrow list a group's row keeps the room of its count and chevron, its name cut short before them; the strip of
  exchanges under a sender in the reading pane (`exchanges::strip_line`) keeps « Afficher l'historique » its room, the words
  before it each cut short in their own, on two or three lines in a narrow pane: nothing is drawn over anything else. Nora's bar floats at the list's bottom right (« Demander à Nora… », Enter
  opens her pane with the question: `assist::ask`), with one line above it only when the sorting has something to say of
  the Inbox in view: what she can file where she files nothing yet (`mail_sorting.survey`, asked while the bar is drawn,
  once in half an hour), her tidying, what her last run filed today; its button opens the flow or the journal, its ✕ hides
  it for the mailbox until the next day (`UiState::nora_hint_hidden`). Both float on a backdrop of the list's paper (a fade
  above it) and the line is opaque, so no row shows through; the list keeps room at its foot for them (`room_below`), its
  last row scrolling above them. A list narrower than 300 (beside Nora's pane in a small window) keeps its title: the
  controls on the right go into the name's menu, and below 220 the line under it too (`COMPACT_BELOW`). « Toutes les boîtes » (`view.allInboxes`,
  `ViewState::all_inboxes`, `Session::all_inboxes`/`own_inboxes`; a marked hunk of `list.rs`, `folder.rs`, `mail.rs`,
  `session.rs`): the Inboxes of the person's own server mailboxes together, first of the Favourites with their unread mail
  (`nav::all_inboxes_row`, and the page's menu through `allInboxes`), each row with its mailbox's colour (a ring round the
  picture, else the stripe of #893), every gesture on each message's own mailbox, the move menu of a row its own mailbox's
  folders (`ribbon::folder_menu_of`), Mark All as Read every Inbox, the rest of each mailbox's conversations its own
  (`list::elsewhere`); a folder picked leaves it. « Afficher les traités » (`view.showDone`, `ViewState::show_done`): an
  Inbox's list with its account's Archive, which a JMAP run then reads too (`done::archive_shown` in `jmap_job.rs`). Both
  are other lists of the same folder (`ListOf`, `list_state`), not kept between visits, refused where the mail is kept
  (`kept_here::hosted_refusal`); `mail.list` of a named folder is that folder's alone.
- « Trier avec Nora » (`crates/ui-egui/src/nora/sorting.rs`, `sorting_view.rs`, tests in `sorting_tests.rs` and
  `sorting_view_tests.rs`): in a hosting page's tab whose host carries its calls (`Host::sorting`: the page's own `fetch`, or
  `window.mailcraftNoraSorting` of a host that makes the calls itself, Neodesk's shell once its `NORA_SORTING_METHODS` has
  them) and where the Neoffice server says Nora files mail (`state.available`), the server's filing of a mailbox (nora
  `nora.api.v2.mail_sorting`, its contract in the vault, NORA/49 note 12; `nora::SORTING_METHODS`): over the Inbox's list,
  the line above Nora's bar (what she proposes, her tidying, her last run: `nora/ask_bar.rs`), « Trier ma boîte » and
  the switch « Nora range mon courrier » in her pane's home, the flow in her pane where the panel draws an empty
  conversation (what she read, the ways the server knows, her plan to file now or change, the tidying followed, « Annuler
  ce rangement », her questions and her journal), and the activation card, a modal window (a marked hunk in `lib.rs`).
  Nora's questions to the person, of all their mailboxes (`nora.api.asks.mine`, read when the window starts, every fifteen
  minutes and when her pane opens): their number on her buttons of the ribbon (the other marked hunk in `lib.rs`, drawn
  over the ribbon where it put them this frame) and one section « Nora vous demande », first in her pane's home and under the
  flow's result, answered by a button, in the person's own words (what Nora would keep, confirmed by them) or « later »; the
  answer to a question of a family's folder (`topic: "Folder"`) moves what Nora had filed of it, a correction (`run`) that
  « Annuler » undoes and that the journal says (`kind: "correction"`). Her sentences keep a guillemet, « ? », « ! », « : » and
  « ; » on the line of their words (a no-break space, `sorting_view::tied`). The first time, on a mailbox Nora has never
  read (`state.secretary` false), the flow starts her on it (`begin`: her secretary made, her reading of its last 30 days
  started; a host whose list is older than `begin`, Neodesk 1.3.6, refuses it with a bare 403, and the switch does the same)
  before anything is proposed, or says that only the person in charge can; while she reads it (`survey.reading`, until
  `done`), « Je lis votre boîte… 120 messages sur 1248 » and what she read read again every twelve seconds, never
  « 0 messages », and « je continue cette nuit » when she reads the rest at night; a plan by activity that waits for her
  reading (`plan.waiting`) is not given up, one that could not be made says why (`plan.error`); a tidying that waits for
  her reading (`state.tidy.waiting_for`) says « Nora range au fur et à mesure qu'elle lit », read at her reading's pace;
  a refusal is the server's sentence, never an HTTP code (`answer::sorting`). While she reads, the plan shown is read
  again with what she read (its counts brought up to date, not while the person changes it) and says its counts are
  provisional; « Ranger maintenant » stays possible. A plan by party (`parties`, first of `state.modes`): Nora asks first
  whom she found among the correspondents (`survey.parties`), the kinds to keep (`state.party_types`, the server's ticked)
  and how deep (a subfolder for each party, or a folder for each kind only: `propose(types, per_entity)`); the plan shows
  each kind with its parties and its messages (« Clients › 22 entités 187 », some by name) and is read again while its
  counts grow (`plan.counting`); the journal names the suppliers', leads' and employees' messages.
  Only the person in charge of the mailbox changes anything (`may_set`); these are the person's clicks, never her
  conversation's (`REFUSED_FAMILIES` unchanged). Its words are in `crates/i18n/po/neoffice/` in the five languages
  (`sorting_view_tests.rs` holds them there).
- `.github/workflows/neoffice-i18n.yml`: `cargo xtask i18n` on a runner, by hand, its catalogues kept as an artifact to
  commit (the maintainer's Mac can't build the extractor).
- `apps/mailcraft-cli/tests/jmap_list.rs`, `jmap_fetch.rs`, `jmap_up.rs` and `jmap_send.rs`: the engine, `sync_mail`
  and `fetch` against that in-process server, end to end; the last holds the sending of a message and the filing of a
  draft to both kinds of server the stand-in can be.
- The sentences a JMAP Send/Receive and the engine write in English, read back in the interface's language where they
  are drawn (the status bar and its tooltip, Send/Receive Progress and Copy problems, the banner of a message held in
  the Outbox, a command's refusal, what Undo couldn't take back): `crates/ui-egui/src/i18n/run_words.rs` and
  `run_words/` (the matcher, the table of the crates' sentences, written with `run_word!`, which upstream's extractor
  takes as it takes `tl!` (a marked branch of `xtask/src/i18n.rs`), so that `messages.pot` and every catalogue have
  them, and its tests, among them a census of the files that write them, `run_words/census.rs`). The crates and the
  engine are not changed: what they write stays English in the mailbox file, the log and the control channel; a JMAP
  run's progress words are asked for in English (`crates/engine/src/cmd/jmap_mail.rs`). The marked hunks are in
  `crates/ui-egui/src/i18n.rs` (`t_in`, the module, the window's language kept per thread in the tests), `lib.rs`
  (`run_word!`, Copy problems, the refusals of `run`: a refusal the catalogue doesn't have whole is read by
  `run_words`), `chrome.rs` (the status), `sync_panel.rs` (the lines of the panel), `reading.rs` (the banner) and
  `host_menu.rs` (a command's refusal). Their French lines are in `crates/i18n/po/neoffice/fr.po`. The guard that makes
  the real runner fail over the in-process server, in every way it and a stand-in transport can, and reads every line
  in French is `apps/mailcraft-web/src/run_words_tests.rs`.
- The name of a server's folder of a standard kind in English too: "Inbox" for a server's "INBOX", "Sent Items" for its
  "Sent", as this fork's builds have always shown them (upstream shows the server's name in English and translates it
  in the other languages): a marked hunk of `folder_name` in `crates/ui-egui/src/nav.rs`, with `named_kind`, the kind
  `run_words` names a folder by. A hosting page that draws the folders in its own menu is told the same names.
- A hosting page's language first: the browser build takes the language the hosting page says the person reads
  (`crates/ui-egui`'s `Services::system_locale`, from `apps/mailcraft-web/src/host.rs`) before the browser's (`web.rs`).
- An online meeting in a JMAP account's calendar, made by its server (a room of its own, asked for by a virtual
  location whose address is `urn:x-online-meeting:new`, its link read back from the event's `virtualLocations`): the
  reading and the writing are in `crates/jmap-fork/` (`pim/jscalendar.rs`, `pim/calendars.rs`, `pim/write.rs`,
  `pim/push.rs`, and the stand-in's rooms in `standin/pim.rs` and `standin/pim/set.rs`); the marked hunks are in
  `crates/model/src/calendar.rs` (`Calendar::online_service`: Teams where allowed, else the server's own), the engine's
  `cmd/calendar.rs` (a plain calendar refuses one only where its server makes none, and a meeting made online here takes
  its calendar's service), `cmd/calendar/meeting.rs` (`teams_refusal`, `online_fits`, `online_here`, the words of an
  online meeting that is no Teams one), `cmd/remote.rs` (what became of one, said as an online meeting, also for one
  occurrence), `crates/ui-egui/src/forms.rs` (the toggle and the row say "Online Meeting") and `calendar_view.rs`
  (such a meeting is joined by "Join Online Meeting"); its French lines are in `crates/i18n/po/neoffice/fr.po`, and the
  engine's sentences have their rows in `crates/ui-egui/src/i18n/run_words/rows.rs`.
- Notes, the mailbox's own and those of a server that keeps them (the hosting page's server, whose notes are the
  person's: one place for notes): the model (`crates/model/src/note.rs`), the commands, their refusals and what an agent
  may do (`crates/engine/src/cmd/notes.rs` and `notes/`, among them `notes/server.rs`, what is noted for the server and
  taken back from it), the job's part (`crates/jmap-fork/src/pim/notes.rs`, its capability's name the one place the crate
  names that server) and the stand-in's notes (`crates/jmap-fork/src/standin/notes.rs`), the window's job
  (`crates/ui-egui/src/jmap_notes.rs`), the module (`notes_view.rs`, `ribbon/notes_home.rs`), the browser's replay
  of a job done again (`apps/mailcraft-web/src/jmap_notes.rs`) and its question before a hosting page is left
  (`hosted/leave.rs`), and their tests (`apps/mailcraft-cli/tests/jmap_notes.rs`, `apps/mailcraft-web/src/jmap_notes_flow_tests.rs`).
  The marked hunks are in `crates/model/src/lib.rs` and `mailbox.rs` (the field, its repair and the accounts that go),
  `crates/engine/src/session.rs` (`Module::Notes`, the selected note), `cmd/mod.rs`, `agent.rs` (the notes' classes,
  `ui.openNote` among them), `crates/ui-egui/src/lib.rs` (the module, `ui.openNote`), `nav.rs` (Notes in the module
  bar where notes are kept, and each module's button in the hit map), `ribbon.rs`, `chrome.rs`, `keys.rs`,
  `apps/mailcraft-web/src/web.rs` and `Cargo.toml` (the `web-sys` features of the question); their French lines are in
  `crates/i18n/po/neoffice/fr.po`.
- A hosting page's tab, which keeps nothing of its own between visits (`Session::keeps_local` false), refuses what it
  would lose, with the reason a greyed control says: Tasks are not offered at all (`view.tasks`, `tasks.new`, Add to
  Tasks, Mod+4, the module bar), nor Import, nor a contact's favourite and categories
  (`crates/engine/src/cmd/kept_here.rs`; File › Open & Export greys its Import tile, `backstage.rs`); New Contact says
  whether the books are still being read (`Session::books_listed`), none is listed or the rights forbid it, and Delete
  says it is deleting that the rights forbid (`cmd/remote_contacts.rs`). A calendar whose server keeps no categories,
  importance or other times proposed, and asks everyone invited for an answer (`Calendar::plain`: this program writes
  every person invited as asked to answer), greys them and the response options in the ribbon, the Categorize menus,
  the appointment's window and the invitation bar, with one reason (`cmd/calendar.rs` `needs_kept_options`,
  `options_refusal`; `forms.rs`, `ribbon.rs`, `reading/invitation.rs`); an appointment moved into one in its form
  drops them, and it refuses to forward in words of its own. Delete is greyed for an event of a calendar the account
  may only read (`needs_changeable_event`). Such a tab asks before a server's event with nobody to tell is deleted, or
  one day of its series, naming the calendar, and before a server's contact is (an administrator restores it from the
  instance's Deleted Documents), in `crates/ui-egui/src/dialogs.rs`; it keeps which of the servers' calendars are
  ticked with the interface's settings, by the account's address and the calendar's name on its server, noted whenever
  the person changes them and put back on the calendars the first list of a visit makes
  (`crates/ui-egui/src/calendar_ticks.rs`, `UiState::calendar_ticks`). The window's tests of all this are
  `crates/ui-egui/src/kept_here_tests.rs`.
- The hosted browser build tells the page that frames it whether closing it now would lose work: a message being
  written with changes, an appointment's window or a form a dialog holds with something typed into it (an
  appointment's, a contact's), and in a tab that keeps nothing, a change of an event or a contact not told to its
  server yet, mail in an Outbox, a draft saved here that the next run files, a move or a delete for good not told yet,
  a JMAP account's messages read, flagged or moved here (worked out once for each state of the mailbox), or what the
  notes' own question counts (`MailApp::notes_unsent`): `MailApp::unsent_work`, `crates/ui-egui/src/unsent.rs`. It speaks the Craft
  editors' contract with their host page (`<editor>:dirty`), in `apps/mailcraft-web/src/host_dirty.rs`, sent from the
  shell's frame loop (`apps/mailcraft-web/src/web.rs`, a tab of a hosting page only):
  `window.parent.postMessage({type: "mailcraft:dirty", dirty: true|false}, location.origin)` — once as the tab starts
  (`false`, or `true` if it already holds such work), then at each change and never twice the same; nothing when the
  page is not framed. **What the host must do** (Neodesk, `desktop/src/editors/host/host.js`, in `startMail`, not done
  yet): listen to `message` on the host page's window, take an event only when `event.source === frame.contentWindow`
  and `event.origin === location.origin` and `event.data` is an object whose `type` is `"mailcraft:dirty"`, and call
  `bridge.setDirty(Boolean(event.data.dirty))` — the `editors:dirty` message that `index.js` already turns into
  `session.dirty`, which its `onClose` asks about. NeoMail has no Save for that question to run
  (`saveBeforeClosing` drives an editor's Save): for a window of `kind === 'mail'` it offers leaving and staying only.
  The frame stays loaded as now (no `?host=parent`); the browser's own `beforeunload` question (`hosted/leave.rs`, the
  notes') is left as it is.
- The browser build pastes the HTML a paste carries (neoffice-maintenance#1705): eframe's web runner reads the `text/plain`
  of the browser's `paste` event alone, and the browser build gave the window no clipboard (`Services::clipboard` was
  `None`), so a message, a web page or a Word document pasted into a message kept its text alone. `apps/mailcraft-web/src/paste.rs`
  listens to the window's `paste` events in the capture phase (before eframe's own) and hands the `text/html` they carry
  to the paste the window then makes: once, within two seconds, without the pictures written into it (`data:` addresses,
  which the engine leaves out of a pasted HTML anyway and which would put a document with a large picture over the most
  one paste takes) and at most the engine's 4 MB; `edit.paste` reduces it to what a message holds as it does on the
  desktop. A copy stays text (`put` says no). Such a clipboard can't be read at once when asked: `RichClipboard::reads_on_demand`
  (`crates/ui-egui/src/lib.rs`, `true` unless a clipboard says otherwise) keeps a signature's Paste Picture away for it
  (`signatures.rs`). Tests: `paste_tests.rs` (natively) and `crates/ui-egui/src/text_menu_tests.rs`
  (`a_clipboard_read_through_a_paste_…`).
- Paste of a right click (and the ribbon's) in the browser build, greyed until 28.12.2026: `RichClipboard::read_later`, which
  `apps/mailcraft-web/src/paste.rs` answers from `navigator.clipboard`, and `crates/ui-egui/src/browser_paste.rs` (added), which
  waits for the answer and gives it to the text Paste was chosen on, by the way of a desktop's (`text_menu::carry_out`, its end
  now `give`). Refused, by the person or by the page around, it says which keys paste. Neodesk's window has to allow
  `clipboard-read` to the editors' origin (its `desktop/src/editors/mail.js`, `mailPermission`).
- A name of the list under a recipient line is taken as the button goes down: `crates/ui-egui/src/list_press.rs` (added), an
  egui plugin over every window's input, told by `compose.rs` `recipient_line` where the open list is. egui makes no click of
  a press of 0.8 s or more, nor of one that slides by 6 points, so such a click on a name took nobody and said nothing
  (upstream's #2050, which it settled for a message's links alone). Tests: `recipient_choice_tests.rs`.
- A hosting page that draws MailCraft's navigation in its own menu (Neoffice's desk at `/app/neomail`, which hands
  `chrome: "menu"` with its mailboxes; Neodesk never does, and without it nothing changes): the window draws no module
  bar and, in Mail, no folder pane, not even its strip, so that the message list starts at its left edge; the ribbon
  with its search box, the list, the reading pane, the side panes of Calendar, People and Notes and every shortcut
  stay (`Services::host_menu`; the marked hunks are in `crates/ui-egui/src/lib.rs`, `mail_view.rs` and `nav.rs`, whose
  folder order and unread counts the page is told). What the page is told and what it may ask are
  `crates/ui-egui/src/host_menu.rs`, natively tested with their window in `host_menu/tests.rs`: posted to
  `window.parent` on the page's own origin, `{type: "mailcraft:ready", version}` once, then
  `{type: "mailcraft:state", module, account, folder, favorites, accounts, views, allInboxes}` at each change, at most every 250 ms and
  never twice the same, of the mailboxes the page handed over alone (their folders in the pane's order with the name
  shown, the role, the parent, the unread mail known here, the number the pane shows beside each (`count`: unread,
  or the total it puts in brackets for Drafts, Outbox and Junk Email, or null), by the pane's own rule, which
  `nav.rs` keeps in one place for both (`shown_count`), and the server's id, `local:<n>` for one only MailCraft has;
  their Favourites as the pane lists them; the mailbox and folder in view; the views offered, `notes` only where
  Notes are; « Toutes les boîtes » where two of the page's mailboxes have an Inbox (`allInboxes: {name, on, unread}`, else
  null; while it is shown, `account` and `folder` are null); no message, no other address, no token);
  and nine commands from `window.parent` on that origin (`event.source`, `event.origin`), any other ignored:
  `view.mail`, `view.calendar`, `view.people`, `view.notes`, `view.allInboxes`, `folder.select {account, folder}`, `mail.new`,
  `search {query}` (the search box's) and `message.open {account, id}` (a message by its email id on the server,
  shown as a click in the list shows it), each run as the window's own button or box runs it and answered
  `{type: "mailcraft:command-done", id, ok, error?}`, the reason in the interface's language; any other name, a
  parameter it doesn't take or an id that is no number nor a short text is refused. A message `message.open` names
  that no window has brought yet (a link from a notification) is read from its server by its id alone, and the
  answer waits for it, 30 seconds at most: `JmapMailRequest::emails` (a marked hunk of `crates/model/src/sync/jmap.rs`,
  ten at most), a run of `crates/jmap-fork/src/mail.rs` that lists the mailboxes and reads those emails and nothing else,
  each into the mailbox whose window lists it, and `apply_jmap_opened` (`crates/engine/src/cmd/jmap_mail.rs`), which
  takes them in as no Send/Receive (the account's progress and status stay as they were, nothing is taken for gone). The browser's part (the flag,
  the listener, the posts, the throttle, the version with the commit the web build's workflow knows) is
  `apps/mailcraft-web/src/host.rs` (`menu`, and the contract in its comment), `host_menu.rs`, `main.rs`, `web.rs` and
  `Cargo.toml` (the `MessageEvent` feature of `web-sys`); the refusals' French lines are in
  `crates/i18n/po/neoffice/fr.po`.
- The engine's and the JMAP crate's sentences about a JMAP account's calendars and address books, read back in the
  interface's language by `run_words`: what a job says went wrong (`crates/jmap-fork/src/pim.rs`, `pim/calendars.rs`,
  `pim/contacts.rs`), why a server didn't take a change (`pim/push.rs`, `pim/contacts/push.rs`, `pim/write.rs`), what
  became of a change of an event or a contact (`crates/engine/src/cmd/remote.rs`, `cmd/remote_contacts/written.rs`)
  and the engine's refusals of their items (`cmd/remote_contacts.rs`, `cmd/calendar.rs`, `cmd/kept_here.rs`,
  `crates/engine/src/lib.rs`'s "not available"). A line is read with the sentences the engine puts after it
  (`Family::Tail`), an item with no name by the interface's words for one, and what of an event a server shows
  otherwise by its parts (`Family::Parts`). The status bar reads its message through `run_words` too
  (`crates/ui-egui/src/chrome.rs`), and a change that waits says its reason in the interface's language
  (`calendar_sync.rs`, `jmap_pim.rs`); the status bar reads a message once for each text and language. Their French
  lines are in `crates/i18n/po/neoffice/fr.po`; the census of the tests holds those files to their rows.
- A company signature a hosting page hands over with a mailbox (`apps/mailcraft-web/src/page_signature.rs`, read in
  `host.rs`): its HTML or its text, then its pictures by their bytes (`pictures: [{data, name, alt, width, lead, href}]`,
  three at most), the first beside or above the words when `lead`, the others under them in paragraphs of their own, and
  a link for one that has an `href` (the company's banner), as the owner would put them in. With its pictures the page
  gives `placed_html`, its HTML without any of them nor a link they leave holding nothing, read in place of `html` when
  MailCraft takes some of them (`taken_html`): else the banner went out twice, its description as linked words above
  the picture; `html` stays for the builds that place one picture, where those words are what shows of it. A picture that is a link is
  written inside it in the sent HTML, under a text link's rule (`crates/mime/src/rich.rs`, `linked_img`, the picture
  beside or above the words included), and says where it leads in the text part (`crates/model/src/rich.rs`,
  `[alt] <url>`): upstream keeps the link in the model and dropped it there. In the dark theme the composer and
  File › Signatures stand a picture that is dark ink on nothing (a dark logo with a see-through background) on a light
  plate, on screen only (`crates/ui-egui/src/compose/editor.rs`, `plate`; `reading/images.rs`, `dark_on_clear`).
- A hosting page that takes a message to share in its team chat (Neoffice's desk at `/app/neomail`, which hands
  `share: true`; its chat is Synk, the instance's Raven): Share in Synk, a button in the Respond group of Mail's Home
  tab and an entry of a message's context menu after Forward, posts `{type: "mailcraft:share", account, email}` to
  `window.parent` on the page's own origin for the message in the reading pane, by its mailbox's address (as the page
  handed it over) and its id on the server alone, only on the person's click and only for a message of a mailbox the
  page handed over that its server has (`crates/ui-egui/src/host_share.rs`, the window command `ui.shareMessage`,
  tested with its window in `host_share/tests.rs`; `Services::share` and the command's hunks in `lib.rs`, the button's
  in `ribbon.rs`, the entry's in `mail_view.rs`, its drawing `shareChat` in `icons.rs`). The browser's part is
  `apps/mailcraft-web/src/host.rs` (`share`, and the contract in its comment), `host_menu.rs` (`tell`) and `web.rs`;
  the French lines are in `crates/i18n/po/neoffice/fr.po`. Without `share: true` nothing is offered.
  Beside it, Chat in Synk, a button of the same group with a menu (With the Sender, With Everyone; the window
  commands `ui.chatWithSender` and `ui.chatWithEveryone`, also two entries of the context menu after Share in Synk),
  posts `{type: "mailcraft:chat", account, email, who: "sender" | "all"}` the same way, for the same messages; the
  page finds or makes the conversation and opens it in Synk (`host_share.rs`, `chat` and `menu`; the menu's
  `Menu::HostChat` in `ribbon.rs`, its drawing `chatSynk` in `icons.rs`, the commands kept from agents in
  `crates/engine/src/agent.rs`, `NEVER`).
- A hosting page that takes a message as a task between colleagues (Neoffice's desk at `/app/neomail`, which hands
  `tasks: true` where its tasks are open to the person): Give as a Task, a button of the Respond group of Mail's Home
  tab right after Forward and an entry of a message's context menu after Forward as Attachment, posts
  `{type: "mailcraft:task", account, email}` to `window.parent` on the page's own origin, by the path of Share in Synk
  and for the same messages (`host_share.rs`, `named`); the page opens its tasks beside the message
  (`crates/ui-egui/src/host_tasks.rs`, the window command `ui.giveTask`, tested in `host_tasks/tests.rs`;
  `Services::tasks` and the command's hunks in `lib.rs`, the button's in `ribbon.rs`, the entry's in `mail_view.rs`,
  its drawing `giveTask` in `icons.rs`, the command kept from agents in `crates/engine/src/agent.rs`, `NEVER`). The
  browser's part is `apps/mailcraft-web/src/host.rs` (`tasks`) and `web.rs`; its words are in the four catalogues of
  `crates/i18n/po/neoffice/`. Without `tasks: true` nothing is offered.
- A hosting page that files a message's attachment (Neoffice's desk at `/app/neomail`, which hands `attachments`, a
  list among `"drive"`, `"scan"` and `"edit"`, of what the person may do there): an attachment's menu in the reading
  pane gains, after Save As, Save to Drive…, Send to Scanned Documents (a PDF or a picture only) and Open in NeoDoc,
  NeoGrille, NeoPrés or NeoPDF (a `.docx`, `.xlsx`, `.pptx` or `.pdf` only; product names, never translated). Each
  posts `{type: "mailcraft:attachment", action, account, email, attachment: {index, count, name, size, mime, cid}}`
  to `window.parent` on the page's own origin, only on the person's click and only for a message of a mailbox the page
  handed over that its server has: what the window knows of the file, never its bytes; the page's server reads the
  message itself and finds the file by its Content-ID, then its name, size and type, the rank only telling apart files
  that are otherwise alike, and only when the server counts as many attachments as the window (`count`)
  (`crates/ui-egui/src/host_attachments.rs`, the window commands `ui.saveAttachmentToDrive`,
  `ui.sendAttachmentToScans` and `ui.openAttachmentInEditor`, tested with its window in `host_attachments/tests.rs`;
  `Services::attachments` and the commands' hunks in `lib.rs`, the menu's call in `reading.rs`, the commands kept from
  agents in `crates/engine/src/agent.rs`, `NEVER`). The browser's part is `apps/mailcraft-web/src/host.rs`
  (`attachments`, and the contract in its comment) and `web.rs`; the French lines are in
  `crates/i18n/po/neoffice/fr.po`. Without `attachments` nothing is offered and nothing changes on screen.
- A hosting page that draws modules of its own (Neodesk's NeoMail window, which hands `modules` and draws Synk, its
  chat, itself): a button each in the module bar after Calendar, with the badge the page gives
  (`mailcraft:module-badge`); chosen, the window keeps its title bar, module bar and status bar, leaves the rest empty
  and tells the page where that is (`mailcraft:module {id, rect}`), or that there is nothing to draw while a window, a
  menu or Backstage of its own stands over it, and a view of its own brings it back (`crates/ui-egui/src/host_modules.rs`
  and its tests, `Services::modules`, the layout's and `run`'s hunks in `lib.rs`, the button's in `nav.rs`). The
  browser's part: `apps/mailcraft-web/src/host.rs` (`modules`, the contract in its comment), `web.rs`, and
  `host_menu.rs` (the page's messages heard). Without `modules` nothing changes.
- Mail, the calendar and the contacts without a row over them in a tab whose mailboxes a hosting page handed over
  (`Session::keeps_local` false): no title row, tabs, ribbon nor status bar (`crates/ui-egui/src/light_chrome.rs`; `ui.fullChrome`
  brings them back, remembered), a head for each (`mail_view/header.rs`, `light_heads.rs`), the search as a page with the last
  searches and what can be typed (`mail_view/search_page.rs`), and, where the page draws no menu of its own, one menu at the left
  in place of the module bar and the folder pane (`side_menu.rs`): every mailbox's Inboxes, Sent and so on together (upstream's
  All Accounts, `crates/engine/src/unified.rs`) and the flagged and put away mail of them all (`crates/engine/src/gathered.rs`,
  `view.gathered`), which a run of each account reads (`folders_beside`, `jmap_job.rs`). Nora is a pill at the foot of what is
  in view, her pane floats over it, and an empty conversation offers questions about what is open (`nora/ask_bar.rs`,
  `nora/assist.rs`, `nora/starters.rs`; `ui.noraSummarize`). A page whose window has no title bar hands the room its buttons take
  (`lights`) and is told what of the window's top is free, to move it by (`host_window.rs`, `mailcraft:window`; the browser's part:
  `apps/mailcraft-web/src/host.rs`, the contract in its comment, and `web.rs`). One pin there: a message pinned is flagged, which
  its server keeps, and the flag is shown as the pin (`Session::one_pin` in `gathered.rs`; what was pinned in the browser alone
  is flagged as its copy is read, `apps/mailcraft-web/src/hosted/cache.rs`). The program that keeps its mail has none of it.
- No Copy Diagnostics and no Report a Problem in a tab whose mailboxes a hosting page handed over (Neoffice's desk at
  `/app/neomail`, Neodesk's NeoMail window, `Services::jmap_host_credentials`): the two pills at the right of the title
  bar, beside the account picture, and the two buttons of the Help tab are for testers' problem reports to MailCraft's
  makers (its repository, or a message to them), of no use to the people reading their mail there, and the browser
  keeps no log to copy (`crates/ui-egui/src/host_diagnostics.rs` and its tests; the pills' hunk in `chrome.rs`, the
  Help tab's in `ribbon.rs`, `describe`). The commands `ui.copyDiagnostics` and `ui.reportProblem` stay, as upstream
  has them; Search Commands lists neither, and no shortcut runs them. A window without a hosting page, the desktop's
  among them, keeps all four. Help › Feedback and Get Support go the same way: they open the makers' issue tracker and
  support page, so in such a tab they are refused and greyed with the reason (`kept_here::support_refusal`, a `.when` of
  `help.support` and `help.feedback`), the Report a Problem dialog is not drawn for a stale request, and Search Commands
  lists neither (the doc links of the Help tab stay: reading is harmless).
- File › Info in a tab whose mailboxes a hosting page handed over (`Session::keeps_local` false): a mailbox's Settings
  opens the page of its site where it is set up (its servers, its password, its name on mail) in a new tab, in place of
  the window's own account settings, which the tab loses when it closes; and in place of Add Account, whose account
  would be lost too, a line says the mailboxes come from the site, with a link to where it lists them. The page says
  both (`settings` on a mailbox, `accounts_home`); for a mailbox on Neoffice's JMAP facade that a page hands over
  without them (Neodesk's window, which rebuilds the handover field by field), the form of its Webmail Account on the
  same site and their list stand in. None for a mailbox shared with the person: its owner sets it up
  (`crates/ui-egui/src/hosted_accounts.rs` and its tests, `Services::account_settings` and `Services::accounts_home`
  in `lib.rs`, the Settings button's and Add Account's hunks in `backstage.rs`). The browser's part:
  `apps/mailcraft-web/src/host.rs` (`settings`, `accounts_home`, the contract in its comment), `hosted.rs`
  (`settings_page`, `accounts_home`, and their tests) and `web.rs`. A window without a hosting page keeps its own.
- A message's categories kept on a JMAP account's server, as keywords of their own (`$cat:` and the name, escaped:
  `crates/model/src/sync/category_keywords.rs` and its tests; `JmapChange::Keywords::categories` in `sync/jmap.rs`, its
  module in `sync.rs`, and `categories: None` in upstream's tests that build that change: `sync/jmap_tests.rs`,
  `engine/src/cmd/jmap_flag_tests.rs`, `ui-egui/src/jmap_going_up_tests.rs`): sent with the message's marks by the fork's
  `cmd/jmap_up.rs` and `crates/jmap-fork` (`mail/up.rs`), read from its keywords (`mail/message.rs`) and taken in by
  `cmd/jmap_down.rs`, so that a hosting page's tab, which keeps nothing of its own, finds them again at the next visit
  (neoffice-maintenance#2487). A refusal of it is said as the others are (`run_words` rows).
- Junk E-mail Options in the interface's language (`crates/ui-egui/src/forms/junk.rs`): its pages' names and what each is
  for are literals of `tl!` (the scan of the interface's strings took none of upstream's `tl!(title(page))`), its tabs as
  wide as their names and named to a screen reader (tests in `forms/junk_words_tests.rs`).
- No Send Later, Delay Delivery nor follow-up reminders in a tab whose mailboxes a hosting page handed over
  (`Session::keeps_local` false): upstream's (0.14.0, #950 and #948) keep the message in the Outbox of the tab, and the
  reminder rings in it, so neither would go nor ring once it is closed, and a reminder "if nobody replies" would be a second way
  beside Nora's follow-up, which the mailbox's server keeps. The commands refuse whoever asks
  (`crates/engine/src/cmd/kept_here.rs`: `LATER`, `later_refusal`, read in `Session::run_here` and in the `.when`s of
  `send_later.rs`, `followup.rs` and `compose.followUp`); the window draws none of them (`crates/ui-egui/src/host_later.rs` and
  its tests: the arrow beside Send in `send_later.rs`, Delay Delivery and the Follow Up of the message being written in the
  ribbon, Add Reminder in Follow Up and in a message's menu, Change Send Time over a message waiting in the Outbox, Search
  Commands, and their windows in `dialogs.rs`). Undo Send and Cancel Send stay. The calendars subscribed to on the web (#209)
  go the same way (`SUBSCRIBED`, `subscription_refusal`, `.when`s of `calendar_subscribed.rs`; Open Calendar › From Internet… in
  `ribbon.rs`, File › Info's Subscribed calendars in `backstage.rs`): the browser build has no host to update them, and the
  subscription would be gone at the next visit. A window without a hosting page keeps them all.
- Unsubscribe in such a tab (`crates/engine/src/cmd/unsubscribe.rs`, `hosted_way`, and `unsubscribe_hosted_tests.rs`): the
  browser has no host to post one click with, and opening its address as a page may not unsubscribe; a list whose header also
  gives an address to write to is asked by mail, a message that goes through the mailbox's run, kept from going twice. The
  window's question says that way (`reading/unsubscribe.rs`).
- Each field of a message being written takes the keys typed in it, also when the browser draws late (a page in the background,
  a busy frame) and hands one frame keys typed in a field and the click that moves the keyboard to another: egui let the body
  read all of the frame's keys once its click gave it the keyboard (what was typed in the Subject or To came into the body), and
  the body dropped the keys typed before a click in the Subject. A click and what is typed never share a frame now: the
  window's input hook gives what was typed before a click, the click, and what is typed after it a frame each, in order
  (`crates/ui-egui/src/input_order.rs` and its tests; `MailApp::raw_input_hook`, its `held_input`, the repaint `ui` asks for in
  `lib.rs`), and the body reads, of a frame that holds both, only its own keys: those before the click when it had the
  keyboard at the frame's start, those after it when the click gave it the keyboard (`compose/editor.rs`; tests in
  `compose/input_order_tests.rs`, which show each case red on the code before).
- What a message answers comes with its header from a JMAP server (`In-Reply-To`: `GraphMessage::in_reply_to` in
  `crates/model/src/sync.rs`, read in `crates/jmap-fork/src/mail/message.rs`, taken in by `graph_down::new_message`; Graph's
  and EWS's literals in `crates/net/src/graph/mail/down.rs` and `crates/ews/src/items.rs` give none): the copy of a reaction
  the server files in Sent, the one that stays once the run has sent it, is known by it before it is fetched, so the same
  reaction twice is refused there too (`react`'s check; upstream's own tests send from accounts whose Sent copy is local). The
  stand-in's preview of a message in parts is its text, as a store gives it (`crates/jmap-fork/src/standin.rs`). Test:
  `apps/mailcraft-cli/tests/jmap_send.rs`, red on the code before.
- Unsubscribe's question asks nothing the engine then refuses (`reading/unsubscribe.rs`, `question`): mail in Junk E-mail, or
  that its server doesn't vouch for (`auth_results::vouched`), gets no question, and the command says why at once.
- The attachments' bar (upstream's #834): its rows are top-aligned (egui gave every row after a picture's tile that tile's
  height, its chips centred in it), and a picture's room is as tall as the picture, at least `MIN_ROOM`
  (`reading.rs`, `attachments`; `reading/attachment_pictures.rs`, `tile`; test in `attachment_pictures_tests.rs`).
- A JMAP account believes its mail server's `Authentication-Results` as an IMAP account believes its host's (upstream: a JMAP
  account believed none, so in a hosting page's tab no list mail was offered Unsubscribe): a Neoffice server names the mail
  server behind the mailbox in its session (`crates/jmap-fork/src/lib.rs`, `MAIL_SERVER`, `incoming_host_of`), each run's piece
  carries it (`JmapMailResult::incoming_host` in `crates/model/src/sync/jmap.rs`; `mail.rs`, `Run::piece`), the engine keeps it on
  the account (`Account::jmap_mail_host` in `crates/model/src/mailbox.rs`; `cmd/jmap_mail.rs`), and `auth_results::incoming_host`
  reads it for a JMAP account; the sender warnings' fingerprint counts it (`engine/src/sender_warnings.rs`). Only the topmost
  results are read, as upstream reads them: a pass a sender writes under the server's own, in its name, is not believed. The
  stand-in names one when a test sets `Data::incoming_host`. Tests: `auth_results_tests.rs`, `jmap-fork/src/tests.rs`,
  `apps/mailcraft-cli/tests/jmap_unsubscribe.rs` (through the server, the header in its order).
- No due date for a flag in a hosting page's tab: a JMAP server keeps the flag (`$flagged`) and nothing of its date, which the tab
  would lose. Follow Up offers the flag without a date only (`ribbon.rs`, `Menu::FollowUp`; `menu_contents` is `pub(crate)` for the
  test), and `mail.flag` with a `due` is refused whoever asks (`cmd/kept_here.rs`, `due_refusal`, read in `cmd/mail.rs`, `flag`;
  its sentence in the `run_words` rows and the fork's catalogues). Test in `host_later_tests.rs`.
- Upstream's refusal of a second reaction (« you already reacted to this message with … ») begins with a capital in the fork's
  French, Italian, Spanish and Dutch catalogues (the window shows it alone in a message box; test in `crates/i18n/src/lib.rs`).
- The six emoji of a reaction in Noto Emoji's current black-and-white design, in front of egui's older Noto Emoji in every
  family (`crates/ui-egui/src/theme.rs`, `REACTION_FACE`; `assets/fonts/NotoEmoji-Reactions.ttf`): egui's faces (😂 😮 😢)
  are filled shapes that read as blots at the picker's size, and the browser build has no colour face; the system's colour
  face stays in front where there is one (tests in `theme_emoji_tests.rs`).
- Search Commands in a hosting page's tab: Snooze and Return Now by the names « Plus tard »'s button and menus give them, and
  Snooze opens its window of times, the Enter that picked it taken out first (`snooze_hosted.rs`, `search_label`;
  `dialogs.rs`); and nothing that acts on a calendar
  subscribed to on the web, where none can be (`host_later.rs`, `SUBSCRIPTION_LEFTOVERS`). The fork's commands that only a
  hosting page's code runs (« Plus tard »'s and the Inbox tabs' records and answers) are in it nowhere (`HOST_PLUMBING`).
  Nothing it offers there asks for a parameter, which nobody can type into it: a command that wants one opens the page or the window
  where it is done (`opens`: « Signatures », « Account », the rules, the categories, Junk Options…), Cut, Copy and Paste use the
  clipboard as the ribbon's do (`run_found`, called by `dialogs.rs`), and the others are left out (`WANT_PARAMS`; Snooze where the
  server keeps no « Plus tard »). A test of `host_later_tests.rs` runs all it lists and refuses a new one: put it in one or the other.
- This file.
- In a hosting page's tab, two of upstream's choices are not taken: `crates/ui-egui/src/compose.rs` keeps the Cc line and a
  quiet Bcc link on the To line, as before upstream 0.17 (what Options › Show Fields ticks is not kept from one visit to the
  next there); `crates/ui-egui/src/senders.rs` and `dialogs.rs` ask before Folder › Clean Up › Senders' Delete All, which
  nothing undoes there (their tests: `compose_window_tests.rs`, `senders_tests.rs`).


## What cannot carry a comment

A `Cargo.lock` change or a binary asset that differs from upstream gets a line here, and so does any file of a format
the marker check does not know as one that takes comments:

- `Cargo.lock`: the `mailcraft-jmap-fork` package (the workspace's version, with its dependencies on
  `mailcraft-mime-model`, `mailcraft-model`, `mailcraft-time`, `base64`, `log`, `serde_json` and `thiserror`, and `proptest`
  for its tests), and the dependencies on it of the web app and, for its tests, the command line; the `craft-nora` and
  `craft-nora-ui` packages from Neoffice's craft-libs fork (git, a pinned revision, `4876ba6e`, the editors' `32473870` and
  the panel's `new_leaves_page`; `serde`,
  `serde_json` and `egui` under them, the workspace's egui 0.37, and the browser's `js-sys`, `wasm-bindgen`,
  `wasm-bindgen-futures` and `web-sys` of the panel's microphone, already in the tree) and the dependencies of
  `mailcraft-ui-egui` on them (Nora's pane); and no `mailcraft-jmap` package of upstream's (`crates/jmap` is left out of
  the workspace since 0.13.0, the apps' `mailcraft-jmap` being the fork's client); `zbus` and `zbus_macros` 5.19.3, ahead of
  upstream's 5.19.2, for RUSTSEC-2026-0752 (Linux desktop only, not in the browser build: take upstream's once it is 5.19.3 or
  later); nothing else.
- `crates/i18n/po/messages.pot`, `crates/i18n/po/fr.po`, `crates/i18n/po/de.po`, `crates/i18n/po/es.po`,
  `crates/i18n/po/it.po`, `crates/i18n/po/nl.po` (upstream's Dutch, 0.8.1 on), `crates/i18n/po/ro.po` and
  `crates/i18n/po/zh_CN.po` (upstream's Romanian and Simplified Chinese, 0.13.0 on), `crates/i18n/po/cs.po`,
  `crates/i18n/po/hu.po`, `crates/i18n/po/ka.po` and `crates/i18n/po/pl.po` (upstream's Czech, Hungarian, Georgian and
  Polish, 0.14.0 on), `crates/i18n/po/he.po`, `crates/i18n/po/ja.po`, `crates/i18n/po/pt_BR.po`, `crates/i18n/po/pt_PT.po`
  and `crates/i18n/po/sl.po` (upstream's Hebrew, Japanese, both Portugueses and Slovenian, 0.16.0 on), `crates/i18n/po/tr.po`
  (upstream's Turkish, 0.17.0 on): written by
  `cargo xtask i18n`, never by hand. They differ from upstream's by the fork's
  texts the extractor finds (new entries, untranslated in upstream's catalogues: their translations are in the fork's
  catalogues below) and by the files named in the references of
  shared texts. At the next upstream merge: take upstream's, then run `cargo xtask i18n` again.
- `crates/i18n/po/neoffice/fr.po`: the fork's own French catalogue, read over upstream's (above). Its first line is a
  `#` comment that says it is ours (the format has comments), but the check does not read `.po` comments. A catalogue
  added next to it for another language (`crates/i18n/po/neoffice/<code>.po`, read by the same `OVERLAYS`) is named
  here the same way.
- `crates/i18n/po/neoffice/de.po`, `crates/i18n/po/neoffice/es.po` and `crates/i18n/po/neoffice/it.po`: the same
  entries as `fr.po`, in German, Spanish and Italian (translated by Haiku), read over upstream's catalogues the same
  way; `it.po` also writes a numeric date with dots, as in Switzerland (`crates/i18n/src/date.rs`, its test). When a
  text is added to `fr.po`, it is added to these three too.
- `assets/neoffice/neoffice-icon-64.png`: Neoffice's icon, the design system's `assets/logo/favicon.png` as it is (a PNG
  takes no comment; `ATTRIBUTION.md` names it, with a marked row).
- `assets/fonts/NotoEmoji-Reactions.ttf`: the six emoji of a reaction from Noto Emoji 2.001 (OFL-1.1), a 5 KB subset (a font
  takes no comment; `ATTRIBUTION.md` and `NOTICE` name it, with marked rows; its licence is `assets/fonts/OFL-NotoEmoji.txt`).
- `crates/i18n/po/neoffice/nl.po`: the Dutch of the fork's own texts that upstream's Dutch lacks (so far the inbox's tabs,
  which a merge once left without a word in any language because they lived only in the generated catalogues; a test of
  `stream_tabs_tests.rs` holds their French to the catalogue, and the words Nora's pane took from craft-libs `32473870`);
  read over upstream's Dutch the same way.
