//! Whitespace-preserving tokenization shared by the post-processing steps.

/// A word and the whitespace that follows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub word: String,
    pub space: String,
}

const TRAILING_PUNCT: &[char] = &[',', '.', ';', ':', '!', '?', '…', '،', '؛', '؟'];
pub const SENTENCE_END: &[char] = &['.', '!', '?', '…', '؟'];

pub fn tokenize(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let word_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (word, after) = rest.split_at(word_end);
        let space_end = after.find(|c: char| !c.is_whitespace()).unwrap_or(after.len());
        let (space, next) = after.split_at(space_end);
        tokens.push(Token {
            word: word.to_string(),
            space: space.to_string(),
        });
        rest = next;
    }
    tokens
}

pub fn render(tokens: &[Token]) -> String {
    let text: String = tokens
        .iter()
        .flat_map(|t| [t.word.as_str(), t.space.as_str()])
        .collect();
    text.trim_end().to_string()
}

/// The word without trailing punctuation, and that punctuation.
pub fn split_punct(word: &str) -> (&str, &str) {
    let core = word.trim_end_matches(TRAILING_PUNCT);
    (core, &word[core.len()..])
}

pub fn ends_sentence(word: &str) -> bool {
    word.ends_with(SENTENCE_END)
}

pub fn starts_upper(word: &str) -> bool {
    word.chars().next().is_some_and(char::is_uppercase)
}

pub fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_newlines() {
        let t = tokenize("Hello,  world.\nNext");
        assert_eq!(t.len(), 3);
        assert_eq!(t[1].space, "\n");
        assert_eq!(render(&t), "Hello,  world.\nNext");
        assert_eq!(split_punct("world.."), ("world", ".."));
    }
}
