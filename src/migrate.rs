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

use crate::alloy::{Runner, Setup};
use crate::assembly::Assembly;
use crate::spec::{self, Description};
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
    let (mut block, mut opens, mut kept) = (false, Vec::new(), Vec::new());
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let comment = block || ["--", "//", "/*"].iter().any(|mark| trimmed.starts_with(mark));
        block = if block { !trimmed.contains("*/") } else { trimmed.starts_with("/*") && !trimmed.contains("*/") };
        match trimmed.split_whitespace().next().filter(|_| index < head && !comment) {
            Some("module") => kept.push(None),
            Some("open") => {
                opens.push(trimmed.to_owned());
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

/// The digest of excerpts as `Description::fragment` gives it: sorted, so that it does not
/// depend on where the declarations sit.
fn digest_sorted(mut excerpts: Vec<String>) -> String {
    excerpts.sort();
    store::digest(excerpts.iter().map(|excerpt| format!("{excerpt}\n")).collect::<String>().as_bytes())
}

/// Moves a store of layout 1 to pairs in the locale `locale`, and says what it wrote.
pub fn run(store: &Store, locale: &str) -> Result<Vec<String>, String> {
    if !store::is_locale(locale) {
        return Err(format!("`{locale}` is no locale as BCP 47 writes one, such as `en-GB` or `en-US`"));
    }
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
    let settings_text = fs::read_to_string(store.path(store::SETTINGS)).unwrap_or_default();
    let table: toml::Table = toml::from_str(&settings_text).map_err(|error| format!("{}: {error}", store::SETTINGS))?;
    let spec_table = table.get("spec").and_then(toml::Value::as_table);
    let root =
        spec_table.and_then(|spec| spec.get("root")).and_then(toml::Value::as_str).unwrap_or("spec/concepts.als");
    let alloy: AlloySettings = table
        .get("alloy")
        .cloned()
        .map_or(Ok(AlloySettings::default()), toml::Value::try_into)
        .map_err(|error| error.to_string())?;
    let modules: Vec<&String> = lock.files.keys().filter(|path| path.starts_with("spec/")).collect();
    if modules.iter().any(|path| path.as_str() != root) {
        return Err(format!(
            "spec/ holds modules other than its root, {root}: a store of one module migrates, so merge them into the root first"
        ));
    }
    let root_file = store.path(root);
    let text = fs::read_to_string(&root_file).map_err(|error| format!("{root}: {error}"))?;
    let mut olds = Vec::new();
    for path in lock.files.keys().filter(|path| path.starts_with("en/")) {
        let text = fs::read_to_string(store.path(path)).map_err(|error| format!("{path}: {error}"))?;
        let entry = Entry::read(&text).map_err(|error| format!("{path}: {error}"))?;
        let stem = path.trim_start_matches("en/").trim_end_matches(".md").to_owned();
        olds.push(Old { stem, text, entry });
    }
    let setup = Setup::from_environment(&alloy, &store.cache())?;
    let mut runner = Runner::start(&setup)?;
    let before: Description =
        serde_json::from_value(runner.load("before", &root_file)?).map_err(|error| error.to_string())?;
    if before.files.len() > 1 {
        return Err("the root module opens another module of the store: a store of one module migrates".into());
    }
    let before_texts: BTreeMap<String, String> = before.files.iter().map(|file| (file.clone(), text.clone())).collect();
    let named: BTreeMap<String, String> = (olds.iter())
        .flat_map(|old| {
            old.entry.front.alloy.iter().filter(|name| !name.contains('.')).map(|name| (name.clone(), old.stem.clone()))
        })
        .rev()
        .collect();
    let module = Path::new(root).file_stem().map_or("specification".into(), |stem| stem.to_string_lossy().into_owned());
    let files = place(&text, &before, &named, &module);
    // The new files, assembled and described in a scratch folder of the cache.
    fs::create_dir_all(store.cache()).map_err(|error| error.to_string())?;
    let scratch = tempfile::tempdir_in(store.cache()).map_err(|error| error.to_string())?;
    let mut texts = BTreeMap::new();
    for (stem, text) in &files {
        let file = scratch.path().join(format!("{stem}.als"));
        fs::write(&file, text).map_err(|error| error.to_string())?;
        texts.insert(file.to_string_lossy().into_owned(), text.clone());
    }
    let assembly = Assembly::new(texts, &store.cache())?;
    fs::create_dir_all(assembly.file.parent().expect("in a folder")).map_err(|error| error.to_string())?;
    fs::write(&assembly.file, &assembly.text).map_err(|error| error.to_string())?;
    let loaded = runner.load("after", &assembly.file).map_err(|error| assembly.message(&error))?;
    let after = assembly.locate(serde_json::from_value(loaded).map_err(|error| error.to_string())?);
    let (meant, means) = (meanings(&before, &before_texts), meanings(&after, &assembly.texts));
    if meant != means {
        return Err(format!(
            "the migration would change a meaning ({}): nothing was changed",
            first_difference(&meant, &means)
        ));
    }
    let mut entries = Vec::new();
    for old in &olds {
        let path = format!("{}.{locale}.md", old.stem);
        if old.entry.provisional() {
            entries.push((path, old.text.clone(), false));
            continue;
        }
        let excerpts = before.excerpts(&old.entry.front.alloy, &before_texts)?;
        let in_step = old.entry.front.digest.as_deref()
            == Some(&store::digest(excerpts.iter().map(|e| format!("{e}\n")).collect::<String>().as_bytes()));
        let moved = after.excerpts(&old.entry.front.alloy, &assembly.texts)?;
        if in_step && digest_sorted(excerpts) != digest_sorted(moved.clone()) {
            return Err(format!("the fragment of {} would change: nothing was changed", old.stem));
        }
        let text = if in_step { Entry::stamped(&old.text, Some(&digest_sorted(moved)))? } else { old.text.clone() };
        entries.push((path, text, in_step));
    }
    write(store, lock, locale, &settings_text, &files, &entries)
}

/// Writes the store in pairs, removes layout 1 and records the lock; on a failure to write a
/// new file, removes those it wrote, so that the store is as it was.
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
    let mut writes: Vec<(String, String)> =
        files.iter().map(|(stem, text)| (format!("{stem}.als"), text.clone())).collect();
    writes.extend(entries.iter().map(|(path, text, _)| (path.clone(), text.clone())));
    writes.push((store::SETTINGS.to_owned(), document.to_string()));
    if replaced {
        writes.push(("README.md".to_owned(), crate::change::README.to_owned()));
    }
    let mut written: Vec<PathBuf> = Vec::new();
    for (path, text) in &writes {
        let file = store.path(path);
        let before = fs::read(&file).ok();
        if let Err(error) = store::put(&file, text.as_bytes()) {
            written.iter().for_each(|file| drop(fs::remove_file(file)));
            return Err(format!("{path}: {error}: nothing was changed"));
        }
        if before.is_none() {
            written.push(file);
        }
    }
    for folder in [SPEC, EN] {
        let folder = store.path(folder);
        if folder.exists() {
            fs::remove_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        }
    }
    let lock = Lock { version: 2, files: store.digests().map_err(|error| error.to_string())?, ..lock };
    store.write_lock(&lock)?;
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
        "removed spec/ and en/, and recorded the lock, version 2: review the change with git and commit it".into(),
    );
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{Paragraph as Rule, Sig, Span};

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
