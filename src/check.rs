//! The store's check: its integrity against the lock, its records, its translations and its
//! specification, which Alloy checks. Results of the specification's checks are cached by a
//! digest of the specification and of the runner's setup, so that the check of an unchanged
//! store starts no JVM.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use toml::value::Datetime;

use crate::alloy::{Runner, Setup};
use crate::checks::{self, Checks, Report};

/// The sources of the checks and of the reading of the specification that they derive
/// from, whose digests key the cache: a change to either runs Alloy again.
const CHECKS: &str = include_str!("checks.rs");
const SPEC: &str = include_str!("spec.rs");
use crate::records::{self, Decision, Difference};
use crate::spec::{self, Coverage, Description};
use crate::store::{self, Kind, Store};
use crate::translation::Entry;
use crate::vocabulary::Avoid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Error,
    Warning,
}

/// One thing the check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub level: Level,
    pub area: &'static str,
    pub message: String,
}

/// What the check found, and the report of the specification's checks when they ran.
#[derive(Debug, Default)]
pub struct Outcome {
    pub findings: Vec<Finding>,
    pub alloy: Option<Report>,
    /// Whether the specification's checks came from the cache.
    pub cached: bool,
}

impl Outcome {
    /// Whether the store passes: no error, and no command of Alloy past its deadline, which
    /// can leave every verdict decided, as a joint run does, yet the check undecided.
    pub fn passed(&self) -> bool {
        self.findings.iter().all(|finding| finding.level == Level::Warning)
            && self.alloy.as_ref().is_none_or(|report| report.undecided == 0)
    }

    fn add(&mut self, level: Level, area: &'static str, message: impl Into<String>) {
        self.findings.push(Finding { level, area, message: message.into() });
    }

    fn extend(&mut self, level: Level, area: &'static str, messages: impl IntoIterator<Item = String>) {
        self.findings.extend(messages.into_iter().map(|message| Finding { level, area, message }));
    }
}

/// How to check.
pub struct Options {
    /// Run Alloy again even if the cache holds the specification's results.
    pub fresh: bool,
    pub today: Datetime,
}

/// The specification's files and their texts, by absolute path, and a digest of them all.
pub struct Sources {
    pub root: std::path::PathBuf,
    pub texts: BTreeMap<String, String>,
    pub digest: String,
}

impl Sources {
    /// The root module and every module in its folder, subfolders included, which it may
    /// open: the files that the runner counts as the specification's own, wherever `root`
    /// puts them. None when the store has no specification yet.
    pub fn read(store: &Store, root: &str) -> Result<Option<Sources>, String> {
        let root = store.path(root);
        if !root.is_file() {
            return Ok(None);
        }
        let mut texts = BTreeMap::new();
        let mut folders: Vec<std::path::PathBuf> = root.parent().map(Path::to_path_buf).into_iter().collect();
        while let Some(folder) = folders.pop() {
            for item in fs::read_dir(&folder).map_err(|error| format!("{}: {error}", folder.display()))? {
                let path = item.map_err(|error| error.to_string())?.path();
                if path.is_dir() {
                    folders.push(path);
                } else if path == root || path.extension().is_some_and(|e| e == "als") {
                    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
                    texts.insert(path.to_string_lossy().into_owned(), text);
                }
            }
        }
        let all: String = texts.iter().map(|(path, text)| format!("{path}\n{text}\n")).collect();
        let digest = store::digest(format!("{}\n{all}", root.display()).as_bytes());
        Ok(Some(Sources { root, texts, digest }))
    }
}

/// The description of the specification and the report of its checks, from the cache when
/// both are there for the same digests, else from a runner started for them. `checks` false
/// asks for the description only.
pub fn analyse(
    store: &Store,
    sources: &Sources,
    fresh: bool,
    checks: bool,
) -> Result<(Description, Option<Report>, bool), String> {
    let settings = store.settings()?;
    let cache = store.cache();
    let setup = Setup::from_environment(&settings.alloy, &cache)?;
    // The checks derived depend on this version's code as much as on the specification.
    let code = format!("{}\n{}", store::digest(CHECKS.as_bytes()), store::digest(SPEC.as_bytes()));
    let derived = format!("{}\n{code}\n{:?}", env!("CARGO_PKG_VERSION"), settings.spec);
    let key = store::digest(format!("{}\n{}\n{derived}", sources.digest, setup.fingerprint()).as_bytes());
    let described = store::digest(format!("{}\n{}", sources.digest, setup.fingerprint()).as_bytes());
    let described = cache.join(format!("describe-{}.json", &described[7..23]));
    let reported = cache.join(format!("report-{}.json", &key[7..23]));
    let read = |path: &Path| fs::read_to_string(path).ok();
    if !fresh {
        let description = read(&described).and_then(|text| serde_json::from_str::<Description>(&text).ok());
        let report = read(&reported).and_then(|text| serde_json::from_str::<Report>(&text).ok());
        match (description, report) {
            (Some(description), Some(report)) => return Ok((description, Some(report), true)),
            (Some(description), None) if !checks => return Ok((description, None, true)),
            _ => {}
        }
    }
    fs::create_dir_all(&cache).map_err(|error| format!("{}: {error}", cache.display()))?;
    let mut runner = Runner::start(&setup)?;
    let description: Description = serde_json::from_value(runner.load("main", &sources.root)?)
        .map_err(|error| format!("the runner's description: {error}"))?;
    fs::write(&described, serde_json::to_string(&description).expect("serialises"))
        .map_err(|error| error.to_string())?;
    if !checks {
        return Ok((description, None, false));
    }
    let scratch = tempfile::tempdir_in(&cache).map_err(|error| error.to_string())?;
    let context = checks::Context {
        setup: &setup,
        root: &sources.root,
        scratch: scratch.path(),
        description: &description,
        settings: &settings.spec,
    };
    let report = Checks::new(runner, context).run()?;
    if report.undecided == 0 {
        fs::write(&reported, serde_json::to_string(&report).expect("serialises")).map_err(|error| error.to_string())?;
    }
    Ok((description, Some(report), false))
}

/// Checks the store.
pub fn run(store: &Store, options: &Options) -> Result<Outcome, String> {
    let mut outcome = Outcome::default();
    let lock = store.lock()?;
    let digests = store.digests().map_err(|error| error.to_string())?;
    // A file with no place in the store is neither adopted nor restored: it is named below.
    let managed = store::changes(&lock.files, &digests).into_iter().filter(|change| Kind::of(change.path()).is_some());
    let outside = managed.map(|change| {
        let what = match &change {
            store::Change::Added(_) => "was added",
            store::Change::Edited(_) => "was edited",
            store::Change::Deleted(_) => "was deleted",
        };
        let path = change.path();
        format!(
            "{path} {what} outside four-loops: `four-loops adopt {path}` validates and records it, `four-loops restore {path}` undoes it"
        )
    });
    outcome.extend(Level::Error, "integrity", outside);
    let placeless = digests.keys().filter(|path| Kind::of(path).is_none());
    let placeless = placeless.map(|path| format!("{path} has no place in the store: move it out of `.concepts/`"));
    outcome.extend(Level::Error, "integrity", placeless);
    let settings = store.settings()?;
    let code = store.code()?;
    let (entries, entry_problems) = store.entries();
    let (decisions, decision_problems) = store.records::<Decision>("decisions", |d| &d.id);
    let (differences, difference_problems) = store.records::<Difference>("differences", |d| &d.id);
    let unread = entry_problems.iter().chain(&decision_problems).chain(&difference_problems);
    outcome.extend(Level::Error, "records", unread.map(|(path, problem)| format!("{path}: {problem}")));
    let ruled = records::decision_problems(&decisions).into_iter();
    outcome.extend(Level::Error, "decisions", ruled.map(|problem| format!("{}: {}", problem.id, problem.message)));
    let mut concepts: BTreeSet<String> = entries.iter().map(|(_, entry)| entry.front.concept.clone()).collect();
    // The concepts that an avoided word's `allow` names, each of which an entry must translate.
    let allowed = entries.iter().flat_map(|(path, entry)| {
        let tables = entry.front.avoid.iter().filter_map(|avoid| match avoid {
            Avoid::Table(table) => Some(table),
            Avoid::Text(_) => None,
        });
        tables.flat_map(move |table| table.allow.iter().map(move |concept| (path, &table.word, concept)))
    });
    let strangers = allowed.filter(|(_, _, concept)| !concepts.contains(*concept)).map(|(path, word, concept)| {
        format!("{path}: `{word}` is allowed in the files of {concept}, which no entry translates")
    });
    outcome.extend(Level::Error, "records", strangers.collect::<Vec<_>>());
    if let Some(sources) = Sources::read(store, &settings.spec.root)? {
        // No jar, or a folder of natives that is not one, is the environment's, not the store's.
        Setup::from_environment(&settings.alloy, &store.cache())?;
        match analyse(store, &sources, options.fresh, true) {
            Ok((description, report, cached)) => {
                concepts.extend(description.declarations().keys().map(|name| name.to_string()));
                specification(&mut outcome, &description, &entries, &decisions, &sources.texts);
                outcome.alloy = report;
                outcome.cached = cached;
            }
            Err(error) => outcome.add(Level::Error, "specification", error),
        }
        let authorised =
            lock.spec_decision.as_ref().is_some_and(|id| decisions.iter().any(|d| &d.id == id && d.authorises()));
        if !authorised {
            outcome.add(
                Level::Error,
                "authorised",
                "the recorded specification cites no accepted ruling: adopt it with `--decision <id>`",
            );
        }
    }
    let differing = records::difference_problems(&differences, &decisions, &concepts, options.today).into_iter();
    outcome.extend(
        Level::Error,
        "differences",
        differing.map(|problem| format!("{}: {}", problem.id, problem.message)),
    );
    let pending = decisions.iter().filter(|d| d.pending).map(|d| &d.id);
    let pending = pending.chain(differences.iter().filter(|d| d.pending).map(|d| &d.id));
    outcome.extend(Level::Warning, "records", pending.map(|id| format!("{id} awaits the owner's acknowledgement")));
    let unbound = code.concept.keys().filter(|concept| !concepts.contains(*concept));
    let unbound = unbound.map(|concept| format!("code.toml binds {concept}, which the store does not define"));
    outcome.extend(Level::Error, "code", unbound);
    let verdicts = outcome.alloy.iter().flat_map(|report| &report.verdicts);
    let failed: Vec<_> = verdicts.filter(|verdict| !verdict.passed).cloned().collect();
    for verdict in failed {
        outcome.add(Level::Error, verdict.kind.word(), format!("{}: {}", verdict.subject, verdict.detail));
    }
    Ok(outcome)
}

/// The findings of the specification against its entries and decisions: coverage, steps,
/// and annotations that cite decisions which do not exist.
fn specification(
    outcome: &mut Outcome,
    description: &Description,
    entries: &[(String, Entry)],
    decisions: &[Decision],
    texts: &BTreeMap<String, String>,
) {
    for finding in spec::coverage(description, entries, texts) {
        let message = match finding {
            Coverage::Untranslated(name) => {
                format!("{name} has no English entry: write one under en/, or mark it `--@ four-loops/aux`")
            }
            Coverage::Unknown { entry, name } => {
                format!("{entry} translates {name}, which the specification does not declare")
            }
            Coverage::Tier { entry, name } => format!("{entry} is a derived term, but {name} is not a function"),
            Coverage::Stale { entry } => {
                format!("{entry} is out of step with the specification: redraft it, then `four-loops adopt {entry}`")
            }
            Coverage::Unapproved { entry } => {
                format!("{entry} was never approved: `four-loops adopt {entry}` records it")
            }
            Coverage::Unreadable { entry, reason } => format!("{entry}: its fragment cannot be read: {reason}"),
        };
        outcome.add(Level::Error, "translations", message);
    }
    let ids: BTreeSet<&str> = decisions.iter().map(|d| d.id.as_str()).collect();
    let declarations = description.sigs.iter().map(|s| &s.span).chain(description.functions.iter().map(|f| &f.span));
    let paragraphs = declarations.chain(description.facts.iter().chain(&description.assertions).map(|p| &p.span));
    // Each place once: the atoms of an enumeration share their line, and its annotations.
    let places: BTreeSet<(&str, usize)> = paragraphs.map(|span| (span.file.as_str(), span.line)).collect();
    let mut short: BTreeMap<&str, usize> = BTreeMap::new();
    for (file, line) in places {
        let text = texts.get(file).map(String::as_str).unwrap_or("");
        for annotation in spec::annotations(text, line) {
            *short.entry(file).or_default() += usize::from(spec::SHORT.contains(&annotation.key.as_str()));
            if annotation.key.strip_prefix(spec::NAMESPACE).is_some_and(|name| !spec::NAMES.contains(&name)) {
                let known = spec::NAMES.map(|name| format!("`{}{name}`", spec::NAMESPACE)).join(", ");
                let message = format!("{file}:{line}: four-loops reads no `{}`, but {known}", annotation.key);
                outcome.add(Level::Error, "annotations", message);
            }
            let cited = annotation.value.split(',').map(str::trim);
            for id in cited.filter(|id| annotation.is("decision") && !ids.contains(id)) {
                outcome.add(Level::Error, "decisions", format!("{file}:{line} cites {id}, which no record holds"));
            }
        }
    }
    let short = short.into_iter().filter(|(_, count)| *count > 0).map(|(file, count)| {
        format!(
            "{file}: annotations in a short form, read for now ({count}): write `--@ {}decision:` and `--@ {}aux`",
            spec::NAMESPACE,
            spec::NAMESPACE
        )
    });
    outcome.extend(Level::Warning, "annotations", short.collect::<Vec<_>>());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Undecided is no pass (`docs/reference/commands.md`, status 3), even when every verdict
    /// was decided after a joint run passed its deadline.
    #[test]
    fn an_undecided_command_is_no_pass() {
        let warning = Finding { level: Level::Warning, area: "records", message: "Q1 awaits".into() };
        let decided = Outcome { findings: vec![warning.clone()], alloy: Some(Report::default()), cached: false };
        assert!(decided.passed());
        let undecided = Report { undecided: 1, ..Report::default() };
        assert!(!Outcome { findings: vec![warning], alloy: Some(undecided), cached: false }.passed());
    }
}
