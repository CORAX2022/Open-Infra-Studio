//! Interface language: Dutch, English or Chinese.
//!
//! Open Infra started as a Dutch tool; it is used worldwide, so new parts of
//! the interface come in both languages. The choice is `language` in
//! `<config>/OpenCADStudio/open-infra/settings.json` ("nl", "en" or "zh");
//! without it the system locale decides (`nl*` → Dutch, `zh*` → Chinese,
//! anything else → English).
//!
//! Chinese is a third choice on top of the existing two-language call sites:
//! `tr(nl, en)` looks the English half up in [`crate::lang_zh`] and falls back
//! to English when a line has no translation yet.
//! In the OpenAEC SuperCloud the user's language there (`OPENAEC_TAAL`)
//! comes first.

use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Nl,
    En,
    Zh,
}

fn from_settings() -> Option<Lang> {
    let text = std::fs::read_to_string(crate::settings::path()).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    parse(v.get("language")?.as_str()?)
}

fn parse(code: &str) -> Option<Lang> {
    let c = code.trim().to_ascii_lowercase();
    if c.starts_with("nl") {
        Some(Lang::Nl)
    } else if c.starts_with("zh") || c.starts_with("cn") {
        Some(Lang::Zh)
    } else if c.starts_with("en") {
        Some(Lang::En)
    } else {
        None
    }
}

fn from_locale() -> Lang {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        if let Ok(v) = std::env::var(var) {
            if !v.is_empty() {
                return parse(&v).unwrap_or(Lang::En);
            }
        }
    }
    // Windows has no LANG; its user locale name sits in the registry, which a
    // plugin should not read. English is the safe default there.
    Lang::En
}

/// The SuperCloud's language (nl, en, de, fr, es, tr): Dutch or else English.
fn from_supercloud() -> Option<Lang> {
    let v = std::env::var("OPENAEC_TAAL").ok().filter(|v| !v.trim().is_empty())?;
    Some(parse(&v).unwrap_or(Lang::En))
}

/// Open CAD Studio's interface language; `None` for "system" or unknown.
fn from_host() -> Option<Option<Lang>> {
    let path = crate::gis::servers::config_dir().parent()?.join("settings.json");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    let code = v.get("language")?.as_str()?;
    Some(if code.eq_ignore_ascii_case("system") { None } else { Some(parse(code).unwrap_or(Lang::En)) })
}

/// The interface language, decided once per session.
pub fn current() -> Lang {
    static L: OnceLock<Lang> = OnceLock::new();
    *L.get_or_init(resolve)
}

/// The language the next session starts in: [`current`] read afresh, so it
/// shows a choice saved during this session.
pub fn next() -> Lang {
    resolve()
}

fn resolve() -> Lang {
    // Unit tests must not depend on the developer's own settings.json (or on
    // the host's interface language): a session saved as "zh" would otherwise
    // fail every assertion written against the English wording. OPENAEC_TAAL
    // still wins, because the IMRO probes spawn themselves per language.
    #[cfg(test)]
    {
        return from_supercloud().unwrap_or(Lang::En);
    }
    #[allow(unreachable_code)]
    from_supercloud().or_else(from_settings).or_else(|| from_host().flatten()).unwrap_or_else(from_locale)
}

/// Store the language for the next session (the ribbon is built at load).
pub fn save(lang: Lang) -> Result<(), String> {
    crate::settings::update(&crate::settings::path(), |settings| {
        let code = match lang {
            Lang::Nl => "nl",
            Lang::En => "en",
            Lang::Zh => "zh",
        };
        settings.insert("language".into(), code.into());
    })
}

/// Compatibility check for the application's regional ribbon profile.
/// The drawing's project region is selected separately in the workbench.
pub fn dutch() -> bool {
    crate::localisation::current() == crate::localisation::Region::Netherlands
}

/// Compatibility entry point; new interfaces select an explicit regional profile.
pub fn save_dutch(on: bool) -> Result<(), String> {
    crate::localisation::save(if on {crate::localisation::Region::Netherlands} else {crate::localisation::Region::International})
}

/// Pick the text for the current language.
pub fn tr<'a>(nl: &'a str, en: &'a str) -> &'a str {
    match current() {
        Lang::Nl => nl,
        Lang::En => en,
        Lang::Zh => crate::lang_zh::lookup(en).unwrap_or(en),
    }
}

/// Format a message using the same language choice as `tr`.
macro_rules! tr_format {
    ($nl:literal, $en:literal $(, $args:expr)* $(,)?) => {
        match $crate::lang::current() {
            $crate::lang::Lang::Nl => format!($nl $(, $args)*),
            // Formatted messages keep their English wording until a translated
            // template exists; the alternative is a runtime formatter, which
            // std does not offer. Static labels do go through `tr` and are
            // translated in `lang_zh`.
            $crate::lang::Lang::En | $crate::lang::Lang::Zh => format!($en $(, $args)*),
        }
    };
}

/// Like [`tr_format`], but with a template written for Chinese too.
///
/// Only use this where the word order really differs — a sentence that puts
/// the number before the noun, or a location before the verb. Static labels
/// keep going through `tr`, and messages whose Chinese is a literal copy of
/// the English keep going through `tr_format`.
///
/// Positional arguments only: the pattern takes `$args:expr`, so a named
/// argument such as `scale = 1` does not match and the templates would report
/// "unused formatting arguments". Number the placeholders (`{0}`, `{1}`).
macro_rules! tr_fmt {
    ($nl:literal, $en:literal, $zh:literal $(, $args:expr)* $(,)?) => {
        match $crate::lang::current() {
            $crate::lang::Lang::Nl => format!($nl $(, $args)*),
            $crate::lang::Lang::Zh => format!($zh $(, $args)*),
            $crate::lang::Lang::En => format!($en $(, $args)*),
        }
    };
}

pub(crate) use tr_fmt;
pub(crate) use tr_format;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chinese_template_is_picked_when_the_ui_is_chinese() {
        let expected = match current() {
            Lang::Zh => "中文 3",
            Lang::Nl => "nl 3",
            Lang::En => "en 3",
        };
        assert_eq!(tr_fmt!("nl {}", "en {}", "中文 {}", 3), expected);
    }

    #[test]
    fn codes() {
        assert_eq!(parse("nl_NL.UTF-8"), Some(Lang::Nl));
        assert_eq!(parse("EN"), Some(Lang::En));
        assert_eq!(parse("de_DE"), None);
        assert_eq!(parse("zh_CN.UTF-8"), Some(Lang::Zh));
        assert_eq!(parse("CN"), Some(Lang::Zh));
        assert_eq!(parse("zh"), Some(Lang::Zh));
    }
}
