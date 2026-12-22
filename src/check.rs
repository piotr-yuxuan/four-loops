//! The store's check: its integrity against the lock, its records, its translations and its
//! specification, which Alloy checks, each store's in its own assembly. Results of the
//! specification's checks are cached by a digest of each assembly and of the runner's setup,
//! so that the check of an unchanged assembly starts no JVM.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use toml::value::Datetime;

use crate::claim::alloy::{Runner, Setup};
use crate::claim::checks::{self, Checks, Report};

/// The sources of the checks, of the reading of the specification that they derive from,
/// and of its assembly, whose digests key the cache: a change to any runs Alloy again.
const CHECKS: &str = include_str!("claim/checks.rs");
const SPEC: &str = include_str!("claim/description.rs");
const ASSEMBLY: &str = include_str!("assembly.rs");
use crate::assembly::{self, Assembly, Sources};
use crate::claim::description::{self as spec, Coverage, Description};
use crate::records::{self, Decision, Difference};
use crate::store::{self, Concepts, Kind, Store, Stores};
use crate::translation::Entry;
use crate::vocabulary::Avoid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Error,
    /// Nothing is wrong, and the store does not pass: the owner has an answer to give.
    Awaiting,
    Warning,
}

impl std::fmt::Display for Level {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Level::Error => "error",
            Level::Awaiting => "awaiting the owner",
            Level::Warning => "warning",
        })
    }
}

/// What everything that the check found comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Passed,
    Failed,
    /// A command of Alloy passed its deadline, which can leave every check decided, as a joint run
    /// does: neither a pass nor a defect found.
    Undecided,
    /// Nothing failed, and the owner has an answer to give.
    Awaiting,
}

/// One thing the check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub level: Level,
    pub area: &'static str,
    pub message: String,
}

/// The report of the checks of one store's assembly.
#[derive(Debug)]
pub struct Checked {
    /// The store's folder from the project's root, `""` for the root's.
    pub store: String,
    pub report: Report,
    /// Whether the report came from the cache.
    pub cached: bool,
}

/// What the check found, and the report of each assembly whose checks ran, the root's first.
#[derive(Debug, Default)]
pub struct Outcome {
    pub findings: Vec<Finding>,
    pub alloy: Vec<Checked>,
}

impl Outcome {
    pub fn verdict(&self) -> Verdict {
        let found = |level: Level| self.findings.iter().any(|finding| finding.level == level);
        match self.alloy.iter().any(|checked| checked.report.undecided > 0) {
            true => Verdict::Undecided,
            false if found(Level::Error) => Verdict::Failed,
            false if found(Level::Awaiting) => Verdict::Awaiting,
            false => Verdict::Passed,
        }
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

/// The description of the specification and the report of its checks, from the cache when
/// both are there for the same digests, else from a runner started for them. `checks` false
/// asks for the description only.
pub fn analyse(
    store: &Store,
    assembly: &Assembly,
    fresh: bool,
    checks: bool,
) -> Result<(Description, Option<Report>, bool), String> {
    let settings = store.settings()?;
    let cache = store.cache();
    let setup = Setup::from_environment(&settings.alloy, &cache)?;
    // The checks derived depend on this version's code as much as on the specification.
    let code = [CHECKS, SPEC, ASSEMBLY].map(|source| store::digest(source.as_bytes())).join("\n");
    let derived = format!("{}\n{code}\n{:?}", env!("CARGO_PKG_VERSION"), settings.spec);
    let key = store::digest(format!("{}\n{}\n{derived}", assembly.digest, setup.fingerprint()).as_bytes());
    let described = store::digest(format!("{}\n{}\n{code}", assembly.digest, setup.fingerprint()).as_bytes());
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
    assembly.write()?;
    let mut runner = Runner::start(&setup)?;
    let loaded = runner.load("main", &assembly.file).map_err(|error| assembly.message(&error))?;
    let description: Description =
        assembly.locate(serde_json::from_value(loaded).map_err(|error| format!("the runner's description: {error}"))?);
    fs::write(&described, serde_json::to_string(&description).expect("serialises"))
        .map_err(|error| error.to_string())?;
    if !checks {
        return Ok((description, None, false));
    }
    let scratch = tempfile::tempdir_in(&cache).map_err(|error| error.to_string())?;
    let context = checks::Context {
        setup: &setup,
        root: &assembly.file,
        scratch: scratch.path(),
        description: &description,
        settings: &settings.spec,
    };
    let mut report = Checks::new(runner, context).run().map_err(|error| assembly.message(&error))?;
    // An unsat core names its facts by their place in the module.
    report.verdicts.iter_mut().for_each(|verdict| verdict.detail = assembly.message(&verdict.detail));
    if report.undecided == 0 {
        fs::write(&reported, serde_json::to_string(&report).expect("serialises")).map_err(|error| error.to_string())?;
    }
    Ok((description, Some(report), false))
}

/// Checks the store, and the domains' stores below it, which a walk of the tree finds.
pub fn run(store: &Store, options: &Options) -> Result<Outcome, String> {
    let mut outcome = Outcome::default();
    let lock = store.lock()?;
    let stores = Stores::read(store, true);
    let digests = stores.digests().map_err(|error| error.to_string())?;
    // A file with no place in the store is neither adopted nor restored: it is named below.
    let managed = store::changes(&lock.files, &digests).into_iter().filter(|change| Kind::at(change.path()).is_some());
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
    let placeless = digests.keys().filter(|path| Kind::at(path).is_none());
    let placeless = placeless.map(|path| format!("{path} has no place in the store: move it out of `.concepts/`"));
    outcome.extend(Level::Error, "integrity", placeless);
    let recorded: BTreeSet<&str> = lock.files.keys().map(|path| store::located(path).0).collect();
    let unadopted = stores.all().filter(|(folder, _)| !folder.is_empty() && !recorded.contains(folder));
    let unadopted = unadopted.map(|(folder, _)| {
        format!(
            "{folder}/{}/ is a store that the lock does not record yet: `four-loops adopt` records its files",
            store::DIR
        )
    });
    outcome.extend(Level::Warning, "integrity", unadopted.collect::<Vec<_>>());
    let settings = store.settings()?;
    let (entries, entry_problems) = stores.entries();
    let (decisions, decision_problems) = store.records::<Decision>("decisions", |d| &d.id);
    let (differences, difference_problems) = store.records::<Difference>("differences", |d| &d.id);
    let unread = entry_problems.iter().chain(&decision_problems).chain(&difference_problems);
    outcome.extend(Level::Error, "records", unread.map(|(path, problem)| format!("{path}: {problem}")));
    let ruled = records::decision_problems(&decisions).into_iter();
    outcome.extend(Level::Error, "decisions", ruled.map(|problem| format!("{}: {}", problem.id, problem.message)));
    let mut concepts = store::concepts(&entries);
    words(&mut outcome, &entries);
    let locale = &settings.locale;
    let judged = |problem: &String| problem.contains("`locale`") || problem.contains("`[rules]");
    outcome.extend(Level::Error, "settings", settings.problems().into_iter().filter(judged).collect::<Vec<_>>());
    let foreign = entries.iter().filter(|(path, _)| !path.ends_with(&format!(".{locale}.md")));
    let foreign = foreign.map(|(path, _)| format!("{path} is in another locale than the store's, `{locale}`"));
    outcome.extend(Level::Error, "translations", foreign.collect::<Vec<_>>());
    let failures = match Sources::read(&stores) {
        Err(error) => {
            outcome.add(Level::Error, "specification", error);
            None
        }
        Ok(sources) => {
            let (fresh, decisions) = (options.fresh, &decisions);
            let read = Read { store, sources: &sources, entries: &entries, decisions, locale, fresh };
            specifications(&mut outcome, &read, &mut concepts)?
        }
    };
    let followed = decisions.iter().find(|d| lock.spec_decision.as_ref() == Some(&d.id));
    if !lock.accepted(&decisions) {
        match followed.filter(|ruling| ruling.proposed() || ruling.authorises()) {
            Some(Decision { id, .. }) => outcome.add(
                Level::Awaiting,
                "authorised",
                format!(
                    "the specification follows {id}, and the owner has not accepted it as it is: ask them to run \
                     `four-loops decision accept {id}` at a terminal"
                ),
            ),
            None => outcome.add(
                Level::Error,
                "authorised",
                "the specification follows no ruling that stands: `four-loops adopt <file>.als --decision <id>` cites \
                 one, proposed or accepted",
            ),
        }
    } else if let Some(Decision { id, .. }) = followed.filter(|_| records::acceptances(&decisions).next().is_none()) {
        let shown = format!(
            "the specification follows {id}, accepted before four-loops kept what the owner is shown, so that a change \
             of it under {id} would not await them: `four-loops decision accept {id}`, once, at a terminal, has every \
             change await them"
        );
        outcome.add(Level::Warning, "authorised", shown);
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
    let proposed = decisions.iter().filter(|d| d.proposed());
    let proposed = proposed.map(|d| format!("{} is proposed, and awaits the owner's acceptance", d.id));
    outcome.extend(Level::Warning, "records", proposed);
    for (folder, _) in stores.all() {
        let code = stores.code(folder)?;
        let unbound =
            code.concept.into_keys().filter(|concept| !concepts.get(concept).is_some_and(|at| at.contains(folder)));
        let path = store::managed(folder, store::CODE);
        outcome.extend(
            Level::Error,
            "code",
            unbound.map(|concept| format!("{path} binds {concept}, which the store does not define")),
        );
    }
    if let Some((failures, several)) = failures {
        named(&mut outcome, failures, several);
    }
    // A finding that several assemblies make, such as of an annotation of the root's, once.
    let mut seen = BTreeSet::new();
    outcome.findings.retain(|finding| seen.insert((finding.level, finding.area, finding.message.clone())));
    Ok(outcome)
}

/// The findings of the entries' words: each concept that an avoided word's `allow` names must
/// be one that an entry of its store, or of a store below, translates; and a domain's entry
/// cannot redefine a concept of a store above it.
fn words(outcome: &mut Outcome, entries: &[(String, Entry)]) {
    let defines = |folder: &str, concept: &str| {
        let below = |path: &str| store::covers(folder, store::located(path).0);
        entries.iter().any(|(path, entry)| entry.front.concept == concept && below(path))
    };
    let allowed = entries.iter().flat_map(|(path, entry)| {
        let tables = entry.front.avoid.iter().filter_map(|avoid| match avoid {
            Avoid::Table(table) => Some(table),
            Avoid::Text(_) => None,
        });
        tables.flat_map(move |table| table.allow.iter().map(move |concept| (path, &table.word, concept)))
    });
    let strangers = allowed.filter(|(path, _, concept)| !defines(store::located(path).0, concept));
    let strangers = strangers.map(|(path, word, concept)| {
        format!("{path}: `{word}` is allowed in the files of {concept}, which no entry translates")
    });
    outcome.extend(Level::Error, "records", strangers.collect::<Vec<_>>());
    let above = |path: &str, entry: &Entry| {
        let folder = store::located(path).0;
        let defining = entries.iter().filter(|(_, theirs)| theirs.front.concept == entry.front.concept);
        defining.map(|(other, _)| store::located(other).0).find(|at| *at != folder && store::covers(at, folder))
    };
    let redefined = entries.iter().filter_map(|(path, entry)| {
        let at = above(path, entry)?;
        let store = if at.is_empty() { "the root's store".to_owned() } else { format!("the store of {at}") };
        Some(format!(
            "{path}: {} is a concept of {store} already: a domain cannot redefine a concept of a store above it",
            entry.front.concept
        ))
    });
    outcome.extend(Level::Error, "domains", redefined.collect::<Vec<_>>());
}

/// What a check of the stores' specifications reads: the root store, the files of every
/// store, the entries of every store by their managed paths, and the root's decisions.
struct Read<'a> {
    store: &'a Store,
    sources: &'a Sources,
    entries: &'a [(String, Entry)],
    decisions: &'a [Decision],
    locale: &'a str,
    fresh: bool,
}

/// Failures that several assemblies may share: each area and message once, with the folders
/// of the stores whose assemblies gave it.
type Shared = Vec<(&'static str, String, Vec<String>)>;

/// Adds a failure of the assembly of the store of `folder`, or its folder to the same one.
fn share(shared: &mut Shared, area: &'static str, message: String, folder: &str) {
    match shared.iter_mut().find(|(at, said, _)| *at == area && *said == message) {
        Some((_, _, folders)) => folders.push(folder.to_owned()),
        None => shared.push((area, message, vec![folder.to_owned()])),
    }
}

/// Each shared failure as an error, naming the assemblies that gave it when there are several.
fn named(outcome: &mut Outcome, shared: Shared, several: bool) {
    for (area, message, folders) in shared {
        let names: Vec<&str> =
            folders.iter().map(|folder| if folder.is_empty() { "the root" } else { folder }).collect();
        let message = if several { format!("{message} (in {})", names.join(", ")) } else { message };
        outcome.add(Level::Error, area, message);
    }
}

/// Checks each store's specification in its own assembly, its entries against it, and adds
/// the concepts that each store's files declare; the failures of the verdicts, which come
/// last, are returned with whether there are several assemblies, or None when no assembly
/// could be written.
fn specifications(
    outcome: &mut Outcome,
    read: &Read,
    concepts: &mut Concepts,
) -> Result<Option<(Shared, bool)>, String> {
    let (store, sources) = (read.store, read.sources);
    let (errors, advice) = sources.ties();
    outcome.extend(Level::Error, "ties", errors);
    outcome.extend(Level::Warning, "ties", advice);
    let cache = store.cache();
    let built: Vec<(&str, Result<Assembly, String>)> = (sources.stores.all())
        .filter_map(|(folder, _)| sources.assembly(folder, &cache).transpose().map(|assembly| (folder, assembly)))
        .collect();
    // No jar, or a folder of natives that is not one, is the environment's, not the store's.
    let written = built.iter().any(|(_, assembly)| assembly.is_ok());
    if written {
        Setup::from_environment(&store.settings()?.alloy, &cache)?;
    }
    let untold = read.entries.iter().filter(|(_, entry)| built.is_empty() && !entry.provisional());
    let untold = untold.map(|(path, _)| format!("{path} translates declarations, but the store has no specification"));
    outcome.extend(Level::Error, "translations", untold.collect::<Vec<_>>());
    let (mut errors, mut failures, mut described) = (Shared::new(), Shared::new(), Vec::new());
    for (folder, assembly) in &built {
        let analysed = assembly.clone().and_then(|assembly| analyse(store, &assembly, read.fresh, true));
        let (description, report, cached) = match analysed {
            Ok(analysed) => analysed,
            Err(error) => {
                share(&mut errors, "specification", error, folder);
                continue;
            }
        };
        let assembly = assembly.as_ref().expect("analysed");
        assembled(outcome, read, folder, &description, assembly);
        for (name, span) in description.declarations() {
            let at = sources.store_of(&span.file).unwrap_or_default();
            concepts.entry(name.to_owned()).or_default().insert(at.to_owned());
        }
        let report = report.expect("the checks ran");
        for verdict in report.verdicts.iter().filter(|verdict| !verdict.passed) {
            share(&mut failures, verdict.kind.word(), format!("{}: {}", verdict.subject, verdict.detail), folder);
        }
        outcome.alloy.push(Checked { store: (*folder).to_owned(), report, cached });
        described.push(description);
    }
    explain(&mut errors, &built, sources, &described);
    named(outcome, errors, built.len() > 1);
    Ok(written.then_some((failures, built.len() > 1)))
}

/// The findings of one store's assembly: its own entries' coverage and the annotations of its
/// files; the files of ties' rules; and, for a domain's, the declarations of other stores that
/// its own files name.
fn assembled(outcome: &mut Outcome, read: &Read, folder: &str, description: &Description, assembly: &Assembly) {
    let sources = read.sources;
    let own: Vec<(String, Entry)> =
        read.entries.iter().filter(|(path, _)| store::located(path).0 == folder).cloned().collect();
    let files: BTreeSet<&str> = sources.own(folder).map(String::as_str).collect();
    specification(outcome, description, &own, read.decisions, &assembly.texts, &files, read.locale);
    let declared = description.declarations();
    let paragraphs = description.facts.iter().chain(&description.assertions);
    for paragraph in paragraphs.filter(|paragraph| sources.ties.contains_key(&paragraph.span.file)) {
        let (file, line) = (&paragraph.span.file, paragraph.span.line);
        let at = sources.store_of(file).unwrap_or_default();
        let text = assembly.texts.get(file).map_or("", String::as_str);
        let annotations = spec::annotations(text, line).into_iter().filter(|annotation| annotation.is("domains"));
        let named: BTreeSet<String> = annotations.flat_map(|annotation| assembly::domains(at, &annotation)).collect();
        if Some(&named) != sources.ties.get(file) {
            let domains: Vec<&str> = sources.ties[file].iter().map(String::as_str).collect();
            let message = format!(
                "{}:{line}: every fact and assertion of a file of ties names the same domains, here {}",
                sources.name(file),
                domains.join(", ")
            );
            outcome.add(Level::Error, "ties", message);
        }
    }
    let tied = description.concepts(&assembly.texts).into_iter().filter_map(|name| {
        let span = declared.get(name).filter(|span| sources.ties.contains_key(&span.file))?;
        Some(format!(
            "{}:{}: a file of ties declares no concept: mark {name} `--@ four-loops/aux`, or move it to its store",
            sources.name(&span.file),
            span.line
        ))
    });
    outcome.extend(Level::Error, "ties", tied.collect::<Vec<_>>());
    if folder.is_empty() {
        return;
    }
    let sigs = description.sigs.iter().map(|sig| (&sig.name, &sig.span, &sig.refs));
    let functions = description.functions.iter().map(|function| (&function.name, &function.span, &function.refs));
    let rules = description.facts.iter().chain(&description.assertions).map(|p| (&p.name, &p.span, &p.refs));
    let mine = sigs.chain(functions).chain(rules).filter(|(_, span, _)| files.contains(span.file.as_str()));
    let foreign = mine.flat_map(|(name, span, refs)| {
        let theirs =
            refs.iter().filter_map(|named| Some((named, sources.store_of(&declared.get(named.as_str())?.file)?)));
        theirs.filter(|(_, at)| !store::covers(at, folder)).map(move |(named, at)| {
            format!(
                "{}:{}: {name} names {named}, which the store of {at} declares: a domain uses its own concepts and \
                 those of the stores above it; a fact of ties names both",
                sources.name(&span.file),
                span.line
            )
        })
    });
    outcome.extend(Level::Error, "domains", foreign.collect::<Vec<_>>());
}

/// The reasons that follow an error of Alloy that the stores explain: a name that two tied
/// domains both declare, which the files of ties of the assembly join into one module; and a
/// name that cannot be found, which another store declares.
fn explain(
    errors: &mut Shared,
    built: &[(&str, Result<Assembly, String>)],
    sources: &Sources,
    described: &[Description],
) {
    for (_, message, folders) in errors.iter_mut() {
        let assemblies = built.iter().filter(|(folder, _)| folders.iter().any(|at| at == folder));
        let texts =
            assemblies.filter_map(|(_, assembly)| assembly.as_ref().ok()).flat_map(|assembly| assembly.texts.keys());
        let ties: BTreeSet<String> =
            texts.filter(|file| sources.ties.contains_key(*file)).map(|file| sources.name(file)).collect();
        if message.contains("is already the name of") && !ties.is_empty() {
            let (verb, tie) = if ties.len() == 1 { ("assembles", "it ties") } else { ("assemble", "they tie") };
            let ties: Vec<String> = ties.into_iter().collect();
            message.push_str(&format!(
                "; {} {verb} the domains that {tie} into one module, where a name is declared once: rename one \
                 of the two, or move the shared declaration to a store above both",
                ties.join(", ")
            ));
        }
        let missing =
            message.split_once("The name \"").and_then(|(_, rest)| rest.split_once('"')).map(|(name, _)| name);
        let elsewhere = missing.is_some_and(|name| described.iter().any(|d| d.declarations().contains_key(name)));
        if elsewhere && folders.iter().any(String::is_empty) {
            message.push_str("; a domain may use the root's concepts, never the reverse");
        } else if elsewhere {
            message.push_str(
                "; a domain uses its own concepts and those of the stores above it; a fact of ties names both",
            );
        }
    }
}

/// The findings of the specification against its entries and decisions: coverage, steps,
/// and annotations that cite decisions which do not exist.
fn specification(
    outcome: &mut Outcome,
    description: &Description,
    entries: &[(String, Entry)],
    decisions: &[Decision],
    texts: &BTreeMap<String, String>,
    own: &BTreeSet<&str>,
    locale: &str,
) {
    let declarations = description.declarations();
    // A concept of another store's file is that store's to translate, in its own assembly.
    let theirs = |name: &str| declarations.get(name).is_some_and(|span| !own.contains(span.file.as_str()));
    let findings = spec::coverage(description, entries, texts).into_iter();
    for finding in findings.filter(|finding| !matches!(finding, Coverage::Untranslated(name) if theirs(name))) {
        let level = if matches!(finding, Coverage::Elsewhere { .. }) { Level::Warning } else { Level::Error };
        let message = match finding {
            Coverage::Untranslated(name) => {
                let file = declarations.get(name.as_str()).map(|span| Path::new(&span.file));
                let stem = file.and_then(Path::file_stem).map_or("<concept>".into(), |stem| stem.to_string_lossy());
                let pair = format!("{stem}.{locale}.md");
                let written = entries.iter().any(|(path, _)| path.rsplit('/').next() == Some(pair.as_str()));
                let way = if written {
                    format!("add it to `alloy` in `{pair}`, if it serves that concept")
                } else {
                    format!("write `{pair}` beside `{stem}.als`")
                };
                format!("{name} has no entry: {way}, or mark it `--@ four-loops/aux`")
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
            Coverage::Elsewhere { entry, name, file } => {
                format!("{entry} translates {name}, which {file} declares: move it beside its entry")
            }
        };
        outcome.add(level, "translations", message);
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

    /// Undecided is no pass (`docs/reference/commands.md`, status 3), even when every check was
    /// decided after a joint run passed its deadline; nor is an answer that the owner owes, status
    /// 4, which an error hides.
    #[test]
    fn neither_an_undecided_command_nor_an_answer_awaited_is_a_pass() {
        let warning = Finding { level: Level::Warning, area: "records", message: "Q1 awaits".into() };
        let checked = |report| Checked { store: String::new(), report, cached: false };
        let decided = Outcome { findings: vec![warning.clone()], alloy: vec![checked(Report::default())] };
        assert_eq!(decided.verdict(), Verdict::Passed);
        let undecided = Report { undecided: 1, ..Report::default() };
        let undecided = Outcome { findings: vec![warning.clone()], alloy: vec![checked(undecided)] };
        assert_eq!(undecided.verdict(), Verdict::Undecided);
        let of = |level| Finding { level, ..warning.clone() };
        let findings = |findings: Vec<Finding>| Outcome { findings, alloy: vec![] }.verdict();
        assert_eq!(findings(vec![of(Level::Awaiting), warning.clone()]), Verdict::Awaiting);
        assert_eq!(findings(vec![of(Level::Awaiting), of(Level::Error)]), Verdict::Failed);
    }
}
