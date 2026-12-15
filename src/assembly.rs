//! The specification assembled from a store's files: four-loops writes one Alloy module of
//! them all, which the runner reads, and maps every position that the runner gives back to
//! the file and line that the author wrote.
//!
//! A file of the specification holds no `module` line, since the assembly writes the
//! module's. Its `open` lines, of Alloy's library, stand in its head, before its first
//! paragraph; the assembly writes each open once, in their first order, then each file with
//! its opens blanked, so that every line of a file keeps its order and an offset of its own.
//!
//! Each store has an assembly of its own: its files and those of the stores above it, with
//! the files of ties that name one of those stores and the files of the other domains that
//! each such file ties, with their stores; the root's holds no file of ties.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::spec::{Annotation, Description, Span};
use crate::store::{self, Stores};

/// The first line of the assembled module.
const HEADER: &str = "module specification";

/// Where a run of the module's lines came from: from the module's line `start` on, one
/// file's lines from its line `line` on, until the next run.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Segment {
    start: usize,
    file: String,
    line: usize,
}

/// The module that four-loops writes from a store's files, and where its lines came from.
#[derive(Debug, Clone)]
pub struct Assembly {
    /// The module's text.
    pub text: String,
    /// Where the module is written: a folder of its own, named after its digest, so that no
    /// other file, such as the library that Alloy extracts, counts as the specification's.
    pub file: PathBuf,
    /// The texts of the files, by absolute path, as their authors wrote them.
    pub texts: BTreeMap<String, String>,
    /// The digest of the files' paths and texts.
    pub digest: String,
    /// The files of the stores above the one assembled, whose `check` commands, which held
    /// with fewer facts, are not run again here.
    pub settled: BTreeSet<String>,
    segments: Vec<Segment>,
}

/// The first word of each line of an Alloy text that starts outside a comment, such as
/// `open`, `module` or `sig`, past a leading `private`, so that `private open` reads as
/// `open`; None for a blank line or one that a comment holds. A block comment is open after a
/// line whose last `/*`, before any `--` or `//`, follows its last `*/`.
pub fn keywords(text: &str) -> Vec<Option<&str>> {
    let mut block = false;
    let mut words = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        let comment = block || ["--", "//", "/*"].iter().any(|mark| trimmed.starts_with(mark));
        let code =
            if block { line } else { line.split("--").next().unwrap_or(line).split("//").next().unwrap_or(line) };
        block = match (code.rfind("/*"), code.rfind("*/")) {
            (Some(opened), closed) => closed.is_none_or(|closed| opened > closed),
            (None, closed) => block && closed.is_none(),
        };
        let mut first = trimmed.split_whitespace().skip_while(|word| *word == "private");
        words.push(first.next().filter(|_| !comment));
    }
    words
}

impl Assembly {
    /// The module of the files given by absolute path, in the order of their paths, to be
    /// written under `folder`; or why it cannot be written: a `module` line, or an `open`
    /// after a file's head, named by its file and line.
    pub fn new(texts: BTreeMap<String, String>, folder: &Path) -> Result<Assembly, String> {
        let mut opens: Vec<Segment> = Vec::new();
        let mut opened: Vec<&str> = Vec::new();
        let mut bodies: Vec<(&str, Vec<&str>)> = Vec::new();
        for (path, text) in &texts {
            let mut head = true;
            let mut lines = Vec::new();
            for ((index, line), word) in text.lines().enumerate().zip(keywords(text)) {
                match word {
                    Some("module") => {
                        return Err(format!(
                            "{path}:{}: a file of the specification holds no `module` line: four-loops writes the module's",
                            index + 1
                        ));
                    }
                    Some("open") if !head => {
                        return Err(format!(
                            "{path}:{}: an `open` stands in the file's head, before its first paragraph",
                            index + 1
                        ));
                    }
                    Some("open") => {
                        let open = line.trim();
                        if !opened.contains(&open) {
                            opened.push(open);
                            opens.push(Segment { start: 0, file: path.clone(), line: index + 1 });
                        }
                        lines.push("");
                    }
                    _ => {
                        head &= word.is_none();
                        lines.push(line);
                    }
                }
            }
            bodies.push((path, lines));
        }
        let mut text = format!("{HEADER}\n");
        for (at, segment) in opens.iter_mut().enumerate() {
            segment.start = at + 2;
            text.push_str(opened[at]);
            text.push('\n');
        }
        let mut segments = opens;
        for (path, lines) in bodies {
            let start = text.lines().count() + 1;
            segments.push(Segment { start, file: path.to_owned(), line: 1 });
            text.extend(lines.iter().map(|line| format!("{line}\n")));
        }
        let all: String = texts.iter().map(|(path, text)| format!("{path}\n{text}\n")).collect();
        let digest = store::digest(all.as_bytes());
        // Named after its own text, so that a module written by another version, or for other
        // files, is never read with this one's map of lines.
        let named = store::digest(text.as_bytes());
        // Absolute, as the runner names it in every position, which `locate` compares.
        let folder = std::path::absolute(folder).unwrap_or_else(|_| folder.to_path_buf());
        let file = folder.join("assembled").join(&named[7..23]).join("specification.als");
        Ok(Assembly { text, file, texts, digest, settled: BTreeSet::new(), segments })
    }

    /// Writes the module where the runner reads it, whole, through a temporary file.
    pub fn write(&self) -> Result<(), String> {
        let folder = self.file.parent().expect("the module lies in a folder of its own");
        fs::create_dir_all(folder)
            .and_then(|()| store::put(&self.file, self.text.as_bytes()))
            .map_err(|error| error.to_string())
    }

    /// The file and line that a line of the module came from; None for the module's header.
    /// A line past the module's end, where a parser reports an unclosed paragraph, is past the
    /// last file's end.
    fn place(&self, line: usize) -> Option<(&str, usize)> {
        let segment = self.segments.iter().rev().find(|segment| segment.start <= line)?;
        Some((&segment.file, segment.line + line - segment.start))
    }

    /// A description of the module, its spans mapped back to the files as written.
    pub fn locate(&self, mut description: Description) -> Description {
        let module = self.file.to_string_lossy().into_owned();
        let relocate = |span: &mut Span| {
            if span.file != module {
                return;
            }
            if let (Some((file, line)), Some((_, end))) = (self.place(span.line), self.place(span.end_line)) {
                (span.file, span.line, span.end_line) = (file.to_owned(), line, end);
            }
        };
        for sig in &mut description.sigs {
            relocate(&mut sig.span);
            sig.fields.iter_mut().for_each(|field| relocate(&mut field.span));
        }
        description.functions.iter_mut().for_each(|function| relocate(&mut function.span));
        description.facts.iter_mut().chain(&mut description.assertions).for_each(|p| relocate(&mut p.span));
        description.commands.iter_mut().for_each(|command| relocate(&mut command.span));
        description.files = self.texts.keys().cloned().collect();
        description
    }

    /// A text, such as an error or a verdict's detail, with each position of the module,
    /// `<module>:<line>`, mapped back to its file and line.
    pub fn message(&self, text: &str) -> String {
        let module = format!("{}:", self.file.to_string_lossy());
        let mut mapped = String::new();
        let mut rest = text;
        while let Some(at) = rest.find(&module) {
            mapped.push_str(&rest[..at]);
            let after = &rest[at + module.len()..];
            let digits = after.chars().take_while(char::is_ascii_digit).count();
            match after[..digits].parse().ok().and_then(|line| self.place(line)) {
                Some((file, line)) => mapped.push_str(&format!("{file}:{line}")),
                None => mapped.push_str(&rest[at..at + module.len() + digits]),
            }
            rest = &after[digits..];
        }
        mapped.push_str(rest);
        mapped
    }
}

/// The domains that an annotation `four-loops/domains: <folder>, ...` names in a file of the
/// store of `folder`, each by its folder from the project's root: a name is a folder below the
/// file's store's.
pub fn domains(folder: &str, annotation: &Annotation) -> BTreeSet<String> {
    let names = annotation.value.split(',').map(|name| name.trim().trim_matches('/')).filter(|name| !name.is_empty());
    names.map(|name| if folder.is_empty() { name.to_owned() } else { format!("{folder}/{name}") }).collect()
}

/// The files of the specification of a project's stores, `*.als` at the top of each, read
/// once, and the files of ties among them: those that hold a line `--@ four-loops/domains:`.
pub struct Sources {
    pub stores: Stores,
    /// Each file, by absolute path, with its store's folder and its text.
    files: BTreeMap<String, (String, String)>,
    /// Each file of ties, by absolute path, with the domains that it ties, by folder from the
    /// project's root: each name of its lines `--@ four-loops/domains:`, read from its store's.
    pub ties: BTreeMap<String, BTreeSet<String>>,
}

impl Sources {
    pub fn read(stores: &Stores) -> Result<Sources, String> {
        let mut files = BTreeMap::new();
        for (folder, store) in stores.all() {
            let Ok(items) = fs::read_dir(&store.dir) else { continue };
            for item in items {
                let path = item.map_err(|error| error.to_string())?.path();
                if path.is_file() && path.extension().is_some_and(|extension| extension == "als") {
                    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
                    files.insert(path.to_string_lossy().into_owned(), (folder.to_owned(), text));
                }
            }
        }
        let ties = (files.iter())
            .filter_map(|(path, (folder, text))| {
                let named = text.lines().filter_map(Annotation::read).filter(|annotation| annotation.is("domains"));
                let domains: BTreeSet<String> = named.flat_map(|annotation| domains(folder, &annotation)).collect();
                (!domains.is_empty()).then(|| (path.clone(), domains))
            })
            .collect();
        Ok(Sources { stores: stores.clone(), files, ties })
    }

    /// The folder of the store that holds a file of the specification.
    pub fn store_of(&self, file: &str) -> Option<&str> {
        self.files.get(file).map(|(folder, _)| folder.as_str())
    }

    /// A store's own files, its files of ties left out.
    pub fn own<'a>(&'a self, folder: &'a str) -> impl Iterator<Item = &'a String> + 'a {
        let files = self.files.iter().filter(move |(path, (at, _))| at == folder && !self.ties.contains_key(*path));
        files.map(|(path, _)| path)
    }

    /// The assembly of a store, by its folder, to be written under `cache`: its own files and
    /// those of the stores above it; the files of ties that name one of those stores; and, for
    /// each, the files of each other domain that it ties, with its stores, though not those of
    /// a tie of theirs. The files of the stores above are settled. None when the store has no
    /// file of its own.
    pub fn assembly(&self, folder: &str, cache: &Path) -> Result<Option<Assembly>, String> {
        if self.own(folder).next().is_none() {
            return Ok(None);
        }
        let chain: Vec<&str> = self.stores.of(folder).into_iter().map(|(at, _)| at).collect();
        let ties: Vec<(&String, &BTreeSet<String>)> = self
            .ties
            .iter()
            .filter(|(_, domains)| domains.iter().any(|domain| chain.contains(&domain.as_str())))
            .collect();
        let tied = ties.iter().flat_map(|(_, domains)| domains.iter().flat_map(|domain| self.stores.of(domain)));
        let stores: BTreeSet<&str> = chain.iter().copied().chain(tied.map(|(at, _)| at)).collect();
        let files = stores.iter().flat_map(|at| self.own(at)).chain(ties.iter().map(|(path, _)| *path));
        let texts = files.map(|path| (path.clone(), self.files[path].1.clone())).collect();
        let mut assembly = Assembly::new(texts, cache)?;
        let above = &chain[..chain.len() - 1];
        assembly.settled = above.iter().flat_map(|at| self.own(at)).cloned().collect();
        Ok(Some(assembly))
    }

    /// The managed path of a file of the specification, for messages.
    pub fn name(&self, file: &str) -> String {
        let root = self.stores.root();
        root.relative(Path::new(file), &root.root).unwrap_or_else(|| file.to_owned())
    }

    /// What the text of the files of ties says wrong: an error for each name that holds no
    /// store of its own strictly below the file's, and for each line `four-loops/domains` that
    /// stands above anything but a fact or an assertion; advice for a file of ties in another
    /// store than the nearest common one of its domains, which is where they belong.
    pub fn ties(&self) -> (Vec<String>, Vec<String>) {
        let (mut errors, mut advice) = (Vec::new(), Vec::new());
        let known: BTreeSet<&str> = self.stores.all().map(|(folder, _)| folder).collect();
        for (path, domains) in &self.ties {
            let (folder, text) = &self.files[path];
            let name = self.name(path);
            let strangers = domains.iter().filter(|domain| *domain == folder || !known.contains(domain.as_str()));
            errors.extend(strangers.map(|domain| {
                format!(
                    "{name}: `four-loops/domains` names {domain}, which holds no store of its own below this file's"
                )
            }));
            let words = keywords(text);
            let misplaced = (text.lines().enumerate())
                .filter(|(_, line)| Annotation::read(line).is_some_and(|annotation| annotation.is("domains")))
                .filter(|(at, _)| !matches!(words[at + 1..].iter().find_map(|word| *word), Some("fact" | "assert")));
            errors.extend(misplaced.map(|(at, _)| {
                format!("{name}:{}: `four-loops/domains` stands above a fact or an assertion only", at + 1)
            }));
            let mut common = known
                .iter()
                .filter(|store| domains.iter().all(|domain| *domain != **store && store::covers(store, domain)));
            let common = common.next_back().copied().unwrap_or_default();
            if common != folder {
                let there = Path::new(common).join(store::DIR);
                advice.push(format!("{name}: its domains meet in {}/: move it there", there.display()));
            }
        }
        (errors, advice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "-- Relation.\nopen util/ordering[Relation] as order\n\nsig Relation {}\n";
    const SECOND: &str =
        "open util/ordering[Relation] as order\nopen util/integer\n\n-- Column.\nsig Column {\n  of: one Relation\n}\n";

    fn assembly() -> Assembly {
        let texts =
            BTreeMap::from([("/s/b.als".to_owned(), SECOND.to_owned()), ("/s/a.als".to_owned(), FIRST.to_owned())]);
        Assembly::new(texts, Path::new("/cache")).unwrap()
    }

    #[test]
    fn files_assemble_in_name_order_with_their_opens_hoisted_once() {
        let assembly = assembly();
        let expected = "module specification\n\
                        open util/ordering[Relation] as order\nopen util/integer\n\
                        -- Relation.\n\n\nsig Relation {}\n\
                        \n\n\n-- Column.\nsig Column {\n  of: one Relation\n}\n";
        assert_eq!(assembly.text, expected);
        assert!(assembly.file.starts_with("/cache/assembled"), "{}", assembly.file.display());
        assert!(assembly.file.ends_with("specification.als"));
        let relative = Assembly::new(BTreeMap::from([("/s/a.als".to_owned(), FIRST.to_owned())]), Path::new("cache"));
        assert!(relative.unwrap().file.is_absolute(), "a cache named relative to the current folder");
        let swapped =
            BTreeMap::from([("/s/a.als".to_owned(), SECOND.to_owned()), ("/s/b.als".to_owned(), FIRST.to_owned())]);
        assert_ne!(Assembly::new(swapped, Path::new("/cache")).unwrap().digest, assembly.digest);
    }

    #[test]
    fn a_span_maps_back_to_its_file_and_line() {
        let assembly = assembly();
        let module = assembly.file.to_string_lossy().into_owned();
        // The column's signature: lines 12 to 14 of the module, 5 to 7 of `b.als`; each open
        // where it was first written; a line past the end, past the last file's end.
        let places = [
            (12, Some(("/s/b.als", 5))),
            (14, Some(("/s/b.als", 7))),
            (7, Some(("/s/a.als", 4))),
            (2, Some(("/s/a.als", 2))),
            (3, Some(("/s/b.als", 2))),
            (15, Some(("/s/b.als", 8))),
            (1, None),
        ];
        for (line, place) in places {
            assert_eq!(assembly.place(line), place, "line {line} of the module");
        }
        let error = format!("{module}:13:7: The name \"Relatoin\" cannot be found.");
        assert_eq!(assembly.message(&error), "/s/b.als:6:7: The name \"Relatoin\" cannot be found.");
        let core = format!("conflict: {module}:7 sig Relation; {module}:12 sig Column");
        assert_eq!(assembly.message(&core), "conflict: /s/a.als:4 sig Relation; /s/b.als:5 sig Column");
        assert_eq!(assembly.message("no position"), "no position");
    }

    #[test]
    fn a_module_line_or_a_late_open_is_an_error_naming_its_line() {
        let module = BTreeMap::from([("/s/a.als".to_owned(), "-- A.\nmodule a\nsig A {}\n".to_owned())]);
        let error = Assembly::new(module, Path::new("/cache")).unwrap_err();
        assert!(error.starts_with("/s/a.als:2: ") && error.contains("`module`"), "{error}");
        let late = BTreeMap::from([("/s/a.als".to_owned(), "sig A {}\nopen util/integer\n".to_owned())]);
        let error = Assembly::new(late, Path::new("/cache")).unwrap_err();
        assert!(error.starts_with("/s/a.als:2: ") && error.contains("`open`"), "{error}");
        // In a comment, the words are prose, also in a block that opens after a paragraph.
        let prose = "/*\nmodule docs say\nopen questions\n*/\nsig A {}\n-- open later\nfact F {} /*\nmodule x\n*/\n";
        let commented = BTreeMap::from([("/s/a.als".to_owned(), prose.to_owned())]);
        assert!(Assembly::new(commented, Path::new("/cache")).is_ok());
    }
}
