// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent)
//! « Trier avec Nora » through real frames: what she says over the Inbox's list (above her bar) only where she files the
//! mailbox, the switch of her pane's home, the flow with the ways the server knows and nothing it doesn't, the person who
//! only reads, the activation card, its words in every language of the fork; and (`--ignored`, with
//! `NORA_SORTING_SHOTS=<folder>`) each screen drawn in French, light and dark, to PNG files.

use egui::vec2;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::json;

use super::super::sorting::{Card, Flow, Known, Noted, Questions, Stage, read_asks, read_journal, read_plan, read_state, read_survey};
use super::super::testing::{ME, page};
use super::*;
use crate::MailApp;

type Window = egui_kittest::Harness<'static, MailApp>;

const BOX: &str = ME;

/// Whether a node of the window is labelled `label` (one or more: a switch and its words share theirs).
fn has(h: &Window, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

fn contains(h: &Window, part: &str) -> bool {
    h.query_all_by_label_contains(part).next().is_some()
}

fn window(app: MailApp, size: (f32, f32)) -> Window {
    let mut harness = egui_kittest::Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size(vec2(size.0, size.1))
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, app: &mut MailApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
    harness.run_steps(4);
    harness
}

/// The JSON of the server's answers, from the logic's tests.
mod answers {
    pub(crate) use super::super::super::sorting::tests::{
        first_reading, journal, party_plan, plan, reading, state, survey, survey_with_parties, unread_state, with_parties,
    };
}

/// A hosting page's tab, its Inbox in view, the server having said `state` of its mailbox (and the run of `latest`).
fn hosted(state: serde_json::Value, latest: bool) -> MailApp {
    let (mut app, _calls, _) = page(true);
    app.session.keeps_local = false;
    // (Her button of the ribbon is what is tested: a hosted tab has it when asked, light_chrome.rs.)
    app.ui.full_chrome = true;
    app.execute("folder.select", json!({"kind": "inbox"})).unwrap();
    let run = latest.then(|| read_journal(&answers::journal("NFR-3")).runs.remove(0));
    app.nora.sorting.boxes.insert(BOX.to_string(), Known::said(read_state(&state), run));
    app
}

#[test]
fn what_nora_says_over_the_inbox_is_there_only_where_she_files_the_mailbox() {
    // On, her last run filed mail today: what it filed, and the journal, above her bar.
    let h = window(hosted(answers::state(true, "validated", true), true), (1440.0, 900.0));
    assert!(h.state().hit.rect("noraAsk", 0).is_some(), "the bar");
    assert!(h.state().hit.rect("noraHint", 0).is_some(), "what her last run filed");
    assert!(has(&h, "See the journal"));
    assert!(h.state().hit.rect("noraSort", 0).is_none() && h.state().hit.rect("noraBanner", 0).is_none(), "no button nor banner");
    // Off, what she read of it has notifications and newsletters: what she can file, and the plan.
    let mut app = hosted(answers::state(false, "", true), false);
    let said = read_state(&answers::state(false, "", true));
    app.nora.sorting.boxes.insert(BOX.to_string(), Known::surveyed(said, read_survey(&answers::survey())));
    let h = window(app, (1440.0, 900.0));
    assert!(contains(&h, "I can file 8 notifications and 6 newsletters"));
    assert!(has(&h, "See the plan"));
    // Off, nothing read yet: no line, the bar alone.
    let h = window(hosted(answers::state(false, "validated", true), false), (1440.0, 900.0));
    assert!(h.state().hit.rect("noraAsk", 0).is_some() && h.state().hit.rect("noraHint", 0).is_none());
    // Unavailable (a plan without background assistants): no line.
    let mut off = answers::state(false, "", true);
    off["available"] = json!(false);
    off["unavailable"] = json!("plan");
    let h = window(hosted(off, false), (1440.0, 900.0));
    assert!(h.state().hit.rect("noraHint", 0).is_none());
    // The program that keeps its mail on the computer: no bar at all.
    let mut app = hosted(answers::state(true, "validated", true), true);
    app.session.keeps_local = true;
    let h = window(app, (1440.0, 900.0));
    assert!(h.state().hit.rect("noraAsk", 0).is_none() && h.state().hit.rect("noraHint", 0).is_none());
}

#[test]
fn see_the_plan_opens_her_pane_on_the_flow_and_its_home_has_sort_my_mailbox_and_the_switch() {
    let mut app = hosted(answers::state(false, "", true), false);
    let said = read_state(&answers::state(false, "", true));
    app.nora.sorting.boxes.insert(BOX.to_string(), Known::surveyed(said, read_survey(&answers::survey())));
    let mut h = window(app, (1440.0, 900.0));
    // Her pane's home: « Trier ma boîte » first, the switch after the recipes; the bar and its line give way to the pane.
    h.state_mut().run("ui.noraAssistant", json!({"open": true})).unwrap();
    h.run_steps(4);
    assert!(has(&h, "Sort my mailbox"));
    assert!(has(&h, "Nora files my mail"), "the switch");
    assert!(has(&h, "More ideas"), "the recipes stay");
    assert!(h.state().hit.rect("noraAsk", 0).is_none() && h.state().hit.rect("noraHint", 0).is_none());
    h.state_mut().run("ui.noraAssistant", json!({"open": false})).unwrap();
    h.run_steps(4);
    // « Voir le plan » over the list opens the flow in it.
    h.get_by_label("See the plan").click();
    h.run_steps(3);
    let flow = h.state().nora.sorting.flow.as_ref().unwrap();
    assert_eq!((flow.account.as_str(), flow.journal_first), (BOX, false));
    assert!(has(&h, "‹ Back to the conversation"));
}

// //// Neoffice — a mailbox she has filed before has a long journal, and the pane keeps to its end: « Trier ma boîte » showed the
// journal alone, the plan and its questions out of sight above (neoffice-maintenance#4120).
#[test]
fn a_filed_mailbox_opens_on_its_plan_and_not_on_the_end_of_its_journal() {
    let mut app = in_flow(Stage::Plan, true);
    let mut journal = read_journal(&answers::journal("NFR-3"));
    let run = journal.runs[0].clone();
    journal.runs = (0..12).map(|_| run.clone()).collect();
    let flow = app.nora.sorting.flow.as_mut().unwrap();
    flow.plan = Some(read_plan(&answers::plan("Validated")));
    flow.journal = None;
    let mut h = window(app, (1440.0, 800.0));
    // The journal comes after the plan, as from the server.
    h.state_mut().nora.sorting.flow.as_mut().unwrap().journal = Some(journal);
    h.run_steps(12);
    let link = h.get_by_label("Make a new plan").rect();
    assert!(link.min.y > 130.0 && link.max.y < 700.0, "« Make a new plan » is in sight: {link:?}");
}

// //// Neoffice — the journal alone led nowhere: from the status bar or « Voir le journal » there was no way to the plan
// (neoffice-maintenance#4120).
#[test]
fn the_journal_opens_on_its_newest_runs_and_leads_to_the_plan() {
    let mut app = in_flow(Stage::Done, true);
    let mut journal = read_journal(&answers::journal("NFR-3"));
    let run = journal.runs[0].clone();
    journal.runs = (0..12).map(|_| run.clone()).collect();
    let flow = app.nora.sorting.flow.as_mut().unwrap();
    flow.journal_first = true;
    flow.journal = Some(journal);
    let mut h = window(app, (1440.0, 800.0));
    h.run_steps(12);
    let link = h.get_by_label("See the plan").rect();
    assert!(link.min.y > 130.0 && link.max.y < 700.0, "« See the plan » is in sight: {link:?}");
    h.get_by_label("See the plan").click();
    h.run_steps(4);
    assert!(!h.state().nora.sorting.flow.as_ref().unwrap().journal_first);
}

/// Her pane open on the flow at `stage`, with what the server said.
fn in_flow(stage: Stage, may_set: bool) -> MailApp {
    let mut app = hosted(answers::state(false, if stage == Stage::Done { "validated" } else { "proposed" }, may_set), false);
    app.run("ui.noraAssistant", json!({"open": true})).unwrap();
    let mut flow = Flow::new(BOX.to_string(), false, crate::now_ms());
    flow.stage = stage;
    flow.survey = Some(read_survey(&answers::survey()));
    flow.plan = Some(read_plan(&answers::plan(if stage == Stage::Done { "Validated" } else { "Proposed" })));
    flow.chosen = app.nora.sorting.available(BOX).and_then(|s| mode(s, "clients"));
    if stage == Stage::Done {
        flow.tidy_run = "NFR-3".into();
        flow.journal = Some(read_journal(&answers::journal("NFR-3")));
        app.nora.sorting.questions = Questions::said(read_asks(&questions(1)).0);
    }
    app.nora.sorting.flow = Some(flow);
    app
}

#[test]
fn the_flow_offers_the_servers_ways_and_nothing_it_cant_do() {
    let mut app = in_flow(Stage::Choose, true);
    app.nora.sorting.flow.as_mut().unwrap().chosen = None;
    let h = window(app, (1440.0, 900.0));
    for label in ["One folder per client", "By activity", "Notifications and newsletters only", "Let me explain"] {
        assert!(has(&h, label), "{label}");
    }
    assert!(!has(&h, "By project"), "no way the server does not know");
    assert!(contains(&h, "I read the last 30 days of ada@example.org: 91 messages."));
}

#[test]
fn the_plan_offers_to_file_now_or_change_it_and_the_reader_only_reads() {
    let h = window(in_flow(Stage::Plan, true), (1440.0, 900.0));
    assert!(has(&h, "Here is what I would do:"));
    assert!(has(&h, "Clients › Atelier Exemple"));
    assert!(has(&h, "Clients › 3 other clients"));
    assert!(has(&h, "Bulletins d'information"), "the server's own name of the folder");
    assert!(has(&h, "File now") && has(&h, "Change this plan"));
    let h = window(in_flow(Stage::Plan, false), (1440.0, 900.0));
    assert!(has(&h, "Here is what I would do:"));
    assert!(!has(&h, "File now") && !has(&h, "Change this plan"));
    assert!(contains(&h, "only the person in charge of it"));
}

#[test]
fn the_result_can_be_undone_and_asks_whether_to_carry_on() {
    let h = window(in_flow(Stage::Done, true), (1440.0, 900.0));
    assert!(contains(&h, "23 messages changed folder"));
    assert!(has(&h, "Undo this filing"));
    assert!(has(&h, "Next, shall I carry on by myself?"));
    assert!(has(&h, "Every 15 minutes") && has(&h, "No, when I ask"));
    assert!(has(&h, "Nora asks you") && has(&h, "Yes, a task"));
    assert!(has(&h, "JOURNAL"));
    assert!(has(&h, "Undo"), "the journal's « Annuler »");
}

#[test]
fn the_card_turns_nora_on_in_the_ways_the_server_knows() {
    let mut app = hosted(answers::state(false, "", true), false);
    app.nora.sorting.card = Some(Card { account: BOX.into(), mode: "clients".into(), interval: 15, prepare: false, error: None, busy: false });
    let mut h = window(app, (1440.0, 900.0));
    assert!(has(&h, "Nora files your mail"));
    for label in ["One folder per client", "Prepare the work", "Every 15 minutes", "Turn on and see the plan", "Later"] {
        assert!(has(&h, label), "{label}");
    }
    assert!(!contains(&h, "notifications and newsletters apart"), "no switch the server can't honour");
    // « Plus tard »
    h.get_by_label("Later").click();
    h.run_steps(2);
    assert!(h.state().nora.sorting.card.is_none());
}

/// `count` questions of Nora's, as `nora.api.asks.mine` says them, the first about the page's mailbox.
fn questions(count: usize) -> serde_json::Value {
    let asks: Vec<serde_json::Value> = (1..=count)
        .map(|i| {
            if i == 1 {
                json!({"name": "ASK-1", "title": "Payment notices from your bank: shall I make a task of each?", "context": "3 this month",
                       "choices": [{"code": "task", "label": "Yes, a task"}, {"code": "none", "label": "No, file them"}], "box": BOX})
            } else {
                json!({"name": format!("ASK-{i}"), "title": format!("Is Garage Exemple {i} a client or a supplier?"), "context": "",
                       "choices": [{"code": "client", "label": "A client"}, {"code": "supplier", "label": "A supplier"}], "box": "team@example.org"})
            }
        })
        .collect();
    json!({"asks": asks, "retained": 0})
}

#[test]
fn her_questions_are_first_in_her_pane_and_their_number_is_on_her_button_of_the_ribbon() {
    // None: no number, no section.
    let h = window(hosted(answers::state(false, "validated", true), false), (1440.0, 900.0));
    assert!(h.state().hit.rect("noraQuestions", 1).is_none());
    // One, then ten (« 9+ »: the read gives ten at most, as the server shows them).
    for (count, label, shown) in [(1, "1 question from Nora", "1"), (10, "10 questions from Nora", "9+")] {
        let mut app = hosted(answers::state(false, "validated", true), false);
        app.nora.sorting.questions = Questions::said(read_asks(&questions(count)).0);
        let mut h = window(app, (1440.0, 900.0));
        let badge = h.state().hit.rect("noraQuestions", 1).expect("the number on her button");
        let button = h.state().hit.rect("ribbon", crate::ribbon::hit_id("nora")).unwrap();
        assert!(button.intersects(badge), "{badge:?} on {button:?}");
        assert!(has(&h, label), "{label}");
        assert_eq!(badge_words(count), shown);
        // Her pane's home: how many, before what can be asked; a click shows them, each with its answers, a field and « Later ».
        h.state_mut().run("ui.noraAssistant", json!({"open": true})).unwrap();
        h.run_steps(6);
        let pane = h.state().hit.rect("noraPane", 0).unwrap();
        let row = h.query_all_by_label(label).map(|node| node.rect()).find(|rect| pane.contains_rect(*rect)).expect("in her pane");
        assert!(row.max.y < h.get_by_label("Try asking me:").rect().min.y && !has(&h, "Yes, a task"));
        click_at(&mut h, row.center());
        h.run_steps(4);
        assert!(has(&h, &format!("Nora asks you ({count})")) && has(&h, "Yes, a task"));
        assert!(contains(&h, "Later") && contains(&h, "Send my answer"));
        if count > 1 {
            assert!(has(&h, "team@example.org"), "which mailbox, where the person has several");
        }
    }
}

/// The string literals of `text`, in order.
fn strings(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut literal = String::new();
        while let Some(c) = chars.next() {
            match c {
                '\\' => literal.extend(chars.next()),
                '"' => break,
                c => literal.push(c),
            }
        }
        found.push(literal);
    }
    found
}

/// The words of each `tl!(` of `source` whose argument is a literal, and the first form of each `tln!(` (its first literal
/// that counts, `{n}`), however rustfmt laid them out.
fn literals(source: &str, macro_open: &str) -> Vec<String> {
    let mut found = Vec::new();
    for rest in source.split(macro_open).skip(1) {
        // The call, to its end on the line, or a few lines on where rustfmt broke it.
        let call: String = rest.lines().take(4).collect::<Vec<_>>().join(" ");
        let quoted = strings(&call);
        let word = if macro_open == "tln!(" {
            quoted.into_iter().find(|w| w.contains("{n}"))
        } else if call.trim_start().starts_with('"') {
            quoted.into_iter().next()
        } else {
            // `tl!(english)`: no literal of its own.
            None
        };
        found.extend(word);
    }
    found
}

/// Its words are this fork's: each has its translation in every language of the fork's catalogues (`po/neoffice/`),
/// read in what is compiled in.
#[test]
fn every_word_of_it_is_translated_in_every_language_of_the_fork() {
    let mut words = Vec::new();
    for source in [include_str!("sorting.rs"), include_str!("sorting_view.rs")] {
        words.extend(literals(source, "tl!("));
        words.extend(literals(source, "tln!("));
    }
    words.sort();
    words.dedup();
    assert!(words.len() >= 80, "the scan finds its words: {}", words.len());
    for lang in [
        mailcraft_i18n::Lang::French,
        mailcraft_i18n::Lang::German,
        mailcraft_i18n::Lang::Spanish,
        mailcraft_i18n::Lang::Italian,
        mailcraft_i18n::Lang::Dutch,
    ] {
        let catalogue = mailcraft_i18n::catalogue(lang).expect("compiled in");
        let missing: Vec<&String> = words.iter().filter(|w| catalogue.get(w).is_none()).collect();
        assert!(missing.is_empty(), "{lang:?} has no word for {missing:?}: add them to crates/i18n/po/neoffice/");
    }
}

/// What the server says in the person's language (its ways to file, its questions), in French.
fn in_french(app: &mut MailApp) {
    let french = [
        ("parties", "Par tiers : clients, fournisseurs, prospects"),
        ("clients", "Un dossier par client"),
        ("activity", "Par activité"),
        ("streams", "Notifications et newsletters seulement"),
    ];
    let kinds = [("clients", "Clients"), ("suppliers", "Fournisseurs"), ("leads", "Prospects"), ("employees", "Employés")];
    let say = |code: &str, words: &[(&str, &str)]| words.iter().find(|(c, _)| *c == code).map(|(_, w)| (*w).to_string());
    if let Some(state) = app.nora.sorting.boxes.get_mut(BOX).and_then(|k| k.state.as_mut()) {
        for mode in &mut state.modes {
            if let Some(label) = say(&mode.code, &french) {
                mode.label = label;
            }
        }
        for kind in &mut state.party_types {
            if let Some(label) = say(&kind.code, &kinds) {
                kind.label = label;
            }
        }
    }
    if let Some(flow) = app.nora.sorting.flow.as_mut() {
        if let Some(chosen) = flow.chosen.as_mut() {
            chosen.label = say(&chosen.code, &french).unwrap_or_else(|| "Un dossier par client".into());
        }
        for kind in flow.survey.iter_mut().flat_map(|s| s.parties.iter_mut()) {
            if let Some(label) = say(&kind.code, &kinds) {
                kind.label = label;
            }
        }
    }
    for ask in &mut app.nora.sorting.questions.list {
        if ask.name == "ASK-1" {
            ask.title = "Les avis de paiement de votre banque : j’en fais une tâche chaque fois ?".into();
            ask.context = "3 ce mois-ci".into();
            ask.choices = vec![("task".into(), "Oui, une tâche".into()), ("none".into(), "Non, rangez-les".into())];
        } else if ask.choices.first().is_some_and(|(code, _)| code == "client") {
            ask.title = format!("Garage Exemple {} : un client ou un fournisseur ?", ask.name.trim_start_matches("ASK-"));
            ask.choices = vec![("client".into(), "Un client".into()), ("supplier".into(), "Un fournisseur".into())];
        }
    }
}

/// Each screen of « Trier avec Nora » in French, light and dark, to PNG files in `NORA_SORTING_SHOTS`: the button and the
/// banner, her pane with the switch, the conversation, the result, the card.
#[test]
#[ignore = "draws to PNG files: NORA_SORTING_SHOTS=<folder> cargo test -p mailcraft-ui-egui --lib -- --ignored sorting_screens"]
fn sorting_screens_in_french() {
    let Some(dir) = std::env::var_os("NORA_SORTING_SHOTS").map(std::path::PathBuf::from) else { return };
    let _language = crate::i18n::RestoreLanguage::hold();
    for dark in [false, true] {
        for screen in [
            "1-bouton-bandeau",
            "2-volet-interrupteur",
            "3-conversation",
            "4-resultat",
            "5-carte",
            "6-questions",
            "7-question-dossier",
            "8-premiere-lecture",
            "9-range-en-lisant",
            "10-sans-droit",
            "11-refus",
            "12-par-tiers-question",
            "13-par-tiers-plan",
        ] {
            let mut app = match screen {
                "1-bouton-bandeau" => hosted(answers::state(true, "validated", true), true),
                "2-volet-interrupteur" => {
                    let mut app = hosted(answers::state(true, "validated", true), true);
                    app.run("ui.noraAssistant", json!({"open": true})).unwrap();
                    app
                }
                "3-conversation" => in_flow(Stage::Plan, true),
                "6-questions" => {
                    // Her questions: their number on her button of the ribbon, and the section at the head of her pane's home.
                    let mut app = hosted(answers::state(true, "validated", true), true);
                    app.nora.sorting.questions = Questions::said(read_asks(&questions(2)).0);
                    app.run("ui.noraAssistant", json!({"open": true})).unwrap();
                    app
                }
                "4-resultat" => in_flow(Stage::Done, true),
                "8-premiere-lecture" | "11-refus" => {
                    // The first time: she reads the mailbox, the way to file chosen meanwhile; and a refusal of the server's.
                    let mut app = in_flow(Stage::Choose, true);
                    let flow = app.nora.sorting.flow.as_mut().unwrap();
                    flow.chosen = None;
                    flow.plan = None;
                    flow.survey = Some(read_survey(&answers::first_reading(0, "running")));
                    app
                }
                "9-range-en-lisant" => tidying_as_she_reads(),
                "12-par-tiers-question" => asking_parties(),
                "13-par-tiers-plan" => party_planned(true, true),
                "10-sans-droit" => unstarted(),
                "7-question-dossier" => {
                    // The result's « Nora vous demande »: a folder question still open, the answer to another with the
                    // correction it made and its « Annuler », and that correction in the journal.
                    let mut app = in_flow(Stage::Done, true);
                    let folder = json!({"asks": [{"name": "ASK-0007", "kind": "Family", "topic": "Folder",
                        "title": "« Avis n° 117 » : je les mets dans « Factures reçues » ou dans « Notifications » ?",
                        "context": "Ces 30 derniers jours, j’en ai rangé 4 dans « Factures reçues » et 3 dans « Notifications ».",
                        "choices": [{"code": "folder_1", "label": "Factures reçues"}, {"code": "folder_2", "label": "Notifications"},
                                    {"code": "inbox", "label": "Les laisser dans la boîte de réception"}], "box": BOX}], "retained": 0});
                    app.nora.sorting.questions = Questions::said(read_asks(&folder).0);
                    app.nora.sorting.questions.noted = Some(Noted {
                        words:
                            "C’est noté : les relevés de « Banque Exemple » vont dans « Factures reçues ». 5 messages de cette famille y sont passés."
                                .into(),
                        account: BOX.into(),
                        run: "NFR-C1".into(),
                    });
                    let mut journal = answers::journal("NFR-3");
                    journal["runs"].as_array_mut().unwrap().insert(
                        0,
                        json!({"run": "NFR-C1", "kind": "correction", "ask": "ASK-0005", "about": "Relevés de Banque Exemple", "status": "done",
                            "started_at": "2026-10-14 15:58:00", "filed": 5, "still_filed": 5,
                            "folders": [{"folder": "Factures reçues", "parent": "", "leaf": "Factures reçues", "count": 5}],
                            "kinds": {"invoices": 5}, "can_undo": true}),
                    );
                    app.nora.sorting.flow.as_mut().unwrap().journal = Some(read_journal(&journal));
                    app
                }
                _ => {
                    // From her pane's switch, as it opens.
                    let mut app = hosted(answers::state(false, "", true), false);
                    app.run("ui.noraAssistant", json!({"open": true})).unwrap();
                    app.nora.sorting.card =
                        Some(Card { account: BOX.into(), mode: "clients".into(), interval: 15, prepare: false, error: None, busy: false });
                    app
                }
            };
            in_french(&mut app);
            app.execute("ui.language", json!({"language": "fr"})).unwrap();
            if screen == "11-refus" {
                // As the window says it when the server answers so: in the person's language, the server's own sentence.
                let refused = super::super::NoraAnswer { id: 1, status: 417, body: thrown("Cette boîte n’a pas encore de secrétaire.") };
                app.nora.sorting.flow.as_mut().unwrap().error = super::super::answer::sorting(&refused).err();
            }
            let _ = app.run("ui.theme", json!({"value": if dark { "dark" } else { "light" }}));
            let tall = matches!(screen, "3-conversation" | "4-resultat" | "7-question-dossier" | "9-range-en-lisant" | "13-par-tiers-plan");
            let mut h = window(app, (1440.0, if tall { 1150.0 } else { 900.0 }));
            h.run_steps(8);
            let image = h.render().expect("drawn");
            image.save(dir.join(format!("{screen}-{}.png", if dark { "sombre" } else { "clair" }))).expect("saved");
        }
    }
}

#[test]
fn a_guillemet_is_never_alone_at_the_start_or_the_end_of_a_line() {
    let said = tied("« Avis n° 117 » : je les mets dans « Factures reçues » ou dans « Notifications » ?");
    assert_eq!(said, "«\u{a0}Avis n° 117\u{a0}»\u{a0}: je les mets dans «\u{a0}Factures reçues\u{a0}» ou dans «\u{a0}Notifications\u{a0}»\u{a0}?");
    // Already tied, or English: as it is.
    assert_eq!(tied("«\u{a0}A\u{a0}»"), "«\u{a0}A\u{a0}»");
    assert_eq!(tied("Shall I file them? Yes: now."), "Shall I file them? Yes: now.");
    assert_eq!(kinds_said(&[("inbox".to_string(), 3)].into_iter().collect()), "3 messages back in the inbox");
}

#[test]
fn the_journal_says_a_correction_and_what_it_was_about() {
    let mut app = in_flow(Stage::Done, true);
    let correction = json!({"runs": [{"run": "NFR-C1", "kind": "correction", "ask": "ASK-1", "about": "Payment notices", "status": "done",
        "started_at": "2026-10-14 15:58:00", "filed": 4, "still_filed": 4, "folders": [{"folder": "Notifications", "parent": "", "leaf": "Notifications", "count": 4}],
        "kinds": {"notifications": 4}, "can_undo": true}], "learned": [], "may_set": true});
    app.nora.sorting.flow.as_mut().unwrap().journal = Some(read_journal(&correction));
    let h = window(app, (1440.0, 1150.0));
    assert!(contains(&h, "Correction: Payment notices · 4 messages filed"));
}

/// Frappe's refusal (`frappe.throw`, 417) as the server writes it: the person's sentence in `_server_messages`.
fn thrown(words: &str) -> String {
    let shown = json!({"message": words}).to_string();
    json!({"exc_type": "ValidationError", "_server_messages": json!([shown]).to_string()}).to_string()
}

/// The result of « Ranger maintenant » asked while Nora still reads the mailbox (her first time on it): what she filed so
/// far, `filed` of the run.
fn as_she_reads_filed(filed: u64) -> MailApp {
    let mut app = in_flow(Stage::Done, true);
    let flow = app.nora.sorting.flow.as_mut().unwrap();
    flow.filing = true;
    flow.survey = Some(read_survey(&answers::first_reading(40, "running")));
    let mut journal = answers::journal("NFR-3");
    journal["runs"][0]["filed"] = json!(filed);
    flow.journal = Some(read_journal(&journal));
    app
}

fn as_she_reads() -> MailApp {
    as_she_reads_filed(0)
}

/// « Ranger maintenant » on a mailbox she still reads: the tidying has filed all she sorted, 12 messages, and waits for her
/// reading of the rest of its days (`waiting_for` « reading »).
fn tidying_as_she_reads() -> MailApp {
    let mut waits = answers::state(false, "validated", true);
    waits["tidy"]["status"] = json!("running");
    waits["tidy"]["run"] = json!("NFR-3");
    waits["tidy"]["filed"] = json!(12);
    waits["tidy"]["waiting_for"] = json!("reading");
    waits["tidy"]["reading"] = answers::reading("running");
    let mut app = in_flow(Stage::Tidying, true);
    app.nora.sorting.boxes.insert(BOX.to_string(), Known::said(read_state(&waits), None));
    let flow = app.nora.sorting.flow.as_mut().unwrap();
    flow.plan = Some(read_plan(&answers::plan("Validated")));
    flow.filing = true;
    flow.tidy_run = "NFR-3".into();
    app
}

/// The flow on a mailbox Nora has never read, opened by a person who may not start her on it.
fn unstarted() -> MailApp {
    let mut app = hosted(answers::unread_state(false), false);
    app.run("ui.noraAssistant", json!({"open": true})).unwrap();
    let mut flow = Flow::new(BOX.to_string(), false, crate::now_ms());
    flow.unstarted = true;
    flow.stage = Stage::Done;
    flow.journal = Some(read_journal(&json!({"runs": [], "learned": [], "may_set": false})));
    app.nora.sorting.flow = Some(flow);
    app
}

#[test]
fn the_first_time_she_says_she_reads_never_zero_messages_and_the_way_to_file_may_be_chosen() {
    let mut app = in_flow(Stage::Choose, true);
    app.nora.sorting.flow.as_mut().unwrap().survey = Some(read_survey(&answers::first_reading(0, "running")));
    let h = window(app, (1440.0, 900.0));
    assert!(contains(&h, "I'm reading your mailbox… 120 of 1248 messages"));
    assert!(!contains(&h, "I read the last") && !contains(&h, "I have not read any message"), "never « 0 messages »");
    assert!(has(&h, "One folder per client") && has(&h, "How do you want me to file?"), "the way to file may be chosen meanwhile");
    // Some read already: what she read, and that it will grow.
    let mut app = in_flow(Stage::Choose, true);
    let mut some = answers::first_reading(40, "running");
    some["reading"]["counted"] = json!(false);
    app.nora.sorting.flow.as_mut().unwrap().survey = Some(read_survey(&some));
    let h = window(app, (1440.0, 900.0));
    assert!(contains(&h, "40 messages.") && contains(&h, "I'm still reading your mailbox: these numbers will grow."));
}

#[test]
fn file_now_while_she_reads_says_she_files_as_she_reads_never_that_nothing_needed_filing() {
    let h = window(as_she_reads(), (1440.0, 1150.0));
    assert!(contains(&h, "Nora files as she reads"));
    assert!(contains(&h, "I'm still reading your mailbox: I file the messages as I read them."));
    assert!(!contains(&h, "Nothing needed filing") && !contains(&h, "Nora filed your mailbox"));
    assert!(!contains(&h, "0 messages filed"), "a run that filed nothing is no line of the journal");
    assert!(contains(&h, "Next, shall I carry on by myself?"), "the rhythm is still asked");
    // What she filed already is said, and that she files the rest as she reads.
    let h = window(as_she_reads_filed(23), (1440.0, 1150.0));
    assert!(contains(&h, "It's filed.") && contains(&h, "I'm still reading your mailbox: I file the rest as I read it."));
    // A tidying that waits for her reading (`tidy.status` « waiting »), her reading done: the same.
    let mut app = as_she_reads();
    app.nora.sorting.flow.as_mut().unwrap().survey = Some(read_survey(&answers::survey()));
    let mut waits = answers::state(false, "validated", true);
    waits["tidy"]["status"] = json!("waiting");
    app.nora.sorting.boxes.insert(BOX.to_string(), Known::said(read_state(&waits), None));
    let h = window(app, (1440.0, 1150.0));
    assert!(contains(&h, "Nora files as she reads"));
    // Her reading done, nothing waiting: over.
    let mut app = as_she_reads();
    app.nora.sorting.flow.as_mut().unwrap().survey = Some(read_survey(&answers::survey()));
    let h = window(app, (1440.0, 1150.0));
    assert!(!contains(&h, "Nora files as she reads") && contains(&h, "Nothing needed filing"));
}

#[test]
fn the_person_who_may_not_start_her_is_told_so_and_a_refusal_is_the_servers_sentence() {
    let h = window(unstarted(), (1440.0, 900.0));
    assert!(contains(&h, "Only the person in charge of this mailbox can start the filing."));
    assert!(!contains(&h, "Nora is reading your mailbox") && !contains(&h, "Try again"));
    // A refusal: the server's sentence, and « Réessayer ».
    let mut app = in_flow(Stage::Choose, true);
    let refused = super::super::NoraAnswer { id: 1, status: 417, body: thrown("Cette boîte n’a pas encore de secrétaire.") };
    app.nora.sorting.flow.as_mut().unwrap().error = super::super::answer::sorting(&refused).err();
    let h = window(app, (1440.0, 900.0));
    assert!(contains(&h, "Nora couldn't do it: Cette boîte n’a pas encore de secrétaire.") && has(&h, "Try again"));
}

#[test]
fn a_tidying_that_waits_for_her_reading_says_she_files_as_she_reads_and_how_far_she_is() {
    let h = window(tidying_as_she_reads(), (1440.0, 1150.0));
    assert!(contains(&h, "Nora files as she reads"));
    assert!(contains(&h, "I'm reading your mailbox… 120 of 1248 messages · 12 messages filed so far"));
    assert!(!contains(&h, "Nora is filing your mailbox"), "{}", "not the tidying's words while it waits for her reading");
    // Her reading of a long history waits for the night: she says so.
    let mut app = tidying_as_she_reads();
    let mut tonight = answers::first_reading(40, "running");
    tonight["reading"]["now"] = json!(false);
    tonight["reading"]["counted"] = json!(false);
    app.nora.sorting.flow.as_mut().unwrap().stage = Stage::Choose;
    app.nora.sorting.flow.as_mut().unwrap().survey = Some(read_survey(&tonight));
    let h = window(app, (1440.0, 900.0));
    assert!(contains(&h, "I'm still reading your mailbox: these numbers will grow. I carry on tonight."));
}

#[test]
fn the_plans_counts_are_said_to_be_provisional_while_she_reads() {
    let mut app = in_flow(Stage::Plan, true);
    app.nora.sorting.flow.as_mut().unwrap().survey = Some(read_survey(&answers::first_reading(544, "running")));
    let h = window(app, (1440.0, 1150.0));
    assert!(contains(&h, "Provisional counts: I'm still reading your mailbox."));
    assert!(has(&h, "File now"), "filing stays possible: she files as she reads");
    let h = window(in_flow(Stage::Plan, true), (1440.0, 1150.0));
    assert!(!contains(&h, "Provisional counts"));
}

/// Her pane on Nora's question before a plan by party, the server's kinds ticked.
fn asking_parties() -> MailApp {
    let mut app = in_flow(Stage::Parties, true);
    let said = read_state(&answers::with_parties(answers::state(false, "", true)));
    app.nora.sorting.boxes.insert(BOX.to_string(), Known::said(said.clone(), None));
    let flow = app.nora.sorting.flow.as_mut().unwrap();
    flow.chosen = Some(said.modes[0].clone());
    flow.plan = None;
    flow.survey = Some(read_survey(&answers::survey_with_parties()));
    flow.party_types = vec!["clients".into(), "suppliers".into(), "leads".into()];
    app
}

/// Her pane on a plan by party, a folder for each party or for its kind only, its counts final or still growing.
fn party_planned(per_entity: bool, counting: bool) -> MailApp {
    let mut app = asking_parties();
    let flow = app.nora.sorting.flow.as_mut().unwrap();
    flow.stage = Stage::Plan;
    flow.per_entity = Some(per_entity);
    flow.plan = Some(read_plan(&answers::party_plan(per_entity, counting)));
    app
}

#[test]
fn nora_asks_which_kinds_of_party_and_how_deep_before_a_plan_by_party() {
    let mut h = window(asking_parties(), (1440.0, 1150.0));
    assert!(contains(&h, "Among your correspondents I found: Clients 22, Suppliers 8 and Leads 3."));
    assert!(contains(&h, "Shall I make a folder for each kind of party (Clients, Suppliers…) with a subfolder for each of them"));
    assert!(contains(&h, "a notification a client sends goes to the client's folder"));
    for kind in ["Clients · 22", "Suppliers · 8", "Leads · 3", "Employees"] {
        assert!(has(&h, kind), "{kind}");
    }
    assert!(has(&h, "A subfolder for each client, supplier…") && has(&h, "Only a folder for each kind"));
    // A kind ticked and the depth: the plan asked.
    h.get_by_label("Employees").click();
    h.run_steps(2);
    assert!(h.state().nora.sorting.flow.as_ref().unwrap().party_types.contains(&"employees".to_string()));
    h.get_by_label("Only a folder for each kind").click();
    h.run_steps(2);
    assert_eq!(h.state().nora.sorting.flow.as_ref().unwrap().stage, Stage::Proposing);
}

#[test]
fn a_plan_by_party_shows_each_kind_with_its_parties_and_its_messages() {
    let h = window(party_planned(true, false), (1440.0, 1150.0));
    assert!(has(&h, "Clients › 22 entities") && has(&h, "Fournisseurs › 8 entities"));
    assert!(contains(&h, "Atelier Exemple, Garage Exemple and 20 others"));
    assert!(contains(&h, "A subfolder for each client, supplier…"), "the person's answer, as theirs");
    assert!(!contains(&h, "Provisional counts"));
    // A folder for each kind only; its counts still growing: said so.
    let h = window(party_planned(false, true), (1440.0, 1150.0));
    assert!(has(&h, "Clients · 22 entities") && contains(&h, "Provisional counts: I'm still reading your mailbox."));
    assert!(has(&h, "File now"), "filing stays possible: she files as she reads");
    // The journal says the suppliers' messages.
    assert_eq!(
        kinds_said(&[("suppliers".to_string(), 4), ("leads".to_string(), 1)].into_iter().collect()),
        "4 messages from suppliers and 1 message from leads"
    );
}

// //// Neoffice — Nora's questions in one click: her badge, the first entry of her menus, the line above her bar.

/// A hosting page's tab with `count` of her questions, `selected` a message or none.
fn with_questions(count: usize, selected: bool) -> Window {
    let mut app = hosted(answers::state(false, "validated", true), false);
    app.nora.sorting.questions = Questions::said(read_asks(&questions(count)).0);
    if !selected {
        app.execute("mail.select", json!({"ids": []})).unwrap();
    }
    window(app, (1440.0, 900.0))
}

fn click_at(h: &mut Window, at: egui::Pos2) {
    crate::people_view::testing::click(h, at, egui::PointerButton::Primary, 1);
    h.run_steps(4);
}

/// The entry of an open menu that says `words` (a menu's entry is wide; her badges, which say the same, are not).
fn entry<'a>(h: &'a Window, words: &'a str) -> Option<egui_kittest::Node<'a>> {
    h.query_all_by_label_contains(words).find(|n| n.rect().width() > 120.0)
}

/// Her button of the ribbon's menu, open.
fn ribbon_menu(h: &mut Window) {
    let at = h.state().hit.rect("ribbon", crate::ribbon::hit_id("nora")).expect("her button").center();
    click_at(h, at);
}

#[test]
fn the_first_entry_of_her_menus_names_her_questions_and_opens_her_pane_at_their_top() {
    let mut h = with_questions(3, true);
    ribbon_menu(&mut h);
    let first = entry(&h, "3 questions from Nora").expect("first of the ribbon's menu");
    let ask = entry(&h, "Ask Nora").expect("then her pane");
    assert!(first.rect().max.y <= ask.rect().min.y, "her questions first");
    first.click();
    h.run_steps(4);
    assert!(h.state().nora.assist.open && h.state().nora.assist.questions);
    assert!(has(&h, "Nora asks you (3)") && has(&h, "Back to the conversation"), "her questions' head, at the top");
    assert!(contains(&h, "Payment notices from your bank") && has(&h, "Yes, a task"));
    // The reading pane's pill: its menu too.
    h.state_mut().run("ui.noraAssistant", json!({"open": false})).unwrap();
    h.run_steps(3);
    let first = h.state().session.sel.focus().unwrap();
    let pill = h.state().hit.rect("nora", first).expect("her pill").center();
    click_at(&mut h, pill);
    assert!(entry(&h, "3 questions from Nora").is_some(), "first of the pill's menu");
    assert!(h.state().hit.rect("noraQuestionsPill", first).is_some(), "the number on the pill too");
}

#[test]
fn a_click_on_her_badge_opens_her_questions_even_from_a_conversation_which_stays_a_click_away() {
    let mut h = with_questions(2, true);
    // A conversation with her first.
    assert!(super::super::assist::ask(h.state_mut(), "What is waiting for my answer?"));
    h.run_steps(4);
    assert!(contains(&h, "What is waiting for my answer?"));
    h.state_mut().run("ui.noraAssistant", json!({"open": false})).unwrap();
    h.run_steps(3);
    let badge = h.state().hit.rect("noraQuestions", 1).expect("her badge").center();
    click_at(&mut h, badge);
    assert!(h.state().nora.assist.questions, "straight to her questions, no menu");
    assert!(has(&h, "Nora asks you (2)") && !contains(&h, "What is waiting for my answer?"));
    // The way back: her conversation as it was.
    h.get_by_label("Back to the conversation").click();
    h.run_steps(4);
    assert!(!h.state().nora.assist.questions && contains(&h, "What is waiting for my answer?"));
}

#[test]
fn each_answer_lowers_her_count_everywhere_and_the_last_one_leaves_a_word_then_her_conversation() {
    let mut h = with_questions(2, true);
    h.state_mut().run("ui.noraQuestions", json!({})).unwrap();
    h.run_steps(3);
    assert!(has(&h, "Nora asks you (2)"));
    // One answered: one left, on the pane's head and the badge.
    h.state_mut().nora.sorting.questions.list.remove(0);
    h.run_steps(3);
    assert!(has(&h, "Nora asks you (1)") && has(&h, "1 question from Nora"));
    // The last: the badge goes, the pane says she has none, then her conversation comes back.
    h.state_mut().nora.sorting.questions.list.clear();
    h.run_steps(3);
    assert!(has(&h, "Nora has no more questions for you.") && h.state().hit.rect("noraQuestions", 1).is_none());
    super::super::assist::age_questions_done(h.state_mut(), super::super::assist::QUESTIONS_DONE_MS + 1.0);
    h.run_steps(3);
    assert!(!h.state().nora.assist.questions && h.state().nora.assist.open);
}

#[test]
fn what_she_noted_of_the_last_answer_stays_with_its_undo_and_ask_nora_brings_her_conversation_back() {
    let mut h = with_questions(1, true);
    h.state_mut().run("ui.noraQuestions", json!({})).unwrap();
    h.run_steps(3);
    // The last answered, and Nora moved mail for it: what she says of it and « Annuler » stay until the person goes back.
    let questions = &mut h.state_mut().nora.sorting.questions;
    questions.list.clear();
    questions.noted = Some(Noted { words: "Noted: your family's mail goes to Family.".into(), account: ME.into(), run: "RUN-1".into() });
    h.run_steps(3);
    assert!(has(&h, "Nora has no more questions for you.") && contains(&h, "Noted: your family") && has(&h, "Undo"));
    super::super::assist::age_questions_done(h.state_mut(), 60_000.0);
    h.run_steps(3);
    assert!(h.state().nora.assist.questions && has(&h, "Undo"), "it stays for its « Annuler »");
    // « Demander à Nora » (her ribbon's entry) shows her conversation.
    h.state_mut().run("ui.noraAssistant", json!({"open": true})).unwrap();
    h.run_steps(3);
    assert!(!h.state().nora.assist.questions && h.state().nora.assist.open);
    // Words only: twice the time, then her conversation.
    h.state_mut().run("ui.noraQuestions", json!({})).unwrap();
    h.state_mut().nora.sorting.questions.noted = Some(Noted { words: "Noted.".into(), account: ME.into(), run: String::new() });
    h.run_steps(3);
    super::super::assist::age_questions_done(h.state_mut(), super::super::assist::QUESTIONS_DONE_MS + 1.0);
    h.run_steps(3);
    assert!(h.state().nora.assist.questions, "still to be read");
    super::super::assist::age_questions_done(h.state_mut(), super::super::assist::QUESTIONS_DONE_MS + 1.0);
    h.run_steps(3);
    assert!(!h.state().nora.assist.questions);
}

#[test]
fn her_questions_are_refused_where_her_sorting_is_not_offered() {
    let mut app = hosted(answers::state(false, "validated", true), false);
    app.session.keeps_local = true;
    assert!(app.execute("ui.noraQuestions", json!({})).is_err());
    assert!(!app.nora.assist.questions);
}

#[test]
fn the_line_above_her_bar_says_how_many_questions_and_opens_them() {
    let mut h = with_questions(3, true);
    assert!(contains(&h, "Nora has 3 questions") && has(&h, "See"));
    assert!(h.state().hit.rect("noraHintClose", 0).is_none(), "no ✕: it goes once they are answered");
    h.get_by_label("See").click();
    h.run_steps(4);
    assert!(h.state().nora.assist.questions && has(&h, "Nora asks you (3)"));
}

#[test]
fn without_a_message_her_menu_greys_what_needs_one_and_says_why() {
    let mut h = with_questions(1, false);
    ribbon_menu(&mut h);
    assert!(entry(&h, "1 question from Nora").is_some() && entry(&h, "Ask Nora").is_some());
    for label in ["Reply with Nora", "Reply all with Nora", "Translate"] {
        let node = entry(&h, label).unwrap_or_else(|| panic!("{label}"));
        assert!(node.accesskit_node().is_disabled(), "{label} greyed");
    }
    assert!(!contains(&h, "Select a message first"), "no dead line in the menu: it is their hint");
    let at = entry(&h, "Reply with Nora").unwrap().rect().center();
    // (A click hides tooltips until the pointer moves.)
    h.hover_at(at + egui::vec2(0.0, 300.0));
    h.run_steps(5);
    h.hover_at(at);
    h.run_steps(60);
    assert!(entry(&h, "Reply with Nora").is_some(), "the menu stays open");
    assert!(contains(&h, "Select a message first"), "said under the pointer");
}

/// Her questions in French, light and dark, to PNG files in `NORA_QUESTIONS_SHOTS`: the ribbon's menu with them, her pane on
/// them (from an empty pane, and from a conversation), the line above her bar, and the menu without a message.
#[test]
#[ignore = "draws to PNG files: NORA_QUESTIONS_SHOTS=<folder> cargo test -p mailcraft-ui-egui --lib -- --ignored questions_screens"]
fn questions_screens_in_french() {
    let Some(dir) = std::env::var_os("NORA_QUESTIONS_SHOTS").map(std::path::PathBuf::from) else { return };
    let _language = crate::i18n::RestoreLanguage::hold();
    for dark in [false, true] {
        for screen in [
            "1-menu-avec-questions",
            "2-volet-sur-les-questions",
            "3-depuis-une-conversation",
            "4-ligne-au-dessus-de-la-barre",
            "5-menu-sans-message",
            "6-ligne-etroite-220",
        ] {
            let mut h = if screen == "6-ligne-etroite-220" {
                // (A tab of 1000 × 625, its list the narrowest there is.)
                let mut app = hosted(answers::state(false, "validated", true), false);
                app.nora.sorting.questions = Questions::said(read_asks(&questions(3)).0);
                app.ui.list_width = 220.0;
                window(app, (1000.0, 625.0))
            } else {
                with_questions(3, screen != "5-menu-sans-message")
            };
            h.state_mut().execute("ui.language", json!({"language": "fr"})).unwrap();
            in_french(h.state_mut());
            let _ = h.state_mut().run("ui.theme", json!({"value": if dark { "dark" } else { "light" }}));
            h.run_steps(4);
            match screen {
                "1-menu-avec-questions" | "5-menu-sans-message" => ribbon_menu(&mut h),
                "2-volet-sur-les-questions" => {
                    h.state_mut().run("ui.noraQuestions", json!({})).unwrap();
                }
                "3-depuis-une-conversation" => {
                    assert!(super::super::assist::ask(h.state_mut(), "Qu'est-ce qui attend ma réponse ?"));
                    h.run_steps(4);
                    h.state_mut().run("ui.noraAssistant", json!({"open": false})).unwrap();
                    h.run_steps(3);
                    let badge = h.state().hit.rect("noraQuestions", 1).unwrap().center();
                    click_at(&mut h, badge);
                }
                _ => {}
            }
            h.run_steps(4);
            let image = h.render().expect("drawn");
            image.save(dir.join(format!("{screen}-{}.png", if dark { "sombre" } else { "clair" }))).expect("saved");
        }
    }
}
