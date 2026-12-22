//! Spoken commands: phrases the user chose to delete the last sentence or cancel the recording.

use unicode_normalization::UnicodeNormalization;

use super::fa_normalize::map_chars;
use super::fillers::{fillers_for, is_filler};
use super::tokens::{Token, capitalize, ends_sentence, render, starts_upper, tokenize};

/// What is compared: letters and digits only, so spacing, half-spaces, case and punctuation do not matter.
pub fn fold(text: &str) -> String {
    let nfc: String = text.nfc().collect();
    map_chars(&nfc, false)
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn fold_all(phrases: &[String]) -> Vec<String> {
    phrases
        .iter()
        .map(|p| fold(p))
        .filter(|p| !p.is_empty())
        .collect()
}

/// How many of the folded words, from the first on, spell exactly `phrase`.
fn phrase_len(words: &[String], phrase: &str) -> Option<usize> {
    if words.first()?.is_empty() {
        return None;
    }
    let mut rest = phrase;
    for (i, word) in words.iter().enumerate() {
        rest = rest.strip_prefix(word.as_str())?;
        if rest.is_empty() {
            return Some(i + 1);
        }
    }
    None
}

/// The length of the longest phrase at the start of `words`, with any detached punctuation after it.
fn command_len(words: &[String], phrases: &[String]) -> Option<usize> {
    let len = phrases.iter().filter_map(|p| phrase_len(words, p)).max()?;
    let punctuation = words[len..].iter().take_while(|w| w.is_empty()).count();
    Some(len + punctuation)
}

fn fold_words(tokens: &[Token]) -> Vec<String> {
    tokens.iter().map(|t| fold(&t.word)).collect()
}

/// Whether one of `phrases` is said anywhere in `text`.
pub fn contains_command(text: &str, phrases: &[String]) -> bool {
    let phrases = fold_all(phrases);
    let words = fold_words(&tokenize(text));
    (0..words.len()).any(|i| command_len(&words[i..], &phrases).is_some())
}

/// Whether one of `phrases` is the last thing said in `text`.
pub fn ends_with_command(text: &str, phrases: &[String]) -> bool {
    let phrases = fold_all(phrases);
    let words = fold_words(&tokenize(text));
    (0..words.len()).any(|i| command_len(&words[i..], &phrases) == Some(words.len() - i))
}

fn closes_sentence(token: &Token) -> bool {
    ends_sentence(&token.word) || token.space.contains('\n')
}

/// Removes the last sentence, finished or not; returns its first word.
fn pop_sentence(tokens: &mut Vec<Token>) -> Option<Token> {
    let before_last = tokens.len().checked_sub(1)?;
    let start = tokens[..before_last]
        .iter()
        .rposition(closes_sentence)
        .map_or(0, |i| i + 1);
    tokens.drain(start..).next()
}

/// Drops the hesitation before a command ("Two. Um, scratch that"), which is not a sentence to delete.
fn pop_fillers(tokens: &mut Vec<Token>, fillers: &[&str]) {
    while tokens.last().is_some_and(|t| is_filler(fillers, &t.word)) {
        tokens.pop();
    }
}

/// Removes every delete command together with the sentence said before it.
pub fn delete_sentences(text: &str, phrases: &[String], lang: &str) -> String {
    if !contains_command(text, phrases) {
        return text.to_string();
    }
    let phrases = fold_all(phrases);
    let tokens = tokenize(text);
    let words = fold_words(&tokens);
    let fillers = fillers_for(lang);
    let mut out: Vec<Token> = Vec::new();
    let mut capitalize_next = false;
    let mut i = 0;
    while i < tokens.len() {
        if let Some(len) = command_len(&words[i..], &phrases) {
            pop_fillers(&mut out, fillers);
            let removed = pop_sentence(&mut out);
            capitalize_next |= starts_upper(&removed.as_ref().unwrap_or(&tokens[i]).word);
            i += len;
            continue;
        }
        let mut token = tokens[i].clone();
        if capitalize_next {
            token.word = capitalize(&token.word);
            capitalize_next = false;
        }
        out.push(token);
        i += 1;
    }
    render(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phrases(list: &[&str]) -> Vec<String> {
        list.iter().map(|p| (*p).to_string()).collect()
    }

    fn delete(text: &str) -> String {
        delete_sentences(text, &phrases(&["scratch that", "پاک کن"]), "en")
    }

    #[test]
    fn deletes_the_sentence_before_the_command() {
        assert_eq!(
            delete("It is on Monday. Invite the team. Scratch that! Invite the designers."),
            "It is on Monday. Invite the designers."
        );
        assert_eq!(delete("One. Two. Scratch that."), "One.");
    }

    #[test]
    fn deletes_an_unfinished_sentence() {
        assert_eq!(
            delete("It is on Monday. We invite the team scratch that we invite the designers."),
            "It is on Monday. We invite the designers."
        );
        assert_eq!(delete("One. Two, scratch that, three."), "One. Three.");
        assert_eq!(delete("one two scratch that three"), "three");
    }

    #[test]
    fn a_filler_before_the_command_is_not_the_last_sentence() {
        assert_eq!(delete("One. Two. Um, scratch that. Three."), "One. Three.");
        assert_eq!(delete("One. Two, um, scratch that."), "One.");
        assert_eq!(delete("One. Two um. Scratch that."), "One.");
    }

    #[test]
    fn repeated_commands_delete_one_sentence_each() {
        assert_eq!(delete("One. Two. Scratch that. Scratch that. Three."), "Three.");
        assert_eq!(delete("One. Two. Scratch that. Three. Scratch that."), "One.");
    }

    #[test]
    fn nothing_before_the_command() {
        assert_eq!(delete("Scratch that."), "");
        assert_eq!(delete("Scratch that. one"), "One");
    }

    #[test]
    fn line_breaks_separate_sentences() {
        assert_eq!(delete("Title\nBody text scratch that more"), "Title\nMore");
    }

    #[test]
    fn persian_letters_half_spaces_and_marks_do_not_matter() {
        assert_eq!(delete("سلام. خوبی؟ پاك\u{200c}كن. بله."), "سلام. بله.");
    }

    #[test]
    fn only_whole_words_match() {
        let text = "Scratch thatch. Backscratch that.";
        assert_eq!(delete(text), text);
    }

    #[test]
    fn phrases_without_letters_never_match() {
        assert_eq!(
            delete_sentences("One. Two.", &phrases(&["", "..."]), "en"),
            "One. Two."
        );
        assert!(!ends_with_command("One ...", &phrases(&["..."])));
    }

    #[test]
    fn cancel_must_be_said_last() {
        let p = phrases(&["cancel recording"]);
        assert!(ends_with_command("It is on Monday. Cancel recording.", &p));
        assert!(ends_with_command("Cancel recording !", &p));
        assert!(!ends_with_command("You can cancel recording sessions", &p));
        assert!(!ends_with_command("", &p));
    }
}
