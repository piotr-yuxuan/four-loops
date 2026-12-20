//! The store's change by meaning between a git revision and the work tree: what plan outlines
//! declare and what reviews show. Declarations of the specification are compared by name
//! and by text; records, entries and homes by identifier. Each store's declarations, entries
//! and homes have sections of their own, named after it when the project has several.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use crate::alloy::{Runner, Setup};
use crate::assembly::{Assembly, Sources};
use crate::records::{self, Decision, Difference};
use crate::spec::{self, Description};
use crate::store::{self, Lock, Store, Stores};
use crate::translation::Entry;

/// Runs git in the project's root.
fn git(store: &Store, args: &[&str]) -> Result<Output, String> {
    let run = Command::new("git").arg("-C").arg(&store.root).args(args).output();
    run.map_err(|error| format!("cannot run git: {error}"))
}

/// The last commit that holds a specification that the owner was shown and accepted, by its short
/// name; None when none does. Its files must be those that they accepted, and not its lock alone: a
/// draft may be committed before it is adopted, under a lock that still records the former one.
pub fn accepted_revision(store: &Store) -> Result<Option<String>, String> {
    let (decisions, _) = store.records::<Decision>("decisions", |d| &d.id);
    if records::acceptances(&decisions).next().is_none() {
        return Ok(None);
    }
    let lock = format!("./{}/{}", store::DIR, store::LOCK);
    let root = format!("{}/", store::DIR);
    let log = git(store, &["log", "--format=%h", "--", &lock])?;
    for revision in String::from_utf8_lossy(&log.stdout).lines() {
        let content = git(store, &["show", &format!("{revision}:{lock}")])?;
        let recorded = toml::from_str::<Lock>(&String::from_utf8_lossy(&content.stdout));
        let Some(recorded) = recorded.ok().filter(|lock| lock.version == 2 && lock.accepted(&decisions)) else {
            continue;
        };
        let digested = |(path, content): (String, Vec<u8>)| {
            (path.strip_prefix(&root).unwrap_or(&path).to_owned(), store::file_digest(&content))
        };
        let files = files_at(store, revision)?.into_iter().map(digested).collect();
        if (Lock { files, ..recorded }).accepted(&decisions) {
            return Ok(Some(revision.to_owned()));
        }
    }
    Ok(None)
}

/// The files of every store at a revision, by their paths from the project's root.
fn files_at(store: &Store, revision: &str) -> Result<BTreeMap<String, Vec<u8>>, String> {
    // The paths come relative to the project's root, which may lie below the repository's top,
    // and unquoted with `-z`; `./` makes `git show` read them from there.
    let listing = git(store, &["ls-tree", "-r", "-z", "--name-only", revision, "--", "."])?;
    if !listing.status.success() {
        return Err(format!("git knows no revision {revision}: {}", String::from_utf8_lossy(&listing.stderr).trim()));
    }
    let mut files = BTreeMap::new();
    let listed = String::from_utf8_lossy(&listing.stdout);
    for path in listed.split_terminator('\0').filter(|path| path.split('/').any(|part| part == store::DIR)) {
        let content = git(store, &["show", &format!("{revision}:./{path}")])?;
        if !content.status.success() {
            let error = String::from_utf8_lossy(&content.stderr);
            return Err(format!("git cannot read {path} at {revision}: {}", error.trim()));
        }
        files.insert(path.to_owned(), content.stdout);
    }
    Ok(files)
}

/// Each declaration of a description, by the folder of the store whose file declares it, then
/// by kind and name, with its text by meaning: comments and layout left out.
type Declared = BTreeMap<String, BTreeMap<String, String>>;

/// Adds the declarations of a description to those of each store.
fn declarations(
    declared: &mut Declared,
    description: &Description,
    texts: &BTreeMap<String, String>,
    sources: &Sources,
) {
    let mut add = |kind: &str, name: &str, span: &spec::Span| {
        let file = texts.get(&span.file).map(String::as_str).unwrap_or("");
        let at = sources.store_of(&span.file).unwrap_or_default().to_owned();
        declared.entry(at).or_default().insert(format!("{kind} `{name}`"), spec::canonical(spec::excerpt(file, span)));
    };
    description.sigs.iter().for_each(|s| add("sig", &s.name, &s.span));
    description.functions.iter().for_each(|f| add(if f.pred { "pred" } else { "fun" }, &f.name, &f.span));
    description.facts.iter().for_each(|p| add("fact", &p.name, &p.span));
    description.assertions.iter().for_each(|p| add("assert", &p.name, &p.span));
}

/// Lines `- added …`, `- removed …`, `- changed …` for two maps of named things.
fn compare<T: PartialEq>(
    old: &BTreeMap<String, T>,
    new: &BTreeMap<String, T>,
    show: impl Fn(&T) -> String,
) -> Vec<String> {
    let mut lines = Vec::new();
    let shown =
        |value: &T| Some(show(value)).filter(|text| !text.is_empty()).map_or(String::new(), |t| format!(": {t}"));
    for (name, value) in new {
        match old.get(name) {
            None => lines.push(format!("- added {name}{}", shown(value))),
            Some(before) if before != value => lines.push(format!("- changed {name}{}", shown(value))),
            Some(_) => {}
        }
    }
    lines.extend(old.keys().filter(|name| !new.contains_key(*name)).map(|name| format!("- removed {name}")));
    lines
}

/// The stores' files of specification and the assembly of each store that has one, to be
/// written under `cache`.
fn assemblies(stores: &Stores, cache: &Path) -> Result<(Sources, Vec<Assembly>), String> {
    let sources = Sources::read(stores)?;
    let built = stores.all().map(|(folder, _)| sources.assembly(folder, cache)).collect::<Result<Vec<_>, _>>()?;
    Ok((sources, built.into_iter().flatten().collect()))
}

/// The change by meaning of the store since a revision, in Markdown.
pub fn run(store: &Store, revision: &str) -> Result<String, String> {
    let before = tempfile::tempdir().map_err(|error| error.to_string())?;
    for (path, content) in files_at(store, revision)? {
        let file = before.path().join(path);
        fs::create_dir_all(file.parent().expect("in a store")).map_err(|error| error.to_string())?;
        fs::write(&file, content).map_err(|error| error.to_string())?;
    }
    let old = Store::at(before.path());
    // The layout before pairs is read by `migrate` alone, which verified that nothing changed.
    let old_lock = store::read_toml::<Lock>(&old.path(store::LOCK)).ok();
    if old_lock.is_some_and(|lock| lock.version == 1) {
        return Err(format!(
            "the store at {revision} has the layout before pairs: `four-loops migrate` verified the move \
             itself, so compare from its commit on"
        ));
    }
    let (stores, olds) = (Stores::read(store, true), Stores::read(&old, true));
    let folders: BTreeSet<String> = stores.all().chain(olds.all()).map(|(folder, _)| folder.to_owned()).collect();
    let title = |title: &str, folder: &str| match (folders.len(), folder) {
        (1, _) => title.to_owned(),
        (_, "") => format!("{title} of the root"),
        (_, folder) => format!("{title} of {folder}"),
    };
    let mut sections = Vec::new();
    let settings = store.settings()?;
    let (new_sources, new_built) = assemblies(&stores, &store.cache())?;
    let (old_sources, old_built) = assemblies(&olds, before.path())?;
    if !new_built.is_empty() || !old_built.is_empty() {
        let setup = Setup::from_environment(&settings.alloy, &store.cache())?;
        let mut runner = Runner::start(&setup)?;
        let mut describe = |name: &str, sources: &Sources, built: &[Assembly]| -> Result<Declared, String> {
            let mut declared = Declared::new();
            for assembly in built {
                assembly.write()?;
                let loaded = runner.load(name, &assembly.file).map_err(|error| assembly.message(&error))?;
                let description: Description =
                    assembly.locate(serde_json::from_value(loaded).map_err(|e| e.to_string())?);
                declarations(&mut declared, &description, &assembly.texts, sources);
            }
            Ok(declared)
        };
        let (old_declared, new_declared) =
            (describe("before", &old_sources, &old_built)?, describe("after", &new_sources, &new_built)?);
        let none = BTreeMap::new();
        for folder in &folders {
            let (old, new) = (old_declared.get(folder).unwrap_or(&none), new_declared.get(folder).unwrap_or(&none));
            sections.push((title("Specification", folder), compare(old, new, |text| text.chars().take(100).collect())));
        }
    }
    let entries = |stores: &Stores, folder: &str| -> BTreeMap<String, String> {
        let all = stores.entries().0.into_iter().filter(|(path, _)| store::located(path).0 == folder);
        all.map(|(path, entry)| (path, entry.body)).collect()
    };
    for folder in &folders {
        let lines = compare(&entries(&olds, folder), &entries(&stores, folder), |body| {
            body.lines().find(|l| !l.trim().is_empty() && !l.starts_with('#')).unwrap_or("").to_owned()
        });
        sections.push((title("Translations", folder), lines));
    }
    let avoided = |stores: &Stores, folder: &str| -> BTreeMap<String, ()> {
        let all = stores.entries().0.into_iter().filter(|(path, _)| store::located(path).0 == folder);
        let named = |entry: &Entry, word: String| (format!("{}: {word}", entry.front.concept), ());
        all.flat_map(|(_, entry)| entry.avoided().map(|word| named(&entry, word)).collect::<Vec<_>>()).collect()
    };
    for folder in &folders {
        let lines = compare(&avoided(&olds, folder), &avoided(&stores, folder), |()| String::new());
        sections.push((title("Words to avoid", folder), lines));
    }
    let decisions = |store: &Store| -> BTreeMap<String, Decision> {
        store.records::<Decision>("decisions", |d| &d.id).0.into_iter().map(|d| (d.id.clone(), d)).collect()
    };
    sections.push((
        "Decisions".to_owned(),
        compare(&decisions(&old), &decisions(store), |d| format!("{:?} {:?}, {}", d.kind, d.status, d.title)),
    ));
    let differences = |store: &Store| -> BTreeMap<String, Difference> {
        store.records::<Difference>("differences", |d| &d.id).0.into_iter().map(|d| (d.id.clone(), d)).collect()
    };
    let show = |d: &Difference| {
        format!("{:?}, {:?}{}: {}", d.class, d.disposition, if d.closed.is_some() { ", closed" } else { "" }, d.summary)
    };
    sections.push(("Differences".to_owned(), compare(&differences(&old), &differences(store), show)));
    let homes = |stores: &Stores, folder: &str| -> BTreeMap<String, String> {
        (stores.code(folder))
            .map(|code| code.concept.into_iter().map(|(concept, b)| (concept, b.home.join(", "))).collect())
            .unwrap_or_default()
    };
    for folder in &folders {
        sections.push((
            title("Homes", folder),
            compare(&homes(&olds, folder), &homes(&stores, folder), |home| home.clone()),
        ));
    }
    // The settings at the revision may be absent, or written before there were rules.
    let raised = |settings: store::Settings| -> BTreeMap<String, ()> {
        settings.rules.refuse.iter().map(|rule| (format!("`{rule}`"), ())).collect()
    };
    let refusing = compare(&raised(old.settings().unwrap_or_default()), &raised(settings), |()| String::new());
    sections.push(("Rules that refuse".to_owned(), refusing));
    let state = |store: &Store| {
        store.lock().map(|lock| format!("{:?}", lock.state).to_lowercase()).unwrap_or_else(|_| "absent".into())
    };
    let (old_state, new_state) = (state(&old), state(store));
    if old_state != new_state {
        sections.push(("State".to_owned(), vec![format!("- {old_state} then {new_state}")]));
    }
    let mut text = format!("# Concepts changed since {revision}\n");
    for (title, lines) in sections.into_iter().filter(|(_, lines)| !lines.is_empty()) {
        text.push_str(&format!("\n## {title}\n\n{}\n", lines.join("\n")));
    }
    Ok(text)
}
