//! The fonts the app installs.
//!
//! egui's built-in fonts lack some characters printed on the keys (`ˣ`, `ᵧ`, `⁻`,
//! the arrows `← ↑ → ↓`, `⇄` and the combining macron of `x̄`). DejaVu Sans, bundled in
//! `assets/` under its own licence, is added as the last fallback of both font families
//! so that those characters have glyphs.

use eframe::egui::{Context, FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

/// The name under which the bundled font is registered.
const FALLBACK_NAME: &str = "DejaVu Sans";

/// The bundled fallback font (DejaVu Sans; licence in `assets/DejaVu-LICENSE.txt`).
static FALLBACK_BYTES: &[u8] = include_bytes!("../assets/DejaVuSans.ttf");

/// egui's default fonts with the bundled fallback added at the end of the proportional
/// and the monospace family.
pub fn definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        FALLBACK_NAME.to_owned(),
        Arc::new(FontData::from_static(FALLBACK_BYTES)),
    );
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .push(FALLBACK_NAME.to_owned());
    }
    fonts
}

/// Installs [`definitions`] in `ctx`.
pub fn install(ctx: &Context) {
    ctx.set_fonts(definitions());
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::FontId;
    use hp15c_core::Key;

    /// Every character printed on any key has a glyph in both font families.
    #[test]
    fn every_key_label_has_a_glyph() {
        let ctx = Context::default();
        install(&ctx);
        let mut missing = Vec::new();
        for key in Key::ALL {
            let labels = key.labels();
            let texts = [
                Some(labels.primary),
                labels.gold,
                labels.blue,
                labels.bracket,
            ];
            for text in texts.into_iter().flatten() {
                for family in [FontFamily::Proportional, FontFamily::Monospace] {
                    let font = FontId::new(12.0, family.clone());
                    for c in text.chars() {
                        if !ctx.fonts_mut(|f| f.has_glyph(&font, c)) {
                            missing.push((key, family.clone(), c));
                        }
                    }
                }
            }
        }
        assert!(missing.is_empty(), "no glyph for {missing:?}");
    }
}
