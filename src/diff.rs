//! The store's change by meaning between a git revision and the work tree: what plan outlines
//! declare and what reviews show. Declarations of the specification are compared by name
//! and by text; records, entries and homes by identifier.

use std::collections::BTreeMap;
use std::fs;
use std::process::Command;

use crate::alloy::{Runner, Setup};
use crate::assembly::Assembly;
use crate::records::{Decision, Difference};
use crate::spec::{self, Description};
use crate::store::{self, Store};

/// The store's files at a revision, by their path relative to `.concepts/`.
fn files_at(store: &Store, revision: &str) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(&store.root)
            .args(args)
            .output()
            .map_err(|error| format!("cannot run git: {error}"))
    };
    // The paths come relative to the project's root, which may lie below the repository's top,
    // and unquoted with `-z`; `./` makes `git show` read them from there.
    let listing = git(&["ls-tree", "-r", "-z", "--name-only", revision, "--", store::DIR])?;
    if !listing.status.success() {
        return Err(format!("git knows no revision {revision}: {}", String::from_utf8_lossy(&listing.stderr).trim()));
    }
    let mut files = BTreeMap::new();
    for path in String::from_utf8_lossy(&listing.stdout).split_terminator('\0') {
        let content = git(&["show", &format!("{revision}:./{path}")])?;
        if !content.status.success() {
            let error = String::from_utf8_lossy(&content.stderr);
            return Err(format!("git cannot read {path} at {revision}: {}", error.trim()));
        }
        let relative = path.strip_prefix(&format!("{}/", store::DIR)).unwrap_or(path);
        files.insert(relative.to_owned(), content.stdout);
    }
    Ok(files)
}

/// Each declaration of a description, by kind and name, with its text by meaning: comments
/// and layout left out.
fn declarations(description: &Description, texts: &BTreeMap<String, String>) -> BTreeMap<(String, String), String> {
    let text = |span: &spec::Span| {
        let file = texts.get(&span.file).map(String::as_str).unwrap_or("");
        spec::canonical(spec::excerpt(file, span))
    };
    let sigs = description.sigs.iter().map(|s| (("sig".to_owned(), s.name.clone()), text(&s.span)));
    let functions = description
        .functions
        .iter()
        .map(|f| ((if f.pred { "pred" } else { "fun" }.to_owned(), f.name.clone()), text(&f.span)));
    let facts = description.facts.iter().map(|p| (("fact".to_owned(), p.name.clone()), text(&p.span)));
    let assertions = description.assertions.iter().map(|p| (("assert".to_owned(), p.name.clone()), text(&p.span)));
    sigs.chain(functions).chain(facts).chain(assertions).collect()
}

/// Lines `- added …`, `- removed …`, `- changed …` for two maps of named things.
fn compare<T: PartialEq>(
    old: &BTreeMap<String, T>,
    new: &BTreeMap<String, T>,
    show: impl Fn(&T) -> String,
) -> Vec<String> {
    let mut lines = Vec::new();
    for (name, value) in new {
        match old.get(name) {
            None => lines.push(format!("- added {name}: {}", show(value))),
            Some(before) if before != value => lines.push(format!("- changed {name}: {}", show(value))),
            Some(_) => {}
        }
    }
    lines.extend(old.keys().filter(|name| !new.contains_key(*name)).map(|name| format!("- removed {name}")));
    lines
}

/// The change by meaning of the store since a revision, in Markdown.
pub fn run(store: &Store, revision: &str) -> Result<String, String> {
    let before = tempfile::tempdir().map_err(|error| error.to_string())?;
    let old = Store::at(before.path());
    for (path, content) in files_at(store, revision)? {
        let file = old.path(&path);
        fs::create_dir_all(file.parent().expect("in the store")).map_err(|error| error.to_string())?;
        fs::write(&file, content).map_err(|error| error.to_string())?;
    }
    // The layout before pairs is read by `migrate` alone, which verified that nothing changed.
    let old_lock = store::read_toml::<store::Lock>(&old.path(store::LOCK)).ok();
    if old_lock.is_some_and(|lock| lock.version == 1) {
        return Err(format!(
            "the store at {revision} has the layout before pairs: `four-loops migrate` verified the move \
             itself, so compare from its commit on"
        ));
    }
    let mut sections = Vec::new();
    let settings = store.settings()?;
    let new_assembly = Assembly::read(store, &store.cache())?;
    let old_assembly = if old.dir.exists() { Assembly::read(&old, before.path())? } else { None };
    if new_assembly.is_some() || old_assembly.is_some() {
        let setup = Setup::from_environment(&settings.alloy, &store.cache())?;
        let mut runner = Runner::start(&setup)?;
        let mut describe = |name: &str, assembly: &Option<Assembly>| -> Result<BTreeMap<String, String>, String> {
            let Some(assembly) = assembly else { return Ok(BTreeMap::new()) };
            assembly.write()?;
            let loaded = runner.load(name, &assembly.file).map_err(|error| assembly.message(&error))?;
            let description: Description = assembly.locate(serde_json::from_value(loaded).map_err(|e| e.to_string())?);
            let named = declarations(&description, &assembly.texts);
            Ok(named.into_iter().map(|((kind, name), text)| (format!("{kind} `{name}`"), text)).collect())
        };
        let (old_declarations, new_declarations) =
            (describe("before", &old_assembly)?, describe("after", &new_assembly)?);
        let lines = compare(&old_declarations, &new_declarations, |text| text.chars().take(100).collect());
        sections.push(("Specification", lines));
    }
    let entries = |store: &Store| -> BTreeMap<String, String> {
        store.entries().0.into_iter().map(|(path, entry)| (path, entry.body)).collect()
    };
    sections.push((
        "Translations",
        compare(&entries(&old), &entries(store), |body| {
            body.lines().find(|l| !l.trim().is_empty() && !l.starts_with('#')).unwrap_or("").to_owned()
        }),
    ));
    let decisions = |store: &Store| -> BTreeMap<String, Decision> {
        store.records::<Decision>("decisions", |d| &d.id).0.into_iter().map(|d| (d.id.clone(), d)).collect()
    };
    sections.push((
        "Decisions",
        compare(&decisions(&old), &decisions(store), |d| format!("{:?} {:?}, {}", d.kind, d.status, d.title)),
    ));
    let differences = |store: &Store| -> BTreeMap<String, Difference> {
        store.records::<Difference>("differences", |d| &d.id).0.into_iter().map(|d| (d.id.clone(), d)).collect()
    };
    let show = |d: &Difference| {
        format!("{:?}, {:?}{}: {}", d.class, d.disposition, if d.closed.is_some() { ", closed" } else { "" }, d.summary)
    };
    sections.push(("Differences", compare(&differences(&old), &differences(store), show)));
    let homes = |store: &Store| -> BTreeMap<String, String> {
        store
            .code()
            .map(|code| code.concept.into_iter().map(|(concept, b)| (concept, b.home.join(", "))).collect())
            .unwrap_or_default()
    };
    sections.push(("Homes", compare(&homes(&old), &homes(store), |home| home.clone())));
    let state = |store: &Store| {
        store.lock().map(|lock| format!("{:?}", lock.state).to_lowercase()).unwrap_or_else(|_| "absent".into())
    };
    let (old_state, new_state) = (state(&old), state(store));
    if old_state != new_state {
        sections.push(("State", vec![format!("- {old_state} then {new_state}")]));
    }
    let mut text = format!("# Concepts changed since {revision}\n");
    for (title, lines) in sections.into_iter().filter(|(_, lines)| !lines.is_empty()) {
        text.push_str(&format!("\n## {title}\n\n{}\n", lines.join("\n")));
    }
    Ok(text)
}
