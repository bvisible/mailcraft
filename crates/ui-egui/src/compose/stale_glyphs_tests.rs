// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// //// Neoffice — added file (no upstream equivalent): the body is laid out again when egui makes its font texture anew.

use super::*;

/// Where the glyphs of `text` are in the font texture, as `galley` has them.
fn glyphs(galley: &Galley) -> Vec<([u16; 2], [u16; 2])> {
    galley.rows.iter().flat_map(|row| row.glyphs.iter()).map(|g| (g.uv_rect.min, g.uv_rect.max)).collect()
}

/// The theme's text settings change (light to dark) and as much text as before is laid out before the body: the texture is as full
/// as it was, which it was told from alone, and the body kept glyphs that were no longer there.
#[test]
fn a_body_follows_a_font_texture_made_anew_though_it_is_as_full_as_before() {
    let words = "Pouvez-vous confirmer votre présence jeudi à 14 h sur le chantier ?";
    let mut body = mailcraft_mime_model::rich::from_html_for_compose(&format!("<p>{words}</p>")).paragraphs().to_vec();
    body.truncate(1);
    let (mut layout, key, t) = (Layout::default(), LayoutKey::at(false, false), Tokens::light());
    let ctx = egui::Context::default();
    let frame = |before: &str, layout: &mut Layout| {
        let (mut full, mut now) = (0.0, Vec::new());
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let ctx = ui.ctx().clone();
            ctx.fonts_mut(|f| f.layout_no_wrap(before.to_owned(), regular(15.0), egui::Color32::BLACK));
            full = ctx.fonts(|f| f.font_atlas_fill_ratio());
            layout.sync(&ctx, &body, &[], None, key, &t, 900.0);
            let job = layout.paras.first().unwrap().galley.job.clone();
            now = glyphs(&ctx.fonts_mut(|f| f.layout_job((*job).clone())));
        });
        out.textures_delta.clear();
        (full, now)
    };
    let (_, first) = frame("", &mut layout);
    assert_eq!(glyphs(&layout.paras.first().unwrap().galley), first);
    let laid = layout.laid;
    let (known, _) = frame("", &mut layout);
    assert_eq!(layout.laid, laid, "nothing changed: nothing is laid out again");

    ctx.all_styles_mut(|s| s.visuals.text_options.subpixel_binning = !s.visuals.text_options.subpixel_binning);
    let (full, now) = frame("Répondre à Camille : 0123456789 ABCDEFGHIJKLMNOPQRSTUVWXYZ", &mut layout);
    assert!(full >= known, "the texture is as full as it was: {full} {known}");
    assert_ne!(first, now, "its glyphs are elsewhere");
    assert_eq!(glyphs(&layout.paras.first().unwrap().galley), now, "and the body's are those");
}
