//! Per-language UI catalogs for BUA Dive.
//!
//! One language is one sorted table of `(English source, translation)` pairs plus a typography
//! profile. The English source doubles as the key: [`crate::i18n::tr`] looks the source up in the
//! selected language's catalog and falls back to English when an entry is missing, so a catalog
//! can ship partially translated and a copy tweak never breaks a build.
//!
//! Adding a language:
//! 1. add a `UiLanguage` variant in `buadive-core` (`config.rs`),
//! 2. add `locales/<code>.rs` with a sorted `ENTRIES` table,
//! 3. point [`of`] at it.
//!
//! That's it — no lookup arm, message builder or formatter needs to learn the language.

pub mod bn;
pub mod zh_cn;

use buadive_core::UiLanguage;

/// How the active language shapes text: Latin copy gets the tight Inter tracking, while CJK and
/// Bengali read better with the weight trimmed and no negative tracking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Typography {
    Latin,
    Script,
}

pub struct Locale {
    /// `(English source, translation)` sorted by the English source. Entries whose English source
    /// has `{placeholders}` keep the same placeholders in the translation (it may drop one, e.g.
    /// a plural suffix, but never invent a new one).
    pub entries: &'static [(&'static str, &'static str)],
    pub typography: Typography,
}

impl Locale {
    /// The translation of `key`, or `None` when this catalog has no entry for it.
    pub fn translation(&self, key: &str) -> Option<&'static str> {
        self.entries
            .binary_search_by(|(source, _)| (*source).cmp(key))
            .ok()
            .map(|index| self.entries[index].1)
    }
}

static ENGLISH: Locale = Locale {
    entries: &[],
    typography: Typography::Latin,
};
static CHINESE_SIMPLIFIED: Locale = Locale {
    entries: zh_cn::ENTRIES,
    typography: Typography::Script,
};
static BENGALI: Locale = Locale {
    entries: bn::ENTRIES,
    typography: Typography::Script,
};

/// The catalog for a selected UI language. English has no table: its source strings are already
/// the copy.
pub fn of(lang: UiLanguage) -> &'static Locale {
    match lang {
        UiLanguage::English => &ENGLISH,
        UiLanguage::ChineseSimplified => &CHINESE_SIMPLIFIED,
        UiLanguage::Bengali => &BENGALI,
    }
}

/// Replaces `{name}` in `template` with the matching value from `args`. Unknown placeholders are
/// left untouched so a missing argument shows up in a screenshot instead of disappearing.
pub fn interpolate(template: &str, args: &[(&str, &str)]) -> String {
    if !template.contains('{') {
        return template.to_string();
    }
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}').map(|offset| open + offset) else {
            break;
        };
        out.push_str(&rest[..open]);
        let name = &rest[open + 1..close];
        match args.iter().find(|(key, _)| *key == name) {
            Some((_, value)) => out.push_str(value),
            None => out.push_str(&rest[open..=close]),
        }
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every `{placeholder}` in a template, in order.
    fn placeholders(template: &str) -> Vec<&str> {
        let mut names = Vec::new();
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            let Some(close) = rest[open..].find('}').map(|offset| open + offset) else {
                break;
            };
            names.push(&rest[open + 1..close]);
            rest = &rest[close + 1..];
        }
        names
    }

    #[test]
    fn catalogs_are_sorted_and_unique() {
        for (name, entries) in [("zh_cn", zh_cn::ENTRIES), ("bn", bn::ENTRIES)] {
            for pair in entries.windows(2) {
                assert!(
                    pair[0].0 < pair[1].0,
                    "{name}: entries out of order: {:?} before {:?}",
                    pair[0].0,
                    pair[1].0
                );
            }
            for (source, translation) in entries {
                assert!(!source.is_empty(), "{name}: empty source key");
                assert!(
                    !translation.is_empty(),
                    "{name}: empty translation for {source:?}"
                );
                assert!(
                    !translation.contains('\u{FFFD}'),
                    "{name}: replacement character in translation for {source:?}"
                );
            }
        }
    }

    #[test]
    fn catalogs_cover_the_same_english_keys() {
        let zh: Vec<&str> = zh_cn::ENTRIES.iter().map(|(source, _)| *source).collect();
        let bn: Vec<&str> = bn::ENTRIES.iter().map(|(source, _)| *source).collect();
        let missing_from_bn: Vec<_> = zh.iter().filter(|key| !bn.contains(key)).collect();
        let missing_from_zh: Vec<_> = bn.iter().filter(|key| !zh.contains(key)).collect();
        assert!(
            missing_from_bn.is_empty(),
            "bn is missing zh keys: {missing_from_bn:?}"
        );
        assert!(
            missing_from_zh.is_empty(),
            "zh is missing bn keys: {missing_from_zh:?}"
        );
    }

    #[test]
    fn translations_only_use_placeholders_from_the_english_source() {
        for (name, entries) in [("zh_cn", zh_cn::ENTRIES), ("bn", bn::ENTRIES)] {
            for (source, translation) in entries {
                let source = placeholders(source);
                for name_in_translation in placeholders(translation) {
                    assert!(
                        source.contains(&name_in_translation),
                        "{name}: {translation:?} uses {{{name_in_translation}}} but the English source {source:?} does not"
                    );
                }
            }
        }
    }

    #[test]
    fn interpolate_replaces_known_and_keeps_unknown_placeholders() {
        assert_eq!(
            interpolate("{count} commands", &[("count", "3")]),
            "3 commands"
        );
        assert_eq!(
            interpolate("Step {step} · {tag}", &[("step", "2"), ("tag", "Click")]),
            "Step 2 · Click"
        );
        assert_eq!(interpolate("No braces here", &[]), "No braces here");
        assert_eq!(
            interpolate("{unknown} stays", &[("other", "x")]),
            "{unknown} stays"
        );
    }
}
