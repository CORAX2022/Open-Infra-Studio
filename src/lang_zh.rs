//! Chinese interface text, keyed by the English text.
//!
//! The interface is written in Dutch and English side by side: every label is
//! `tr("Nederlands", "English")`. Adding a third language at all 1,500 call
//! sites would mean touching every file, so Chinese is layered on instead:
//! [`Lang::Zh`](crate::lang::Lang::Zh) looks the English text up in this table
//! and falls back to English when a line has not been translated yet. Missing
//! entries therefore degrade to English rather than to Dutch or to nothing.
//!
//! The table lives in `assets/lang/zh.tsv`: one `English<TAB>中文` pair per
//! line, `#` starts a comment. Keys are matched exactly, including trailing
//! punctuation, so a line only applies to the string it was written for.
//!
//! Adding a translation:
//! 1. take the English half of a `tr("…", "…")` call verbatim,
//! 2. add `English<TAB>中文` to the TSV (keep the file sorted by key),
//! 3. rebuild — no call site changes.
//!
//! `cargo test` checks the file parses, has no duplicate keys and no tabs in
//! either column, and that every key actually occurs in the source.

use std::collections::HashMap;
use std::sync::OnceLock;

const TABLE: &str = include_str!("../assets/lang/zh.tsv");

fn map() -> &'static HashMap<&'static str, &'static str> {
    static M: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    M.get_or_init(|| {
        let mut m = HashMap::new();
        for line in TABLE.lines() {
            let line = line.trim_end_matches('\r');
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((en, zh)) = line.split_once('\t') else { continue };
            let (en, zh) = (en.trim_end(), zh.trim());
            if en.is_empty() || zh.is_empty() {
                continue;
            }
            m.insert(en, zh);
        }
        m
    })
}

/// The Chinese text for an English interface string, if it has been translated.
pub fn lookup(en: &str) -> Option<&'static str> {
    map().get(en).copied()
}

/// How many strings the table carries.
pub fn len() -> usize {
    map().len()
}

/// Every key in the table, for the coverage check in the test suite.
pub fn keys() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = map().keys().copied().collect();
    v.sort_unstable();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_parses_and_is_not_empty() {
        assert!(len() > 0, "zh.tsv is empty");
        // Every raw line must be a comment, blank, or a `key<TAB>value` pair.
        for (i, line) in TABLE.lines().enumerate() {
            let line = line.trim_end_matches('\r');
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split('\t').collect();
            assert_eq!(parts.len(), 2, "line {} is not `en<TAB>zh`: {line:?}", i + 1);
            assert!(!parts[0].trim().is_empty(), "line {} has an empty key", i + 1);
            assert!(!parts[1].trim().is_empty(), "line {} has an empty value", i + 1);
        }
    }

    #[test]
    fn keys_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for line in TABLE.lines() {
            let line = line.trim_end_matches('\r');
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let en = line.split('\t').next().unwrap().trim_end();
            assert!(seen.insert(en), "duplicate key in zh.tsv: {en:?}");
        }
    }

    #[test]
    fn lookup_is_exact_and_falls_back_to_none() {
        // A known line from the table.
        assert_eq!(lookup("Language"), Some("语言"));
        // Unknown strings return None so `tr` can fall back to English.
        assert_eq!(lookup("this string is not in the table"), None);
        // Matching is exact: case and punctuation matter.
        assert_eq!(lookup("language"), None);
    }
}
