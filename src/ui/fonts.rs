//! A system CJK face for the workbench window.
//!
//! egui's bundled fonts (Ubuntu-Light and friends) carry no Chinese glyphs, so
//! every label we translate would render as tofu. We do not embed a 10–20 MB
//! font in the plugin: we read one of the faces Windows already installs and
//! append it as a fallback to the two default families, which keeps the Latin
//! look untouched.

use eframe::egui;
use std::path::PathBuf;
use std::sync::Arc;

/// Faces to try, in order: single-face TrueType first, then the collections
/// Windows ships (face 0 is the regular weight in all of them).
const CANDIDATES: &[(&str, u32)] = &[
    ("Deng.ttf", 0),
    ("msyh.ttc", 0),
    ("simhei.ttf", 0),
    ("simsun.ttc", 0),
    ("simkai.ttf", 0),
];

/// Font name to register; the file name keeps parallel faces apart.
fn key(file: &str) -> String {
    format!("system-cjk-{file}")
}

fn fonts_dir() -> Option<PathBuf> {
    let windir = std::env::var("WINDIR").ok().filter(|v| !v.is_empty())?;
    let dir = PathBuf::from(windir).join("Fonts");
    dir.is_dir().then_some(dir)
}

/// The first usable face, read into memory.
pub fn find() -> Option<(String, egui::FontData)> {
    let dir = fonts_dir()?;
    for (file, index) in CANDIDATES {
        let path = dir.join(file);
        let Ok(bytes) = std::fs::read(&path) else { continue };
        if bytes.is_empty() {
            continue;
        }
        return Some((key(file), egui::FontData::from_blob(Arc::new(bytes), *index)));
    }
    None
}

/// The bundled font definitions with our face appended to both families.
/// `None` when the system has no usable CJK face.
pub fn definitions_with_cjk() -> Option<(egui::FontDefinitions, String)> {
    let (name, data) = find()?;
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(name.clone(), Arc::new(data));
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        // Appended, not prepended: Latin text keeps the bundled face and only
        // the glyphs it lacks fall through to the system font.
        fonts.families.entry(family).or_default().push(name.clone());
    }
    Some((fonts, name))
}

/// Install the system CJK face as a fallback. Does nothing when no face is
/// found, so the plugin keeps working on a system without one.
pub fn install(ctx: &egui::Context) {
    if let Some((fonts, _)) = definitions_with_cjk() {
        ctx.set_fonts(fonts);
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_cjk_face_is_found_on_windows() {
        let (name, data) = find().expect("Windows always ships at least one CJK face");
        assert!(name.starts_with("system-cjk-"));
        assert!(data.bytes().len() > 1_000_000, "a CJK face is at least a megabyte");
    }

    /// The whole point of the module: Chinese characters must resolve to real
    /// glyphs instead of the tofu box. Building `Fonts` directly keeps this
    /// headless — no window, no render backend, no screenshot.
    #[test]
    fn chinese_text_resolves_to_glyphs_not_tofu() {
        let Some((definitions, _)) = definitions_with_cjk() else {
            return;
        };
        let mut fonts = egui::epaint::text::Fonts::new(
            egui::epaint::text::TextOptions::default(),
            definitions,
        );
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            let font_id = egui::FontId::new(14.0, family.clone());
            for sample in ["服务", "坐标系", "纵断面", "准备 KLIC 申请"] {
                assert!(
                    fonts.has_glyphs(&font_id, sample),
                    "{sample:?} has no glyph in {family:?} — it would draw as tofu"
                );
            }
        }
    }

    /// The bug this module fixes, pinned: the bundled faces alone cannot draw
    /// Chinese, so without the system face every label is a tofu box.
    #[test]
    fn the_bundled_faces_alone_have_no_chinese_glyphs() {
        let mut fonts = egui::epaint::text::Fonts::new(
            egui::epaint::text::TextOptions::default(),
            egui::FontDefinitions::default(),
        );
        let font_id = egui::FontId::new(14.0, egui::FontFamily::Proportional);
        assert!(
            !fonts.has_glyphs(&font_id, "服务"),
            "if egui ever ships CJK glyphs the font workaround can be dropped"
        );
    }

    #[test]
    fn the_bundled_faces_stay_in_front_and_the_cjk_face_comes_last() {
        let Some((fonts, name)) = definitions_with_cjk() else { return };
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            let list = &fonts.families[&family];
            assert!(list.len() >= 2, "the bundled face must stay in front");
            assert_eq!(list.last(), Some(&name), "the CJK face goes last");
            assert!(fonts.font_data.contains_key(&name));
        }
    }
}
