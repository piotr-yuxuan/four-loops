// SPDX-License-Identifier: EUPL-1.2
//! Sentences, cut from a text that a person wrote.

/// A text on one line, each run of spaces and ends of lines one space.
pub fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A text on one line, as a clause that goes on after a colon: its first letter in lower case, unless its first
/// word holds another capital.
pub fn clause(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let text = words.join(" ");
    let mut letters = text.chars();
    match letters.next() {
        Some(first) if !words[0].chars().skip(1).any(char::is_uppercase) => {
            first.to_lowercase().chain(letters).collect()
        }
        _ => text,
    }
}

/// Whether a word ends a sentence: by a full stop, a question mark or an exclamation mark, but for that of `e.g.` or
/// `i.e.`.
pub fn ends(word: &str) -> bool {
    word.ends_with(['.', '?', '!']) && !word.ends_with("e.g.") && !word.ends_with("i.e.")
}

/// The first sentence of a text and what follows it, each on one line.
pub fn cut(text: &str) -> (String, String) {
    let words: Vec<&str> = text.split_whitespace().collect();
    let last = words.iter().position(|word| ends(word));
    let (first, rest) = words.split_at(last.map_or(words.len(), |last| last + 1));
    (first.join(" "), rest.join(" "))
}

/// The first sentence of a text, as a clause without its full stop.
pub fn first(text: &str) -> String {
    let sentence = clause(&cut(text).0);
    sentence.strip_suffix('.').unwrap_or(&sentence).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_sentence_is_a_clause_on_one_line() {
        for (text, sentence) in [
            ("Carry out a piece\nof work. Then rest.", "carry out a piece of work"),
            ("Read `CONCEPT.md` whole", "read `CONCEPT.md` whole"),
            ("SQL names it.", "SQL names it"),
            ("Is it done? It is.", "is it done?"),
            ("", ""),
        ] {
            assert_eq!(first(text), sentence, "{text}");
        }
    }

    #[test]
    fn a_text_is_cut_after_its_first_sentence() {
        for (text, first, rest) in [
            ("It waits.  Ada\nis told. She reads.", "It waits.", "Ada is told. She reads."),
            ("Version 1.2 is\nread", "Version 1.2 is read", ""),
            ("Does it wait? No.", "Does it wait?", "No."),
            ("It is told (e.g. by a line). It reads.", "It is told (e.g. by a line).", "It reads."),
            ("It waits, i.e. sleeps. It wakes.", "It waits, i.e. sleeps.", "It wakes."),
            ("", "", ""),
        ] {
            assert_eq!(cut(text), (first.to_owned(), rest.to_owned()), "{text}");
        }
    }
}
