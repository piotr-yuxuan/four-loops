//! The move of a store from layout 1, a root module under `spec/` and entries under `en/`,
//! to pairs at the top of the store: `four-loops migrate --locale <tag>`.
//!
//! The migration reads layout 1 itself, since no other command does once the store is in
//! pairs. It cuts the module into paragraphs and places each with the entry that names it,
//! or near what it references; it rewrites the short annotations; it restamps the entries
//! that were in step. Before it writes anything, it has the runner describe the new files,
//! assembled, and stops unless every paragraph, with its annotations, reads as it did.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::assembly::{self, Assembly};
use crate::claim::alloy::{Runner, Setup};
use crate::claim::description::{self as spec, Description};
use crate::store::{self, AlloySettings, Lock, Store};
use crate::translation::Entry;

/// The README that `init` wrote for a store of layout 1, which the migration replaces.
const README_1: &str = "# Concepts\n\n\
    This folder holds the project's concepts, managed by four-loops: a formal specification in\n\
    Alloy 6 (`spec/`), its English translation (`en/`), decision records (`decisions/`), the\n\
    known differences between code and specification (`differences/`), how the code renders\n\
    the concepts (`code.toml`) and a lock (`concepts.lock`).\n\n\
    Change it through four-loops, which validates and records every change:\n\n\
    - `four-loops check` checks the store, and the specification with Alloy;\n\
    - `four-loops adopt <path>` validates and records an edit made by hand;\n\
    - `four-loops write <path> < file` writes a file and records it, for agents;\n\
    - `four-loops restore <path>` returns a file to its recorded version;\n\
    - `four-loops decision new`, `four-loops difference new` and `four-loops home add`;\n\
    - `four-loops decision settle`, `four-loops difference close` and `four-loops ack` settle records;\n\
    - `four-loops freeze` and `four-loops open` set the state.\n";

/// The folders of layout 1.
const SPEC: &str = "spec";
const EN: &str = "en";

/// An entry of layout 1: its stem, its text and what it reads as.
struct Old {
    stem: String,
    text: String,
    entry: Entry,
}

/// A paragraph of the module: its lines, what it declares, what it references, the name of
/// a command and the parent of an enumeration atom.
struct Paragraph {
    start: usize,
    end: usize,
    declares: Vec<String>,
    refs: Vec<String>,
    label: Option<String>,
    parent: Option<String>,
}

/// The paragraphs of a description, in the order of their lines.
fn paragraphs(description: &Description) -> Vec<Paragraph> {
    let sigs = description.sigs.iter().map(|sig| {
        let fields = sig.fields.iter().map(|field| field.name.clone());
        let parent = sig.enumerated(&description.sigs).then(|| sig.parents[0].clone());
        let declares = std::iter::once(sig.name.clone()).chain(fields).collect();
        Paragraph {
            start: sig.span.line,
            end: sig.span.end_line,
            declares,
            refs: sig.refs.clone(),
            label: None,
            parent,
        }
    });
    let functions = description.functions.iter().map(|f| (&f.span, &f.name, &f.refs));
    let rules = description.facts.iter().chain(&description.assertions).map(|p| (&p.span, &p.name, &p.refs));
    let named = functions.chain(rules).map(|(span, name, refs)| Paragraph {
        start: span.line,
        end: span.end_line,
        declares: vec![name.clone()],
        refs: refs.clone(),
        label: None,
        parent: None,
    });
    let commands = description.commands.iter().map(|c| Paragraph {
        start: c.span.line,
        end: c.span.end_line,
        declares: vec![],
        refs: vec![],
        label: Some(c.label.clone()),
        parent: None,
    });
    let mut all: Vec<Paragraph> = sigs.chain(named).chain(commands).collect();
    all.sort_by_key(|p| (p.start, p.end));
    all
}

/// An annotation line in its long form, `--@ four-loops/decision: R1` for `--@ decision: R1`;
/// any other line as it is.
fn long_form(line: &str) -> String {
    let trimmed = line.trim_start();
    let indent = &line[..line.len() - trimmed.len()];
    for marker in ["--@", "//@"] {
        let Some(rest) = trimmed.strip_prefix(marker) else { continue };
        let body = rest.trim_start();
        let key = body.split(':').next().unwrap_or(body).trim();
        if spec::SHORT.contains(&key) {
            let space = &rest[..rest.len() - body.len()];
            return format!("{indent}{marker}{space}{}{body}", spec::NAMESPACE);
        }
    }
    line.to_owned()
}

/// Paragraphs that share a line, which stay together: their first and last lines.
struct Group {
    start: usize,
    end: usize,
    members: Vec<Paragraph>,
}

/// The groups of a description's paragraphs, in the order of their lines.
fn groups(description: &Description) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for paragraph in paragraphs(description) {
        match groups.last_mut() {
            Some(group) if paragraph.start <= group.end => {
                group.end = group.end.max(paragraph.end);
                group.members.push(paragraph);
            }
            _ => groups.push(Group { start: paragraph.start, end: paragraph.end, members: vec![paragraph] }),
        }
    }
    groups
}

/// The stem of the file that each group goes to: that of the entry that names one of its
/// signatures or functions; else an enumeration atom's parent's, a command's assertion's or
/// predicate's, the nearest above that it references, the nearest above; else the first
/// that an entry names, or `module` when no entry names any.
fn stems(groups: &[Group], named: &BTreeMap<String, String>, module: &str) -> Vec<String> {
    let declares = |at: usize, name: &str| groups[at].members.iter().any(|m| m.declares.iter().any(|d| d == name));
    let declared = |name: &str, upto: usize| (0..upto).rev().find(|at| declares(*at, name));
    let mut stems: Vec<Option<String>> = (groups.iter())
        .map(|group| group.members.iter().find_map(|m| m.declares.first().and_then(|name| named.get(name)).cloned()))
        .collect();
    let first = stems.iter().flatten().next().cloned().unwrap_or_else(|| module.to_owned());
    for at in 0..groups.len() {
        let members = &groups[at].members;
        let enumerated = members.iter().find_map(|m| m.parent.as_deref()).and_then(|p| declared(p, groups.len()));
        let commanded = members.iter().find_map(|m| m.label.as_deref()).and_then(|l| declared(l, groups.len()));
        let referenced = members.iter().flat_map(|m| &m.refs).filter_map(|name| declared(name, at)).max();
        let above = at.checked_sub(1);
        let source = [enumerated, commanded, referenced, above].into_iter().flatten().find(|s| stems[*s].is_some());
        let stem = source.and_then(|source| stems[source].clone()).unwrap_or_else(|| first.clone());
        stems[at].get_or_insert(stem);
    }
    stems.into_iter().map(Option::unwrap_or_default).collect()
}

/// The files of pairs that a module's text becomes, by stem: each group of paragraphs, with
/// the comments and blank lines above it, in the file of its stem; the module's library
/// opens in the head of the file of its first paragraph; its `module` line dropped and its
/// short annotations rewritten. `named` gives the entry's stem of each signature or function
/// that an entry translates; `module` names a file for a module that no entry names.
pub fn place(
    text: &str,
    description: &Description,
    named: &BTreeMap<String, String>,
    module: &str,
) -> BTreeMap<String, String> {
    let groups = groups(description);
    let stems = stems(&groups, named, module);
    let lines: Vec<&str> = text.lines().collect();
    let head = groups.first().map_or(lines.len(), |group| group.start - 1);
    let (mut opens, mut kept) = (Vec::new(), Vec::new());
    for ((index, line), word) in lines.iter().enumerate().zip(assembly::keywords(text)) {
        match word.filter(|_| index < head) {
            Some("module") => kept.push(None),
            Some("open") => {
                opens.push(line.trim().to_owned());
                kept.push(None);
            }
            _ => kept.push(Some(long_form(line))),
        }
    }
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let mut from = 0;
    for (at, group) in groups.iter().enumerate() {
        let to = if at + 1 == groups.len() { lines.len() } else { group.end };
        let text: String = kept[from..to].iter().flatten().map(|line| format!("{line}\n")).collect();
        files.entry(stems[at].clone()).or_default().push_str(&text);
        from = to;
    }
    if let (false, Some(stem)) = (opens.is_empty(), stems.first()) {
        let file = files.entry(stem.clone()).or_default();
        *file = format!("{}\n\n{}", opens.join("\n"), file.trim_start_matches('\n'));
    }
    files.into_iter().map(|(stem, text)| (stem, format!("{}\n", text.trim_matches('\n')))).collect()
}

/// Each paragraph of a description by meaning, sorted: its kind, its name unless Alloy gave
/// it one, its text by meaning and its annotations in their long form. Two specifications
/// that mean the same give the same list, wherever their paragraphs sit.
fn meanings(description: &Description, texts: &BTreeMap<String, String>) -> Vec<(String, String, String, Vec<String>)> {
    let spans = (description.sigs.iter().map(|s| ("sig", &s.name, &s.span)))
        .chain(description.functions.iter().map(|f| ("function", &f.name, &f.span)))
        .chain(description.facts.iter().map(|p| ("fact", &p.name, &p.span)))
        .chain(description.assertions.iter().map(|p| ("assert", &p.name, &p.span)))
        .chain(description.commands.iter().map(|c| ("command", &c.label, &c.span)));
    let mut all: Vec<_> = spans
        .map(|(kind, name, span)| {
            let text = texts.get(&span.file).map(String::as_str).unwrap_or("");
            let annotations = spec::annotations(text, span.line).into_iter().map(|a| {
                let key = a.key.strip_prefix(spec::NAMESPACE).unwrap_or(&a.key).to_owned();
                format!("{key}: {}", a.value)
            });
            let name = if name.contains('$') { String::new() } else { name.clone() };
            (kind.to_owned(), name, spec::canonical(spec::excerpt(text, span)), annotations.collect())
        })
        .collect();
    all.sort();
    all
}

/// The first meaning that two lists do not share, for the refusal.
fn first_difference(
    before: &[(String, String, String, Vec<String>)],
    after: &[(String, String, String, Vec<String>)],
) -> String {
    let missing = before.iter().find(|m| !after.contains(m)).map(|m| format!("{} {} would read otherwise", m.0, m.1));
    let added = after.iter().find(|m| !before.contains(m)).map(|m| format!("{} {} would be new", m.0, m.1));
    missing.or(added).unwrap_or_else(|| "a paragraph would be repeated".into())
}

/// A store of layout 1 as the migration reads it: its lock, its settings, as text and as Alloy's,
/// its root module's path and text, and its entries.
struct Layout1 {
    lock: Lock,
    settings: String,
    alloy: AlloySettings,
    root: String,
    text: String,
    olds: Vec<Old>,
}

impl Layout1 {
    /// Reads a store of layout 1, or says why the migration cannot move it: a lock of another
    /// version, files that differ from the lock, modules other than the root, or a root that
    /// takes parameters.
    fn read(store: &Store) -> Result<Layout1, String> {
        let lock: Lock = store::read_toml(&store.path(store::LOCK))?;
        if lock.version != 1 {
            return Err("the store is in pairs already: there is nothing to migrate".into());
        }
        let changed = store::changes(&lock.files, &store.digests().map_err(|error| error.to_string())?);
        if let Some(change) = changed.first() {
            let path = change.path();
            return Err(format!(
                "{path} differs from the lock, and the migration moves recorded text only: adopt or restore it first"
            ));
        }
        let settings = fs::read_to_string(store.path(store::SETTINGS)).unwrap_or_default();
        let table: toml::Table = toml::from_str(&settings).map_err(|error| format!("{}: {error}", store::SETTINGS))?;
        let root = (table.get("spec").and_then(toml::Value::as_table))
            .and_then(|spec| spec.get("root"))
            .and_then(toml::Value::as_str)
            .unwrap_or("spec/concepts.als")
            .to_owned();
        let alloy = table.get("alloy").cloned().map_or(Ok(AlloySettings::default()), toml::Value::try_into);
        let alloy = alloy.map_err(|error| error.to_string())?;
        if lock.files.keys().any(|path| path.starts_with("spec/") && *path != root) {
            return Err(format!(
                "spec/ holds modules other than its root, {root}: a store of one module migrates, so merge them into the \
                 root first"
            ));
        }
        let text = fs::read_to_string(store.path(&root)).map_err(|error| format!("{root}: {error}"))?;
        // Each line of code without its comment, with its first word.
        let code = text.lines().map(|line| line.split("--").next().unwrap_or(line).split("//").next().unwrap_or(line));
        let words: Vec<(&str, Option<&str>)> = code.zip(assembly::keywords(&text)).collect();
        let header = words.iter().find(|(_, word)| *word == Some("module"));
        if header.is_some_and(|(line, _)| line.contains('[')) {
            return Err(format!("{root} takes parameters: a module with parameters does not migrate"));
        }
        // Alloy's library is opened as `util/...`; any other open is a module of the store.
        let opened =
            |line: &str| line.split_whitespace().skip_while(|word| *word == "private").nth(1).map(str::to_owned);
        let mut opens = words.iter().filter(|(_, word)| *word == Some("open"));
        if let Some((line, _)) = opens.find(|(line, _)| !opened(line).is_some_and(|m| m.starts_with("util/"))) {
            return Err(format!(
                "the root module opens another module of the store, `{}`: a store of one module migrates",
                line.trim()
            ));
        }
        let mut olds = Vec::new();
        for path in lock.files.keys().filter(|path| path.starts_with("en/")) {
            let text = fs::read_to_string(store.path(path)).map_err(|error| format!("{path}: {error}"))?;
            let entry = Entry::read(&text).map_err(|error| format!("{path}: {error}"))?;
            let stem = path.trim_start_matches("en/").trim_end_matches(".md").to_owned();
            olds.push(Old { stem, text, entry });
        }
        Ok(Layout1 { lock, settings, alloy, root, text, olds })
    }
}

/// The description of the new files, assembled in a scratch folder of `cache`, with their
/// assembly; or why they would not mean what the module meant, every paragraph read with its
/// text and its annotations.
pub fn verify(
    runner: &mut Runner,
    cache: &Path,
    before: (&Description, &BTreeMap<String, String>),
    files: &BTreeMap<String, String>,
) -> Result<(Description, Assembly), String> {
    fs::create_dir_all(cache).map_err(|error| error.to_string())?;
    let scratch = tempfile::tempdir_in(cache).map_err(|error| error.to_string())?;
    let mut texts = BTreeMap::new();
    for (stem, text) in files {
        let file = scratch.path().join(format!("{stem}.als"));
        fs::write(&file, text).map_err(|error| error.to_string())?;
        texts.insert(file.to_string_lossy().into_owned(), text.clone());
    }
    let assembly = Assembly::new(texts, cache)?;
    assembly.write()?;
    let loaded = runner.load("after", &assembly.file).map_err(|error| assembly.message(&error))?;
    let after = assembly.locate(serde_json::from_value(loaded).map_err(|error| error.to_string())?);
    let (meant, means) = (meanings(before.0, before.1), meanings(&after, &assembly.texts));
    if meant != means {
        return Err(format!(
            "the migration would change a meaning ({}): nothing was changed",
            first_difference(&meant, &means)
        ));
    }
    Ok((after, assembly))
}

/// Moves a store of layout 1 to pairs in the locale `locale`, and says what it wrote.
pub fn run(store: &Store, locale: &str) -> Result<Vec<String>, String> {
    if !store::is_locale(locale) {
        return Err(format!("`{locale}` is no locale as BCP 47 writes one, such as `en-GB` or `en-US`"));
    }
    let layout = Layout1::read(store)?;
    let setup = Setup::from_environment(&layout.alloy, &store.cache())?;
    let mut runner = Runner::start(&setup)?;
    let root_file = store.path(&layout.root);
    let before: Description =
        serde_json::from_value(runner.load("before", &root_file)?).map_err(|error| error.to_string())?;
    // What Alloy resolved, beside the text's own rule: one module, the root.
    if before.files.len() > 1 {
        return Err("the root module opens another module of the store: a store of one module migrates".into());
    }
    let text = &layout.text;
    let before_texts: BTreeMap<String, String> = before.files.iter().map(|file| (file.clone(), text.clone())).collect();
    let named: BTreeMap<String, String> = (layout.olds.iter())
        .flat_map(|old| {
            old.entry.front.alloy.iter().filter(|name| !name.contains('.')).map(|name| (name.clone(), old.stem.clone()))
        })
        .rev()
        .collect();
    let module =
        Path::new(&layout.root).file_stem().map_or("specification".into(), |s| s.to_string_lossy().into_owned());
    let files = place(text, &before, &named, &module);
    let (after, assembly) = verify(&mut runner, &store.cache(), (&before, &before_texts), &files)?;
    let mut entries = Vec::new();
    let mut advice = Vec::new();
    for old in &layout.olds {
        let path = format!("{}.{locale}.md", old.stem);
        if old.entry.provisional() {
            entries.push((path, old.text.clone(), false));
            continue;
        }
        // The digest of layout 1 took the excerpts in the order of their spans.
        let mut excerpts = before.excerpts(&old.entry.front.alloy, &before_texts)?;
        let in_step = old.entry.front.digest.as_deref()
            == Some(&store::digest(excerpts.iter().map(|e| format!("{e}\n")).collect::<String>().as_bytes()));
        let mut moved = after.excerpts(&old.entry.front.alloy, &assembly.texts)?;
        excerpts.sort();
        moved.sort();
        if in_step && excerpts != moved {
            return Err(format!("the fragment of {} would change: nothing was changed", old.stem));
        }
        let digest = after.fragment(&old.entry.front.alloy, &assembly.texts)?;
        let text = if in_step { Entry::stamped(&old.text, Some(&digest))? } else { old.text.clone() };
        advice.extend(spec::citations(&after, &path, &old.entry));
        entries.push((path, text, in_step));
    }
    let mut lines = write(store, layout.lock, locale, &layout.settings, &files, &entries)?;
    lines.extend(advice);
    Ok(lines)
}

/// Writes the store in pairs, records the lock, then removes layout 1. A failure to write a file
/// puts back every file as it was, and the store stays in layout 1; once the lock is recorded,
/// the store reads in pairs, and a folder of layout 1 that could not be removed has no place in
/// it, which `check` names.
fn write(
    store: &Store,
    lock: Lock,
    locale: &str,
    settings: &str,
    files: &BTreeMap<String, String>,
    entries: &[(String, String, bool)],
) -> Result<Vec<String>, String> {
    let mut document: toml_edit::DocumentMut =
        settings.parse().map_err(|error| format!("{}: {error}", store::SETTINGS))?;
    if let Some(spec) = document.get_mut("spec").and_then(toml_edit::Item::as_table_like_mut) {
        spec.remove("root");
    }
    document.insert("locale", toml_edit::value(locale));
    let readme = fs::read_to_string(store.path("README.md")).ok();
    let replaced = readme.as_deref() == Some(README_1);
    let mut writes: Vec<(String, String)> = vec![(store::SETTINGS.to_owned(), document.to_string())];
    if replaced {
        writes.push(("README.md".to_owned(), crate::change::README.to_owned()));
    }
    writes.extend(files.iter().map(|(stem, text)| (format!("{stem}.als"), text.clone())));
    writes.extend(entries.iter().map(|(path, text, _)| (path.clone(), text.clone())));
    // Each file written, with what it held before, if anything, to put back on a failure.
    let mut written: Vec<(PathBuf, Option<Vec<u8>>)> = Vec::new();
    for (path, text) in &writes {
        let file = store.path(path);
        let before = fs::read(&file).ok();
        if let Err(error) = store::put(&file, text.as_bytes()) {
            put_back(written);
            return Err(format!("{path}: {error}: nothing was changed"));
        }
        written.push((file, before));
    }
    let locked = store.digests().map_err(|error| error.to_string()).and_then(|current| {
        let recorded = current.into_iter().filter(|(path, _)| !path.starts_with("spec/") && !path.starts_with("en/"));
        store.write_lock(&Lock { version: 2, files: recorded.collect(), ..lock })
    });
    if let Err(error) = locked {
        put_back(written);
        return Err(format!("{error}: nothing was changed"));
    }
    for folder in [SPEC, EN].map(|folder| store.path(folder)).iter().filter(|folder| folder.exists()) {
        fs::remove_dir_all(folder).map_err(|error| {
            format!(
                "{}: {error}: the store is in pairs, and the folder has no place in it; remove it",
                folder.display()
            )
        })?;
    }
    let mut lines: Vec<String> = files.keys().map(|stem| format!("wrote {stem}.als")).collect();
    lines.extend(entries.iter().map(|(path, _, restamped)| {
        let how = if *restamped { ", restamped" } else { "" };
        format!("wrote {path}{how}")
    }));
    lines.push(format!("wrote {}: `locale = \"{locale}\"`, and no `[spec] root`", store::SETTINGS));
    lines.push(if replaced {
        "wrote README.md, as `init` writes it now".into()
    } else {
        "kept README.md, which was not the one `init` wrote".into()
    });
    lines.push(
        "recorded the lock, version 2, and removed spec/ and en/: review the change with git and commit it".into(),
    );
    Ok(lines)
}

/// Puts back each file written, as it was before, or removes it when it was new.
fn put_back(written: Vec<(PathBuf, Option<Vec<u8>>)>) {
    for (file, before) in written {
        drop(match before {
            Some(content) => store::put(&file, &content),
            None => fs::remove_file(&file),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::description::{Paragraph as Rule, Sig, Span};

    /// A description of a signature `A` and a fact `F`, each in the file and at the line given.
    fn description(sig: (&str, usize), fact: (&str, usize)) -> Description {
        let span = |(file, line): (&str, usize), column, end_column| Span {
            file: file.into(),
            line,
            column,
            end_line: line,
            end_column,
        };
        let a = Sig {
            name: "A".into(),
            span: span(sig, 5, 8),
            is_abstract: false,
            multiplicity: "set".into(),
            var: false,
            subset: false,
            parents: vec!["univ".into()],
            fields: vec![],
            refs: vec![],
        };
        let f = Rule { name: "F".into(), span: span(fact, 1, 17), refs: vec!["A".into()] };
        Description {
            files: vec![],
            temporal: false,
            sigs: vec![a],
            functions: vec![],
            facts: vec![f],
            assertions: vec![],
            commands: vec![],
        }
    }

    fn texts(files: &[(&str, &str)]) -> BTreeMap<String, String> {
        files.iter().map(|(file, text)| ((*file).to_owned(), (*text).to_owned())).collect()
    }

    #[test]
    fn a_description_that_differs_stops_the_migration() {
        let one = texts(&[("/m.als", "--@ aux\nsig A {}\n--@ decision: R1\nfact F { some A }\n")]);
        let before = meanings(&description(("/m.als", 2), ("/m.als", 4)), &one);
        let pairs = texts(&[
            ("/a.als", "--@ four-loops/aux\nsig A {}\n"),
            ("/f.als", "--@ four-loops/decision: R1\nfact F { some A }\n"),
        ]);
        let moved = description(("/a.als", 2), ("/f.als", 2));
        assert_eq!(meanings(&moved, &pairs), before, "moved, in the long form: the same meaning");
        let changed = texts(&[("/a.als", "--@ aux\nsig A {}\n"), ("/f.als", "--@ decision: R1\nfact F { lone A }\n")]);
        assert_ne!(meanings(&moved, &changed), before, "a fact's text changed");
        let swapped = texts(&[("/a.als", "--@ decision: R1\nsig A {}\n"), ("/f.als", "--@ aux\nfact F { some A }\n")]);
        assert_ne!(meanings(&moved, &swapped), before, "an annotation moved to another paragraph");
        assert!(first_difference(&before, &meanings(&moved, &changed)).contains("fact F"));
    }

    #[test]
    fn short_annotations_read_in_their_long_form() {
        assert_eq!(long_form("--@ decision: R1, R2"), "--@ four-loops/decision: R1, R2");
        assert_eq!(long_form("  //@aux"), "  //@four-loops/aux");
        assert_eq!(long_form("--@ four-loops/aux"), "--@ four-loops/aux");
        assert_eq!(long_form("--@ other: x"), "--@ other: x");
        assert_eq!(long_form(" * a line `--@ decision: <id>` names it"), " * a line `--@ decision: <id>` names it");
    }
}
