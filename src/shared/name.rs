//! The words of names, whatever language and case a name is written in.

/// The words of a name, lower case: `RelationName`, `relation_name` and `RELATION_NAME` all give
/// `relation`, `name`; an acronym is one word, in the plural too (`HTTPServer` gives `http`, `server`, and
/// `JobIDs` gives `job`, `ids`); digits are words of their own (`sql2dbt` gives `sql`, `2`, `dbt`). A phrase, or a
/// whole text, is cut the same way.
pub fn words(name: &str) -> Vec<String> {
    let mut words = Vec::new();
    for part in name.split(|c: char| !c.is_alphanumeric()).filter(|part| !part.is_empty()) {
        let chars: Vec<char> = part.chars().collect();
        let mut start = 0;
        for i in 1..chars.len() {
            let (before, here) = (chars[i - 1], chars[i]);
            // The last capital of a run begins a word, unless what follows it makes the acronym plural.
            let begins_word =
                || match chars[i + 1..].iter().take_while(|c| c.is_lowercase()).collect::<String>().as_str() {
                    "" | "s" => false,
                    "es" => !matches!(here, 'S' | 'X' | 'Z'),
                    _ => true,
                };
            let boundary = (before.is_lowercase() && here.is_uppercase())
                || (before.is_uppercase() && here.is_uppercase() && begins_word())
                || (before.is_ascii_digit() != here.is_ascii_digit());
            if boundary {
                words.push(chars[start..i].iter().collect::<String>().to_lowercase());
                start = i;
            }
        }
        words.push(chars[start..].iter().collect::<String>().to_lowercase());
    }
    words
}

/// Where a phrase stands first in a name, both given by their words, and whether its last word is in the
/// plural there: `s`, `es`, or a `y` turned into `ies`.
pub fn position(name: &[String], phrase: &[String]) -> Option<(usize, bool)> {
    let (last, init) = phrase.split_last()?;
    name.windows(phrase.len()).enumerate().find_map(|(at, window)| {
        let word = &window[init.len()];
        let plural = word.strip_prefix(last.as_str()).is_some_and(|end| ["s", "es"].contains(&end))
            || last.strip_suffix('y').is_some_and(|stem| word.strip_prefix(stem) == Some("ies"));
        (window[..init.len()] == *init && (word == last || plural)).then_some((at, plural))
    })
}

/// Whether two phrases, given by their words, are one, the last word in either number.
pub fn same(one: &[String], other: &[String]) -> bool {
    one.len() == other.len() && (position(one, other).is_some() || position(other, one).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_cut_at_its_case_its_underscores_and_its_digits() {
        for (name, cut) in [
            ("ImportResult", "import result"),
            ("import_result", "import result"),
            ("IMPORT_RESULT", "import result"),
            ("importResult", "import result"),
            ("HTTPServer", "http server"),
            ("JobIDs", "job ids"),
            ("PublicAPIs", "public apis"),
            ("IDsOf", "ids of"),
            ("OSes", "oses"),
            // An acronym before `As` or `Is` reads as a plural.
            ("JOBAsText", "jobas text"),
            ("JOBIsDone", "jobis done"),
            ("JobAsText", "job as text"),
            ("ASet", "a set"),
            ("AYes", "a yes"),
            ("sql2dbt", "sql 2 dbt"),
            ("définition file", "définition file"),
            ("__init__", "init"),
            ("__", ""),
        ] {
            assert_eq!(words(name).join(" "), cut, "{name}");
        }
    }

    #[test]
    fn a_phrase_stands_in_a_name_by_whole_words_in_either_number() {
        for (name, phrase, found) in [
            ("ImportResult", "result", Some((1, false))),
            ("run_results", "result", Some((1, true))),
            ("Boxes", "box", Some((0, true))),
            ("JobIDs", "ID", Some((1, true))),
            ("PublicAPIs", "API", Some((1, true))),
            ("entries_of", "entry", Some((0, true))),
            ("definition_files", "definition file", Some((0, true))),
            ("file_definition", "definition file", None),
            ("definitions_file", "definition file", None),
            ("resulting", "result", None),
            ("resultset", "result", None),
            ("result", "results", None),
            ("result", "", None),
            ("", "result", None),
        ] {
            assert_eq!(position(&words(name), &words(phrase)), found, "{phrase} in {name}");
        }
    }
}
