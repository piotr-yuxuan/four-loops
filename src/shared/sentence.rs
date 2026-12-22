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

/// The first sentence of a text, as a clause without its full stop. It ends at the first full stop, question mark or
/// exclamation mark that a space or the end follows.
pub fn first(text: &str) -> String {
    let mut words = Vec::new();
    for word in text.split_whitespace() {
        words.push(word);
        if word.ends_with(['.', '?', '!']) {
            break;
        }
    }
    let sentence = clause(&words.join(" "));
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
}
