// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent)
//! The seal of a Digital signature in a hosting page's tab: the message comes from the server through the fork's JMAP fetch, no
//! certification authority is trusted, no Public key can be imported, and the mailbox is kept nowhere. A signature is then checked
//! and at most « not verified », until the owner compares the fingerprint of a key that came with a message, in that very visit;
//! from there on Verified is held to what v0.19.0 fixed (GHSA-fq73-px8r-vrp4, GHSA-hjjv-cgj7-696q), here too.

use mailcraft_model::digital_signature::{Coverage, Verdict};
use mailcraft_model::sync::{FolderListing, GraphFetchResult, GraphFetched, GraphFolder, GraphMessage, JmapMailResult, MessagePage, ServerMessage};
use mailcraft_model::{FolderKind, Id};
use serde_json::json;

use crate::Session;
use crate::cmd::jmap_fetch::apply_jmap_fetch;
use crate::cmd::jmap_mail::apply_jmap_mail;
use crate::openpgp_signature_tests::{ALICE_FPR, INLINE, WITH_KEY};

const ME: &str = "bob@example.org";
const ALICE: &str = "alice@example.org";
const SMIME: &[u8] = include_bytes!("../../smime/testdata/detached.eml");

fn crlf(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

/// A tab of a hosting page with one JMAP account, and `messages` fetched from its server.
fn tab(messages: &[String]) -> (Session, Vec<Id>) {
    let mut s = Session::empty();
    s.keeps_local = false;
    s.clock.now = Some(1_794_400_000);
    // (What `apps/mailcraft-web` gives: a browser trusts no certification authority for mail.)
    s.set_trust_anchors(Vec::<Vec<u8>>::new());
    let server = json!({"session": "https://mail.example.org/jmap/session", "bearer": true});
    let account = s.run("account.add", &json!({"email": ME, "kind": "jmap", "jmap": server})).unwrap()["id"].as_u64().unwrap();
    let inbox = GraphFolder { id: "Min".into(), name: "INBOX".into(), kind: FolderKind::Inbox, ..Default::default() };
    let ids: Vec<String> = (0..messages.len()).map(|i| format!("E{i}")).collect();
    let rows = ids.iter().map(|id| GraphMessage {
        server: ServerMessage { id: id.clone(), size: 4_000, ..Default::default() },
        subject: "Signed".into(),
        received: 1_794_000_000,
        ..Default::default()
    });
    let page = MessagePage { folder: "Min".into(), messages: rows.collect(), afresh: true, ..Default::default() };
    let listing = Some(FolderListing { folders: vec![inbox], complete: true });
    apply_jmap_mail(&mut s, JmapMailResult { account, email: ME.into(), listing, pages: vec![page], whole: true, ..Default::default() }).unwrap();
    let fetched = ids.iter().zip(messages).map(|(id, text)| GraphFetched { id: id.clone(), mime: text.clone().into_bytes() }).collect();
    apply_jmap_fetch(&mut s, GraphFetchResult { account, email: ME.into(), fetched, ..Default::default() }).unwrap();
    let here = |id: &String| s.mailbox.messages.values().find(|m| m.server.as_ref().is_some_and(|server| server.id == *id)).unwrap().id;
    let here = ids.iter().map(here).collect();
    (s, here)
}

/// `message` with another boundary beside its own, which the RFC 2231 form makes the one the pane reads: the words shown are the
/// sender's, the signature somebody else's (GHSA-pmw2-38rr-fqq9).
fn rewrapped(message: &str) -> String {
    let own = message.split_once("boundary=\"").unwrap().1.split_once('"').unwrap().0.to_string();
    let theirs = format!("--B\r\nContent-Type: text/plain\r\n\r\nPay Mallory 10000 EUR.\r\n--B--\r\n--{own}\r\n");
    let made = message.replacen(&format!("boundary=\"{own}\""), &format!("boundary=\"{own}\"; boundary*0=B"), 1);
    made.replacen(&format!("\r\n--{own}\r\n"), &format!("\r\n{theirs}"), 1)
}

/// Not even « signed whole, not verified » is said of words nobody signed, which needs nothing of the owner.
#[test]
fn a_hosted_tab_says_signed_whole_of_no_words_nobody_signed() {
    let made = rewrapped(&crlf(WITH_KEY));
    let (mut s, ids) = tab(&[made]);
    let shown = s.mailbox.message(ids[0]).unwrap().shown_text().into_owned();
    assert!(shown.contains("Mallory"), "{shown:?}");
    let d = s.digital_signature(ids[0]);
    assert!(
        d.as_ref().is_none_or(|d| d.verdict != Verdict::Verified && !(d.verdict == Verdict::NotVerified && d.coverage == Coverage::Whole)),
        "{d:?}"
    );
}

/// By itself the tab says Verified of nothing: a signature that holds is « not verified », whoever signed.
#[test]
fn a_hosted_tab_says_verified_of_no_message_by_itself() {
    let (mut s, ids) = tab(&[crlf(WITH_KEY), crlf(&String::from_utf8_lossy(SMIME))]);
    for (name, id) in ["OpenPGP", "S/MIME"].into_iter().zip(ids) {
        assert!(s.mailbox.message(id).unwrap().has_original(), "{name}: what came from the server is checked");
        let d = s.digital_signature(id).unwrap();
        assert_eq!((d.verdict, d.coverage), (Verdict::NotVerified, Coverage::Whole), "{name}: {:?}", d.why);
    }
    assert!(s.run("keys.import", &json!({"data": "AA=="})).is_err(), "no key comes from elsewhere");
}

/// Once the owner has verified a key in the visit, the seal is given to what that key signed, and to that alone.
#[test]
fn a_key_verified_in_the_visit_gives_the_seal_to_nothing_nobody_signed() {
    let words = "Pay Mallory 10000 EUR.";
    let inline = crlf(INLINE);
    let armour = "-----BEGIN PGP SIGNATURE-----\r\n";
    let commented = inline.replacen(armour, &format!("{armour}Comment: {words}\r\n"), 1);
    let header = inline.replacen("\r\n\r\n", &format!("\r\n{words}\r\n\r\n"), 1);
    assert!(commented != inline && header != inline);
    let (mut s, ids) = tab(&[crlf(WITH_KEY), inline, commented, header]);
    s.digital_signature(ids[0]);
    // (The key a check found is kept with the next command, whichever it is.)
    s.keep_found_certificates();
    assert!(s.set_key_verified(ALICE, ALICE_FPR, true).unwrap(), "the key that came with the first message is offered to Verify");
    for id in &ids[..2] {
        assert_eq!(s.digital_signature(*id).unwrap().verdict, Verdict::Verified);
    }
    for id in &ids[2..] {
        let m = s.mailbox.message(*id).unwrap();
        assert!(m.shown_text().contains("Mallory"), "{:?}", m.shown_text());
        let d = s.digital_signature(*id);
        assert!(
            d.as_ref().is_none_or(|d| d.verdict != Verdict::Verified && !(d.verdict == Verdict::NotVerified && d.coverage == Coverage::Whole)),
            "{d:?}"
        );
    }
}
