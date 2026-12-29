// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the second press of a double click never sends the message that came next.
//! Once the message in front is sent or thrown away, the one put aside last takes its place, its Send where the other's was: the
//! second press of a double click sent it too, unread (29.12.2026, a message Nora had written beside the person's). So does the one
//! Nora opens over what the person was about to press. For a moment, a press that would send it or throw it away is taken for what it
//! is, and does nothing.

use serde_json::Value;

use crate::{MailApp, now_ms};

/// How long, in milliseconds: longer than the slowest double click of a system's settings.
const MOMENT_MS: f64 = 1_000.0;

/// `before`: the messages being written before a command ran, the one in front first. When that one is gone and another took its
/// place, it is noted.
pub(crate) fn note(app: &mut MailApp, before: &[u64]) {
    let gone = before.first().is_some_and(|was| app.session.composing_by_id(*was).is_none());
    if gone && app.session.compose_id().is_some_and(|now| before.contains(&now)) {
        came(app);
    }
}

/// The message in front was put there by itself, or by Nora.
pub(crate) fn came(app: &mut MailApp) {
    app.nora.came_forward = app.session.compose_id().map(|now| (now, now_ms()));
}

/// Whether `id`, pressed by the person, would send or throw away a message that took another's place a moment ago.
pub(crate) fn too_soon(app: &MailApp, id: &str, params: &Value) -> bool {
    let presses = matches!(id, "compose.send" | "compose.sendLater" | "compose.discard") && params.get("compose").is_none();
    presses && app.by_hand && app.nora.came_forward.is_some_and(|(c, at)| app.session.compose_id() == Some(c) && now_ms() - at < MOMENT_MS)
}
