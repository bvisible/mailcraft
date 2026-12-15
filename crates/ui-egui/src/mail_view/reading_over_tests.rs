// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the reading pane over the list (`reading_over.rs`).

use super::reading_over::widths;

/// The panel's width in a room `room` wide, with no history.
fn width_in(room: f32) -> f32 {
    widths(room, 0.0).0
}

#[test]
fn the_panel_covers_most_of_a_wide_list_and_all_of_a_narrow_one() {
    // A wide window: a share of it, kept between the least and the most.
    assert!((width_in(1000.0) - 620.0).abs() < 0.01);
    assert!((width_in(1900.0) - 900.0).abs() < 0.01);
    // Not so wide that the list is left less than it needs to be clicked in: the whole room.
    assert!((width_in(520.0) - 520.0).abs() < 0.01);
    assert!((width_in(300.0) - 300.0).abs() < 0.01);
    for room in [200.0, 420.0, 560.0, 700.0, 1000.0, 3000.0] {
        let width = width_in(room);
        assert!(width <= room + 0.01 && (room - width >= 140.0 || (width - room).abs() < 0.01), "{room} -> {width}");
    }
}

#[test]
fn with_the_history_the_message_keeps_its_share_and_the_history_comes_in_addition() {
    // A wide list: the message's share (62 %, at most 900), then the history at its own width.
    let (total, message) = widths(1900.0, 380.0);
    assert!((message - 900.0).abs() < 0.01 && (total - 1280.0).abs() < 0.01, "{total} {message}");
    // Less room: the message gives way, so that a strip of the list stays to be clicked in.
    let (total, message) = widths(1050.0, 380.0);
    assert!((total - 910.0).abs() < 0.01 && (message - 530.0).abs() < 0.01, "{total} {message}");
    // Where the message would then have less than it needs: the panel covers all, and the message has what the history leaves.
    let (total, message) = widths(900.0, 380.0);
    assert!((total - 900.0).abs() < 0.01 && (message - 520.0).abs() < 0.01, "{total} {message}");
    // No history: as the panel alone.
    assert_eq!(widths(1000.0, 0.0).0, width_in(1000.0));
    for room in [500.0, 760.0, 1000.0, 1400.0, 2600.0] {
        for history in [0.0, 240.0, 380.0] {
            let (total, message) = widths(room, history);
            assert!(total <= room + 0.01 && message >= 0.0 && (total - history - message).abs() < 0.01, "{room} {history}: {total} {message}");
        }
    }
}
