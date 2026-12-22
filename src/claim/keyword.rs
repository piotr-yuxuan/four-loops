//! The words that Alloy keeps for itself. Where one stands as a name, Alloy says which marks it expected there, and
//! not that the word is its own.

/// The keywords of Alloy 6.2, none of which can name a field, a parameter or anything else.
pub const KEYWORDS: &str = "
    Int String abstract after all always and as assert before but check disj else enum eventually exactly expect
    extends fact for fun historically iden iff implies in int let lone module no none not once one open or pred private
    releases run seq set sig since some steps sum this triggered univ until var";

/// After one of these, a name is declared.
const DECLARING: [&str; 10] = ["assert", "check", "enum", "fact", "fun", "let", "module", "pred", "run", "sig"];

/// After one of these, a name or a list of names is declared, which a colon or a comma then follows.
const QUANTIFYING: [&str; 9] = ["all", "disj", "lone", "no", "one", "private", "some", "sum", "var"];

/// The reason why Alloy refuses a text of claims, `<path>:<line>:<column>: <message>`, with the keyword named first
/// when one stands as a name where Alloy stopped reading: at the word, at what follows it or, after a quantifier, at
/// what comes before.
pub fn explained(text: &str, path: &str, reason: String) -> String {
    let apart = |c: char| !(c.is_alphanumeric() || c == '_');
    // Where the word that ends a text begins, and where the one that begins at a place of a line ends.
    let last = |text: &str| text.rfind(apart).map_or(0, |at| at + text[at..].chars().next().map_or(0, char::len_utf8));
    let ends = |line: &str, from: usize| line[from..].find(apart).map_or(line.len(), |length| from + length);
    let is_name = |line: &str, (from, to): (usize, usize)| {
        let (before, after) = (line[..from].trim_end(), line[to..].trim_start());
        let word = &before[last(before)..];
        let declared = DECLARING.contains(&word) && !after.starts_with(|c: char| c.is_ascii_digit());
        let begins = before.is_empty() || before.ends_with(['{', '[', '(', ',', '|']) || QUANTIFYING.contains(&word);
        let listed = begins && after.starts_with([':', ',', '=']);
        KEYWORDS.split_whitespace().any(|kept| kept == &line[from..to]) && (declared || listed || before.ends_with('.'))
    };
    let named = || {
        let (number, rest) = reason.strip_prefix(path)?.strip_prefix(':')?.split_once(':')?;
        let (column, message) = rest.split_once(": ").filter(|(_, message)| message.contains("possible tokens"))?;
        let line = text.lines().nth(number.parse::<usize>().ok()?.checked_sub(1)?)?;
        let at = line.char_indices().nth(column.parse::<usize>().ok()?.checked_sub(1)?);
        let at = at.map_or(line.len(), |(at, _)| at);
        let before = line[..at].trim_end();
        let next = line.len() - line[ends(line, at)..].trim_start().len();
        let words = [(at, ends(line, at)), (last(before), before.len()), (next, ends(line, next))];
        let (from, to) = words.into_iter().find(|&word| is_name(line, word))?;
        Some(format!(
            "{path}:{number}:{column}: `{}` is a word that Alloy keeps for itself: choose another name. Alloy says: \
             {message}",
            &line[from..to]
        ))
    };
    named().unwrap_or(reason)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is said of a second line at which Alloy stopped at this column.
    fn said(line: &str, column: usize) -> String {
        let reason = format!("CONCEPT.als:2:{column}: There are 1 possible tokens that can appear here: }}");
        explained(&format!("sig B {{}}\n{line}\n"), "CONCEPT.als", reason)
    }

    /// The places are those that Alloy 6.2 gave for these lines.
    #[test]
    fn a_keyword_is_found_where_it_stands_as_a_name() {
        for (line, column, word) in [
            ("sig A { since: one B }", 9, "since"),
            ("  after: one B,", 3, "after"),
            ("sig A { f, set: one B }", 12, "set"),
            ("sig A { this: one B }", 13, "this"),
            ("sig A { private: one B }", 16, "private"),
            ("sig open {}", 5, "open"),
            ("pred check[b: B] { some b }", 6, "check"),
            ("pred p[before, after: B] { some b }", 8, "before"),
            ("pred p[disj, post: B] { some post }", 12, "disj"),
            ("fact { all once: B | some B }", 8, "once"),
            ("fact { some int: B | some B }", 16, "int"),
            ("fact { all b: B | some b.until }", 26, "until"),
            ("fact { let seq = B | some B }", 16, "seq"),
            ("run steps { some B }", 5, "steps"),
            ("module run", 8, "run"),
        ] {
            let expected = format!(
                "CONCEPT.als:2:{column}: `{word}` is a word that Alloy keeps for itself: choose another name. Alloy \
                 says: There are 1 possible tokens that can appear here: }}"
            );
            assert_eq!(said(line, column), expected, "{line}");
        }
    }

    /// The skill that states claims says which words to leave to Alloy, and it is not to leave one out.
    #[test]
    fn the_skill_names_each_keyword() {
        let skill = include_str!("../../.claude/skills/concept-design/claims.md");
        for word in KEYWORDS.split_whitespace() {
            assert!(skill.contains(&format!("`{word}`")), "{word}");
        }
    }

    #[test]
    fn a_keyword_in_its_own_place_is_not_named() {
        for (line, column) in [
            ("sig A { f: B  pred p { some B }", 15),
            ("sig A { f: lone, g: B }", 16),
            ("fact { some B ", 15),
            ("run for 3", 5),
            ("sig A { été: one B }", 9),
            ("fact { all b: B | some }", 24),
            ("", 1),
        ] {
            let expected = format!("CONCEPT.als:2:{column}: There are 1 possible tokens that can appear here: }}");
            assert_eq!(said(line, column), expected, "{line}");
        }
        // Alloy read this one, and says what is wrong in its own words.
        for reason in ["CONCEPT.als:1:11: The name \"this\" cannot be found.", "no place at all"] {
            assert_eq!(explained("fact { B.this }", "CONCEPT.als", reason.into()), reason);
        }
    }
}
