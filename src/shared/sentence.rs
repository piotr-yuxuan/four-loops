//! Sentences, cut from a text that a person wrote.

/// The first sentence of a text, on one line, as a clause that goes on after a colon: its first letter in
/// lower case, unless its first word holds another capital, and without its full stop. It ends at the first
/// full stop, question mark or exclamation mark that a space or the end follows.
pub fn first(text: &str) -> String {
    let mut words = Vec::new();
    for word in text.split_whitespace() {
        words.push(word);
        if word.ends_with(['.', '?', '!']) {
            break;
        }
    }
    let sentence = words.join(" ");
    let sentence = sentence.strip_suffix('.').unwrap_or(&sentence);
    let mut letters = sentence.chars();
    match letters.next() {
        Some(first) if !words[0].chars().skip(1).any(char::is_uppercase) => {
            first.to_lowercase().chain(letters).collect()
        }
        _ => sentence.to_owned(),
    }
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
