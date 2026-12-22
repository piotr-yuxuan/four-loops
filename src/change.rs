//! The commands that change the store: adopt, write, restore, freeze, open, and the records,
//! homes and baseline that four-loops writes itself. Each validates the change against the
//! store's state and contents before the lock records it, so that the lock only ever records
//! a store that the tool accepted.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::process::Command;

use toml::value::Datetime;

use crate::assembly::Sources;
use crate::check::{self, Level};
use crate::claim::description as spec;
use crate::diff;
use crate::records::{self, Acceptance, Decision, DecisionKind, DecisionStatus, Difference};
use crate::store::{self, Change, Kind, Lock, State, Store, Stores};
use crate::translation::Entry;

/// The files of a store that `init` writes, and their text.
pub const README: &str = "# Concepts\n\n\
    This folder holds the project's concepts, managed by four-loops. Each concept is a pair:\n\
    its part of the specification in Alloy 6, `<concept>.als`, and its entry, a translation in\n\
    the store's locale written for people first, `<concept>.<locale>.md`. Beside them: decision\n\
    records (`decisions/`), the known differences between code and specification\n\
    (`differences/`), how the code renders the concepts (`code.toml`), the settings\n\
    (`four-loops.toml`) and a lock (`concepts.lock`).\n\n\
    Start with the page: `four-loops concepts <path>` prints the words of the stores that a file\n\
    reads, this one and each domain's `.concepts/` on its path. The Alloy is the source of\n\
    truth: read it to settle a doubt, and run `four-loops check` for what follows from it,\n\
    rather than relying on your own reading.\n\n\
    Change it through four-loops, which validates and records every change:\n\n\
    - `four-loops check` checks the store, and the specification with Alloy;\n\
    - `four-loops adopt <path>` validates and records an edit made by hand;\n\
    - `four-loops write <path> < file` writes a file and records it, for agents;\n\
    - `four-loops restore <path>` returns a file to its recorded version;\n\
    - `four-loops decision new` proposes a ruling, which the owner accepts at a terminal with\n\
      `four-loops decision accept`; `four-loops difference new` and `four-loops home add`;\n\
    - `four-loops decision settle`, `four-loops difference close` and `four-loops ack` settle records;\n\
    - `four-loops freeze` and `four-loops open` set the state.\n";

/// Creates a store at a project's root, its entries in a locale; refused where a store lies
/// above or below, since a project's root store is its topmost and the others are domains.
pub fn init(store: &Store, locale: &str) -> Result<(), String> {
    if store.dir.exists() {
        return Err(format!("{} exists already", store.dir.display()));
    }
    if let Some(above) = Store::find(&store.root) {
        return Err(format!(
            "{} lies above: this folder is in its project, whose domains' stores `four-loops write \
             <folder>/.concepts/<file>` begins from the project's root",
            above.dir.display()
        ));
    }
    if let Some((folder, _)) = Stores::read(store, true).all().find(|(folder, _)| !folder.is_empty()) {
        return Err(format!(
            "{folder}/{} lies below: a project's root store is its topmost, the stores below it its domains; \
             run `four-loops init` in a folder that holds no store",
            store::DIR
        ));
    }
    if !store::is_locale(locale) {
        return Err(format!("`{locale}` is no locale as BCP 47 writes one, such as `en-GB` or `en-US`"));
    }
    for folder in ["decisions", "differences"] {
        fs::create_dir_all(store.path(folder)).map_err(|error| error.to_string())?;
    }
    let settings = store::Settings { locale: locale.to_owned(), ..store::Settings::default() };
    let settings = toml::to_string(&settings).expect("serialises");
    let files =
        [("README.md", README.to_owned()), (".gitignore", format!("{}/\n", store::CACHE)), (store::SETTINGS, settings)];
    for (name, text) in files {
        fs::write(store.path(name), text).map_err(|error| error.to_string())?;
    }
    let files = store.digests().map_err(|error| error.to_string())?;
    let lock = Lock { files, ..Lock::default() };
    store.write_lock(&lock)
}

/// Validates the changes to the named files, or to every changed file, and records them.
/// The policy judges each change from the file's text in HEAD and as it is. A change to the
/// specification needs a ruling, proposed or accepted, and passing checks; an entry is stamped
/// with the digest of the fragment it translates.
pub fn adopt(store: &Store, paths: &[String], decision: Option<&str>, today: Datetime) -> Result<Vec<String>, String> {
    // A store written by hand has no lock yet: adopting it records every file. A store whose
    // lock HEAD holds has lost it, with its state: a lock started anew would be open.
    let mut lock = if store.path(store::LOCK).exists() {
        store.lock()?
    } else if committed(store, store::LOCK)?.is_none() {
        Lock::default()
    } else {
        return Err(format!(
            "{} has no lock, but HEAD holds one: `git restore {}` brings it back",
            store.dir.display(),
            store.path(store::LOCK).display()
        ));
    };
    let stores = Stores::read(store, true);
    let current = stores.digests().map_err(|error| error.to_string())?;
    let every = store::changes(&lock.files, &current);
    let named = |path: &str| paths.is_empty() || paths.iter().any(|given| given == path);
    let mut changes: Vec<Change> = every.iter().filter(|change| named(change.path())).cloned().collect();
    // A named entry that has not changed is approved again, and so is a file of the specification
    // under the ruling given: an edit, which the policy judges.
    let approved = |path: &str| match Kind::at(path) {
        Some(Kind::Translation) => true,
        Some(Kind::Spec) => decision.is_some() && lock.files.contains_key(path),
        _ => false,
    };
    let again: Vec<Change> = (paths.iter())
        .filter(|path| approved(path) && !changes.iter().any(|c| c.path() == *path))
        .map(|path| Change::Edited(path.clone()))
        .collect();
    changes.extend(again);
    if changes.is_empty() {
        return Ok(vec!["nothing to adopt".into()]);
    }
    for change in &changes {
        if Kind::at(change.path()).is_none() {
            return Err(format!("{} has no place in the store", change.path()));
        }
        let before = committed(store, change.path())?.and_then(|content| String::from_utf8(content).ok());
        let after = fs::read_to_string(store.file(change.path())).ok();
        if let Some(reason) = store::refusal(lock.state, change, before.as_deref(), after.as_deref()) {
            return Err(reason);
        }
    }
    validate_records(&stores, &changes, today)?;
    let spec_changed = changes.iter().any(|change| Kind::at(change.path()) == Some(Kind::Spec));
    if spec_changed {
        authorise(store, decision, today)?;
        lock.spec_decision = decision.map(str::to_owned);
    }
    let settings = store.settings()?;
    // The lock opens with the header, which settings not adopted may hold: one that cannot open
    // it refuses the change before any entry is stamped.
    settings.header()?;
    let (stamped, advice) = stamp(&stores, &changes, &every)?;
    let current = stores.digests().map_err(|error| error.to_string())?;
    let paths: BTreeSet<&str> = changes.iter().map(Change::path).chain(stamped.iter().map(String::as_str)).collect();
    for path in &paths {
        match current.get(*path) {
            Some(digest) => lock.files.insert((*path).to_owned(), digest.clone()),
            None => lock.files.remove(*path),
        };
    }
    store.write_lock(&lock)?;
    let gone = |path: &str| if current.contains_key(path) { "" } else { ", removed" };
    Ok(paths.into_iter().map(|path| format!("adopted {path}{}", gone(path))).chain(advice).collect())
}

/// The changed records and settings must parse, and the records and settings hold no problem.
fn validate_records(stores: &Stores, changes: &[Change], today: Datetime) -> Result<(), String> {
    let store = stores.root();
    let touched = |kind: Kind| changes.iter().any(|change| Kind::at(change.path()) == Some(kind));
    // A file removed has nothing left to parse; a removed record may still be cited.
    let written = |kind: Kind| {
        changes.iter().any(|change| !matches!(change, Change::Deleted(_)) && Kind::at(change.path()) == Some(kind))
    };
    if written(Kind::Settings) {
        let problems = store.settings()?.problems();
        if !problems.is_empty() {
            return Err(problems.join("\n"));
        }
    }
    // Each store's `code.toml`, a domain's holding its concepts alone.
    let codes = changes.iter().filter(|change| !matches!(change, Change::Deleted(_)));
    let mut codes = codes.filter(|change| Kind::at(change.path()) == Some(Kind::Code));
    codes.try_for_each(|change| stores.code(store::located(change.path()).0).map(drop))?;
    if written(Kind::Baseline) {
        store::read_toml::<crate::sweep::Baseline>(&store.path(store::BASELINE))?;
    }
    if !touched(Kind::Decision) && !touched(Kind::Difference) {
        return Ok(());
    }
    let (decisions, mut problems) = store.records::<Decision>("decisions", |d| &d.id);
    let (differences, difference_problems) = store.records::<Difference>("differences", |d| &d.id);
    problems.extend(difference_problems);
    let mut messages: Vec<String> = problems.into_iter().map(|(path, problem)| format!("{path}: {problem}")).collect();
    messages.extend(records::decision_problems(&decisions).into_iter().map(|p| format!("{}: {}", p.id, p.message)));
    let concepts = store::concepts(&stores.entries().0);
    let differing = records::difference_problems(&differences, &decisions, &concepts, today);
    messages.extend(differing.into_iter().map(|p| format!("{}: {}", p.id, p.message)));
    if messages.is_empty() { Ok(()) } else { Err(messages.join("\n")) }
}

/// A change to the specification cites a ruling, proposed to the owner or accepted, and the
/// specification as it is passes every check. Whether the owner accepted it is the check's to say.
fn authorise(store: &Store, decision: Option<&str>, today: Datetime) -> Result<(), String> {
    let id =
        decision.ok_or("a change to the specification cites the ruling that authorises it: add `--decision <id>`")?;
    let (decisions, _) = store.records::<Decision>("decisions", |d| &d.id);
    let ruling = decisions.iter().find(|d| d.id == id).ok_or(format!("no record holds the decision {id}"))?;
    if !ruling.authorises() && !ruling.proposed() {
        return Err(format!(
            "{id} is not a ruling, proposed or accepted, so no change to the specification follows it"
        ));
    }
    // The check reads the lock, which a store adopted for the first time does not have yet.
    let first = !store.path(store::LOCK).exists();
    if first {
        store.write_lock(&Lock::default())?;
    }
    let outcome = check::run(store, &check::Options { fresh: false, today });
    if first {
        fs::remove_file(store.path(store::LOCK)).map_err(|error| error.to_string())?;
    }
    let outcome = outcome?;
    let failures: Vec<String> = outcome
        .findings
        .iter()
        // The entries and the homes of a new concept come after the specification that declares it.
        .filter(|f| f.level == Level::Error && !matches!(f.area, "integrity" | "translations" | "authorised" | "code"))
        .map(|f| format!("{}: {}", f.area, f.message))
        .collect();
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!("the specification does not pass its checks:\n{}", failures.join("\n")))
    }
}

/// Stamps each changed entry with the digest of the fragment it translates, in its own store's
/// assembly, and returns the entries stamped, with the advice of `spec::citations` on each. The
/// fragment is read from the specification as it is, so each change to it among `every` change
/// of the stores must be adopted with the entries.
fn stamp(stores: &Stores, changes: &[Change], every: &[Change]) -> Result<(Vec<String>, Vec<String>), String> {
    let store = stores.root();
    let changed = changes.iter().filter(|c| !matches!(c, Change::Deleted(_))).map(|c| c.path().to_owned());
    let mut targets: Vec<String> = changed.filter(|path| Kind::at(path) == Some(Kind::Translation)).collect();
    targets.sort();
    targets.dedup();
    if targets.is_empty() {
        return Ok((vec![], vec![]));
    }
    let mut read = Vec::new();
    for path in &targets {
        let text = fs::read_to_string(store.file(path)).map_err(|error| format!("{path}: {error}"))?;
        let entry = Entry::read(&text).map_err(|error| format!("{path}: {error}"))?;
        read.push((path, text, entry));
    }
    // A provisional entry translates nothing, so only the others are stamped from the
    // specification, which must then be the one recorded or adopted with them.
    let translating: Vec<&str> = read.iter().filter(|(_, _, e)| !e.provisional()).map(|(p, _, _)| p.as_str()).collect();
    let unadopted =
        every.iter().find(|change| Kind::at(change.path()) == Some(Kind::Spec) && !changes.contains(change));
    if let (Some(change), false) = (unadopted, translating.is_empty()) {
        return Err(format!(
            "{} would be stamped from a specification not adopted: adopt {} in the same call, or restore it",
            translating.join(", "),
            change.path()
        ));
    }
    let sources = Sources::read(stores)?;
    let mut described = BTreeMap::new();
    for folder in read.iter().map(|(path, _, _)| store::located(path).0) {
        if !described.contains_key(folder) {
            let assembly = sources.assembly(folder, &store.cache())?;
            let description = assembly.as_ref().map(|assembly| check::analyse(store, assembly, false, false));
            described.insert(folder, assembly.zip(description.transpose()?.map(|(description, _, _)| description)));
        }
    }
    let described = |path: &str| described[store::located(path).0].as_ref();
    // Every entry is stamped before any is written: one that cannot be stamped changes none.
    let mut stamped = Vec::new();
    let advice = (read.iter())
        .filter_map(|(path, _, entry)| described(path).and_then(|(_, d)| spec::citations(d, path, entry)))
        .collect();
    for (path, text, entry) in &read {
        let digest = match (described(path), entry.provisional()) {
            (_, true) => None,
            (Some((assembly, description)), false) => Some(description.fragment(&entry.front.alloy, &assembly.texts)?),
            (None, false) => return Err(format!("{path} translates declarations, but the store has no specification")),
        };
        stamped.push((path, Entry::stamped(text, digest.as_deref()).map_err(|error| format!("{path}: {error}"))?));
    }
    for (path, text) in stamped {
        store::put(&store.file(path), text.as_bytes()).map_err(|error| format!("{path}: {error}"))?;
    }
    Ok((targets, advice))
}

/// Writes a file of a store from a text, then adopts it; on refusal the file returns to what it
/// was, or goes when it was new, with the folder that the write made for it, such as a domain's
/// first file's store. Both writes go through a temporary file.
pub fn write(
    store: &Store,
    path: &str,
    text: &str,
    decision: Option<&str>,
    today: Datetime,
) -> Result<Vec<String>, String> {
    if Kind::at(path).is_none() {
        return Err(format!("{path} has no place in the store"));
    }
    if text.trim().is_empty() {
        return Err(format!("nothing to write to {path}: the text came empty, and the file stays as it is"));
    }
    let file = store.file(path);
    let before = fs::read(&file).ok();
    // A ruling may be accepted and not committed yet, so that HEAD does not hold it as accepted.
    let recorded = before.as_deref().and_then(|content| std::str::from_utf8(content).ok());
    let refused = store::unaccepted(recorded, Some(text)).filter(|_| Kind::at(path) == Some(Kind::Decision));
    if let Some(reason) = refused {
        return Err(reason);
    }
    let folder = file.parent().expect("a file of a store is in a folder");
    let made = !folder.exists();
    fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    store::put(&file, text.as_bytes()).map_err(|error| format!("{path}: {error}"))?;
    let result = adopt(store, &[path.to_owned()], decision, today);
    if result.is_err() {
        let undone = match &before {
            Some(content) => store::put(&file, content),
            None => fs::remove_file(&file).and_then(|()| if made { fs::remove_dir(folder) } else { Ok(()) }),
        };
        undone.map_err(|error| format!("{path}: could not undo the write: {error}"))?;
    }
    result
}

/// Writes `baseline.toml` and records it: the only way the baseline gains entries, which
/// `four-loops sweep --write-baseline` takes on an open store, for the owner to approve.
pub fn write_baseline(store: &Store, text: &str, _today: Datetime) -> Result<Vec<String>, String> {
    let lock = store.lock()?;
    if lock.state == State::Frozen {
        return Err(
            "the store is frozen: four-loops sweep --write-baseline runs only on an open store, for the owner to approve"
                .into(),
        );
    }
    record(store, lock, &[(store::BASELINE.to_owned(), text.to_owned())])
}

/// Writes `baseline.toml` with entries removed and records it, as `four-loops sweep --prune`
/// asks, in either state. It starts from the baseline as recorded, committed or not, which
/// the file must still be, and the policy judges the change against it rather than HEAD.
pub fn prune_baseline(store: &Store, text: &str) -> Result<Vec<String>, String> {
    let lock = store.lock()?;
    let recorded = fs::read_to_string(store.path(store::BASELINE))
        .ok()
        .filter(|before| lock.files.get(store::BASELINE) == Some(&store::file_digest(before.as_bytes())))
        .ok_or("baseline.toml was changed outside four-loops: adopt or restore it before pruning it")?;
    let change = Change::Edited(store::BASELINE.to_owned());
    if let Some(reason) = store::refusal(lock.state, &change, Some(&recorded), Some(text)) {
        return Err(reason);
    }
    record(store, lock, &[(store::BASELINE.to_owned(), text.to_owned())])
}

/// Writes files of the root store, each by its path with its text, and records their digests in the
/// lock: for the changes that the policy refuses to `adopt`, each of which one command alone makes.
fn record(store: &Store, mut lock: Lock, files: &[(String, String)]) -> Result<Vec<String>, String> {
    for (path, text) in files {
        store::put(&store.path(path), text.as_bytes()).map_err(|error| format!("{path}: {error}"))?;
        lock.files.insert(path.clone(), store::file_digest(text.as_bytes()));
    }
    store.write_lock(&lock)?;
    Ok(files.iter().map(|(path, _)| format!("adopted {path}")).collect())
}

/// A managed file as HEAD holds it, None when HEAD holds no such file. The path given to git
/// starts with `./`, which git reads from the project's root: that root need not be the
/// repository's.
fn committed(store: &Store, path: &str) -> Result<Option<Vec<u8>>, String> {
    let file = store.file(path);
    let relative = file.strip_prefix(&store.root).expect("a managed file is in the project");
    let output = Command::new("git")
        .arg("-C")
        .arg(&store.root)
        .arg("show")
        .arg(format!("HEAD:./{}", relative.to_string_lossy().replace('\\', "/")))
        .output()
        .map_err(|error| format!("cannot run git: {error}"))?;
    Ok(output.status.success().then_some(output.stdout))
}

/// Returns files to their recorded version: the version in HEAD whose digest the lock
/// records, or no file for one that the lock does not record. A path that is no managed file,
/// such as the lock or the cache, has no recorded version: it is refused, and nothing changes.
pub fn restore(store: &Store, paths: &[String]) -> Result<Vec<String>, String> {
    if let Some(path) = paths.iter().find(|path| Kind::at(path).is_none()) {
        return Err(format!("{path} is not a managed file of the store: four-loops records no version of it"));
    }
    let lock = store.lock()?;
    // Every recorded version is found before any file changes: one that HEAD lacks changes none.
    let mut versions = Vec::new();
    for path in paths {
        let version = match lock.files.get(path) {
            None if !store.file(path).exists() => {
                return Err(format!("{path} is neither recorded nor in the store: there is nothing to restore"));
            }
            None => None,
            Some(recorded) => {
                Some(committed(store, path)?.filter(|content| store::file_digest(content) == *recorded).ok_or(
                    format!("{path}: the recorded version is not the one in HEAD; recover it from git's history"),
                )?)
            }
        };
        versions.push((path, version));
    }
    put_back(store, &versions)?;
    let told = versions.iter().map(|(path, version)| match version {
        None => format!("removed {path}, which the lock does not record"),
        Some(_) => format!("restored {path}"),
    });
    Ok(told.collect())
}

/// Puts the specification and its entries back as the last commit that holds a specification that
/// the owner accepted has them, under the ruling by which they accepted it: what follows when they
/// decline a draft. Files that the draft added go. It puts nothing over what the owner accepted: a
/// specification recorded as accepted stays, and one that they accepted since, which no commit
/// holds, is said. On refusal every file returns to what it was.
pub fn restore_accepted(store: &Store, today: Datetime) -> Result<Vec<String>, String> {
    let (decisions, _) = store.records::<Decision>("decisions", |d| &d.id);
    let lock = store.lock()?;
    if lock.accepted(&decisions) {
        return Ok(vec!["nothing of the specification awaits the owner: nothing goes back".into()]);
    }
    let revision = diff::accepted_revision(store)?.ok_or("no commit holds a specification that the owner accepted")?;
    let former = diff::files_at(store, &revision)?;
    let digests = |(path, content): (&String, &Vec<u8>)| (path.clone(), store::file_digest(content));
    let files: BTreeMap<String, String> = former.iter().map(digests).collect();
    let accepted = Lock { files: files.clone(), ..Lock::default() }.specification();
    let committed = |d: &Decision| -> Vec<Acceptance> {
        let content = former.get(&format!("decisions/{}.toml", d.id)).map(|content| String::from_utf8_lossy(content));
        content.and_then(|text| toml::from_str::<Decision>(&text).ok()).map_or_else(Vec::new, |d| d.acceptance)
    };
    let other = |a: &&Acceptance| a.specification.as_ref().is_some_and(|specification| *specification != accepted);
    let since = |d: &&Decision| d.acceptance.iter().filter(other).any(|a| !committed(d).contains(a));
    if let Some(Decision { id, .. }) = decisions.iter().filter(|d| d.taken()).find(since) {
        return Err(format!(
            "the owner accepted a later specification than that of {revision}, with {id}, and no commit holds it: put \
             its files back by hand, then adopt them, or propose what is to follow"
        ));
    }
    let holds = |d: &&Decision| d.acceptance.iter().any(|a| a.specification.as_ref() == Some(&accepted));
    let ruling = (decisions.iter().filter(|d| d.authorises()).find(holds))
        .ok_or(format!("no ruling that stands accepted the specification of {revision}: propose one that does"))?;
    let current = Stores::read(store, true).digests().map_err(|error| error.to_string())?;
    // A file put back by hand already is still the draft's in the lock, which cites its ruling.
    let changes = [&current, &lock.files].into_iter().flat_map(|now| store::changes(now, &files));
    let drafted = changes.map(|change| change.path().to_owned());
    let drafted = drafted.filter(|path| matches!(Kind::at(path), Some(Kind::Spec | Kind::Translation)));
    let drafted: Vec<String> = drafted.collect::<BTreeSet<_>>().into_iter().collect();
    let draft: Vec<_> = drafted.iter().map(|path| (path, fs::read(store.file(path)).ok())).collect();
    let versions: Vec<_> = drafted.iter().map(|path| (path, former.get(path).cloned())).collect();
    let adopted = put_back(store, &versions).and_then(|()| adopt(store, &drafted, Some(&ruling.id), today));
    if adopted.is_err() {
        put_back(store, &draft).map_err(|error| format!("could not undo the restoration: {error}"))?;
    }
    let told = std::iter::once(format!("the specification and its entries are back as at {revision}"));
    Ok(told.chain(adopted?).collect())
}

/// Puts each file of the stores back to a version, or removes it where there is none.
fn put_back(store: &Store, versions: &[(&String, Option<Vec<u8>>)]) -> Result<(), String> {
    for (path, version) in versions {
        let file = store.file(path);
        let folder = file.parent().expect("a file of a store is in a folder");
        // A domain's store goes with its last file, and comes back with a recorded one.
        let emptied =
            || !store::located(path).0.is_empty() && fs::read_dir(folder).is_ok_and(|mut items| items.next().is_none());
        match version {
            None if !file.exists() => {}
            None => {
                fs::remove_file(&file).map_err(|error| format!("{path}: {error}"))?;
                if emptied() {
                    fs::remove_dir(folder).map_err(|error| format!("{path}: {error}"))?;
                }
            }
            Some(content) => {
                let put = fs::create_dir_all(folder).and_then(|()| store::put(&file, content));
                put.map_err(|error| format!("{path}: {error}"))?;
            }
        }
    }
    Ok(())
}

/// Sets the store's state. A store is frozen only when it passes its check, as of `today`,
/// changes not adopted being errors of its integrity: a frozen store could not mend what fails.
/// The lock is read once the check has run, which may take minutes, so that a change recorded
/// meanwhile is not lost.
pub fn set_state(store: &Store, state: State, today: Datetime) -> Result<(), String> {
    if state == State::Frozen {
        let outcome = check::run(store, &check::Options { fresh: false, today })?;
        if outcome.verdict() != check::Verdict::Passed {
            let header = "the store does not pass its check, and a frozen store could not mend it: `four-loops check` \
                          names what fails, is undecided or awaits the owner; mend it, then freeze the store";
            let errors = outcome.findings.iter().filter(|f| f.level < Level::Warning);
            let lines: Vec<String> = std::iter::once(header.to_owned())
                .chain(errors.map(|f| format!("{}: {}", f.area, f.message)))
                .collect();
            return Err(lines.join("\n"));
        }
    }
    let mut lock = store.lock()?;
    lock.state = state;
    store.write_lock(&lock)
}

/// Records a decision: a ruling, proposed to the owner, or an open question. A question recorded
/// while the store is frozen is pending their acknowledgement; a ruling awaits more than that.
pub fn new_decision(store: &Store, mut decision: Decision, today: Datetime) -> Result<Vec<String>, String> {
    let path = format!("decisions/{}.toml", records::identifier(&decision.id)?);
    decision.status = match decision.kind {
        DecisionKind::Ruling => DecisionStatus::Proposed,
        DecisionKind::OpenQuestion => DecisionStatus::Open,
    };
    decision.pending = store.frozen()? && decision.kind == DecisionKind::OpenQuestion;
    decision.date = decision.date.or(Some(today));
    let text = store.serialise(&decision)?;
    write(store, &path, &text, None, today)
}

/// Records a difference; while the store is frozen, pending the owner's acknowledgement.
pub fn new_difference(store: &Store, mut difference: Difference, today: Datetime) -> Result<Vec<String>, String> {
    let path = format!("differences/{}.toml", records::identifier(&difference.id)?);
    difference.pending = store.frozen()?;
    difference.opened = difference.opened.or(Some(today));
    let text = store.serialise(&difference)?;
    write(store, &path, &text, None, today)
}

/// Acknowledges a decision or difference recorded while the store was frozen: the owner's
/// word, which the hook keeps from agents.
pub fn ack(store: &Store, id: &str, today: Datetime) -> Result<Vec<String>, String> {
    let decision = store.records::<Decision>("decisions", |d| &d.id).0.into_iter().find(|d| d.id == id);
    let difference = store.records::<Difference>("differences", |d| &d.id).0.into_iter().find(|d| d.id == id);
    let (path, text) = match (decision, difference) {
        (Some(mut decision), None) if decision.pending => {
            decision.pending = false;
            (format!("decisions/{id}.toml"), store.serialise(&decision))
        }
        (None, Some(mut difference)) if difference.pending => {
            difference.pending = false;
            (format!("differences/{id}.toml"), store.serialise(&difference))
        }
        (None, None) => return Err(format!("no decision or difference has the identifier {id}")),
        (Some(_), Some(_)) => return Err(format!("{id} is both a decision and a difference: rename one")),
        _ => return Ok(vec![format!("{id} awaits no acknowledgement")]),
    };
    write(store, &path, &text?, None, today)
}

/// What the owner is shown before they accept a ruling, and what they then accept.
#[derive(Debug, Clone, PartialEq)]
pub struct Proposal {
    pub ruling: Decision,
    /// The rulings that give way to it.
    pub replaced: Vec<Decision>,
    /// Whether nothing of the specification awaits the owner: they were shown it as it is, or
    /// there is none.
    pub settled: bool,
    pub lock: Lock,
}

impl Proposal {
    /// A ruling that awaits the owner: one proposed, or one accepted, when the specification that
    /// follows it has changed since, or was never shown to them. Every file of the stores is as the
    /// lock records it, so that what the owner reads is what they accept.
    pub fn read(store: &Store, id: &str) -> Result<Proposal, String> {
        let lock = store.lock()?;
        let current = Stores::read(store, true).digests().map_err(|error| error.to_string())?;
        if let Some(change) = store::changes(&lock.files, &current).first() {
            return Err(format!("{} was changed outside four-loops: adopt or restore it first", change.path()));
        }
        let (decisions, _) = store.records::<Decision>("decisions", |d| &d.id);
        let ruling = decisions.iter().find(|d| d.id == id).ok_or(format!("no decision has the identifier {id}"))?;
        let shown = lock.unspecified() || records::acceptances(&decisions).next().is_some();
        let settled = shown && lock.accepted(&decisions);
        let again = ruling.authorises() && !settled && lock.spec_decision.as_deref() == Some(id);
        if ruling.kind == DecisionKind::OpenQuestion {
            return Err(format!("{id} is a question, which `four-loops decision settle {id}` settles"));
        }
        if !ruling.proposed() && !again {
            return Err(format!("{id} is {:?} already", ruling.status));
        }
        let gives_way = |d: &&Decision| ruling.supersedes.contains(&d.id) && (d.authorises() || d.proposed());
        let replaced = decisions.iter().filter(gives_way).cloned().collect();
        Ok(Proposal { ruling: ruling.clone(), replaced, settled, lock })
    }

    /// Whether the owner's acceptance is of the specification as it is, too.
    pub fn follows(&self) -> bool {
        self.settled || self.lock.spec_decision.as_ref() == Some(&self.ruling.id)
    }
}

/// Accepts a ruling as of today, in the owner's words, and with it the specification that follows
/// it, in either state: the only way a ruling becomes accepted. The command line asks the owner for
/// the words at a terminal, and the hook keeps it from agents. What they were shown is read again
/// first: they accept nothing that changed while they read.
pub fn accept(store: &Store, shown: &Proposal, words: &str, today: Datetime) -> Result<Vec<String>, String> {
    let id = &shown.ruling.id;
    if Proposal::read(store, id)? != *shown {
        return Err(format!("the store changed meanwhile: run `four-loops decision accept {id}` again"));
    }
    let specification = shown.follows().then(|| shown.lock.specification());
    let mut ruling = shown.ruling.clone();
    ruling.status = DecisionStatus::Accepted;
    ruling.acceptance.push(Acceptance { on: today, words: words.to_owned(), specification });
    let replaced = shown.replaced.iter().cloned();
    let replaced = replaced.map(|d| Decision { status: DecisionStatus::Superseded, by: Some(id.clone()), ..d });
    let files = std::iter::once(ruling).chain(replaced);
    let files = files.map(|d| Ok((format!("decisions/{}.toml", d.id), store.serialise(&d)?)));
    record(store, shown.lock.clone(), &files.collect::<Result<Vec<_>, String>>()?)
}

/// Settles a decision that the owner has not taken: an open question becomes settled, by the
/// accepted ruling `by` if one is named; a proposed ruling is withdrawn.
pub fn settle(store: &Store, id: &str, by: Option<&str>, today: Datetime) -> Result<Vec<String>, String> {
    let (decisions, _) = store.records::<Decision>("decisions", |d| &d.id);
    if let Some(by) = by.filter(|by| !decisions.iter().any(|d| d.id == *by && d.authorises())) {
        return Err(format!("{by} is not a ruling that the owner accepted, so it settles nothing"));
    }
    let mut decision =
        decisions.into_iter().find(|d| d.id == id).ok_or(format!("no decision has the identifier {id}"))?;
    decision.status = match decision.status {
        DecisionStatus::Open => DecisionStatus::Settled,
        DecisionStatus::Proposed => DecisionStatus::Withdrawn,
        status => return Err(format!("{id} is {status:?} already")),
    };
    decision.by = by.map(str::to_owned);
    let text = store.serialise(&decision)?;
    write(store, &format!("decisions/{id}.toml"), &text, None, today)
}

/// Closes a difference as of today, by the change that closed it: a commit, a plan.
pub fn close(store: &Store, id: &str, by: &str, today: Datetime) -> Result<Vec<String>, String> {
    let (differences, _) = store.records::<Difference>("differences", |d| &d.id);
    let mut difference =
        differences.into_iter().find(|d| d.id == id).ok_or(format!("no difference has the identifier {id}"))?;
    if let Some(closed) = difference.closed {
        return Err(format!("{id} was closed on {closed}"));
    }
    difference.closed = Some(today);
    difference.closed_by = Some(by.to_owned());
    let text = store.serialise(&difference)?;
    write(store, &format!("differences/{id}.toml"), &text, None, today)
}

/// Adds a type to a concept's home in the `code.toml` of the store that has the concept, found
/// among the stores that the lock records; `domain` names its folder when several have one of
/// that name. A domain's `code.toml` holds its concepts alone, opened by the root's header.
pub fn add_home(
    store: &Store,
    concept: &str,
    name: &str,
    domain: Option<&str>,
    today: Datetime,
) -> Result<Vec<String>, String> {
    let stores = Stores::read(store, false);
    let has = |folder: &str, at: &Store| {
        at.entries().0.iter().any(|(_, entry)| entry.front.concept == concept)
            || stores.code(folder).is_ok_and(|code| code.concept.contains_key(concept))
    };
    let having: Vec<&str> = stores.all().filter(|(folder, at)| has(folder, at)).map(|(folder, _)| folder).collect();
    let folder = match (domain, having.as_slice()) {
        (Some(domain), _) if having.contains(&domain) => domain,
        (Some(domain), _) => return Err(format!("{concept} is not a concept of the store of {domain}")),
        (None, [folder]) => *folder,
        (None, []) => {
            return Err(format!(
                "{concept} is not a concept of the store: a new concept enters the specification first, through a \
                 decision"
            ));
        }
        (None, _) => {
            let folders = having.join(", ");
            return Err(format!("{concept} is a concept of several stores, {folders}: add `--domain <folder>`"));
        }
    };
    let mut code = stores.code(folder)?;
    let binding = code.concept.entry(concept.to_owned()).or_default();
    if binding.home.iter().any(|home| home == name) {
        return Ok(vec![format!("{name} is in the home of {concept} already")]);
    }
    binding.home.push(name.to_owned());
    let text = match folder {
        "" => store.serialise(&code)?,
        _ => store.serialise(&std::collections::BTreeMap::from([("concept", &code.concept)]))?,
    };
    write(store, &store::managed(folder, store::CODE), &text, None, today)
}
