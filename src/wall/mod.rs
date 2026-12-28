// SPDX-License-Identifier: EUPL-1.2
//! The walls: each concept has one folder, and no concept's folder imports another's. Whether one file
//! may import another is decided here and nowhere else, as `docs/reference/walls.md` says it.

mod clojure;
mod configuration;
mod python;
mod rust;

use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};

pub use configuration::CONFIGURATION;

use crate::shared::path::relative;
use crate::shared::source::Language;

/// The folders of a project, and the paths of its sources, all from the project's root.
#[derive(Debug, Clone)]
pub struct Walls {
    concepts: BTreeSet<PathBuf>,
    /// The folders of the concepts that are only proposed, around which no wall stands yet.
    proposed: BTreeSet<PathBuf>,
    syncs: PathBuf,
    shared: PathBuf,
    sources: BTreeSet<PathBuf>,
    namespaces: clojure::Namespaces,
}

/// Where a file lies, or where an import leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// The folder of a concept.
    Concept(PathBuf),
    Synchronizations,
    Shared,
    /// What the root of the crate or of the package holds itself, reached by an import: the root's path.
    Root(PathBuf),
    Elsewhere,
}

/// An import of a file that leads inside the project.
#[derive(Debug, PartialEq, Eq)]
struct Import {
    /// From 1, where the name that it brings in begins.
    line: usize,
    /// The import as a message shows it, `crate::run::Outcome`.
    path: String,
    target: Target,
}

#[derive(Debug, PartialEq, Eq)]
enum Target {
    /// The last file or folder that the names lead to.
    Source(PathBuf),
    /// The root of the crate or of the package itself, or what it holds.
    Root(PathBuf),
}

/// An import that crosses a wall.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crossing {
    pub file: String,
    pub line: usize,
    /// What is imported, as the message shows it.
    pub path: String,
    from: Place,
    to: Place,
}

impl Crossing {
    /// The folder of the concept that holds the file or, for a file of the shared folder, to which the import leads;
    /// none where that is no concept's either.
    pub fn concept(&self) -> Option<&Path> {
        match (&self.from, &self.to) {
            (Place::Concept(folder), _) | (_, Place::Concept(folder)) => Some(folder),
            _ => None,
        }
    }
}

/// What a verification found. Shown, it is the line of its counts.
#[derive(Debug, Default)]
pub struct Verified {
    pub crossings: Vec<Crossing>,
    /// What is said of the crossings: a line for all that lead from one place to another.
    pub said: Vec<String>,
    /// The same of the imports that will cross a wall once a proposed concept is accepted, then a line for each file
    /// of code that is not in its folder yet.
    pub notes: Vec<String>,
    files: usize,
    imports: usize,
    /// Those of the files that lie in none of the folders.
    elsewhere: Vec<String>,
}

/// How many files in no concept's folder are named. Beyond, code waits to be moved, and their number tells how much.
const NAMED: usize = 3;

impl fmt::Display for Verified {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let counted = |count: usize, one: &str| format!("{count} {one}{}", if count == 1 { "" } else { "s" });
        write!(
            f,
            "{} and {} read, {} in no concept's folder",
            counted(self.files, "file"),
            counted(self.imports, "import"),
            counted(self.elsewhere.len(), "file")
        )?;
        match self.elsewhere.len() {
            1..=NAMED => write!(f, ": {}", self.elsewhere.join(", ")),
            _ => Ok(()),
        }
    }
}

impl Walls {
    /// The walls of these folders, each a path from the project's root, in a project with these files, wherever they
    /// lie. Those in a language that is not read are passed over, but that a name in Clojure may lead to one in Java.
    pub fn declare(
        concepts: impl IntoIterator<Item = PathBuf>,
        syncs: &str,
        shared: &str,
        files: impl IntoIterator<Item = PathBuf>,
    ) -> Walls {
        let mut sources: BTreeSet<PathBuf> = files.into_iter().collect();
        let namespaces = clojure::Namespaces::among(&sources);
        sources.retain(|file| Language::of(file).is_some());
        Walls {
            concepts: concepts.into_iter().collect(),
            proposed: BTreeSet::new(),
            syncs: syncs.into(),
            shared: shared.into(),
            sources,
            namespaces,
        }
    }

    /// The paths of the sources.
    pub fn sources(&self) -> impl Iterator<Item = &PathBuf> {
        self.sources.iter()
    }

    /// Adds the folders of the concepts that are only proposed.
    pub fn proposing(self, proposed: impl IntoIterator<Item = PathBuf>) -> Walls {
        Walls { proposed: proposed.into_iter().collect(), ..self }
    }

    /// Reads which namespaces these texts declare, each with the path of its file: without them, no import of a source
    /// in Clojure leads anywhere. Those in other languages are passed over.
    pub fn knowing<'a>(mut self, texts: impl IntoIterator<Item = (&'a Path, &'a str)>) -> Walls {
        let texts = texts.into_iter().filter(|(file, _)| Language::of(file) == Some(Language::Clojure));
        texts.for_each(|(file, text)| self.namespaces.read(file, text));
        self
    }

    /// Where a file or a folder lies: in the nearest concept's folder, itself or one above it, else in the
    /// synchronizations, else in the shared folder, else elsewhere. A file in Clojure lies in the folder of its own name
    /// beside it, `src/order/` for `src/order.clj`: put there, it would be another namespace.
    pub fn place(&self, file: &Path) -> Place {
        let file = match Language::of(file) {
            Some(Language::Clojure) => &file.with_extension(""),
            Some(Language::Rust | Language::Python) | None => file,
        };
        let concept = file.ancestors().find(|folder| self.concepts.contains(*folder));
        match concept {
            Some(folder) => Place::Concept(folder.to_owned()),
            None if file.starts_with(&self.syncs) => Place::Synchronizations,
            None if file.starts_with(&self.shared) => Place::Shared,
            None => Place::Elsewhere,
        }
    }

    /// Where a file lies, as if all code beside its folder already lay in it.
    pub fn moved(&self, file: &Path) -> Place {
        self.place(self.beside(file).as_deref().unwrap_or(file))
    }

    /// Reads the imports of these sources, each a path and its text, and says which cross a wall.
    pub fn verify<'a>(&self, sources: impl IntoIterator<Item = (&'a Path, &'a str)>) -> Verified {
        let mut verified = Verified::default();
        // The walls as they will stand once every proposed concept is accepted.
        let concepts = self.concepts.union(&self.proposed).cloned().collect();
        let accepted = Walls { concepts, ..self.clone() };
        let mut ahead = Vec::new();
        for (file, text) in sources {
            let Some(language) = Language::of(file) else { continue };
            let imports = match language {
                Language::Rust => rust::imports(&self.sources, file, text),
                Language::Python => python::imports(&self.sources, file, text),
                Language::Clojure => clojure::imports(&self.namespaces, file, text),
            };
            let from = self.place(file);
            verified.files += 1;
            verified.imports += imports.len();
            verified.elsewhere.extend((from == Place::Elsewhere).then(|| slashed(file)));
            for import in &imports {
                let to = self.target(import, false);
                let (later, there) = (accepted.place(file), accepted.target(import, false));
                let crossing =
                    |from, to| Crossing { file: slashed(file), line: import.line, path: import.path.clone(), from, to };
                if !may_import(&from, &to) {
                    verified.crossings.push(crossing(from.clone(), to));
                } else if !may_import(&later, &there) {
                    ahead.push(crossing(later, there));
                }
            }
            if let (Some(folder), Some(inside)) = (self.beside(file), language.inside()) {
                let within = self.place(&folder);
                let crossing = imports.iter().filter(|import| !may_import(&within, &self.target(import, true)));
                let moved = folder.join(inside);
                verified.notes.push(format!(
                    "{}: the code of {} is not in its folder yet: {} of its imports will cross a wall once it is {}",
                    slashed(file),
                    self.name(&within),
                    crossing.count(),
                    slashed(&moved)
                ));
            }
        }
        verified.said = self.lines(&verified.crossings);
        verified.notes.splice(..0, self.lines(&ahead));
        verified
    }

    /// A line for all the imports that lead from one place to another: where the first of them stands, then each, its
    /// file and line told where they are not those of the one before. The lines that share an advice on where such a thing
    /// belongs stand together, and the first of them bears it.
    fn lines(&self, crossings: &[Crossing]) -> Vec<String> {
        let mut pairs: Vec<Vec<&Crossing>> = Vec::new();
        for crossing in crossings {
            match pairs.iter_mut().find(|pair| (&pair[0].from, &pair[0].to) == (&crossing.from, &crossing.to)) {
                Some(pair) if pair.contains(&crossing) => {}
                Some(pair) => pair.push(crossing),
                None => pairs.push(vec![crossing]),
            }
        }
        let mut advised: Vec<(String, Vec<String>)> = Vec::new();
        for pair in pairs {
            let Crossing { file, line, path, from, to } = pair[0];
            let (crosses, belongs) = self.says(from, to, pair.len() > 1);
            let mut said = match pair.len() {
                1 => format!("{file}:{line}: `{path}` {crosses}"),
                several => format!("{file}:{line}: {several} imports {crosses}: `{path}`"),
            };
            for two in pair.windows(2) {
                let place = match (two[0].file == two[1].file, two[0].line == two[1].line) {
                    (true, true) => String::new(),
                    (true, false) => format!(":{} ", two[1].line),
                    (false, _) => format!("{}:{} ", two[1].file, two[1].line),
                };
                said += &format!(", {place}`{}`", two[1].path);
            }
            match advised.iter_mut().find(|(advice, _)| *advice == belongs) {
                Some((_, lines)) => lines.push(format!("{said}.")),
                None => advised.push((belongs.clone(), vec![format!("{said}. {belongs}")])),
            }
        }
        advised.into_iter().flat_map(|(_, lines)| lines).collect()
    }

    /// Where an import leads; once `moved`, as if all code beside its folder already lay in it.
    fn target(&self, import: &Import, moved: bool) -> Place {
        let (Target::Source(file) | Target::Root(file)) = &import.target;
        let place = if moved { self.moved(file) } else { self.place(file) };
        match (place, &import.target) {
            (Place::Elsewhere, Target::Root(root)) => Place::Root(root.clone()),
            (place, _) => place,
        }
    }

    /// Whether this is the folder of a concept, that of the synchronizations or the shared one.
    pub fn declares(&self, folder: &Path) -> bool {
        self.concepts.contains(folder) || folder == self.syncs || folder == self.shared
    }

    /// The folder whose code a file is while it lies beside it: `src/run/` for `src/run.rs`, and for
    /// `gallery/run.py` as long as `gallery/run/` holds no `__init__.py`, since Python then loads `run.py`. In Clojure
    /// such a file lies in the folder already.
    fn beside(&self, file: &Path) -> Option<PathBuf> {
        let language = Language::of(file).filter(|_| self.sources.contains(file))?;
        let inside = language.inside()?;
        let folder = file.with_extension("");
        let package = match language {
            Language::Rust | Language::Clojure => false,
            Language::Python => self.sources.contains(&folder.join(inside)),
        };
        (self.declares(&folder) && !package).then_some(folder)
    }

    /// What a message calls a place.
    fn name(&self, place: &Place) -> String {
        match place {
            Place::Concept(folder) => folder.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            Place::Synchronizations => "the synchronizations".into(),
            Place::Shared => "the shared folder".into(),
            Place::Root(root) => format!("the root, {}", slashed(root)),
            Place::Elsewhere => "no folder".into(),
        }
    }

    /// What an import from one place to another does, or `several`, and where such a thing belongs instead.
    fn says(&self, from: &Place, to: &Place, several: bool) -> (String, String) {
        let folder = |folder: &Path| format!("{}/", slashed(folder));
        let (syncs, shared) = (folder(&self.syncs), folder(&self.shared));
        let (one, other) = (self.name(from), self.name(to));
        let is_proposed = |place: &Place| matches!(place, Place::Concept(folder) if self.proposed.contains(folder));
        let once = |awaited: &str| ("will cross", "will go", format!(" once the owner accepts {awaited}"));
        let (cross, go, once) = match (is_proposed(from), is_proposed(to)) {
            (false, false) if several => ("cross", "go", String::new()),
            (false, false) => ("crosses", "goes", String::new()),
            (true, true) => once("both"),
            (true, false) => once(&one),
            (false, true) => once(&other),
        };
        let crosses = match to {
            Place::Root(_) => format!("{go} round the walls{once}, through {other}"),
            _ => format!("{cross} the wall between {one} and {other}{once}"),
        };
        let belongs = match (from, to) {
            (_, Place::Root(_)) => format!(
                "What the root only passes on is imported from where it lies, and the walls stand there too. What it \
                 holds belongs to the concept whose meaning it has; if it is a name or a value without meaning, in \
                 {shared}; if it is a reaction, in {syncs}. Do not copy the type."
            ),
            (Place::Shared, Place::Concept(concept)) => format!(
                "The shared folder knows no concept: what needs the meaning of {other} belongs in {}, or in {syncs} if \
                 it is a reaction. Do not copy the type.",
                folder(concept)
            ),
            (_, Place::Synchronizations) => format!(
                "What takes part in a reaction belongs in {syncs}, which hands {one} what it needs. Do not copy the \
                 type."
            ),
            _ => format!(
                "A reaction of one to the other belongs in {syncs}; a name or a value without meaning, in {shared}. A \
                 value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type."
            ),
        };
        (crosses, belongs)
    }
}

/// Whether a file of one place may import what lies in another.
fn may_import(from: &Place, to: &Place) -> bool {
    match (from, to) {
        (Place::Synchronizations | Place::Elsewhere | Place::Root(_), _) => true,
        (_, Place::Shared | Place::Elsewhere) => true,
        (from, to) => from == to,
    }
}

/// A path from the project's root, with `/`.
fn slashed(path: &Path) -> String {
    relative("".as_ref(), path)
}

#[cfg(test)]
mod tests;
