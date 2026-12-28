// SPDX-License-Identifier: EUPL-1.2
//! The project that a command works on: its settings, `four-loops.toml`, its concepts, each with what the
//! owner accepted of it, and the questions to the owner, each file read once; then its walls and its sources, for
//! the commands that need them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use super::command_line::Stop;
use super::terminal;
use crate::acceptance::{self, Acceptance, Item, Standing, Texts};
use crate::question::{self, Question};
use crate::shared::source::Language;
use crate::shared::{file, path};
use crate::wall::Walls;
use crate::{claim, concept, page};

/// The settings' file, which marks the root of a project of four-loops.
pub const SETTINGS: &str = "four-loops.toml";

/// The settings. The folders are paths from the root, with `/`.
#[derive(Debug, Clone)]
pub struct Settings {
    /// The folder below which a folder that holds an entry is a concept's.
    pub concepts: String,
    /// What the walls need beside the concepts' folders; none in a project that has words and no walls.
    pub walls: Option<Folders>,
    /// The file that holds the page.
    pub page: String,
    pub claims: claim::Settings,
}

/// The folders of the code that is no concept's.
#[derive(Debug, Clone)]
pub struct Folders {
    /// That of the synchronizations.
    pub syncs: String,
    /// That of the shared values.
    pub shared: String,
}

/// The settings as their file gives them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    concepts: String,
    syncs: Option<String>,
    shared: Option<String>,
    page: Option<String>,
    #[serde(default)]
    claims: claim::Settings,
}

/// A project of four-loops, as its files stood when it was read.
pub struct Project {
    pub root: PathBuf,
    pub settings: Settings,
    /// Sorted by folder.
    pub concepts: Vec<Found>,
    /// The claims that several concepts keep together, which may open those of each, as proposed; none in a project
    /// without walls, which names no folder for them.
    pub ties: Option<claim::Item>,
    /// What the owner accepted and no concept bears the name of any more, sorted by record.
    pub gone: Vec<Gone>,
    /// By id, answered or not; an error in one line for a file that does not read.
    pub questions: BTreeMap<String, Result<Question, String>>,
}

/// A concept as its folder gives it.
///
/// What is checked is read *as proposed*: from the proposal of a file where one waits, else from the
/// file. What the page and the walls follow is `written`, whatever is proposed.
pub struct Found {
    /// The title of `CONCEPT.md`, or of the proposal where there is no entry; the folder's name where that file has no
    /// title.
    pub name: String,
    /// The path from the root, with `/`.
    pub folder: String,
    /// The entry, as proposed, or all that is wrong with it.
    pub entry: Result<concept::Entry, Vec<concept::Problem>>,
    /// The path of the file that gave the entry, from the root.
    pub file: String,
    /// The claims, as proposed.
    pub claims: Option<claim::Item>,
    /// The entry in `CONCEPT.md`; none when the concept is only proposed.
    pub written: Option<Result<concept::Entry, Vec<concept::Problem>>>,
    /// The texts of the concept's files and those of its proposal.
    pub item: Item,
    /// The record of the owner's acceptance, or in one line why it does not read.
    pub accepted: Option<Result<Acceptance, String>>,
}

/// A record of an acceptance whose name no entry and no proposal bears: its concept is gone, or it is a copy of
/// another record, which does not read.
pub struct Gone {
    /// The name of the concept, or the record's when it does not read.
    pub name: String,
    /// The path of the record, from the root.
    pub file: String,
    pub accepted: Result<Acceptance, String>,
}

impl Found {
    /// What is wrong with the entry, as proposed, each with its place.
    pub fn problems(&self) -> Vec<String> {
        let problems = self.entry.as_ref().err().into_iter().flatten();
        problems.map(|problem| format!("{}:{}: {}", self.file, problem.line, problem.message)).collect()
    }

    /// How the concept's files stand against what the owner accepted, whatever proposal waits. A record
    /// that does not read accepts nothing.
    pub fn standing(&self) -> Standing {
        self.item.standing(self.record())
    }

    /// Whether the owner has something to say of the concept: a proposal, or files that are not as they
    /// last accepted them. An entry that does not read awaits nobody yet: it is an error first.
    pub fn awaits(&self) -> bool {
        self.entry.is_ok() && self.item.awaits(self.record())
    }

    pub fn record(&self) -> Option<&Acceptance> {
        self.accepted.as_ref().and_then(|record| record.as_ref().ok())
    }

    /// Reads a concept's folder, which holds these files, without the record of its acceptance.
    fn read(root: &Path, folder: &Path, files: &BTreeSet<PathBuf>) -> Result<Found, String> {
        let (mut written, mut proposal) = (Texts::new(), Texts::new());
        // The path of the file that gives each text as proposed.
        let mut given = BTreeMap::new();
        for name in [concept::FILE, claim::FILE] {
            for (named, texts) in [(name.to_owned(), &mut written), (acceptance::proposal_of(name), &mut proposal)] {
                if let Some(file) = files.get(&folder.join(named)) {
                    texts.insert(name.to_owned(), file::read(file)?);
                    given.insert(name, path::relative(root, file));
                }
            }
        }
        let entry = |texts: &Texts| texts.get(concept::FILE).map(|text| concept::Entry::read(text));
        let title = |texts: &Texts| texts.get(concept::FILE).map(|text| concept::title(text).map(str::to_owned));
        let folder = path::relative(root, folder);
        let name = title(&written).or_else(|| title(&proposal)).flatten();
        let name = name.unwrap_or_else(|| last(&folder).to_owned());
        let item = Item { files: written, proposal };
        let mut proposed = item.as_proposed();
        Ok(Found {
            name,
            folder,
            entry: entry(&proposed).expect("the folder holds an entry"),
            file: given[concept::FILE].clone(),
            claims: proposed.remove(claim::FILE).map(|text| claim::Item {
                path: given[claim::FILE].clone(),
                text,
                opens: BTreeMap::new(),
            }),
            written: entry(&item.files),
            item,
            accepted: None,
        })
    }
}

/// The root of the project that holds a folder: the nearest folder, that one or one above it, that
/// holds a `four-loops.toml`. The search stops at the root of a git repository, so that a worktree is
/// a project of its own.
pub fn root(from: &Path) -> Option<PathBuf> {
    let marked = |folder: &Path| folder.join(SETTINGS).is_file();
    let nearest = from.ancestors().find(|folder| marked(folder) || folder.join(".git").exists());
    nearest.filter(|folder| marked(folder)).map(Path::to_owned)
}

impl Settings {
    /// Reads the settings of the project of this root, or says why they do not read.
    pub fn read(root: &Path) -> Result<Settings, String> {
        let written: Written =
            toml::from_str(&file::read(&root.join(SETTINGS))?).map_err(|error| format!("{SETTINGS}: {error}"))?;
        let within = |key: &str, folder: &str| {
            let given = Path::new(folder);
            if !given.components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir)) {
                return Err(format!(
                    "{SETTINGS}: {key} = {folder:?} is no path from the project's root to a place in it"
                ));
            }
            Ok(path::relative(Path::new(""), &path::normalize(given)))
        };
        let lacks = |named: &str, other: &str| {
            format!(
                "{SETTINGS}: it names `{named}` and not `{other}`: name both, or neither where the project has words \
                 and no walls"
            )
        };
        let concepts = within("concepts", &written.concepts)?;
        let walls = match (written.syncs, written.shared) {
            (Some(syncs), Some(shared)) => {
                Some(Folders { syncs: within("syncs", &syncs)?, shared: within("shared", &shared)? })
            }
            (None, None) => None,
            (Some(_), None) => return Err(lacks("syncs", "shared")),
            (None, Some(_)) => return Err(lacks("shared", "syncs")),
        };
        let page = written.page.as_deref().unwrap_or(page::HOST);
        if Path::new(page).file_name().is_none_or(|name| name == SETTINGS) {
            return Err(format!("{SETTINGS}: page = {page:?} names no file that can hold it"));
        }
        let page = within("page", page)?;
        Ok(Settings { concepts, walls, page, claims: written.claims })
    }

    /// Whether a file, a path from the root, is a source of the project's: in one of these folders, or beside it as
    /// `src/syncs.rs` is, and in a language that is read.
    pub fn reads(&self, file: &Path) -> bool {
        let beside = self.walls.iter().flat_map(|folders| [&folders.syncs, &folders.shared]);
        let mut folders = [&self.concepts].into_iter().chain(beside);
        Language::of(file).is_some() && folders.any(|folder| file.with_extension("").starts_with(folder))
    }
}

impl Project {
    /// The project of the current folder.
    pub fn here() -> Result<Project, String> {
        let folder = std::env::current_dir().map_err(|error| format!("the current folder: {error}"))?;
        let none = || format!("no {SETTINGS} in {} or above it: this is no project of four-loops", folder.display());
        Project::read(&root(&folder).ok_or_else(none)?)
    }

    /// Reads the project of this root, or says why it cannot be read. An entry with problems is no such
    /// reason: the check tells of it.
    pub fn read(root: &Path) -> Result<Project, String> {
        let settings = Settings::read(root)?;
        let concepts = root.join(&settings.concepts);
        if !concepts.is_dir() {
            return Err(format!("{SETTINGS}: concepts = {:?} names no folder", settings.concepts));
        }
        let files: BTreeSet<PathBuf> = file::below(&concepts)?.into_iter().collect();
        let proposed = acceptance::proposal_of(concept::FILE);
        let entry = |file: &&PathBuf| file.ends_with(concept::FILE) || file.ends_with(&proposed);
        let folders: BTreeSet<&Path> = files.iter().filter(entry).filter_map(|file| file.parent()).collect();
        let folders = folders.into_iter().filter(|folder| *folder != concepts);
        let mut concepts =
            folders.map(|folder| Found::read(root, folder, &files)).collect::<Result<Vec<Found>, String>>()?;
        let ties = settings.walls.as_ref().map(|folders| Path::new(&folders.syncs).join(claim::TIES));
        let ties = ties.map(|file| path::relative(Path::new(""), &file)).filter(|file| root.join(file).is_file());
        // The claims of a concept are opened by its folder, whose parts begin with a capital: `run` is a word that Alloy
        // keeps for itself.
        let capital = |part: &str| {
            let mut letters = part.chars();
            let first = letters.next();
            first.into_iter().flat_map(char::to_uppercase).chain(letters).collect::<String>()
        };
        let opened = concepts.iter().filter_map(|found| {
            let folder = path::relative(Path::new(&settings.concepts), Path::new(&found.folder)).replace('-', "_");
            Some((folder.split('/').map(capital).collect::<Vec<_>>().join("/"), found.claims.as_ref()?.text.clone()))
        });
        let ties = match ties {
            Some(path) => Some(claim::Item { text: file::read(&root.join(&path))?, path, opens: opened.collect() }),
            None => None,
        };
        let mut records = kept(root, acceptance::FOLDER, Acceptance::read)?;
        for found in &mut concepts {
            found.accepted = records.get(&acceptance::key(&found.name)).cloned();
        }
        records.retain(|key, _| !concepts.iter().any(|found| acceptance::key(&found.name) == *key));
        let gone = records.into_iter().map(|(name, accepted)| {
            let file = format!("{}/{name}.toml", acceptance::FOLDER);
            let accepted = accepted.and_then(|accepted| {
                let own = acceptance::path(&accepted.name);
                if own != file {
                    return Err(format!("it may be a copy, since the record of {} is {own}", accepted.name));
                }
                Ok(accepted)
            });
            Gone { name: accepted.as_ref().map_or(name, |accepted| accepted.name.clone()), file, accepted }
        });
        let mut questions = kept(root, question::FOLDER, Question::read)?;
        for (name, question) in questions.iter_mut().filter(|(name, _)| !question::is_id(name)) {
            let withdraw = terminal::quoted(name);
            *question = Err(format!(
                "it may be a copy, since its name is no id: `four-loops question withdraw {withdraw}` removes it"
            ));
        }
        Ok(Project { root: root.to_owned(), settings, concepts, ties, gone: gone.collect(), questions })
    }

    /// The concept in this folder, else the one of this name, else the one in a folder whose path ends with this
    /// part, in any case. A name that several concepts bear in the same way chooses none of them.
    pub fn concept(&self, named: &str) -> Result<&Found, Stop> {
        let folder = path::relative(Path::new(""), &path::normalize(Path::new(named))).to_lowercase();
        let key = acceptance::key(named);
        let ways: [&dyn Fn(&Found) -> bool; 3] =
            [&|found| found.folder.to_lowercase() == folder, &|found| acceptance::key(&found.name) == key, &|found| {
                last(&found.folder).to_lowercase() == folder
            }];
        let found = ways.map(|way| self.concepts.iter().filter(|found| way(found)).collect::<Vec<_>>());
        match found.into_iter().find(|found| !found.is_empty()).as_deref() {
            None => Err(Stop::Unable(format!("no concept of this project is named {named:?}, nor its folder"))),
            Some([found]) => Ok(found),
            Some(several) => {
                let folders: Vec<&str> = several.iter().map(|found| found.folder.as_str()).collect();
                let folders = folders.join(", ");
                Err(Stop::Unable(format!("{named:?} names several concepts: write the folder of one: {folders}")))
            }
        }
    }

    /// Whether what somebody writes as the name of a concept, on the command line or as the subject of a question,
    /// names this one.
    pub fn is_named(&self, found: &Found, named: &str) -> bool {
        self.concept(named).is_ok_and(|other| other.folder == found.folder)
    }

    /// The files that git sees, each by its path from the root.
    fn files(&self) -> Result<BTreeSet<PathBuf>, String> {
        let files = file::below(&self.root)?;
        Ok(files.iter().filter_map(|file| file.strip_prefix(&self.root).ok().map(Path::to_owned)).collect())
    }

    /// The sources among them, wherever they lie.
    pub fn code(&self) -> Result<BTreeSet<PathBuf>, String> {
        Ok(self.files()?.into_iter().filter(|file| Language::of(file).is_some()).collect())
    }

    /// The walls of its concepts that have a `CONCEPT.md`, those that are only proposed told apart, in a project with
    /// the files that git sees; none where the settings name no folder for them, and nothing is then read.
    pub fn walls(&self) -> Result<Option<Walls>, String> {
        if self.settings.walls.is_none() {
            return Ok(None);
        }
        Ok(self.walls_with(self.files()?))
    }

    /// The same walls, in a project with these files, each a path from the root, none of which is read.
    pub fn walls_with(&self, files: impl IntoIterator<Item = PathBuf>) -> Option<Walls> {
        let Folders { syncs, shared } = self.settings.walls.as_ref()?;
        let folders = |proposed: bool| {
            let concepts = self.concepts.iter().filter(move |found| found.written.is_none() == proposed);
            concepts.map(|found| PathBuf::from(&found.folder))
        };
        Some(Walls::declare(folders(false), syncs, shared, files).proposing(folders(true)))
    }

    /// Those of these sources that are to be read, each by its path from the root, with its text.
    pub fn sources<'a>(
        &self,
        code: impl IntoIterator<Item = &'a PathBuf>,
        reads: impl Fn(&Path) -> bool,
    ) -> Result<Vec<(PathBuf, String)>, String> {
        let read = |file: &PathBuf| match std::fs::read(self.root.join(file)) {
            // Python takes other encodings than UTF-8, whose imports and names read all the same.
            Ok(content) => Ok((file.clone(), String::from_utf8_lossy(&content).into_owned())),
            Err(error) => Err(format!("{}: {error}", file.display())),
        };
        code.into_iter().filter(|file| reads(file)).map(read).collect()
    }

    /// The text of a file, none when it does not exist. The path is from the root.
    pub fn text(&self, file: &str) -> Result<Option<String>, String> {
        let place = self.root.join(file);
        if place.exists() { file::read(&place).map(Some) } else { Ok(None) }
    }

    /// Writes a file whole, its folder made when it is missing. The path is from the root.
    pub fn write(&self, file: &str, text: &str) -> Result<(), String> {
        file::put(&self.root.join(file), text.as_bytes()).map_err(|error| format!("{file}: {error}"))
    }

    /// Removes a file. The path is from the root.
    pub fn remove(&self, file: &str) -> Result<(), String> {
        std::fs::remove_file(self.root.join(file)).map_err(|error| format!("{file}: {error}"))
    }
}

/// The last part of a folder's path, by which a command may name its concept.
pub fn last(folder: &str) -> &str {
    folder.rsplit('/').next().unwrap_or_default()
}

/// The files that four-loops keeps in a folder, each read, by its name without `.toml`. They are read whatever
/// git ignores: a line in `.git/info/exclude` would else hide from the owner what they accepted or are asked. A
/// file whose name begins with `.` is none of them: an editor leaves such a one beside a file that it holds.
fn kept<T>(
    root: &Path,
    folder: &str,
    read: fn(&str) -> Result<T, String>,
) -> Result<BTreeMap<String, Result<T, String>>, String> {
    let folder = root.join(folder);
    if !folder.is_dir() {
        return Ok(BTreeMap::new());
    }
    let fails = |error: std::io::Error| format!("{}: {error}", folder.display());
    let mut kept = BTreeMap::new();
    for entry in std::fs::read_dir(&folder).map_err(fails)? {
        let file = entry.map_err(fails)?.path();
        let name = path::relative(&folder, &file);
        if let Some(name) = name.strip_suffix(".toml").filter(|name| !name.starts_with('.')) {
            kept.insert(name.to_owned(), read(&file::read(&file)?));
        }
    }
    Ok(kept)
}
