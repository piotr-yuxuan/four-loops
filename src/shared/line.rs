// SPDX-License-Identifier: EUPL-1.2
//! Lines that a person types: a short answer, then words of their own if they like.

/// The words after an answer, none when there are none, when a line begins with that answer, whole and in
/// any case. A space or one of `,` `.` `:` `;` `!` ends it, and nothing else does: `no-one` does not begin with
/// `no`, and whoever types `no?` is still in doubt.
pub fn after(answer: &str, line: &str) -> Option<Option<String>> {
    let (begun, rest) = line.trim().split_at_checked(answer.len())?;
    let ends = |c: char| c.is_whitespace() || [',', '.', ':', ';', '!'].contains(&c);
    if rest.starts_with(|c| !ends(c)) || !begun.eq_ignore_ascii_case(answer) {
        return None;
    }
    let words = rest.trim_start_matches(ends);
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
            ("no?", None),
            ("no/yes", None),
            ("no...", Some(None)),
        ] {
            assert_eq!(after("no", line), after_no, "{line:?}");
        }
    }
}
