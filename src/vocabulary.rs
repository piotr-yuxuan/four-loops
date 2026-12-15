//! Words: how names split into words, and what the vocabulary says of a name.
//!
//! The vocabulary is what the edit hook and the sweep check names against: the words that
//! a concept rejects, the names that a decision retired, and the types that each concept's
//! home claims. It is built by the store from its records; this module only decides.

use std::collections::BTreeMap;

use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::Deserialize;

use crate::adapter::Kind;

/// A word to avoid, as an English entry lists it under `avoid`: `"word"`, `"word: sense"`, or a
/// table that also says what to use instead, where the word is free and where it is judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Avoid {
    Text(String),
    Table(AvoidTable),
}

impl<'de> Deserialize<'de> for Avoid {
    /// A string, or else a table, whose error names the key or the role it does not know,
    /// where an untagged enum would say only that no variant matched.
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Avoid, D::Error> {
        match toml::Value::deserialize(deserializer)? {
            toml::Value::String(text) => Ok(Avoid::Text(text)),
            value => value.try_into().map(Avoid::Table).map_err(serde::de::Error::custom),
        }
    }
}

/// An avoided word written as a table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AvoidTable {
    pub word: String,
    /// The sense in which the word is avoided; with one, the word only advises.
    #[serde(default)]
    pub sense: Option<String>,
    /// The words to use instead; by default, for a word without a sense, the concept's name.
    #[serde(default, rename = "use")]
    pub instead: Vec<String>,
    /// The concepts in whose files the word is free, since it means something else there.
    #[serde(default)]
    pub allow: Vec<String>,
    /// The roles at which the word is judged; by default every role but parameters and locals.
    #[serde(default)]
    pub roles: Option<Vec<Role>>,
}

impl Avoid {
    /// What the concept rejects of this word, or None for a word that holds no word.
    pub fn rejected(&self, concept: &str) -> Option<Rejected> {
        let table = match self {
            Avoid::Text(text) => match text.split_once(':') {
                Some((word, sense)) => AvoidTable {
                    word: word.to_owned(),
                    sense: Some(sense.trim().to_owned()).filter(|sense| !sense.is_empty()),
                    ..AvoidTable::default()
                },
                None => AvoidTable { word: text.clone(), ..AvoidTable::default() },
            },
            Avoid::Table(table) => table.clone(),
        };
        let words = words(&table.word);
        let bare = table.instead.is_empty() && table.sense.is_none();
        let instead = if bare { vec![concept.to_owned()] } else { table.instead };
        (!words.is_empty()).then(|| Rejected {
            words,
            sense: table.sense,
            instead,
            allow: table.allow,
            roles: table.roles,
            concept: concept.to_owned(),
        })
    }
}

/// What a name names, as an avoided word's `roles` lists it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    /// A struct, enum, union, trait or type alias.
    Type,
    Function,
    /// A constant or a static.
    Constant,
    Module,
    Macro,
    Field,
    Variant,
    Parameter,
    Local,
}

impl Role {
    pub fn of(kind: Kind) -> Role {
        match kind {
            Kind::Struct | Kind::Enum | Kind::Union | Kind::Trait | Kind::Type => Role::Type,
            Kind::Function => Role::Function,
            Kind::Const | Kind::Static => Role::Constant,
            Kind::Module => Role::Module,
            Kind::Macro => Role::Macro,
            Kind::Field => Role::Field,
            Kind::Variant => Role::Variant,
            Kind::Parameter => Role::Parameter,
            Kind::Local => Role::Local,
        }
    }
}

/// A word that a concept rejects, such as `node`, or a phrase such as `information schema`.
///
/// A word with a sense, such as `source` "for a base relation", only advises: whether a name
/// uses it in that sense is not something a check can tell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejected {
    pub words: Vec<String>,
    pub sense: Option<String>,
    /// The words to use instead, each a word or a phrase.
    pub instead: Vec<String>,
    /// The concepts in whose files the word is free.
    pub allow: Vec<String>,
    pub roles: Option<Vec<Role>>,
    pub concept: String,
}

impl Rejected {
    /// The word as written, its words joined by spaces.
    pub fn phrase(&self) -> String {
        self.words.join(" ")
    }

    /// Whether the word is judged in the name of a declaration of this kind, in a file of
    /// these concepts: where its roles say, by default everywhere but in parameters and
    /// locals, whose names are short-lived and often mean the word's ordinary sense, such as
    /// a node of a syntax tree; and never in the files of a concept that allows it.
    pub fn judges(&self, kind: Kind, concepts: &[&str]) -> bool {
        let role = Role::of(kind);
        let default = !matches!(role, Role::Parameter | Role::Local);
        let judged = self.roles.as_ref().map_or(default, |roles| roles.contains(&role));
        judged && !self.allow.iter().any(|allowed| concepts.contains(&allowed.as_str()))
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
        let retired = self.retired.iter().filter(|retired| position(&name_words, &words(&retired.name)).is_some());
        let rejected = self.rejected.iter().filter(|rejected| position(&name_words, &rejected.words).is_some());
        retired
            .map(Verdict::Retired)
            .chain(rejected.map(|rejected| match rejected.sense {
                Some(_) => Verdict::Advised(rejected),
                None => Verdict::Rejected(rejected),
            }))
            .collect()
    }

    /// The verdicts on the name of a declaration of this kind in a file of these concepts:
    /// every retired name, and each rejected word that `Rejected::judges` judges there.
    pub fn judged(&self, name: &str, kind: Kind, concepts: &[&str]) -> Vec<Verdict<'_>> {
        let verdicts = self.verdicts(name).into_iter();
        verdicts
            .filter(|verdict| match verdict {
                Verdict::Retired(_) => true,
                Verdict::Rejected(rejected) | Verdict::Advised(rejected) => rejected.judges(kind, concepts),
            })
            .collect()
    }

    /// Whether a name is retired, word for word, wherever it appears in a text.
    pub fn retired_in_text<'a>(&'a self, text: &str) -> Vec<&'a Retired> {
        let tokens: Vec<Vec<String>> = identifiers(text).map(words).collect();
        self.retired
            .iter()
            .filter(|retired| tokens.iter().any(|token| position(token, &words(&retired.name)).is_some()))
            .collect()
    }

    /// The concept whose home names a type, if any.
    pub fn home_of(&self, type_name: &str) -> Option<&str> {
        self.homes.get(type_name).map(String::as_str)
    }

    /// The words that the concepts reject, as their entries list them.
    pub fn rejected(&self) -> &[Rejected] {
        &self.rejected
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

/// Where `phrase` appears first in `name` as consecutive words, and whether its last word is
/// in the plural there: `s`, `es`, or a `y` turned into `ies`.
pub fn position(name: &[String], phrase: &[String]) -> Option<(usize, bool)> {
    let (last, init) = phrase.split_last()?;
    name.windows(phrase.len()).enumerate().find_map(|(at, window)| {
        let word = &window[init.len()];
        let plural = *word == format!("{last}s")
            || *word == format!("{last}es")
            || last.strip_suffix('y').is_some_and(|stem| *word == format!("{stem}ies"));
        (window[..init.len()] == *init && (word == last || plural)).then_some((at, plural))
    })
}

/// A name with each phrase replaced by the words of its replacement, in the name's case and
/// with the phrase's number: `NodeList` with `node` replaced by `relation` gives
/// `RelationList`, `all_nodes` gives `all_relations` and `MAX_NODES` gives `MAX_RELATIONS`.
/// Once a phrase is replaced, a word repeated next to itself is kept once, so that
/// `RelationModel` with `model` replaced by `relation` gives `Relation`.
pub fn renamed(name: &str, replacements: &[(&[String], &str)]) -> String {
    let mut parts = words(name);
    let mut replaced = false;
    for (phrase, by) in replacements {
        let Some((at, plural)) = position(&parts, phrase) else { continue };
        replaced = true;
        let mut by = words(by);
        if let Some(last) = by.last_mut().filter(|_| plural) {
            *last = match last.strip_suffix('y') {
                Some(stem) => format!("{stem}ies"),
                None if last.ends_with(['s', 'x']) || last.ends_with("ch") || last.ends_with("sh") => {
                    format!("{last}es")
                }
                None => format!("{last}s"),
            };
        }
        parts.splice(at..at + phrase.len(), by);
    }
    if replaced {
        parts.dedup();
    }
    let capital = |word: &String| {
        word.chars().next().map_or_else(String::new, |c| c.to_uppercase().chain(word.chars().skip(1)).collect())
    };
    let letters = || name.chars().filter(|c| c.is_alphabetic());
    if letters().all(char::is_uppercase) {
        parts.join("_").to_uppercase()
    } else if name.contains('_') || letters().all(char::is_lowercase) {
        parts.join("_")
    } else if name.starts_with(char::is_uppercase) {
        parts.iter().map(capital).collect()
    } else {
        parts.iter().enumerate().map(|(i, word)| if i == 0 { word.clone() } else { capital(word) }).collect()
    }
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
            .filter_map(|text| Avoid::Text(text.into()).rejected("Relation"))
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

    #[derive(serde::Deserialize)]
    struct Front {
        avoid: Vec<Avoid>,
    }

    fn avoided(text: &str) -> Result<Vec<Rejected>, toml::de::Error> {
        let front: Front = toml::from_str(text)?;
        Ok(front.avoid.iter().filter_map(|avoid| avoid.rejected("Relation")).collect())
    }

    #[test]
    fn avoided_words_read_as_strings_or_tables() {
        let rejected = avoided(
            "avoid = [\"node\", \"source: for a base relation\", { word = \"output\", allow = [\"Write\"] },\n\
             { word = \"statement\", sense = \"a write\", use = [\"write\"], roles = [\"type\", \"local\"] }]",
        )
        .unwrap();
        let [node, source, output, statement] = rejected.as_slice() else { panic!("four words: {rejected:?}") };
        // A bare word is replaced by its concept's name; a word with a sense, by what it says.
        assert_eq!((node.sense.as_deref(), node.instead.as_slice()), (None, ["Relation".to_owned()].as_slice()));
        assert_eq!(source.sense.as_deref(), Some("for a base relation"));
        assert!(source.instead.is_empty());
        assert_eq!(statement.instead, ["write"]);
        assert_eq!(output.allow, ["Write"]);
        // A key or a role that the format does not know is an error that names it.
        let key = avoided("avoid = [{ word = \"node\", instead = [\"relation\"] }]").unwrap_err().to_string();
        assert!(key.contains("unknown field `instead`"), "{key}");
        let role = avoided("avoid = [{ word = \"node\", roles = [\"variable\"] }]").unwrap_err().to_string();
        assert!(role.contains("unknown variant `variable`"), "{role}");
    }

    #[test]
    fn a_word_is_judged_where_its_roles_say_and_not_where_it_is_allowed() {
        let rejected = avoided(
            "avoid = [\"node\", { word = \"output\", allow = [\"Write\"] }, { word = \"statement\", roles = [\"type\", \"local\"] }]",
        )
        .unwrap();
        let [node, output, statement] = rejected.as_slice() else { panic!("three words: {rejected:?}") };
        // By default a word is judged everywhere but in parameters and locals.
        assert!(node.judges(Kind::Function, &[]) && node.judges(Kind::Field, &[]));
        assert!(!node.judges(Kind::Local, &[]) && !node.judges(Kind::Parameter, &[]));
        assert!(statement.judges(Kind::Local, &[]) && statement.judges(Kind::Struct, &[]));
        assert!(!statement.judges(Kind::Function, &[]));
        // An allowed concept's files hear nothing of the word; other files do.
        assert!(!output.judges(Kind::Function, &["Answer", "Write"]));
        assert!(output.judges(Kind::Function, &["Answer"]));
    }

    #[test]
    fn a_replacement_keeps_the_names_case_and_number() {
        let (node, link, schema) = (words("node"), words("link"), words("information schema"));
        type Case<'a> = (&'a str, Vec<(&'a [String], &'a str)>, &'a str);
        let model = words("model");
        let cases: [Case; 13] = [
            ("NodeList", vec![(&node, "relation")], "RelationList"),
            ("all_nodes", vec![(&node, "relation")], "all_relations"),
            ("MAX_NODES", vec![(&node, "relation")], "MAX_RELATIONS"),
            ("nodeCount", vec![(&node, "relation")], "relationCount"),
            ("NodeLink", vec![(&node, "relation"), (&link, "edge")], "RelationEdge"),
            ("InformationSchemaRows", vec![(&schema, "catalog")], "CatalogRows"),
            ("source_node", vec![(&node, "base relation")], "source_base_relation"),
            ("all_nodes", vec![(&node, "entry")], "all_entries"),
            ("node_links", vec![(&link, "match")], "node_matches"),
            ("Nodal", vec![(&node, "relation")], "Nodal"),
            ("RelationModel", vec![(&model, "relation")], "Relation"),
            ("rows_rows", vec![(&model, "relation")], "rows_rows"),
            // Once a phrase is replaced, every repeated word is kept once, not only the
            // replacement's: a suggestion, where `rows_rows` is no likelier than `rows`.
            ("rows_rows_node", vec![(&node, "relation")], "rows_relation"),
        ];
        for (name, replacements, expected) in cases {
            assert_eq!(renamed(name, &replacements), expected, "{name}");
        }
    }
}
