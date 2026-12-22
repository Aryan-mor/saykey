//! Persian normalization: Persian letters, zero-width non-joiners, Persian punctuation and digits.
//! The ZWNJ rules are deliberately conservative: they only join forms that are unambiguous.

const ZWNJ: char = '\u{200c}';

#[derive(Clone, Copy, Debug)]
#[allow(clippy::struct_excessive_bools)]
pub struct FaOptions {
    pub zwnj: bool,
    pub punctuation: bool,
    pub digits: bool,
}

/// Verb prefixes written with a ZWNJ before the verb.
const PREFIXES: &[&str] = &["می", "نمی"];
/// Suffixes written with a ZWNJ after the word. `تر` is left out: alone it also means "wet".
const SUFFIXES: &[&str] = &[
    "ها",
    "های",
    "هایی",
    "هایم",
    "هایت",
    "هایش",
    "هایمان",
    "هایتان",
    "هایشان",
    "ترین",
    "ترینِ",
];
/// Punctuation that never takes a space before it.
const NO_SPACE_BEFORE: &[char] = &['،', '؛', '؟', '.', '!', ':', ')', '»', ',', '?', ';'];

pub fn normalize_fa(text: &str, opts: FaOptions) -> String {
    let mut s = map_chars(text, opts.digits);
    if opts.zwnj {
        s = insert_zwnj(&s);
    }
    if opts.punctuation {
        s = persian_punctuation(&s);
    }
    remove_space_before_punct(&s)
}

pub(super) fn map_chars(text: &str, latin_digits: bool) -> String {
    text.chars()
        .filter(|&c| c != '\u{0640}')
        .map(|c| match c {
            'ي' | 'ى' => 'ی',
            'ك' => 'ک',
            '\u{0660}'..='\u{0669}' => shift(c, 0x0660, 0x06F0),
            '0'..='9' if latin_digits => shift(c, '0' as u32, 0x06F0),
            _ => c,
        })
        .collect()
}

fn shift(c: char, from: u32, to: u32) -> char {
    char::from_u32(c as u32 - from + to).unwrap_or(c)
}

fn is_persian_letter(c: char) -> bool {
    matches!(
        c,
        '\u{0621}'..='\u{064A}' | '\u{067E}' | '\u{0686}' | '\u{0698}' | '\u{06A9}' | '\u{06AF}' | '\u{06CC}'
    )
}

fn starts_persian(word: &str) -> bool {
    word.chars().next().is_some_and(is_persian_letter)
}

fn ends_persian(word: &str) -> bool {
    word.chars().last().is_some_and(is_persian_letter)
}

/// Joins `می X` → `می‌X` and `X ها` → `X‌ها` across single spaces.
fn insert_zwnj(text: &str) -> String {
    let words: Vec<&str> = text.split(' ').collect();
    let mut out = String::with_capacity(text.len());
    for (i, w) in words.iter().enumerate() {
        if i > 0 {
            let prev = words[i - 1];
            let join_prefix = PREFIXES.contains(&prev) && starts_persian(w);
            let join_suffix = SUFFIXES.contains(w) && ends_persian(prev) && prev.chars().count() >= 2;
            out.push(if join_prefix || join_suffix { ZWNJ } else { ' ' });
        }
        out.push_str(w);
    }
    out
}

fn persian_punctuation(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    chars
        .iter()
        .enumerate()
        .map(|(i, &c)| match c {
            '?' => '؟',
            ';' => '؛',
            ',' if !between_digits(&chars, i) => '،',
            _ => c,
        })
        .collect()
}

fn between_digits(chars: &[char], i: usize) -> bool {
    let digit = |c: Option<&char>| c.is_some_and(|c| c.is_numeric());
    i > 0 && digit(chars.get(i - 1)) && digit(chars.get(i + 1))
}

fn remove_space_before_punct(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if NO_SPACE_BEFORE.contains(&c) {
            while out.ends_with(' ') {
                out.pop();
            }
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: FaOptions = FaOptions {
        zwnj: true,
        punctuation: true,
        digits: false,
    };

    fn n(s: &str) -> String {
        normalize_fa(s, ALL)
    }

    #[test]
    fn arabic_letters_become_persian() {
        assert_eq!(n("كتاب علي"), "کتاب علی");
        assert_eq!(n("مـــن"), "من");
        assert_eq!(n("٣ نفر"), "۳ نفر");
    }

    #[test]
    fn zwnj_after_verb_prefix() {
        assert_eq!(n("من می روم"), "من می\u{200c}روم");
        assert_eq!(n("نمی دانم"), "نمی\u{200c}دانم");
        assert_eq!(n("می"), "می");
        assert_eq!(n("می 5"), "می 5");
    }

    #[test]
    fn zwnj_before_plural_and_superlative() {
        assert_eq!(n("کتاب ها"), "کتاب\u{200c}ها");
        assert_eq!(n("کتاب های من"), "کتاب\u{200c}های من");
        assert_eq!(n("بزرگ ترین"), "بزرگ\u{200c}ترین");
        assert_eq!(n("لباس تر"), "لباس تر");
        assert_eq!(n("ها ها"), "ها\u{200c}ها");
        assert_eq!(n("و ها"), "و ها");
    }

    #[test]
    fn punctuation_and_spacing() {
        assert_eq!(n("چطوری ?"), "چطوری؟");
        assert_eq!(n("سلام , خوبی"), "سلام، خوبی");
        assert_eq!(n("1,000 تومان"), "1,000 تومان");
        assert_eq!(n("الف ; ب"), "الف؛ ب");
    }

    #[test]
    fn options_are_respected() {
        let none = FaOptions {
            zwnj: false,
            punctuation: false,
            digits: false,
        };
        assert_eq!(normalize_fa("می روم ?", none), "می روم?");
        let digits = FaOptions { digits: true, ..none };
        assert_eq!(normalize_fa("2026", digits), "۲۰۲۶");
    }
}
