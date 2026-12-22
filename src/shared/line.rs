//! Lines that a person types: a short answer, then words of their own if they like.

/// The words after an answer, none when there are none, when a line begins with that answer, whole and in
/// any case. A space or a mark of punctuation ends it, but an apostrophe or a hyphen is part of a word:
/// `no-one` does not begin with `no`.
pub fn after(answer: &str, line: &str) -> Option<Option<String>> {
    let (begun, rest) = line.trim().split_at_checked(answer.len())?;
    let goes_on = rest.starts_with(|c: char| c.is_alphanumeric() || ['\'', '\u{2019}', '-', '_'].contains(&c));
    if goes_on || !begun.eq_ignore_ascii_case(answer) {
        return None;
    }
    let words = rest.trim_start_matches(|c: char| c.is_whitespace() || [',', '.', ':', ';', '!'].contains(&c));
    Some(Some(words.to_owned()).filter(|words| !words.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_begins_with_a_whole_answer_or_with_none() {
        let words = |words: &str| Some(Some(words.to_owned()));
        for (line, after_no) in [
            ("no", Some(None)),
            (" NO \n", Some(None)),
            ("no, a job may start again\n", words("a job may start again")),
            ("No: \"done\" is a word.", words("\"done\" is a word.")),
            ("", None),
            ("n", None),
            ("not yet", None),
            ("no-one asked for it", None),
            ("né", None),
            ("oh no", None),
        ] {
            assert_eq!(after("no", line), after_no, "{line:?}");
        }
    }
}
