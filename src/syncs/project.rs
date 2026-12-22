//! The project that a command works on: its settings, `four-loops.toml`, and its concepts, each read
//! once from its folder.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use crate::shared::{file, path};
use crate::{claim, concept};

/// The settings' file, which marks the root of a project of four-loops.
pub const SETTINGS: &str = "four-loops.toml";

/// The entry and the claims that a concept is proposed with, before it has any.
const PROPOSED_ENTRY: &str = "CONCEPT.proposed.md";
const PROPOSED_CLAIMS: &str = "CONCEPT.proposed.als";

/// The settings. The folders are paths from the root, with `/`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// The folder below which a folder that holds an entry is a concept's.
    pub concepts: String,
    /// The folder of the synchronizations.
    pub syncs: String,
    /// The folder of the shared values.
    pub shared: String,
    #[serde(default)]
    pub claims: claim::Settings,
}

/// A project of four-loops, as its files stood when it was read.
pub struct Project {
    pub root: PathBuf,
    pub settings: Settings,
    /// Sorted by folder.
    pub concepts: Vec<Found>,
}

/// A concept as its folder gives it: from its entry or, when it has none yet, from the proposal of one.
pub struct Found {
    pub concept: concept::Concept,
    /// The path of the file that gave the entry, from the root.
    pub file: String,
    pub claims: Option<claim::Item>,
}

/// The root of the project that holds a folder: the nearest folder, that one or one above it, that
/// holds a `four-loops.toml`. The search stops at the root of a git repository, so that a worktree is
/// a project of its own.
pub fn root(from: &Path) -> Option<PathBuf> {
    let marked = |folder: &Path| folder.join(SETTINGS).is_file();
    let nearest = from.ancestors().find(|folder| marked(folder) || folder.join(".git").exists());
    nearest.filter(|folder| marked(folder)).map(Path::to_owned)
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
        let mut settings: Settings =
            toml::from_str(&file::read(&root.join(SETTINGS))?).map_err(|error| format!("{SETTINGS}: {error}"))?;
        let folders =
            [("concepts", &mut settings.concepts), ("syncs", &mut settings.syncs), ("shared", &mut settings.shared)];
        for (key, folder) in folders {
            let given = Path::new(folder.as_str());
            if !given.components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir)) {
                return Err(format!(
                    "{SETTINGS}: {key} = {folder:?} is no path from the project's root to a folder in it"
                ));
            }
            *folder = path::relative(Path::new(""), &path::normalize(given));
        }
        let concepts = root.join(&settings.concepts);
        if !concepts.is_dir() {
            return Err(format!("{SETTINGS}: concepts = {:?} names no folder", settings.concepts));
        }
        let files: BTreeSet<PathBuf> = file::below(&concepts)?.into_iter().collect();
        let entry = |file: &&PathBuf| file.ends_with(concept::FILE) || file.ends_with(PROPOSED_ENTRY);
        let folders: BTreeSet<&Path> = files.iter().filter(entry).filter_map(|file| file.parent()).collect();
        let found = folders.into_iter().filter(|folder| *folder != concepts).map(|folder| {
            let written = files.contains(&folder.join(concept::FILE));
            let (entry, claims) =
                if written { (concept::FILE, claim::FILE) } else { (PROPOSED_ENTRY, PROPOSED_CLAIMS) };
            let (entry, claims) = (folder.join(entry), folder.join(claims));
            let read = |file: &PathBuf| -> Result<claim::Item, String> {
                let name = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
                Ok(claim::Item { name, path: path::relative(root, file), text: file::read(file)? })
            };
            Ok(Found {
                concept: concept::Concept {
                    folder: path::relative(root, folder),
                    entry: concept::Entry::read(&file::read(&entry)?),
                },
                file: path::relative(root, &entry),
                claims: files.get(&claims).map(read).transpose()?,
            })
        });
        let concepts = found.collect::<Result<Vec<Found>, String>>()?;
        Ok(Project { root: root.to_owned(), settings, concepts })
    }
}
