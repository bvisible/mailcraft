// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): Copy Diagnostics and Report a Problem are not offered in a hosting page's tab.

//! Copy Diagnostics (`ui.copyDiagnostics`) is what a tester pastes into a problem report on MailCraft's own repository,
//! and Report a Problem (`ui.reportProblem`) starts such a report, on that repository or by mail to MailCraft's makers.
//! In a tab whose mailboxes a hosting page handed over (Neoffice's desk at `/app/neomail`, Neodesk's NeoMail window),
//! the people reading their mail have no use for either (their problems go to whoever runs the page), and the browser
//! keeps no log to copy: neither the title bar's two pills (chrome.rs) nor the buttons of the Help tab ([`ribbon`]) are
//! drawn there ([`offered`]). Nor are Feedback, which opens Report a Problem, and Get Support, which opens the repository's list of
//! issues: what sends diagnostics or opens the tracker of MailCraft's makers is off in such a tab, in the Help tab, in Search Commands
//! and in the commands themselves (`help.feedback`, `help.support` and `ui.reportProblem` refuse, [`crate::report_problem`] and
//! `mailcraft_engine::cmd::kept_here::support_refusal`, and no window of Report a Problem opens). Help and Show Training
//! open pages of the repository to read and send nothing, and What's New Neoffice's own novelties: they stay. Copy Diagnostics only copies text for the person to paste: its
//! command stays, as upstream has it.

use crate::MailApp;
use crate::ribbon::Tab;

/// The window's command the pill and the button run.
pub const COMMAND: &str = "ui.copyDiagnostics";

/// The window's command Report a Problem's pill and button run.
pub const REPORT: &str = "ui.reportProblem";

/// The Help tab's two buttons that open MailCraft's issue tracker, with Report a Problem: Feedback and Get Support.
const TRACKER: [&str; 3] = ["help.feedback", "help.support", REPORT];

/// Whether Search Commands and the Help tab leave `id` out: Copy Diagnostics and what leads to MailCraft's makers, in a tab that doesn't offer them.
pub(crate) fn hidden(app: &MailApp, id: &str) -> bool {
    !offered(app) && (id == COMMAND || TRACKER.contains(&id))
}

/// Whether the window offers Copy Diagnostics and Report a Problem: everywhere but a tab whose mailboxes a hosting page handed over (the page
/// holds their credentials, [`crate::Services::jmap_host_credentials`]).
pub(crate) fn offered(app: &MailApp) -> bool {
    !app.services.jmap_host_credentials
}

/// The Help tab's Copy Diagnostics and Report a Problem taken out of `tab` where the window doesn't offer them.
pub(crate) fn ribbon(app: &MailApp, tab: &mut Tab) {
    if offered(app) {
        return;
    }
    for group in &mut tab.groups {
        group.items.retain(|item| item.command.as_ref().is_none_or(|(id, _)| *id != COMMAND && !TRACKER.contains(id)));
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::Queryable as _;
    use mailcraft_engine::Session;
    use serde_json::json;

    use super::*;
    use crate::Services;

    /// Wednesday 2026-10-14 16:00 UTC.
    const NOW: i64 = 1_791_993_600;

    /// The sample mailbox in upstream's own window, or (`hosted`) in a tab whose mailboxes a hosting page handed over,
    /// as `apps/mailcraft-web/src/hosted.rs` makes it.
    fn app(hosted: bool) -> MailApp {
        let mut app = MailApp::new(Session::at(mailcraft_engine::sample::mailbox(NOW, 0), NOW, 0), Services::default());
        app.autosave = false;
        app.session.driver.set_auto_sync(false);
        app.services.jmap_host_credentials = hosted;
        app
    }

    /// The whole window, laid out, on the ribbon's `tab`.
    fn window(mut app: MailApp, tab: &str) -> egui_kittest::Harness<'static, MailApp> {
        app.ui.tab = tab.to_string();
        let mut harness = egui_kittest::Harness::builder()
            .with_accessibility_check(false)
            .allow_missing_glyphs()
            .with_size(egui::vec2(1280.0, 800.0))
            .build_ui_state(
                |ui, app: &mut MailApp| {
                    let ctx = ui.ctx().clone();
                    app.logic(&ctx);
                    app.ui(ui);
                },
                app,
            );
        harness.run_steps(3);
        harness
    }

    /// The commands of the Help tab, as the window stands.
    fn help(mut app: MailApp) -> Vec<&'static str> {
        app.ui.tab = "Help".to_string();
        crate::ribbon::describe(&app).items().filter_map(|item| item.command.as_ref().map(|(id, _)| *id)).collect()
    }

    #[test]
    fn a_hosting_pages_tab_draws_no_copy_diagnostics_pill() {
        let harness = window(app(true), "Home");
        assert_eq!(harness.query_all_by_label_contains("Diagnostics").count(), 0);
    }

    #[test]
    fn upstreams_window_keeps_its_copy_diagnostics_pill() {
        let harness = window(app(false), "Home");
        assert!(harness.query_by_label("Copy Diagnostics").is_some());
    }

    #[test]
    fn a_hosting_pages_tab_draws_no_report_a_problem_pill_and_upstreams_window_does() {
        assert_eq!(window(app(true), "Home").query_all_by_label_contains("Report a Problem").count(), 0);
        assert!(window(app(false), "Home").query_by_label("Report a Problem").is_some());
    }

    #[test]
    fn the_help_tab_offers_report_a_problem_only_outside_a_hosting_page() {
        assert!(help(app(false)).contains(&REPORT));
        let hosted = help(app(true));
        assert!(!hosted.contains(&REPORT), "{hosted:?}");
    }

    #[test]
    fn the_help_tab_offers_copy_diagnostics_only_outside_a_hosting_page() {
        assert!(help(app(false)).contains(&COMMAND));
        let hosted = help(app(true));
        assert!(!hosted.contains(&COMMAND), "{hosted:?}");
        // Search Commands and About MailCraft stay.
        assert_eq!(hosted.iter().filter(|id| **id == "ui.dialog").count(), 2, "{hosted:?}");
        // Drawn on the Help tab: nothing that names it in a hosting page's tab (the ribbon's buttons are painted
        // without a label of their own, so upstream's window shows the pill alone here; `describe` above has the button).
        assert_eq!(window(app(false), "Help").query_all_by_label_contains("Diagnostics").count(), 1);
        assert_eq!(window(app(true), "Help").query_all_by_label_contains("Diagnostics").count(), 0);
    }

    #[test]
    fn the_command_itself_stays_in_a_hosting_pages_tab() {
        let mut hosted = app(true);
        let copied = hosted.execute(COMMAND, json!({})).unwrap();
        assert!(copied["text"].as_str().unwrap().contains(env!("CARGO_PKG_VERSION")));
    }

    /// A host that would send a report to MailCraft's makers (the desktop's, built with their relay), and how many it was asked for.
    fn with_relay(app: &mut MailApp) -> std::sync::Arc<std::sync::Mutex<usize>> {
        let asked = std::sync::Arc::new(std::sync::Mutex::new(0usize));
        let counted = asked.clone();
        app.services.report_send = Some(Box::new(move |_| {
            *counted.lock().unwrap() += 1;
            let (tx, rx) = std::sync::mpsc::channel();
            tx.send(Ok(1)).unwrap();
            rx
        }));
        asked
    }

    // //// Neoffice — upstream's v0.12.0 Report a Problem can send a report straight to its makers (#956), and Feedback and Get Support open its
    // //// Neoffice — issue tracker: none of it from a hosting page's tab.
    #[test]
    fn a_hosting_pages_tab_has_no_way_to_report_to_mailcrafts_makers_nor_to_open_their_tracker() {
        // In upstream's window, a host with a relay offers Send report in the draft an agent or the owner opens.
        let mut open = app(false);
        let _ = with_relay(&mut open);
        open.execute(REPORT, json!({"via": "send", "what": "It stopped"})).unwrap();
        assert!(window(open, "Home").query_by_label("Send report").is_some());
        // In a hosting page's tab, with the same host: the command is refused, whatever its params, no window opens, nothing is asked of the host.
        let mut hosted = app(true);
        let asked = with_relay(&mut hosted);
        for params in [json!({}), json!({"what": "It stopped"}), json!({"via": "send", "what": "It stopped"})] {
            let why = hosted.execute(REPORT, params.clone()).unwrap_err();
            assert!(why.contains("not to MailCraft's makers"), "{params}: {why}");
        }
        assert!(hosted.execute("ui.dialog", json!({"name": "reportProblem"})).is_err());
        assert!(hosted.dialog.is_none());
        assert_eq!(*asked.lock().unwrap(), 0);
        let harness = window(hosted, "Home");
        assert!(harness.query_by_label("Send report").is_none());
    }

    #[test]
    fn feedback_and_get_support_are_neither_in_the_help_tab_nor_in_search_commands_nor_run_in_a_hosting_pages_tab() {
        let ids = |app: &MailApp| -> Vec<String> { crate::dialogs::all_commands(app).into_iter().map(|c| c.0).collect() };
        // Upstream's window: both, in the tab and in the list.
        let open = app(false);
        let upstream_tab = help(app(false));
        assert!(upstream_tab.contains(&"help.feedback") && upstream_tab.contains(&"help.support"));
        assert!(ids(&open).iter().any(|id| id == "help.feedback") && ids(&open).iter().any(|id| id == "help.support"));
        // A hosting page's tab: neither; Help, Show Training and What's New, which only open pages to read, stay.
        let hosted = app(true);
        let tab = help(app(true));
        for gone in ["help.feedback", "help.support", REPORT, COMMAND] {
            assert!(!tab.contains(&gone), "{gone} in {tab:?}");
        }
        for stays in ["help.help", "help.training", "help.whatsNew"] {
            assert!(tab.contains(&stays), "{stays} in {tab:?}");
        }
        let listed = ids(&hosted);
        assert!(!listed.iter().any(|id| id == "help.feedback" || id == "help.support"), "{listed:?}");
        assert!(listed.iter().any(|id| id == "help.help"));
    }
}
