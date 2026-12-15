//! Words: how names split into words, and what the vocabulary says of a name.
//!
//! The vocabulary is what the edit hook and the sweep check names against: the words that
//! a concept rejects, the names that a decision retired, and the types that each concept's
//! home claims. It is built by the store from its records; this module only decides.

use std::collections::BTreeMap;

use globset::{Glob, GlobSet, GlobSetBuilder};

use crate::adapter::Kind;

/// A word that a concept rejects, such as `node`, or a phrase such as `information schema`.
///
/// A word with a sense, such as `source` "for a base relation", only advises: whether a name
/// uses it in that sense is not something a check can tell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejected {
    pub words: Vec<String>,
    pub sense: Option<String>,
    pub concept: String,
}

impl Rejected {
    /// Reads `word` or `word: sense`, as an English entry lists it under `avoid`.
    pub fn read(text: &str, concept: &str) -> Option<Rejected> {
        let (word, sense) = match text.split_once(':') {
            Some((word, sense)) => (word, Some(sense.trim().to_owned()).filter(|sense| !sense.is_empty())),
            None => (text, None),
        };
        let words = words(word);
        (!words.is_empty()).then(|| Rejected { words, sense, concept: concept.to_owned() })
    }

    /// The word as written, its words joined by spaces.
    pub fn phrase(&self) -> String {
        self.words.join(" ")
    }

    /// Whether the word is judged in the name of a declaration of this kind: everywhere but
    /// in parameters and locals, whose names are short-lived and often mean the word's
    /// ordinary sense, such as a node of a syntax tree.
    pub fn judges(&self, kind: Kind) -> bool {
        !matches!(kind, Kind::Parameter | Kind::Local)
    }
}

/// A name that a decision retired, with the name that replaces it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retired {
    pub name: String,
    pub replaced_by: Option<String>,
    pub decision: String,
}

/// What the vocabulary says of one name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict<'a> {
    /// The name uses a retired name: refused.
    Retired(&'a Retired),
    /// The name uses a rejected word that has no sense: refused.
    Rejected(&'a Rejected),
    /// The name uses a rejected word that has a sense: advice only.
    Advised(&'a Rejected),
}

/// The vocabulary of one store.
#[derive(Debug, Default)]
pub struct Vocabulary {
    rejected: Vec<Rejected>,
    retired: Vec<Retired>,
    homes: BTreeMap<String, String>,
    paths: Vec<(GlobSet, String)>,
}

impl Vocabulary {
    /// The vocabulary of rejected words, retired names, homes (type name to concept) and
    /// path globs (glob to concept). A glob that does not parse is an error, named.
    pub fn new(
        rejected: Vec<Rejected>,
        retired: Vec<Retired>,
        homes: BTreeMap<String, String>,
        paths: &[(String, String)],
    ) -> Result<Vocabulary, String> {
        let mut globs = Vec::new();
        for (glob, concept) in paths {
            let glob = Glob::new(glob).map_err(|error| format!("path glob `{glob}` of {concept}: {error}"))?;
            let set = GlobSetBuilder::new().add(glob).build().map_err(|error| error.to_string())?;
            globs.push((set, concept.clone()));
        }
        Ok(Vocabulary { rejected, retired, homes, paths: globs })
    }

    /// Every verdict on a name: retired names first, then rejected words.
    pub fn verdicts(&self, name: &str) -> Vec<Verdict<'_>> {
        let name_words = words(name);
        let retired = self.retired.iter().filter(|retired| contains(&name_words, &words(&retired.name)));
        let rejected = self.rejected.iter().filter(|rejected| contains(&name_words, &rejected.words));
        retired
            .map(Verdict::Retired)
            .chain(rejected.map(|rejected| match rejected.sense {
                Some(_) => Verdict::Advised(rejected),
                None => Verdict::Rejected(rejected),
            }))
            .collect()
    }

    /// Whether a name is retired, word for word, wherever it appears in a text.
    pub fn retired_in_text<'a>(&'a self, text: &str) -> Vec<&'a Retired> {
        let tokens: Vec<Vec<String>> = identifiers(text).map(words).collect();
        self.retired
            .iter()
            .filter(|retired| tokens.iter().any(|token| contains(token, &words(&retired.name))))
            .collect()
    }

    /// The concept whose home names a type, if any.
    pub fn home_of(&self, type_name: &str) -> Option<&str> {
        self.homes.get(type_name).map(String::as_str)
    }

    /// The concepts whose paths match a path relative to the project's root.
    pub fn concepts_of_path(&self, path: &str) -> Vec<&str> {
        self.paths.iter().filter(|(set, _)| set.is_match(path)).map(|(_, concept)| concept.as_str()).collect()
    }
}

/// The identifiers of a text: runs of letters, digits and underscores that start with a
/// letter or an underscore.
pub fn identifiers(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|token| token.starts_with(|c: char| c.is_alphabetic() || c == '_'))
}

/// The words of a name, lower case: `RelationName`, `relation_name` and `RELATION_NAME` all
/// give `relation`, `name`; an acronym is one word (`HTTPServer` gives `http`, `server`);
/// digits are words of their own (`sql2dbt` gives `sql`, `2`, `dbt`).
pub fn words(name: &str) -> Vec<String> {
    let mut words = Vec::new();
    for part in name.split(|c: char| !c.is_alphanumeric()).filter(|part| !part.is_empty()) {
        let chars: Vec<char> = part.chars().collect();
        let mut start = 0;
        for i in 1..chars.len() {
            let (before, here) = (chars[i - 1], chars[i]);
            let next_is_lower = chars.get(i + 1).is_some_and(|c| c.is_lowercase());
            let boundary = (before.is_lowercase() && here.is_uppercase())
                || (before.is_uppercase() && here.is_uppercase() && next_is_lower)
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

/// Whether `phrase` appears in `name` as consecutive words; the last word may be plural.
fn contains(name: &[String], phrase: &[String]) -> bool {
    let Some((last, init)) = phrase.split_last() else { return false };
    name.windows(phrase.len()).any(|window| {
        window[..init.len()] == *init && {
            let word = &window[init.len()];
            word == last || *word == format!("{last}s") || *word == format!("{last}es") || {
                last.strip_suffix('y').is_some_and(|stem| *word == format!("{stem}ies"))
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_split_into_words_whatever_their_case() {
        let cases = [
            ("RelationName", vec!["relation", "name"]),
            ("relation_name", vec!["relation", "name"]),
            ("RELATION_NAME", vec!["relation", "name"]),
            ("HTTPServer", vec!["http", "server"]),
            ("sql2dbt", vec!["sql", "2", "dbt"]),
            ("Write::pieces", vec!["write", "pieces"]),
            ("x", vec!["x"]),
            ("", vec![]),
        ];
        for (name, expected) in cases {
            assert_eq!(words(name), expected, "{name}");
        }
    }

    fn vocabulary() -> Vocabulary {
        let rejected = ["node", "information schema", "source: for a base relation", "dependency"]
            .into_iter()
            .filter_map(|text| Rejected::read(text, "Relation"))
            .collect();
        let retired =
            vec![Retired { name: "Holder".into(), replaced_by: Some("Piece".into()), decision: "R20".into() }];
        let homes = BTreeMap::from([("RelationName".to_owned(), "Relation".to_owned())]);
        let paths = [("src/relation.rs".to_owned(), "Relation".to_owned())];
        Vocabulary::new(rejected, retired, homes, &paths).unwrap()
    }

    #[test]
    fn a_rejected_word_refuses_and_a_word_with_a_sense_advises() {
        let vocabulary = vocabulary();
        let refused = vocabulary.verdicts("NodeList");
        assert!(matches!(refused.as_slice(), [Verdict::Rejected(r)] if r.phrase() == "node"));
        let advised = vocabulary.verdicts("source_columns");
        assert!(
            matches!(advised.as_slice(), [Verdict::Advised(r)] if r.sense.as_deref() == Some("for a base relation"))
        );
    }

    #[test]
    fn plurals_and_phrases_match_and_parts_of_words_do_not() {
        let vocabulary = vocabulary();
        assert_eq!(vocabulary.verdicts("all_nodes").len(), 1);
        assert_eq!(vocabulary.verdicts("dependencies_of").len(), 1);
        assert_eq!(vocabulary.verdicts("InformationSchemaRows").len(), 1);
        assert!(vocabulary.verdicts("schema_information").is_empty());
        assert!(vocabulary.verdicts("Nodal").is_empty());
    }

    #[test]
    fn a_retired_name_refuses_in_a_name_and_in_a_text() {
        let vocabulary = vocabulary();
        assert!(matches!(vocabulary.verdicts("HolderMap").as_slice(), [Verdict::Retired(r)] if r.decision == "R20"));
        assert_eq!(vocabulary.retired_in_text("let x = holders.len(); // Holder").len(), 1);
        assert!(vocabulary.retired_in_text("let placeholder = 1;").is_empty());
    }

    #[test]
    fn homes_and_paths_name_their_concepts() {
        let vocabulary = vocabulary();
        assert_eq!(vocabulary.home_of("RelationName"), Some("Relation"));
        assert_eq!(vocabulary.home_of("Name"), None);
        assert_eq!(vocabulary.concepts_of_path("src/relation.rs"), ["Relation"]);
        assert!(vocabulary.concepts_of_path("src/write.rs").is_empty());
    }
}
