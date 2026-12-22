//! Words to text.

use unicode_normalization::UnicodeNormalization;

use crate::asr::events::Word;

/// Joins words with single spaces, except words marked `join` (clitics, punctuation, CJK pieces).
pub fn join_words(words: &[Word]) -> String {
    let mut out = String::new();
    for w in words {
        if !out.is_empty() && !w.join && !out.ends_with(char::is_whitespace) {
            out.push(' ');
        }
        out.push_str(&w.text);
    }
    out
}

/// The text of `words` in Unicode NFC.
pub fn assemble(words: &[Word]) -> String {
    join_words(words).trim().nfc().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_respects_join_flag() {
        let words = [
            Word::new("کتاب", false),
            Word::new("\u{200c}ها", true),
            Word::new("،", true),
        ];
        assert_eq!(assemble(&words), "کتاب\u{200c}ها،");
        assert_eq!(assemble(&[Word::new("e\u{301}t\u{e9}", false)]), "été");
    }
}
