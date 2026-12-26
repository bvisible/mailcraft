// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent)
//! The signature open in File › Signatures, saved by itself while it is typed: for a host whose window can be hidden or closed at
//! any moment by the page around it (a tab of a hosting page), beside `signature.save`, which is the owner's Save.

use serde_json::json;

use crate::{CmdError, Session};

impl Session {
    /// Save the open signature as its Save does, and leave it as open as it was. `goes_on`: the last step of the history is this
    /// function's own, of the same signature: this save is part of it, so that Undo takes back what was typed and not the last
    /// pause. Where the history stands then ([`Session::undo_steps_moved`]). For the host's timer alone, never a command.
    pub fn save_signature_alone(&mut self, goes_on: bool) -> Result<u64, CmdError> {
        let open = self.signature_edit.as_ref().map(|e| e.signature.clone());
        let before = self.undo_steps_moved();
        self.run("signature.save", &json!({}))?;
        // (Its pictures as they were: Save lets go of one its text no longer holds, and an undo in the text would bring back
        // the place of a picture whose bytes are gone.)
        if let (Some(open), Some(e)) = (open, self.signature_edit.as_mut()) {
            e.signature = open;
        }
        if goes_on && self.undo_steps_moved() != before {
            self.history.pop();
        }
        Ok(self.undo_steps_moved())
    }
}
