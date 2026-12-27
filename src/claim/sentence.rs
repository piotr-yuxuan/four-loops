// SPDX-License-Identifier: EUPL-1.2
//! The sentence of an entry that a claim states, quoted in the comment above it.

/// The quotation in the comment lines right above a line, from 1: from their first double quote to
/// the last one, their marks taken out and the lines joined by a space.
pub fn above(text: &str, line: usize) -> Option<String> {
    let lines: Vec<&str> = text.lines().take(line.saturating_sub(1)).map(str::trim).collect();
    let marked = lines.into_iter().rev().map_while(|line| line.strip_prefix("--").or(line.strip_prefix("//")));
    let mut said: Vec<&str> = marked.map(str::trim).collect();
    said.reverse();
    let said = said.join(" ");
    let (from, to) = (said.find('"')?, said.rfind('"')?);
    said.get(from + 1..to).map(str::trim).filter(|sentence| !sentence.is_empty()).map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sentence of an assertion below these comment lines, as `docs/reference/claims.md` says.
    fn quoted(comment: &str) -> Option<String> {
        let text = format!("sig A {{}}\n{comment}\nassert Kept {{ no none }}\n");
        above(&text, text.lines().count())
    }

    #[test]
    fn a_quotation_may_hold_double_quotes() {
        let sentence = "a question has two endings, \"neither\" and \"not yet\" allowed, the rest after.";
        assert_eq!(quoted(&format!("-- \"{sentence}\"")).as_deref(), Some(sentence));
    }

    #[test]
    fn a_quotation_goes_over_the_comment_lines_that_touch_the_claim() {
        let whole = Some("A run ends once.".to_owned());
        for comment in [
            "-- \"A run ends once.\"",
            "-- The guard of finish: \"A run ends once.\", said the owner.",
            "-- \"A run\n--   ends once.\"",
            "  // \"A run ends\n  -- once.\"",
            "-- \"Another one.\"\n\n-- \"A run ends once.\"",
            "-- \"Another one.\"\nsig B {}\n-- \"A run ends once.\"",
        ] {
            assert_eq!(quoted(comment), whole, "{comment}");
        }
    }

    #[test]
    fn what_quotes_nothing_right_above_the_claim_has_no_sentence() {
        for comment in
            ["", "-- A run ends once.", "-- \"A run", "-- \"\"", "-- \"A run ends once.\"\n", "/* \"A run.\" */"]
        {
            assert_eq!(quoted(comment), None, "{comment}");
        }
        assert_eq!(above("assert Kept { no none }", 1), None);
    }
}
