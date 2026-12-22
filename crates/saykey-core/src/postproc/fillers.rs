//! Filler-word removal and stutter collapse, keeping sentence marks and first-word capitals.

use super::tokens::{Token, capitalize, ends_sentence, render, split_punct, starts_upper, tokenize};

const EN: &[&str] = &["um", "umm", "uh", "uhm", "er", "erm", "hmm"];
const DE: &[&str] = &["äh", "ähm", "öhm", "ähh"];
const FA: &[&str] = &["اِم", "اوم", "اِ", "اممم"];

pub(super) fn fillers_for(lang: &str) -> &'static [&'static str] {
    match lang.split(['-', '_']).next().unwrap_or(lang) {
        "en" => EN,
        "de" => DE,
        "fa" => FA,
        _ => &[],
    }
}

pub(super) fn is_filler(list: &[&str], word: &str) -> bool {
    let (core, _) = split_punct(word);
    !core.is_empty()
        && list
            .iter()
            .any(|f| f.eq_ignore_ascii_case(core) || core.to_lowercase() == *f)
}

/// Moves a removed token's sentence mark (and line breaks) onto the previous token.
fn carry_over(prev: &mut Token, removed: &Token) {
    let (_, punct) = split_punct(&removed.word);
    if let Some(mark) = punct.chars().find(|c| ends_sentence(&c.to_string())) {
        let trimmed = prev.word.trim_end_matches([',', ';', '،', '؛']).to_string();
        prev.word = if ends_sentence(&trimmed) {
            trimmed
        } else {
            format!("{trimmed}{mark}")
        };
    }
    if removed.space.contains('\n') {
        prev.space.clone_from(&removed.space);
    }
}

pub fn remove_fillers(text: &str, lang: &str) -> String {
    let list = fillers_for(lang);
    if list.is_empty() {
        return text.to_string();
    }
    let mut out: Vec<Token> = Vec::new();
    let mut capitalize_next = false;
    for tok in tokenize(text) {
        if is_filler(list, &tok.word) {
            let at_sentence_start = out.last().is_none_or(|t| ends_sentence(&t.word));
            capitalize_next |= at_sentence_start && starts_upper(&tok.word);
            if let Some(prev) = out.last_mut() {
                carry_over(prev, &tok);
            }
            continue;
        }
        let word = if capitalize_next {
            capitalize(&tok.word)
        } else {
            tok.word
        };
        capitalize_next = false;
        out.push(Token {
            word,
            space: tok.space,
        });
    }
    render(&out)
}

/// "the the cat" → "the cat". Only exact, punctuation-free repeats are collapsed.
pub fn collapse_stutter(text: &str) -> String {
    let tokens = tokenize(text);
    let mut out: Vec<Token> = Vec::new();
    for tok in tokens {
        let repeat = out.last().is_some_and(|prev| {
            let (core, punct) = split_punct(&prev.word);
            punct.is_empty()
                && !core.is_empty()
                && core.to_lowercase() == split_punct(&tok.word).0.to_lowercase()
        });
        if repeat {
            let prev = out.pop().expect("checked above");
            let word = if starts_upper(&prev.word) {
                capitalize(&tok.word)
            } else {
                tok.word
            };
            out.push(Token {
                word,
                space: tok.space,
            });
        } else {
            out.push(tok);
        }
    }
    render(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_fillers() {
        assert_eq!(remove_fillers("Um, the cat sat.", "en"), "The cat sat.");
        assert_eq!(remove_fillers("I mean, uh, the cat", "en"), "I mean, the cat");
        assert_eq!(remove_fillers("the cat, um.", "en"), "the cat.");
        assert_eq!(remove_fillers("Yes. Uh, sure", "en"), "Yes. Sure");
        assert_eq!(remove_fillers("umbrella hmm", "en"), "umbrella");
        assert_eq!(
            remove_fillers("line one um\nline two", "en"),
            "line one\nline two"
        );
    }

    #[test]
    fn other_languages() {
        assert_eq!(remove_fillers("Äh, ich weiß nicht", "de"), "Ich weiß nicht");
        assert_eq!(remove_fillers("من اوم فکر می‌کنم", "fa"), "من فکر می‌کنم");
        assert_eq!(remove_fillers("um je", "fr"), "um je");
    }

    #[test]
    fn stutter() {
        assert_eq!(collapse_stutter("the the cat"), "the cat");
        assert_eq!(collapse_stutter("I I I think"), "I think");
        assert_eq!(collapse_stutter("The the cat"), "The cat");
        assert_eq!(collapse_stutter("yes, yes"), "yes, yes");
    }
}
