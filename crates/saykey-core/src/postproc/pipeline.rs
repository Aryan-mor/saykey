//! The post-processing pipeline, in its fixed order.

use super::assemble::assemble;
use super::commands::delete_sentences;
use super::dictionary::apply_dictionary;
use super::fa_normalize::{FaOptions, normalize_fa};
use super::fillers::{collapse_stutter, remove_fillers};
use crate::asr::events::Word;
use crate::settings::schema::{DictionaryEntry, TextSettings, VoiceCommands};

/// Words of one utterance to the text that gets inserted.
pub fn process(
    words: &[Word],
    lang: &str,
    text: &TextSettings,
    commands: &VoiceCommands,
    dictionary: &[DictionaryEntry],
) -> String {
    let mut s = delete_sentences(&assemble(words), &commands.delete_sentence, lang);
    if lang == "fa" && text.fa_normalize {
        let opts = FaOptions {
            zwnj: text.fa_zwnj,
            punctuation: text.fa_punctuation,
            digits: text.fa_digits,
        };
        s = normalize_fa(&s, opts);
    }
    if text.fillers {
        s = remove_fillers(&s, lang);
    }
    if text.stutter_collapse {
        s = collapse_stutter(&s);
    }
    s = apply_dictionary(&s, dictionary, lang);
    if text.trailing_space && !s.is_empty() && !s.ends_with(char::is_whitespace) {
        s.push(' ');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(s: &str) -> Vec<Word> {
        s.split(' ').map(|w| Word::new(w, false)).collect()
    }

    #[test]
    fn english_end_to_end() {
        let dict = [DictionaryEntry {
            id: "1".into(),
            from: "saykey".into(),
            to: "Saykey".into(),
            ..Default::default()
        }];
        let out = process(
            &words("Um, I love saykey."),
            "en",
            &TextSettings::default(),
            &VoiceCommands::default(),
            &dict,
        );
        assert_eq!(out, "I love Saykey. ");
    }

    #[test]
    fn persian_end_to_end() {
        let out = process(
            &words("كتاب ها را می خوانم ?"),
            "fa",
            &TextSettings::default(),
            &VoiceCommands::default(),
            &[],
        );
        assert_eq!(out, "کتاب\u{200c}ها را می\u{200c}خوانم؟ ");
    }

    #[test]
    fn empty_stays_empty() {
        let out = process(
            &[],
            "en",
            &TextSettings::default(),
            &VoiceCommands::default(),
            &[],
        );
        assert_eq!(out, "");
    }

    #[test]
    fn a_command_is_found_before_repeated_words_are_collapsed() {
        let text = TextSettings {
            stutter_collapse: true,
            ..TextSettings::default()
        };
        let commands = VoiceCommands {
            delete_sentence: vec!["no no".into()],
            ..VoiceCommands::default()
        };
        let out = process(&words("One. Two no no three."), "en", &text, &commands, &[]);
        assert_eq!(out, "One. Three. ");
    }
}
