//! User dictionary: whole-word replacements, longest match first, applied last so the user wins.

use crate::settings::schema::DictionaryEntry;

struct Rule<'a> {
    from: Vec<char>,
    from_lower: Vec<char>,
    to: &'a str,
    case_sensitive: bool,
}

fn applies(entry: &DictionaryEntry, lang: &str) -> bool {
    entry.lang.as_deref().is_none_or(|l| l == lang) && !entry.from.is_empty()
}

fn rules<'a>(entries: &'a [DictionaryEntry], lang: &str) -> Vec<Rule<'a>> {
    let mut rules: Vec<Rule<'a>> = entries
        .iter()
        .filter(|e| applies(e, lang))
        .map(|e| Rule {
            from: e.from.chars().collect(),
            from_lower: e.from.to_lowercase().chars().collect(),
            to: &e.to,
            case_sensitive: e.case_sensitive,
        })
        .collect();
    rules.sort_by_key(|r| std::cmp::Reverse(r.from.len()));
    rules
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '\u{200c}' || c == '_'
}

fn matches_at(text: &[char], lower: &[char], i: usize, rule: &Rule) -> bool {
    let n = rule.from.len();
    if i + n > text.len() {
        return false;
    }
    let hit = if rule.case_sensitive {
        text[i..i + n] == rule.from[..]
    } else {
        lower[i..i + n] == rule.from_lower[..]
    };
    let starts_word = rule.from.first().is_some_and(|c| is_word_char(*c));
    let ends_word = rule.from.last().is_some_and(|c| is_word_char(*c));
    let left_ok = !starts_word || i == 0 || !is_word_char(text[i - 1]);
    let right_ok = !ends_word || text.get(i + n).is_none_or(|c| !is_word_char(*c));
    hit && left_ok && right_ok
}

/// Lower-cases char by char so indexes line up with the original.
fn lower_chars(text: &[char]) -> Vec<char> {
    text.iter()
        .map(|c| c.to_lowercase().next().unwrap_or(*c))
        .collect()
}

pub fn apply_dictionary(text: &str, entries: &[DictionaryEntry], lang: &str) -> String {
    let rules = rules(entries, lang);
    if rules.is_empty() {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let lower = lower_chars(&chars);
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if let Some(rule) = rules.iter().find(|r| matches_at(&chars, &lower, i, r)) {
            out.push_str(rule.to);
            i += rule.from.len();
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(from: &str, to: &str, lang: Option<&str>, case_sensitive: bool) -> DictionaryEntry {
        DictionaryEntry {
            id: from.into(),
            from: from.into(),
            to: to.into(),
            lang: lang.map(Into::into),
            case_sensitive,
        }
    }

    #[test]
    fn whole_words_longest_first() {
        let d = [
            e("type script", "TypeScript", None, false),
            e("type", "kind", None, false),
        ];
        assert_eq!(
            apply_dictionary("Type script and type and types", &d, "en"),
            "TypeScript and kind and types"
        );
    }

    #[test]
    fn language_and_case() {
        let d = [
            e("saykey", "Saykey", Some("en"), true),
            e("سی کی", "Saykey", Some("fa"), false),
        ];
        assert_eq!(apply_dictionary("saykey SAYKEY", &d, "en"), "Saykey SAYKEY");
        assert_eq!(apply_dictionary("saykey", &d, "de"), "saykey");
        assert_eq!(apply_dictionary("با سی کی بنویس", &d, "fa"), "با Saykey بنویس");
    }

    #[test]
    fn replacements_are_not_reprocessed() {
        let d = [e("a", "b", None, false), e("b", "c", None, false)];
        assert_eq!(apply_dictionary("a b", &d, "en"), "b c");
    }
}
