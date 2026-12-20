//! The concept store: the folder `.concepts/`, its settings, its lock and its state.
//!
//! Every file of the store but the lock is managed: the lock records its digest, so that an
//! edit made outside the tool is found. The state, open or frozen, decides which changes the
//! tool records. This module reads the store and decides; `main.rs` performs the effects.
//!
//! A project has one root store, the topmost `.concepts/` at or below its repository's root,
//! and may have domain stores below it, each beside a domain's code and named by its folder
//! from the project's root, such as `src/engine`. The root store alone holds the settings,
//! the lock, the records and the cache, which serve every store. A managed file of the root
//! store is named by its path in the store, `relation.als`; a domain's by its path from the
//! project's root, `src/engine/.concepts/edge.als`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::records::{self, Decision, DecisionKind, DecisionStatus, Difference};
use crate::rules::Rules;
use crate::translation::Entry;
use crate::vocabulary::{Retired, Vocabulary};

pub const DIR: &str = ".concepts";
pub const LOCK: &str = "concepts.lock";
pub const SETTINGS: &str = "four-loops.toml";
pub const CODE: &str = "code.toml";
pub const BASELINE: &str = "baseline.toml";
/// Results of earlier checks, kept beside the store and ignored by git.
pub const CACHE: &str = ".cache";

/// A project's store: the project's root and its `.concepts/` folder.
#[derive(Debug, Clone)]
pub struct Store {
    pub root: PathBuf,
    pub dir: PathBuf,
}

/// The files of a store that do not read, each with its path and why.
pub type Problems = Vec<(String, String)>;

/// The store's settings, `four-loops.toml`.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// Comment lines that open every TOML file four-loops writes, such as a licence's
    /// `# SPDX-License-Identifier: ...`; each line starts with `#`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    /// The locale of the store's entries, a BCP 47 tag such as `en-GB`, which names each entry
    /// `<stem>.<locale>.md`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub locale: String,
    #[serde(default)]
    pub spec: SpecSettings,
    #[serde(default)]
    pub alloy: AlloySettings,
    /// Left out when every rule advises, so that a project raises its first one on purpose.
    #[serde(default, skip_serializing_if = "Rules::advise")]
    pub rules: Rules,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SpecSettings {
    /// The scope of every generated check: atoms per signature.
    #[serde(default = "default_scope")]
    pub scope: u32,
    /// The scope at which a vacuous, identical or derivable verdict is confirmed before it
    /// fails: a smaller scope may lack the atoms that would refute it.
    #[serde(default = "default_confirm_scope")]
    pub confirm_scope: u32,
    /// Joint non-vacuity and the reuse of instances across checks; false runs every item
    /// alone, for comparison.
    #[serde(default = "default_true")]
    pub shortcuts: bool,
}

impl Default for SpecSettings {
    fn default() -> Self {
        SpecSettings { scope: default_scope(), confirm_scope: default_confirm_scope(), shortcuts: true }
    }
}

fn default_scope() -> u32 {
    3
}

fn default_confirm_scope() -> u32 {
    5
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AlloySettings {
    /// The SAT solver, by Alloy's identifier: `minisat`, `glucose`, `sat4j`.
    #[serde(default = "default_solver")]
    pub solver: String,
    /// Pardinus's symbolic bounds, which Alloy 6.2 adds to every field and make it quadratic
    /// in the number of relations; off by default, as Alloy 5.1 had none.
    #[serde(default)]
    pub symbolic_bounds: bool,
    /// The deadline of one command, in seconds; past it, the verdict is undecided.
    #[serde(default = "default_timeout")]
    pub timeout: u32,
}

impl Default for AlloySettings {
    fn default() -> Self {
        AlloySettings { solver: default_solver(), symbolic_bounds: false, timeout: default_timeout() }
    }
}

fn default_solver() -> String {
    "minisat".into()
}

fn default_timeout() -> u32 {
    60
}

/// Whether a tag names a locale as BCP 47 writes one by convention: a language of two or three
/// lowercase letters, then optionally a script of four letters with an initial capital, then
/// optionally a region of two capitals or three digits. Variants and extensions are not read.
pub fn is_locale(tag: &str) -> bool {
    let all = |text: &str, test: fn(&char) -> bool| text.chars().all(|c| test(&c));
    let language = |s: &str| (2..=3).contains(&s.len()) && all(s, char::is_ascii_lowercase);
    let script = |s: &str| {
        s.len() == 4 && s.starts_with(|c: char| c.is_ascii_uppercase()) && all(&s[1..], char::is_ascii_lowercase)
    };
    let region =
        |s: &str| (s.len() == 2 && all(s, char::is_ascii_uppercase)) || (s.len() == 3 && all(s, char::is_ascii_digit));
    match tag.split('-').collect::<Vec<_>>().as_slice() {
        [first] => language(first),
        [first, second] => language(first) && (script(second) || region(second)),
        [first, second, third] => language(first) && script(second) && region(third),
        _ => false,
    }
}

/// The solvers that `[alloy] solver` may name, by Alloy's identifier.
const SOLVERS: [&str; 3] = ["minisat", "glucose", "sat4j"];

impl Settings {
    /// The header, None when there is none, or why it cannot open a TOML file.
    pub fn header(&self) -> Result<Option<&str>, String> {
        match self.header.as_deref() {
            Some(header) if !header.lines().all(|line| line.starts_with('#')) => {
                Err(format!("{SETTINGS}: `header` holds comment lines only, each starting with `#`"))
            }
            header => Ok(header.map(str::trim_end)),
        }
    }

    /// Why settings that parse would not serve, one reason each, naming the file: a header
    /// that cannot open a TOML file, a locale that is no BCP 47 tag, a scope or a timeout
    /// below 1, a confirming scope below the scope, a solver that is none of those the checks
    /// name, a rule that cannot refuse.
    pub fn problems(&self) -> Vec<String> {
        let (spec, alloy) = (&self.spec, &self.alloy);
        let wrong = [
            (
                !is_locale(&self.locale),
                "`locale` names the locale of the entries, a BCP 47 tag such as `en-GB` or `en-US`".to_owned(),
            ),
            (spec.scope == 0, "`[spec] scope` is at least 1".to_owned()),
            (spec.confirm_scope < spec.scope, "`[spec] confirm_scope` is at least `scope`".to_owned()),
            (alloy.timeout == 0, "`[alloy] timeout` is at least 1".to_owned()),
            (
                !SOLVERS.contains(&alloy.solver.as_str()),
                format!("`[alloy] solver` is one of `{}`", SOLVERS.join("`, `")),
            ),
            (
                !self.rules.refuse.iter().all(|rule| Rules::RAISED.contains(rule)),
                format!(
                    "`[rules] refuse` lists rules among `{}`",
                    Rules::RAISED.map(|rule| rule.to_string()).join("`, `")
                ),
            ),
        ];
        let wrong = wrong.into_iter().filter(|(fails, _)| *fails).map(|(_, problem)| format!("{SETTINGS}: {problem}"));
        self.header().err().into_iter().chain(wrong).collect()
    }
}

/// How the code renders the concepts, `code.toml`.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Code {
    #[serde(default)]
    pub rust: RustSettings,
    #[serde(default)]
    pub words: WordSettings,
    /// Each concept's home (the types that belong to it), operations and paths.
    #[serde(default)]
    pub concept: BTreeMap<String, Binding>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RustSettings {
    /// Folders whose Rust files the adapter reads, relative to the project's root.
    #[serde(default = "default_rust_roots")]
    pub roots: Vec<String>,
    /// Globs of Rust files left out, such as tests.
    #[serde(default)]
    pub exclude: Vec<String>,
    /// Whether every struct, enum, union, trait and type alias must belong to a concept.
    #[serde(default = "default_true")]
    pub homes: bool,
}

impl Default for RustSettings {
    fn default() -> Self {
        RustSettings { roots: default_rust_roots(), exclude: vec![], homes: true }
    }
}

fn default_rust_roots() -> Vec<String> {
    vec!["src".into()]
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WordSettings {
    /// Globs of other files whose text is checked for retired names.
    #[serde(default)]
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub home: Vec<String>,
    /// The functions through which other modules should act on the concept, each
    /// `name: what it does`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub operations: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
}

impl Binding {
    /// The functions that the operations name, in order: of each, the text before its first `: `.
    pub fn functions(&self) -> impl Iterator<Item = &str> {
        self.operations.iter().map(|o| o.split_once(": ").map_or(o.as_str(), |(name, _)| name).trim())
    }
}

/// The lock, `concepts.lock`: the store's state and the digest of every managed file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Lock {
    pub version: u32,
    pub state: State,
    /// The ruling that the specification follows: the one that its last change cited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec_decision: Option<String>,
    pub files: BTreeMap<String, String>,
}

impl Lock {
    /// Whether the project's stores hold no specification, as recorded.
    pub fn unspecified(&self) -> bool {
        !self.files.keys().any(|path| Kind::at(path) == Some(Kind::Spec))
    }

    /// The digest of the specification as recorded: of every `.als` file of the project's stores,
    /// by path and content. Where there is none, it is the digest of nothing, so that the owner is
    /// asked when a specification that they accepted goes.
    pub fn specification(&self) -> String {
        let files = self.files.iter().filter(|(path, _)| Kind::at(path) == Some(Kind::Spec));
        digest(files.map(|(path, digest)| format!("{path} {digest}\n")).collect::<String>().as_bytes())
    }

    /// Whether the owner accepted the specification as recorded: an acceptance holds its digest.
    /// Where no acceptance was ever kept, it is enough that the specification follows a ruling
    /// accepted before four-loops kept them, or that there is none.
    pub fn accepted(&self, decisions: &[Decision]) -> bool {
        let specification = self.specification();
        let follows = |decision: &Decision| self.spec_decision.as_ref() == Some(&decision.id);
        let mut acceptances = records::acceptances(decisions).peekable();
        match acceptances.peek() {
            Some(_) => acceptances.any(|acceptance| acceptance.specification.as_ref() == Some(&specification)),
            None => self.unspecified() || decisions.iter().any(|decision| follows(decision) && decision.authorises()),
        }
    }
}

impl Default for Lock {
    /// The lock of a store that records no file yet, open.
    fn default() -> Lock {
        Lock { version: 2, state: State::Open, spec_decision: None, files: BTreeMap::new() }
    }
}

/// Open while concepts and outlines are worked on; frozen while plans are executed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    Open,
    Frozen,
}

/// A difference between the files as recorded and as they are.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Change {
    Added(String),
    Edited(String),
    Deleted(String),
}

impl Change {
    pub fn path(&self) -> &str {
        match self {
            Change::Added(path) | Change::Edited(path) | Change::Deleted(path) => path,
        }
    }
}

/// What a managed file holds, by its path in the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Spec,
    Translation,
    Decision,
    Difference,
    Settings,
    Code,
    Baseline,
    /// The store's README and `.gitignore`, which `init` writes.
    Boilerplate,
}

/// Whether a path is plain: no `.` or `..`, which could leave its folder, and no empty part.
fn plain(path: &str) -> bool {
    !path.contains('\\') && !path.split('/').any(|part| matches!(part, "" | "." | ".."))
}

impl Kind {
    /// The kind of a file of a store by its path in the store, the root store's or a domain's,
    /// or None for a file that has no place there: a domain's store holds only the
    /// specification, entries and `code.toml`.
    pub fn of(path: &str, root: bool) -> Option<Kind> {
        // A managed file is named by a plain path.
        if !plain(path) {
            return None;
        }
        let (folder, name) = path.split_once('/').unwrap_or(("", path));
        // A file of a folder is named: `decisions/.toml` names no record.
        let stem = |extension: &str| name.strip_suffix(extension).filter(|s| !s.is_empty() && !s.ends_with('/'));
        let flat = |extension: &str| stem(extension).is_some_and(|stem| !stem.contains('/'));
        // An entry names its locale after its concept's stem: `relation.en-GB.md`.
        let entry = (stem(".md").and_then(|stem| stem.rsplit_once('.')))
            .is_some_and(|(stem, tag)| !stem.is_empty() && is_locale(tag));
        let kind = match (folder, name) {
            ("decisions", _) if flat(".toml") => Some(Kind::Decision),
            ("differences", _) if flat(".toml") => Some(Kind::Difference),
            ("", SETTINGS) => Some(Kind::Settings),
            ("", CODE) => Some(Kind::Code),
            ("", BASELINE) => Some(Kind::Baseline),
            ("", "README.md" | ".gitignore") => Some(Kind::Boilerplate),
            ("", _) if stem(".als").is_some() => Some(Kind::Spec),
            ("", _) if entry => Some(Kind::Translation),
            _ => None,
        };
        kind.filter(|kind| root || matches!(kind, Kind::Spec | Kind::Translation | Kind::Code))
    }

    /// The kind of a managed file, by its managed path, or None for a file that has no place.
    pub fn at(managed: &str) -> Option<Kind> {
        let (folder, path) = located(managed);
        (folder.is_empty() || plain(folder)).then(|| Kind::of(path, folder.is_empty())).flatten()
    }
}

/// A managed path's store, by the folder that holds it from the project's root, `""` for the
/// root store, and its path in that store: `src/engine/.concepts/edge.als` gives `src/engine`
/// and `edge.als`; `relation.als`, the root store's, gives `""` and itself.
pub fn located(managed: &str) -> (&str, &str) {
    managed.split_once(&format!("/{DIR}/")).unwrap_or(("", managed))
}

/// The managed path of a file at `path` in the store of `folder`: `located`'s inverse.
pub fn managed(folder: &str, path: &str) -> String {
    if folder.is_empty() { path.to_owned() } else { format!("{folder}/{DIR}/{path}") }
}

/// Whether the store of `folder` covers a path from the project's root, a file's or a
/// folder's: the root store covers every path, a domain's those in its folder.
pub fn covers(folder: &str, path: &str) -> bool {
    folder.is_empty() || path.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The stores of a project: its root store, and the domain stores below it, each by its folder
/// from the project's root; the root store's folder is `""`.
#[derive(Debug, Clone)]
pub struct Stores {
    stores: BTreeMap<String, Store>,
}

impl Stores {
    /// The stores of the project whose root store is given: the domains whose files its lock
    /// records, and, when `walk`, those that a walk of the tree finds, which the lock may not
    /// record yet. The walk leaves out what git ignores and the repositories nested in the
    /// tree, as a git root ends the search for a store.
    pub fn read(root: &Store, walk: bool) -> Stores {
        let recorded = root.lock().map(|lock| lock.files).unwrap_or_default();
        let mut folders: BTreeSet<String> = recorded.keys().map(|path| located(path).0.to_owned()).collect();
        let tree = || {
            let mut walk = ignore::WalkBuilder::new(&root.root);
            walk.hidden(false).filter_entry(|item| {
                let directory = item.file_type().is_some_and(|kind| kind.is_dir());
                item.file_name() != ".git" && !(directory && item.depth() > 0 && item.path().join(".git").exists())
            });
            let stores = walk.build().filter_map(Result::ok);
            // An empty `.concepts/` is no store yet: it has nothing to adopt.
            let held = |path: &Path| fs::read_dir(path).is_ok_and(|mut items| items.next().is_some());
            stores.filter(move |item| item.file_name() == DIR && held(item.path())).filter_map(|item| {
                let folder = item.path().parent()?.strip_prefix(&root.root).ok()?;
                Some(folder.to_string_lossy().replace('\\', "/"))
            })
        };
        folders.extend(walk.then(tree).into_iter().flatten());
        folders.insert(String::new());
        let at = |folder: &String| if folder.is_empty() { root.clone() } else { Store::at(&root.root.join(folder)) };
        Stores { stores: folders.iter().map(|folder| (folder.clone(), at(folder))).collect() }
    }

    /// The project's root store.
    pub fn root(&self) -> &Store {
        &self.stores[""]
    }

    /// Every store, by its folder, a store before those below it: the root first.
    pub fn all(&self) -> impl Iterator<Item = (&str, &Store)> {
        self.stores.iter().map(|(folder, store)| (folder.as_str(), store))
    }

    /// The stores of a file or a folder, by its path from the project's root: the root, then
    /// every domain store on its path, its nearest last.
    pub fn of(&self, path: &str) -> Vec<(&str, &Store)> {
        self.all().filter(|(folder, _)| covers(folder, path)).collect()
    }

    /// The folder of the nearest store of a path from the project's root.
    pub fn nearest(&self, path: &str) -> &str {
        self.of(path).last().map_or("", |(folder, _)| folder)
    }

    /// Whether two definitions of one type's name, in the files at `a` and `b`, are twins that
    /// a home cannot tell apart: when the files' nearest stores lie on one path, one being the
    /// other or above it, or when a store above both claims the type, among the stores whose
    /// homes name it, `homes`. Definitions in sibling domains are not.
    pub fn related(&self, a: &str, b: &str, homes: &[&str]) -> bool {
        let (x, y) = (self.nearest(a), self.nearest(b));
        covers(x, y) || covers(y, x) || homes.iter().any(|home| covers(home, a) && covers(home, b))
    }

    /// A store's `code.toml`, by the store's folder: the root's whole; a domain's holds only
    /// `[concept.*]`, whose `paths` are relative to the domain's folder, `[rust]` and `[words]`
    /// being the root's.
    pub fn code(&self, folder: &str) -> Result<Code, String> {
        let store = self.stores.get(folder).ok_or(format!("{folder} holds no store of the project"))?;
        if !folder.is_empty() && store.path(CODE).exists() {
            let table: toml::Table = read_toml(&store.path(CODE))?;
            if let Some(key) = table.keys().find(|key| *key != "concept") {
                let path = managed(folder, CODE);
                return Err(format!(
                    "{path}: a domain's code.toml holds only `[concept.*]`, not `{key}`, which is the root's"
                ));
            }
        }
        store.code()
    }

    /// The entries of every store, each by its managed path, and those that do not read.
    pub fn entries(&self) -> (Vec<(String, Entry)>, Problems) {
        let (mut entries, mut problems) = (Vec::new(), Vec::new());
        for (folder, store) in self.all() {
            let (read, unread) = store.entries();
            entries.extend(read.into_iter().map(|(path, entry)| (managed(folder, &path), entry)));
            problems.extend(unread.into_iter().map(|(path, problem)| (managed(folder, &path), problem)));
        }
        (entries, problems)
    }

    /// The digest of every managed file of every store, by its managed path; a domain's store
    /// whose folder is gone has none.
    pub fn digests(&self) -> std::io::Result<BTreeMap<String, String>> {
        let mut digests = BTreeMap::new();
        for (folder, store) in self.all().filter(|(_, store)| store.dir.is_dir()) {
            digests.extend(store.digests()?.into_iter().map(|(path, digest)| (managed(folder, &path), digest)));
        }
        Ok(digests)
    }
}

/// The lines that end each refusal that only a frozen store gives, but that of a difference:
/// how a need that the code finds is recorded meanwhile, as a difference in one of its two
/// roles, in the words of `docs/reference/store.md`.
const ROLES: &str = "Meanwhile, a need that the code finds is recorded as a difference, \
                     `four-loops difference new`, in one of two roles:\n\
                     - the code cannot or should not follow the concept yet: `--class code-defect`, `aspiration` \
                     or `intended-gap`, and the work goes on;\n\
                     - the concept itself is wrong: `--class definition-defect`, citing under `--ruling` a ruling \
                     recorded first with `four-loops decision new`, which proposes the answer to the owner, or with \
                     `--kind open-question` when there is none to propose; neither side is fixed silently, and the \
                     specification changes once the owner opens the store.";

/// The refusal of a change that adds an entry to the baseline.
const SHRINKS: &str = "the baseline only shrinks: four-loops sweep --write-baseline on an open store accepts \
                       current violations, for the owner to approve";

/// Why the policy refuses a change, if it does. `before` is the file's text as approved, in
/// HEAD, or as recorded for a prune of the baseline, and `after` its text as it is to be
/// recorded, None where there is no such file.
///
/// In both states, only the owner accepts a ruling (`unaccepted`). A frozen store refuses changes
/// to the specification, translations, settings and boilerplate, and records only new rulings,
/// proposed, and new open questions and differences, pending the owner's
/// acknowledgement; each refusal that only a frozen store gives, but a difference's, ends with
/// `ROLES`. A frozen store also takes more words to avoid in an entry, since they are learnt while
/// the code is written. In both states the code binding changes freely, the baseline only
/// shrinks (`change::write_baseline` alone adds to it), and an acknowledgement is accepted: a
/// record whose only change is that it is pending no more.
pub fn refusal(state: State, change: &Change, before: Option<&str>, after: Option<&str>) -> Option<String> {
    let path = change.path();
    let kind = Kind::at(path)?;
    let added = matches!(change, Change::Added(_));
    let undecided = |text: &str| {
        let question = |d: &Decision| d.kind == DecisionKind::OpenQuestion && d.status == DecisionStatus::Open;
        toml::from_str::<Decision>(text).is_ok_and(|d| d.proposed() || question(&d) && d.pending)
    };
    let difference = |text: &str| toml::from_str::<Difference>(text).is_ok_and(|d| d.pending);
    match kind {
        Kind::Code => None,
        Kind::Baseline => match baseline_entries(after.unwrap_or("")) {
            Err(error) => Some(format!("{path}: {error}")),
            Ok(entries) => {
                // A baseline approved before that does not read counts as empty: the stricter reading.
                let approved = baseline_entries(before.unwrap_or("")).unwrap_or_default();
                (!entries.is_subset(&approved)).then(|| SHRINKS.to_owned())
            }
        },
        Kind::Decision if unaccepted(before, after).is_some() => unaccepted(before, after),
        _ if state == State::Open => None,
        Kind::Decision
            if acknowledges(before, after, |d: &mut Decision| &mut d.pending)
                || added && after.is_some_and(undecided) =>
        {
            None
        }
        Kind::Difference
            if acknowledges(before, after, |d: &mut Difference| &mut d.pending)
                || added && after.is_some_and(difference) =>
        {
            None
        }
        Kind::Translation if avoids_more(before, after) => None,
        Kind::Decision => Some(format!(
            "the store is frozen: only a new ruling, proposed, or a new open question can be recorded, and a record already committed acknowledged\n{ROLES}"
        )),
        Kind::Difference => Some(
            "the store is frozen: only a new difference, pending, can be recorded, and one already committed acknowledged"
                .to_owned(),
        ),
        Kind::Translation => Some(format!(
            "the store is frozen: {path} cannot change until the owner opens it, but for more words under `avoid`\n{ROLES}"
        )),
        _ => Some(format!("the store is frozen: {path} cannot change until the owner opens it\n{ROLES}")),
    }
}

/// Why a decision's record cannot go from one text to another without the owner, if it cannot: a
/// ruling that they have not accepted would become accepted, or a record gain an acceptance; or
/// one that they accepted, superseded since or not, would change. `change::accept` alone does both.
pub fn unaccepted(before: Option<&str>, after: Option<&str>) -> Option<String> {
    let taken = |decision: &Decision| decision.taken() || !decision.acceptance.is_empty();
    let read = |text: Option<&str>| text.and_then(|text| toml::from_str::<Decision>(text).ok());
    let (before, after) = (read(before).filter(taken), read(after));
    match before {
        Some(before) if after.as_ref() == Some(&before) => None,
        Some(Decision { id, .. }) => Some(format!(
            "{id} stays as the owner accepted it: to change what it says, propose a ruling that takes its place, \
             `four-loops decision new --supersedes {id}`"
        )),
        None => after.filter(taken).map(|Decision { id, .. }| {
            format!(
                "only the owner accepts a ruling: record {id} as `proposed`, with no `[[acceptance]]`, and ask \
                 them to run `four-loops decision accept {id}` at a terminal"
            )
        }),
    }
}

/// The entries of a baseline by rule and name, read as plain TOML rather than as the sweep's
/// types; an empty text holds none.
fn baseline_entries(text: &str) -> Result<BTreeSet<(String, String)>, String> {
    let table: toml::Table = toml::from_str(text).map_err(|error| error.message().to_owned())?;
    let Some(accepted) = table.get("accepted") else { return Ok(BTreeSet::new()) };
    let entries = accepted.as_array().ok_or("`accepted` is an array of tables")?;
    entries
        .iter()
        .map(|entry| {
            let field = |key: &str| entry.get(key).and_then(toml::Value::as_str).map(str::to_owned);
            field("rule").zip(field("name")).ok_or_else(|| "each entry of `accepted` has a rule and a name".to_owned())
        })
        .collect()
}

/// Whether a record's only change from `before` to `after` is that it is pending no more.
fn acknowledges<T: serde::de::DeserializeOwned + PartialEq>(
    before: Option<&str>,
    after: Option<&str>,
    pending: fn(&mut T) -> &mut bool,
) -> bool {
    let read = |text: Option<&str>| toml::from_str::<T>(text?).ok();
    let (Some(mut before), Some(after)) = (read(before), read(after)) else { return false };
    std::mem::replace(pending(&mut before), false) && before == after
}

/// Whether the only effect of a change of an entry is more words to avoid; its digest is
/// four-loops' own.
fn avoids_more(before: Option<&str>, after: Option<&str>) -> bool {
    let read = |text: Option<&str>| Entry::read(text?).ok();
    let (Some(before), Some(mut after)) = (read(before), read(after)) else { return false };
    let words = std::mem::replace(&mut after.front.avoid, before.front.avoid.clone());
    after.front.digest.clone_from(&before.front.digest);
    before == after && words.len() > before.front.avoid.len() && before.front.avoid.iter().all(|w| words.contains(w))
}

/// The changes between the recorded digests and the current ones, in path order.
pub fn changes(recorded: &BTreeMap<String, String>, current: &BTreeMap<String, String>) -> Vec<Change> {
    let paths: BTreeSet<&String> = recorded.keys().chain(current.keys()).collect();
    paths
        .into_iter()
        .filter_map(|path| match (recorded.get(path), current.get(path)) {
            (None, Some(_)) => Some(Change::Added(path.clone())),
            (Some(_), None) => Some(Change::Deleted(path.clone())),
            (Some(old), Some(new)) if old != new => Some(Change::Edited(path.clone())),
            _ => None,
        })
        .collect()
}

/// The digest of a content, as the lock writes it.
pub fn digest(content: &[u8]) -> String {
    let hash = Sha256::digest(content);
    let hex: String = hash.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("sha256:{hex}")
}

/// The digest of a managed file as the lock records it, `\r\n` read as `\n`: a checkout that
/// writes Windows line endings is not an edit.
pub fn file_digest(content: &[u8]) -> String {
    let text: Vec<u8> = content
        .iter()
        .enumerate()
        .filter(|&(at, &byte)| byte != b'\r' || content.get(at + 1) != Some(&b'\n'))
        .map(|(_, &byte)| byte)
        .collect();
    digest(&text)
}

impl Store {
    /// The project's root store, from any folder of the project: the topmost folder at or above
    /// `start` that holds `.concepts/`, the stores below it being domains.
    pub fn find(start: &Path) -> Option<Store> {
        // A git root ends the search: a worktree nested in another checkout's folder, as
        // `.worktree/` holds them, is a project of its own, with or without a store.
        let mut root = None;
        for folder in start.ancestors() {
            if folder.join(DIR).is_dir() {
                root = Some(folder);
            }
            if folder.join(".git").exists() {
                break;
            }
        }
        root.map(Store::at)
    }

    /// The store of a project's root, whether or not it exists yet.
    pub fn at(root: &Path) -> Store {
        // Absolute, so that the paths of the specification's files compare equal to the ones
        // that the runner reports.
        let root = std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf());
        Store { dir: root.join(DIR), root }
    }

    /// The folder of the compiled runner and of cached results: `FOUR_LOOPS_CACHE` when set,
    /// else `.cache` in the store, which git ignores.
    pub fn cache(&self) -> PathBuf {
        std::env::var_os("FOUR_LOOPS_CACHE").map(PathBuf::from).unwrap_or_else(|| self.path(CACHE))
    }

    /// A path inside `.concepts/`, from its path relative to the folder.
    pub fn path(&self, relative: &str) -> PathBuf {
        self.dir.join(relative)
    }

    /// The file of a managed path, this store being the project's root store: the path of one
    /// of its own files in it, a domain's from the project's root.
    pub fn file(&self, managed: &str) -> PathBuf {
        match located(managed) {
            ("", path) => self.path(path),
            _ => self.root.join(managed),
        }
    }

    /// The managed path of a path given on the command line or by a hook, this store being the
    /// project's root store: absolute, relative to the current folder, to the project's root,
    /// or to this store; the first of them that lies in a store whose folder exists, so that
    /// from `src/engine`, `.concepts/edge.als` names the domain's file and `edge.als` this
    /// store's.
    pub fn relative(&self, path: &Path, current: &Path) -> Option<String> {
        let absolute = if path.is_absolute() { path.to_path_buf() } else { current.join(path) };
        let candidates = [absolute, self.root.join(path), self.dir.join(path)];
        let (dir, inside) = (format!("{DIR}/"), format!("/{DIR}/"));
        candidates.iter().find_map(|candidate| {
            let normal = normalise(candidate);
            let relative = normal.strip_prefix(normalise(&self.root)).ok()?.to_string_lossy().replace('\\', "/");
            let (folder, file) = match relative.strip_prefix(&dir) {
                Some(file) => ("", file),
                None => relative.split_once(&inside)?,
            };
            // A store holds no store: a file named so would read as a domain's.
            let exists = folder.is_empty() || self.root.join(folder).is_dir();
            (!file.is_empty() && !file.contains(&inside) && exists).then(|| managed(folder, file))
        })
    }

    /// The digest of every managed file, by its path relative to `.concepts/`.
    pub fn digests(&self) -> std::io::Result<BTreeMap<String, String>> {
        let mut digests = BTreeMap::new();
        let mut folders = vec![self.dir.clone()];
        while let Some(folder) = folders.pop() {
            for item in fs::read_dir(&folder)? {
                let path = item?.path();
                let relative =
                    path.strip_prefix(&self.dir).expect("under the store").to_string_lossy().replace('\\', "/");
                if relative == LOCK || relative == CACHE || relative.starts_with(".cache/") {
                    continue;
                }
                if path.is_dir() {
                    folders.push(path);
                } else {
                    digests.insert(relative, file_digest(&fs::read(&path)?));
                }
            }
        }
        Ok(digests)
    }

    pub fn lock(&self) -> Result<Lock, String> {
        if !self.path(LOCK).exists() {
            return Err(format!(
                "{} has no lock: `four-loops adopt` validates the store and records it",
                self.dir.display()
            ));
        }
        let lock: Lock = read_toml(&self.path(LOCK))?;
        if lock.version == 1 {
            return Err(format!(
                "{} has the layout of four-loops before pairs, `spec/` and `en/`: `four-loops migrate --locale <tag>` \
                 moves it, verifying that nothing changes meaning",
                self.dir.display()
            ));
        }
        Ok(lock)
    }

    /// Whether the store has the layout before pairs, `spec/` and `en/`, which its lock of
    /// version 1 records, and which `four-loops migrate` alone reads.
    pub fn before_pairs(&self) -> bool {
        read_toml::<Lock>(&self.path(LOCK)).is_ok_and(|lock| lock.version == 1)
    }

    /// Whether the store is frozen; a store without a lock yet is open.
    pub fn frozen(&self) -> Result<bool, String> {
        Ok(self.path(LOCK).exists() && self.lock()?.state == State::Frozen)
    }

    /// A value as the TOML text of a file of the store, opened by the settings' header.
    pub fn serialise<T: Serialize>(&self, value: &T) -> Result<String, String> {
        let text = toml::to_string(value).map_err(|error| error.to_string())?;
        self.opened(&text)
    }

    /// A TOML text opened by the settings' header, if they have one.
    fn opened(&self, text: &str) -> Result<String, String> {
        let settings = self.settings()?;
        match settings.header()? {
            Some(header) => Ok(format!("{header}\n{text}")),
            None => Ok(text.to_owned()),
        }
    }

    /// Writes the lock whole, opened by the settings' header and then by a line of its own.
    pub fn write_lock(&self, lock: &Lock) -> Result<(), String> {
        let text = toml::to_string(lock).expect("the lock serialises");
        let managed = "# Managed by four-loops: do not edit. `four-loops adopt` records a change, \
                       `four-loops restore` undoes one.\n";
        let text = self.opened(&format!("{managed}{text}"))?;
        put(&self.path(LOCK), text.as_bytes()).map_err(|error| format!("{LOCK}: {error}"))
    }

    pub fn settings(&self) -> Result<Settings, String> {
        let path = self.path(SETTINGS);
        if path.exists() { read_toml(&path) } else { Ok(Settings::default()) }
    }

    pub fn code(&self) -> Result<Code, String> {
        let path = self.path(CODE);
        if path.exists() { read_toml(&path) } else { Ok(Code::default()) }
    }

    /// The records of one folder, `decisions` or `differences`, each with its path; a record
    /// that does not parse, or whose identifier is not its file's name, is a problem.
    pub fn records<T: serde::de::DeserializeOwned>(&self, folder: &str, id: fn(&T) -> &str) -> (Vec<T>, Problems) {
        let mut records = Vec::new();
        let mut problems = Vec::new();
        for (relative, text) in self.texts(folder, "toml") {
            match toml::from_str::<T>(&text) {
                Ok(record) if format!("{folder}/{}.toml", id(&record)) == relative => records.push(record),
                Ok(record) => problems.push((relative, format!("holds the record {}: name it after it", id(&record)))),
                Err(error) => problems.push((relative, error.message().to_owned())),
            }
        }
        (records, problems)
    }

    /// The entries, each `<stem>.<locale>.md` at the top of the store, with its path; an entry
    /// that does not parse is a problem.
    pub fn entries(&self) -> (Vec<(String, Entry)>, Problems) {
        let mut entries = Vec::new();
        let mut problems = Vec::new();
        let texts =
            self.texts("", "md").into_iter().filter(|(path, _)| Kind::of(path, true) == Some(Kind::Translation));
        for (relative, text) in texts {
            match Entry::read(&text) {
                Ok(entry) => entries.push((relative, entry)),
                Err(error) => problems.push((relative, error)),
            }
        }
        (entries, problems)
    }

    /// The texts of the files of one folder of the store, `""` for its top, with one
    /// extension, by relative path.
    fn texts(&self, folder: &str, extension: &str) -> Vec<(String, String)> {
        let Ok(items) = fs::read_dir(self.path(folder)) else { return vec![] };
        let mut texts: Vec<(String, String)> = items
            .filter_map(|item| item.ok().map(|item| item.path()))
            .filter(|path| path.extension().is_some_and(|e| e == extension) && path.is_file())
            .filter_map(|path| {
                let name = path.file_name()?.to_string_lossy().into_owned();
                let relative = if folder.is_empty() { name } else { format!("{folder}/{name}") };
                fs::read_to_string(&path).ok().map(|text| (relative, text))
            })
            .collect();
        texts.sort();
        texts
    }
}

/// The concepts of the stores, each with the folders of the stores that define it: those that
/// records may name.
pub type Concepts = BTreeMap<String, BTreeSet<String>>;

/// The concepts that entries define, by their managed paths: each entry's concept and the
/// declarations that it translates, with its store's folder.
pub fn concepts(entries: &[(String, Entry)]) -> Concepts {
    let mut concepts = Concepts::new();
    for (path, entry) in entries {
        for name in std::iter::once(&entry.front.concept).chain(&entry.front.alloy) {
            concepts.entry(name.clone()).or_default().insert(located(path).0.to_owned());
        }
    }
    concepts
}

/// The vocabulary of entries, decisions and a code binding: the words that the entries
/// reject, the names that accepted rulings retire, and the homes and paths of the binding.
pub fn vocabulary(entries: &[(String, Entry)], decisions: &[Decision], code: &Code) -> Result<Vocabulary, String> {
    let rejected = entries
        .iter()
        .flat_map(|(_, entry)| entry.front.avoid.iter().filter_map(|word| word.rejected(&entry.front.concept)))
        .collect();
    let retired = decisions
        .iter()
        .filter(|d| d.status == DecisionStatus::Accepted)
        .flat_map(|d| {
            d.retires.iter().map(|r| Retired {
                name: r.name.clone(),
                replaced_by: r.replaced_by.clone(),
                decision: d.id.clone(),
            })
        })
        .collect();
    let homes = code
        .concept
        .iter()
        .flat_map(|(concept, binding)| binding.home.iter().map(|name| (name.clone(), concept.clone())))
        .collect();
    let paths: Vec<(String, String)> = code
        .concept
        .iter()
        .flat_map(|(concept, binding)| binding.paths.iter().map(|path| (path.clone(), concept.clone())))
        .collect();
    Vocabulary::new(rejected, retired, homes, &paths)
}

/// A TOML file read into a value, or why it cannot be.
pub fn read_toml<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    toml::from_str(&text).map_err(|error| format!("{}: {}", path.display(), error.message()))
}

/// Replaces a file's content through a temporary file in its folder and a rename, so that no
/// reader ever sees it half written; a file replaced keeps its permissions.
pub fn put(file: &Path, content: &[u8]) -> std::io::Result<()> {
    let folder = file.parent().expect("a file of the store is in a folder");
    let mut temporary = tempfile::NamedTempFile::new_in(folder)?;
    temporary.write_all(content)?;
    if let Ok(metadata) = fs::metadata(file) {
        temporary.as_file().set_permissions(metadata.permissions())?;
    }
    temporary.persist(file)?;
    Ok(())
}

/// A path with `.` and `..` resolved without touching the file system.
pub fn normalise(path: &Path) -> PathBuf {
    let mut normal = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normal.pop();
            }
            other => normal.push(other),
        }
    }
    normal
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(items: &[(&str, &str)]) -> BTreeMap<String, String> {
        items.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn changes_name_files_added_edited_and_deleted() {
        let recorded = map(&[("a", "1"), ("b", "2"), ("c", "3")]);
        let current = map(&[("a", "1"), ("b", "9"), ("d", "4")]);
        let expected = [Change::Edited("b".into()), Change::Deleted("c".into()), Change::Added("d".into())];
        assert_eq!(changes(&recorded, &current), expected);
    }

    #[test]
    fn kinds_follow_the_pairs_layout() {
        let layout = [
            ("kernel.als", Some(Kind::Spec)),
            ("relation.en-GB.md", Some(Kind::Translation)),
            ("base-relation.zh-Hant-TW.md", Some(Kind::Translation)),
            ("decisions/R12.toml", Some(Kind::Decision)),
            ("differences/D1.toml", Some(Kind::Difference)),
            ("code.toml", Some(Kind::Code)),
            ("README.md", Some(Kind::Boilerplate)),
            // The folders of layout 1, and an entry without a locale or in none.
            ("spec/kernel.als", None),
            ("en/relation.md", None),
            ("relation.md", None),
            ("relation.english.md", None),
            ("sub/x.als", None),
            ("notes.txt", None),
            // A file is named.
            (".als", None),
            (".en-GB.md", None),
            ("decisions/.toml", None),
            ("differences/.toml", None),
            // A plain path: none that could leave its folder.
            ("../x.als", None),
            ("./x.als", None),
            ("decisions//x.toml", None),
            ("x\\y.als", None),
        ];
        for (path, kind) in layout {
            assert_eq!(Kind::of(path, true), kind, "{path}");
        }
        // A domain's store holds only the specification, entries and `code.toml`.
        let domain = [
            ("edge.als", Some(Kind::Spec)),
            ("edge.en-GB.md", Some(Kind::Translation)),
            ("code.toml", Some(Kind::Code)),
            ("four-loops.toml", None),
            ("baseline.toml", None),
            ("README.md", None),
            (".gitignore", None),
            ("decisions/R1.toml", None),
            ("differences/D1.toml", None),
        ];
        for (path, kind) in domain {
            assert_eq!(Kind::of(path, false), kind, "{path} in a domain");
        }
    }

    #[test]
    fn a_locale_is_a_bcp_47_tag_in_its_usual_case() {
        for tag in ["fr", "en-GB", "en-US", "zh-Hant-TW", "es-419", "sr-Latn"] {
            assert!(is_locale(tag), "{tag} is a locale");
        }
        for tag in ["en_GB", "EN-gb", "english", "en-GB-oxendict", "", "e", "en-", "en-gb", "zh-hant"] {
            assert!(!is_locale(tag), "{tag} is no locale");
        }
    }

    /// An open question recorded while the store was frozen.
    const QUESTION: &str = "id = \"Q9\"\nkind = \"open-question\"\nstatus = \"open\"\ntitle = \"t\"\npending = true\n";
    /// A difference recorded while the store was frozen.
    const DIFFERENCE: &str = "id = \"D9\"\nconcepts = []\nclass = \"code-defect\"\nsummary = \"s\"\n\
                              disposition = \"acknowledged\"\npending = true\n";
    const BASELINE_TWO: &str = "[[accepted]]\nrule = \"homeless\"\nname = \"Old\"\n\n\
                                [[accepted]]\nrule = \"retired\"\nname = \"Holder\"\n";
    const BASELINE_ONE: &str = "[[accepted]]\nrule = \"homeless\"\nname = \"Old\"\n";

    /// Each change of a file: added, edited and deleted, with the texts before and after.
    fn every_change(path: &str, text: &'static str) -> [(Change, Option<&'static str>, Option<&'static str>); 3] {
        [
            (Change::Added(path.into()), None, Some(text)),
            (Change::Edited(path.into()), Some(text), Some(text)),
            (Change::Deleted(path.into()), Some(text), None),
        ]
    }

    #[test]
    fn meaning_settings_and_boilerplate_change_only_while_open() {
        for path in ["k.als", "r.en-GB.md", "four-loops.toml", "README.md", ".gitignore"] {
            for (change, before, after) in every_change(path, "x = 1\n") {
                assert_eq!(refusal(State::Open, &change, before, after), None, "{change:?}");
                assert!(refusal(State::Frozen, &change, before, after).is_some(), "{change:?}");
            }
        }
    }

    #[test]
    fn the_code_binding_changes_in_either_state() {
        for (change, before, after) in every_change("code.toml", "[concept.Relation]\nhome = [\"Relation\"]\n") {
            assert_eq!(refusal(State::Open, &change, before, after), None, "{change:?}");
            assert_eq!(refusal(State::Frozen, &change, before, after), None, "{change:?}");
        }
    }

    #[test]
    fn decisions_and_differences_change_freely_while_open() {
        for (path, text) in [("decisions/Q9.toml", QUESTION), ("differences/D9.toml", DIFFERENCE)] {
            for (change, before, after) in every_change(path, text) {
                assert_eq!(refusal(State::Open, &change, before, after), None, "{change:?}");
            }
        }
    }

    #[test]
    fn a_frozen_store_records_only_new_decisions_that_await_the_owner() {
        let added = Change::Added("decisions/Q9.toml".into());
        assert_eq!(refusal(State::Frozen, &added, None, Some(QUESTION)), None);
        let proposed = QUESTION.replace("open-question", "ruling").replace("\"open\"", "\"proposed\"");
        assert_eq!(refusal(State::Frozen, &added, None, Some(&proposed.replace("pending = true\n", ""))), None);
        let ruling = QUESTION.replace("open-question", "ruling");
        let not_pending = QUESTION.replace("pending = true\n", "");
        let settled = QUESTION.replace("status = \"open\"", "status = \"settled\"");
        for text in [&ruling, &not_pending, &settled] {
            assert!(refusal(State::Frozen, &added, None, Some(text)).is_some(), "{text}");
        }
        let edited = Change::Edited("decisions/Q9.toml".into());
        assert!(refusal(State::Frozen, &edited, Some(QUESTION), Some(&QUESTION.replace("\"t\"", "\"u\""))).is_some());
        let deleted = Change::Deleted("decisions/Q9.toml".into());
        assert!(refusal(State::Frozen, &deleted, Some(QUESTION), None).is_some());
    }

    #[test]
    fn a_frozen_store_records_only_new_differences_pending() {
        let added = Change::Added("differences/D9.toml".into());
        assert_eq!(refusal(State::Frozen, &added, None, Some(DIFFERENCE)), None);
        let not_pending = DIFFERENCE.replace("pending = true\n", "");
        assert!(refusal(State::Frozen, &added, None, Some(&not_pending)).is_some());
        let edited = Change::Edited("differences/D9.toml".into());
        let summary = DIFFERENCE.replace("\"s\"", "\"r\"");
        assert!(refusal(State::Frozen, &edited, Some(DIFFERENCE), Some(&summary)).is_some());
        let deleted = Change::Deleted("differences/D9.toml".into());
        assert!(refusal(State::Frozen, &deleted, Some(DIFFERENCE), None).is_some());
    }

    #[test]
    fn an_acknowledgement_is_accepted_in_either_state() {
        let records = [("decisions/Q9.toml", QUESTION, "\"t\""), ("differences/D9.toml", DIFFERENCE, "\"s\"")];
        for (path, text, another_field) in records {
            let edited = Change::Edited(path.into());
            let acknowledged = text.replace("pending = true\n", "");
            for state in [State::Open, State::Frozen] {
                assert_eq!(refusal(state, &edited, Some(text), Some(&acknowledged)), None, "{path}");
            }
            // Laid out differently, the record still changes only in that it is pending no more.
            let reordered = format!("pending = false\n{acknowledged}");
            assert_eq!(refusal(State::Frozen, &edited, Some(text), Some(&reordered)), None, "{path}");
            let more = acknowledged.replace(another_field, "\"other\"");
            assert!(refusal(State::Frozen, &edited, Some(text), Some(&more)).is_some(), "{path}: more than that");
            assert!(
                refusal(State::Frozen, &edited, Some(&acknowledged), Some(text)).is_some(),
                "{path}: pending again"
            );
            assert!(refusal(State::Frozen, &edited, None, Some(&acknowledged)).is_some(), "{path}: never pending");
        }
    }

    #[test]
    fn the_baseline_only_shrinks_in_either_state() {
        let shrinks = "the baseline only shrinks: four-loops sweep --write-baseline on an open store accepts current \
                       violations, for the owner to approve";
        let edited = Change::Edited("baseline.toml".into());
        let added = Change::Added("baseline.toml".into());
        let renamed = BASELINE_TWO.replace("\"Holder\"", "\"Piece\"");
        let ruled = BASELINE_TWO.replace("\"retired\"", "\"rejected\"");
        for state in [State::Open, State::Frozen] {
            assert_eq!(refusal(state, &edited, Some(BASELINE_TWO), Some(BASELINE_ONE)), None);
            assert_eq!(refusal(state, &Change::Deleted("baseline.toml".into()), Some(BASELINE_TWO), None), None);
            assert_eq!(refusal(state, &added, None, Some("")), None);
            for after in [BASELINE_TWO, renamed.as_str(), ruled.as_str()] {
                let refused = refusal(state, &edited, Some(BASELINE_ONE), Some(after));
                assert_eq!(refused.as_deref(), Some(shrinks), "{after}");
            }
            assert_eq!(refusal(state, &added, None, Some(BASELINE_ONE)).as_deref(), Some(shrinks), "absent is empty");
            assert!(refusal(state, &edited, Some(BASELINE_TWO), Some("[[accepted]]\nrule = 1\n")).is_some());
        }
    }

    #[test]
    fn line_endings_do_not_change_a_file_digest() {
        assert_eq!(file_digest(b"a = 1\r\nb = 2\r\n"), file_digest(b"a = 1\nb = 2\n"));
        assert_eq!(file_digest(b"a = 1\n"), digest(b"a = 1\n"), "the digest of a file with `\\n` is unchanged");
        assert_ne!(file_digest(b"a = 1\r\n"), file_digest(b"a = 2\n"));
    }

    #[test]
    fn digests_are_sha256_in_hexadecimal() {
        assert_eq!(digest(b"abc"), "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn a_git_root_ends_the_search_for_a_store() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        fs::create_dir_all(root.join(DIR)).unwrap();
        fs::create_dir_all(root.join(".worktree/plan/src")).unwrap();
        fs::write(root.join(".worktree/plan/.git"), "gitdir: elsewhere\n").unwrap();
        fs::create_dir_all(root.join("src/deep")).unwrap();
        assert_eq!(Store::find(&root.join("src/deep")).map(|store| store.root), Some(root.to_path_buf()));
        assert!(Store::find(&root.join(".worktree/plan/src")).is_none(), "a worktree is a project of its own");
    }

    /// A project in a scratch folder: a git repository, a root store, and a store in each of
    /// the domain folders given, each holding a file, since an empty one is no store.
    fn project(domains: &[&str]) -> (tempfile::TempDir, Store) {
        let folder = tempfile::tempdir().unwrap();
        fs::create_dir_all(folder.path().join(".git")).unwrap();
        for domain in std::iter::once(&"").chain(domains) {
            fs::create_dir_all(folder.path().join(domain).join(DIR)).unwrap();
            fs::write(folder.path().join(domain).join(DIR).join("x.als"), "sig X {}\n").unwrap();
        }
        let store = Store::at(folder.path());
        (folder, store)
    }

    #[test]
    fn a_file_has_the_root_and_the_domains_on_its_path() {
        let (_folder, store) = project(&["src/engine", "src/engine/plan", "src/engine-x", "src/answer"]);
        fs::create_dir_all(store.root.join("src/engine/plan/deep")).unwrap();
        let stores = Stores::read(&store, true);
        let folders = |path: &str| stores.of(path).into_iter().map(|(folder, _)| folder).collect::<Vec<_>>();
        assert_eq!(folders("src/engine/plan/deep/a.rs"), ["", "src/engine", "src/engine/plan"]);
        assert_eq!(folders("src/engine-x/a.rs"), ["", "src/engine-x"]);
        assert_eq!(folders("src/engine"), ["", "src/engine"]);
        assert_eq!(folders("README.md"), [""]);
        assert_eq!(stores.nearest("src/engine/plan/deep/a.rs"), "src/engine/plan");
        assert_eq!(stores.nearest("src/main.rs"), "");
        // From any of its folders, the project's store is the root's, the topmost.
        let found = Store::find(&store.root.join("src/engine/plan/deep")).map(|store| store.root);
        assert_eq!(found, Some(store.root.clone()));
        // Without a walk, the domains are those whose files the lock records.
        assert_eq!(Stores::read(&store, false).all().count(), 1);
        let files = BTreeMap::from([("src/answer/.concepts/plan.als".to_owned(), "sha256:0".to_owned())]);
        fs::write(store.path(LOCK), toml::to_string(&Lock { files, ..Lock::default() }).unwrap()).unwrap();
        let recorded = Stores::read(&store, false);
        assert_eq!(recorded.all().map(|(folder, _)| folder).collect::<Vec<_>>(), ["", "src/answer"]);
    }

    #[test]
    fn a_managed_path_names_its_store() {
        let places = [
            ("src/engine/.concepts/edge.als", ("src/engine", "edge.als")),
            ("relation.als", ("", "relation.als")),
            ("decisions/R1.toml", ("", "decisions/R1.toml")),
        ];
        for (path, (folder, file)) in places {
            assert_eq!((located(path), managed(folder, file).as_str()), ((folder, file), path), "{path}");
        }
        let kinds = [
            ("src/engine/.concepts/edge.en-GB.md", Some(Kind::Translation)),
            ("src/engine/.concepts/code.toml", Some(Kind::Code)),
            ("src/engine/.concepts/four-loops.toml", None),
            ("src/engine/.concepts/decisions/R1.toml", None),
            // A domain's folder is a plain path, as a file's is.
            ("../x/.concepts/edge.als", None),
            ("four-loops.toml", Some(Kind::Settings)),
        ];
        for (path, kind) in kinds {
            assert_eq!(Kind::at(path), kind, "{path}");
        }
        let (_folder, store) = project(&["src/engine"]);
        let engine = store.root.join("src/engine");
        assert_eq!(store.file("src/engine/.concepts/edge.als"), engine.join(".concepts/edge.als"));
        assert_eq!(store.file("relation.als"), store.dir.join("relation.als"));
        // A bare name is the root store's wherever it is typed; from a domain's folder,
        // `.concepts/` is the domain's; a domain's file is named from the project's root, from
        // anywhere in it; a store's folder exists, so that no typo makes up a domain.
        let from_root = "src/engine/.concepts/edge.als";
        let absolute = engine.join(".concepts/edge.als").to_string_lossy().into_owned();
        let given = [
            ("edge.als", engine.clone(), Some("edge.als")),
            (".concepts/edge.als", engine.clone(), Some(from_root)),
            (".concepts/edge.als", store.root.clone(), Some("edge.als")),
            (from_root, store.root.clone(), Some(from_root)),
            (from_root, store.root.join("src"), Some(from_root)),
            (absolute.as_str(), store.root.clone(), Some(from_root)),
            ("src/engin/.concepts/edge.als", store.root.clone(), None),
        ];
        for (path, current, expected) in given {
            assert_eq!(store.relative(Path::new(path), &current).as_deref(), expected, "{path} from {current:?}");
        }
    }

    #[test]
    fn stores_on_one_path_are_related_and_siblings_are_not() {
        let (_folder, store) = project(&["src/engine", "src/engine/plan", "src/answer"]);
        let stores = Stores::read(&store, true);
        // One store, a store and one above it, however far: related.
        assert!(stores.related("src/engine/a.rs", "src/engine/b.rs", &[]));
        assert!(stores.related("src/engine/a.rs", "src/main.rs", &[]));
        assert!(stores.related("src/main.rs", "src/engine/plan/a.rs", &[]));
        assert!(stores.related("src/engine/plan/a.rs", "src/engine/a.rs", &[]));
        // Siblings: not, unless a home of a store above both names the type.
        assert!(!stores.related("src/engine/a.rs", "src/answer/a.rs", &[]));
        assert!(!stores.related("src/engine/plan/a.rs", "src/answer/a.rs", &[]));
        assert!(stores.related("src/engine/a.rs", "src/answer/a.rs", &[""]));
        assert!(!stores.related("src/engine/a.rs", "src/answer/a.rs", &["src/engine"]), "not above both");
    }

    #[test]
    fn paths_resolve_against_the_store_whichever_way_they_are_given() {
        let store = Store::at(Path::new("/p"));
        let here = Path::new("/p/src");
        assert_eq!(store.relative(Path::new("/p/.concepts/r.en-GB.md"), here).as_deref(), Some("r.en-GB.md"));
        assert_eq!(store.relative(Path::new("../.concepts/k.als"), here).as_deref(), Some("k.als"));
        assert_eq!(store.relative(Path::new("r.en-GB.md"), here).as_deref(), Some("r.en-GB.md"));
        assert_eq!(store.relative(Path::new("/p/src/main.rs"), here), None);
        assert_eq!(
            store.relative(Path::new(".concepts/code.toml"), Path::new("/elsewhere")).as_deref(),
            Some("code.toml")
        );
    }
}
