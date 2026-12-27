// SPDX-License-Identifier: EUPL-1.2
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

/// Whether a name holds a phrase, both given by their words: one after the other, the last in either number on both
/// sides, the plural being `s`, `es` where English adds it, or a `y` turned into `ies`.
pub fn holds(name: &[String], phrase: &[String]) -> bool {
    let Some((last, init)) = phrase.split_last() else { return false };
    let plural = |one: &str, many: &str| {
        let takes_es = ["s", "x", "z", "ch", "sh", "o"].iter().any(|end| one.ends_with(end));
        many.strip_prefix(one).is_some_and(|end| end == "s" || (end == "es" && takes_es))
            || one.strip_suffix('y').is_some_and(|stem| many.strip_prefix(stem) == Some("ies"))
    };
    name.windows(phrase.len()).any(|window| {
        let word = &window[init.len()];
        window[..init.len()] == *init && (word == last || plural(last, word) || plural(word, last))
    })
}

/// Whether two phrases, given by their words, are one, the last word in either number.
pub fn same(one: &[String], other: &[String]) -> bool {
    one.len() == other.len() && holds(one, other)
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
        for (name, phrase, held) in [
            ("ImportResult", "result", true),
            ("run_results", "result", true),
            ("Boxes", "box", true),
            ("JobIDs", "ID", true),
            ("PublicAPIs", "API", true),
            ("entries_of", "entry", true),
            ("definition_files", "definition file", true),
            ("file_definition", "definition file", false),
            ("definitions_file", "definition file", false),
            ("resulting", "result", false),
            ("resultset", "result", false),
            ("result", "results", true),
            ("Entry", "entries", true),
            ("Box", "boxes", true),
            ("run_process", "processes", true),
            ("Match", "matches", true),
            ("heroes", "hero", true),
            ("Dish", "dishes", true),
            ("Topazes", "topaz", true),
            ("Note", "notes", true),
            ("NotFound", "notes", false),
            ("Plan", "planes", false),
            ("planes", "plan", false),
            ("DefinitionFile", "definition files", true),
            ("DefinitionFile", "definitions file", false),
            ("result", "", false),
            ("", "result", false),
        ] {
            assert_eq!(holds(&words(name), &words(phrase)), held, "{phrase} in {name}");
        }
    }
}
