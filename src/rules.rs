//! The rules that names in the code follow, which the edit hook applies to what one edit adds
//! and the sweep to the whole tree: no retired name, no rejected word, a home for every type.
//! They advise, until a project's settings have one refuse.
//!
//! Every message names the rule, its reason and the legitimate repair, and never suggests
//! changing the specification to pass.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::{Deserialize, Serialize};

use crate::adapter::Declaration;
use crate::records::Decision;
use crate::store::{self, Code, Stores};
use crate::translation::Entry;
use crate::vocabulary::{Verdict, Vocabulary};

/// One name that breaks a rule.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub path: String,
    pub line: usize,
    pub rule: Rule,
    pub name: String,
    pub message: String,
}

/// The rule that a violation breaks, by the name that the baseline gives it; the last three
/// are the sweep's checks of `code.toml` against the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rule {
    Retired,
    Rejected,
    /// Advice, never a refusal or a failure: a rejected word with a sense, a rejected word
    /// outside its concept's files, or any verdict on a name inside an item.
    Advised,
    Homeless,
    /// A type's name defined more than once outside tests, which a home cannot tell apart.
    DefinedTwice,
    /// A home in `code.toml` that names no type of the adapted files.
    UnknownHome,
    /// An operation in `code.toml` that names no function of the adapted files.
    UnknownOperation,
}

impl std::fmt::Display for Rule {
    /// The rule's name as `baseline.toml` writes it.
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.serialize(formatter)
    }
}

/// `[rules]` of `four-loops.toml`: the rules about names that refuse an edit and fail the sweep.
/// The others advise: a rule is raised once its advice has proved right in the project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    #[serde(default)]
    pub refuse: BTreeSet<Rule>,
}

impl Rules {
    /// The rules that a project may have refuse.
    pub const RAISED: [Rule; 4] = [Rule::Retired, Rule::Rejected, Rule::Homeless, Rule::DefinedTwice];

    /// Whether every rule advises.
    pub fn advise(&self) -> bool {
        self.refuse.is_empty()
    }

    /// Whether a violation of a rule refuses an edit and fails the sweep. One of `code.toml`
    /// always fails: it judges the store's own file, which is wrong or right, and no name.
    pub fn refuses(&self, rule: Rule) -> bool {
        match rule {
            Rule::Advised => false,
            Rule::UnknownHome | Rule::UnknownOperation => true,
            Rule::Retired | Rule::Rejected | Rule::Homeless | Rule::DefinedTwice => self.refuse.contains(&rule),
        }
    }
}

/// What the rules know of the stores of a file or a folder, whose root's lock reads: their code
/// binding, vocabulary and entries, and the globs of the files that they read.
pub struct Context {
    /// The project's stores, every one, though only those of the path were read.
    pub stores: Stores,
    pub code: Code,
    pub rules: Rules,
    pub vocabulary: Vocabulary,
    /// Each entry with its path from the project's root.
    pub entries: Vec<(String, Entry)>,
    /// Each type that a home names, with the folders of the stores whose homes name it.
    homes: BTreeMap<String, Vec<String>>,
    excluded: GlobSet,
    words: GlobSet,
}

impl Context {
    /// What the rules know of the stores of a file or a folder, by its path from the project's
    /// root: the root store's `[rules]`, `[rust]` and `[words]`, and the names that its decisions
    /// retire, which apply everywhere; the entries, avoided words, homes, operations and paths of each
    /// store of the path, a domain's paths read from its folder.
    pub fn read(stores: Stores, path: &str) -> Result<Context, String> {
        let root = stores.root();
        root.lock()?;
        let rules = root.settings()?.rules;
        let mut code = Code { concept: BTreeMap::new(), ..stores.code("")? };
        let mut entries = Vec::new();
        let mut homes: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (folder, store) in stores.of(path) {
            let at = |path: &str| if folder.is_empty() { path.to_owned() } else { format!("{folder}/{path}") };
            for (concept, mut binding) in stores.code(folder)?.concept {
                binding.paths = binding.paths.iter().map(|path| at(path)).collect();
                binding.home.iter().for_each(|name| homes.entry(name.clone()).or_default().push(folder.to_owned()));
                code.concept.insert(concept, binding);
            }
            let read = store.entries().0.into_iter();
            entries.extend(read.map(|(path, entry)| (at(&format!("{}/{path}", store::DIR)), entry)));
        }
        let (decisions, _) = root.records::<Decision>("decisions", |d| &d.id);
        let vocabulary = store::vocabulary(&entries, &decisions, &code)?;
        let set = |globs: &[String]| -> Result<GlobSet, String> {
            let mut builder = GlobSetBuilder::new();
            for glob in globs {
                builder.add(Glob::new(glob).map_err(|error| format!("glob `{glob}`: {error}"))?);
            }
            builder.build().map_err(|error| error.to_string())
        };
        let excluded = set(&code.rust.exclude)?;
        let words = set(&code.words.paths)?;
        Ok(Context { stores, code, rules, vocabulary, entries, homes, excluded, words })
    }

    /// The folders of the stores read whose homes name a type, which `Stores::related` takes.
    pub fn homing(&self, name: &str) -> Vec<&str> {
        self.homes.get(name).map_or_else(Vec::new, |folders| folders.iter().map(String::as_str).collect())
    }

    /// A file's path relative to the project's root, with forward slashes; None outside it.
    pub fn project_path(&self, file: &Path) -> Option<String> {
        let relative = file.strip_prefix(&self.stores.root().root).ok()?;
        Some(relative.to_string_lossy().replace('\\', "/"))
    }

    /// Whether the Rust adapter reads a file: under one of its roots, not excluded.
    pub fn adapted(&self, path: &str) -> bool {
        path.ends_with(".rs")
            && self.code.rust.roots.iter().any(|root| path.starts_with(&format!("{}/", root.trim_end_matches('/'))))
            && !self.excluded.is_match(path)
    }

    /// A concept's entry, with its path in the store.
    pub fn entry(&self, concept: &str) -> Option<&(String, Entry)> {
        self.entries.iter().find(|(_, entry)| entry.front.concept == concept)
    }

    /// Whether the word checks read a file that the adapter does not.
    pub fn worded(&self, path: &str) -> bool {
        self.words.is_match(path)
    }

    /// The violations of declarations, test code and the members that a trait names left out.
    /// A rejected word breaks a rule, which a project may have refuse, only at an item in a file
    /// that the paths of the concept rejecting it claim, and is advice elsewhere, where the word
    /// may well have another sense; it is judged where its roles say. A retired name breaks one at
    /// an item; at a field, a variant, a parameter or a local, every verdict is advice.
    pub fn declarations<'a>(
        &self,
        path: &str,
        declarations: impl IntoIterator<Item = &'a Declaration>,
    ) -> Vec<Violation> {
        let mut found = Vec::new();
        let concepts = self.vocabulary.concepts_of_path(path);
        for declaration in declarations.into_iter().filter(|d| !d.test && !d.fixed) {
            let at = |rule: Rule, message: String| Violation {
                path: path.into(),
                line: declaration.line,
                rule,
                name: declaration.name.clone(),
                message: format!("{path}:{}: `{}` {message}", declaration.line, declaration.name),
            };
            let item = declaration.kind.is_item();
            for verdict in self.vocabulary.judged(&declaration.name, declaration.kind, &concepts) {
                found.push(match verdict {
                    Verdict::Retired(retired) => at(if item { Rule::Retired } else { Rule::Advised }, match &retired.replaced_by {
                        Some(by) => format!("uses `{}`, which {} retired for `{by}`: name it with `{by}`.", retired.name, retired.decision),
                        None => format!("uses `{}`, which {} retired: choose a name of the vocabulary.", retired.name, retired.decision),
                    }),
                    Verdict::Rejected(rejected) if item && concepts.contains(&rejected.concept.as_str()) => at(Rule::Rejected, format!(
                        "uses `{}`, a word that {} rejects (its English entry lists it under `avoid`), in a file of \
                         {}: use the concept's own words.",
                        rejected.phrase(),
                        rejected.concept,
                        rejected.concept
                    )),
                    Verdict::Rejected(rejected) => at(Rule::Advised, format!(
                        "uses `{}`, which {} rejects: keep it only if it means something else here.",
                        rejected.phrase(),
                        rejected.concept
                    )),
                    Verdict::Advised(rejected) => at(Rule::Advised, format!(
                        "uses `{}`, which {} rejects {}: keep it only if it means something else here.",
                        rejected.phrase(),
                        rejected.concept,
                        rejected.sense.as_deref().unwrap_or("")
                    )),
                });
            }
            if self.code.rust.homes
                && declaration.kind.is_type()
                && self.vocabulary.home_of(&declaration.name).is_none()
            {
                found.push(at(Rule::Homeless, format!(
                    "is a {} that belongs to no concept. Every type has a home: if it serves an existing concept, run \
                     `four-loops home add <Concept> {}`; if it is a new concept, the specification changes first, \
                     through a decision, which a frozen store defers: meanwhile, record the need as a definition \
                     defect, `four-loops difference new --class definition-defect`.",
                    declaration.kind.word(),
                    declaration.name
                )));
            }
        }
        found
    }

    /// The retired names of a text, line by line.
    pub fn text(&self, path: &str, text: &str) -> Vec<Violation> {
        let mut found = Vec::new();
        for (index, line) in text.lines().enumerate() {
            for retired in self.vocabulary.retired_in_text(line) {
                let by = retired.replaced_by.as_ref().map(|by| format!(" for `{by}`")).unwrap_or_default();
                found.push(Violation {
                    path: path.into(),
                    line: index + 1,
                    rule: Rule::Retired,
                    name: retired.name.clone(),
                    message: format!(
                        "{path}:{}: `{}` was retired{by} by {}: use the current name.",
                        index + 1,
                        retired.name,
                        retired.decision
                    ),
                });
            }
        }
        found
    }
}
