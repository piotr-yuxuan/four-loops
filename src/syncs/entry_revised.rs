//! When an entry is defined or revised, all that is made from the entries is written again: the page, the file of
//! each concept's folder, and the walls' configuration. The check compares each with what would be written.

use std::path::{Path, PathBuf};

use super::command_line::Stop;
use super::project::{Found, Project};
use super::terminal;
use crate::acceptance::{self, Standing};
use crate::shared::digest::digest;
use crate::shared::{file, path};
use crate::{concept, page, wall};

/// A file made from the entries that is not what they give.
pub struct OutOfStep {
    /// From the project's root.
    pub file: String,
    /// Whether it is so by entries alone that await the owner.
    pub awaits: bool,
}

/// The files made from the entries that changed, from the root.
#[derive(Default)]
pub struct Mended {
    pub written: Vec<String>,
    /// Those for which the entries give nothing any more.
    pub removed: Vec<String>,
}

/// Writes again what is made from the entries, and says which files changed.
pub fn page(project: &Project) -> Result<u8, Stop> {
    let mended = write(project)?;
    if mended.written.is_empty() && mended.removed.is_empty() {
        terminal::show("Everything is in step with the entries: nothing is written.\n");
    }
    for file in mended.written {
        terminal::show(&format!("written: {file}\n"));
    }
    for file in mended.removed {
        terminal::show(&format!("removed: {file}\n"));
    }
    Ok(0)
}

/// Writes each file made from the entries that is not what they give, removes what they give no more, and gives
/// these files.
pub fn write(project: &Project) -> Result<Mended, Stop> {
    let Given { differing, removed } = given(project)?;
    for (file, text) in &differing {
        project.write(file, text)?;
    }
    for file in &removed {
        project.remove(file)?;
    }
    Ok(Mended { written: differing.into_iter().map(|(file, _)| file).collect(), removed })
}

/// What the entries ask of the files made from them, from the root.
pub struct Given {
    /// Each file that is not what they give, with the text that they give.
    pub differing: Vec<(String, String)>,
    /// Those for which they give nothing any more.
    pub removed: Vec<String>,
}

/// What the entries ask of the files made from them; nothing while an entry does not read, or while the markers of the
/// page are no pair.
pub fn given(project: &Project) -> Result<Given, Stop> {
    let unread = |found: &Found| -> String {
        let problems = found.written.iter().filter_map(|entry| entry.as_ref().err()).flatten();
        let file = format!("{}/{}", found.folder, concept::FILE);
        problems.map(|problem| format!("\n{file}:{}: {}", problem.line, problem.message)).collect()
    };
    let problems: String = project.concepts.iter().map(unread).collect();
    if !problems.is_empty() {
        return Err(Stop::Refused(format!("nothing is written while an entry does not read:{problems}")));
    }
    let host = host(project).map_err(|reason| Stop::Refused(format!("nothing is written: {reason}")))?;
    let text = project.text(&host)?.unwrap_or_default();
    let put = words(project).put(&text);
    let put = put.map_err(|marker| Stop::Refused(format!("nothing is written: {host}:{}: {marker}", marker.line)))?;
    let mut files = vec![(host, put)];
    for (_, file) in folder_files(project) {
        let text = page::folder_file(concept::FILE, &project.text(&file)?.unwrap_or_default());
        files.push((file, text));
    }
    let (walls, _) = walls(project)?;
    let mut given = Given { differing: Vec::new(), removed: Vec::new() };
    for tool in wall::Tool::ALL {
        let file = tool.file().to_owned();
        match walls.configuration(tool) {
            Some(text) => files.push((file, text)),
            None if walls.out_of_step(tool, project.text(&file)?.as_deref()).is_some() => given.removed.push(file),
            None => {}
        }
    }
    for (file, text) in files {
        if !holds(project, &file, &text)? {
            given.differing.push((file, text));
        }
    }
    Ok(given)
}

/// Compares the page and the folders' files with the entries, but the line of an entry that does not read; or says
/// why the page cannot be compared.
pub fn verify_page(project: &Project) -> Result<Vec<OutOfStep>, String> {
    let host = host(project)?;
    let text = project.text(&host)?.unwrap_or_default();
    let differs = words(project).verify(&text).map_err(|marker| format!("{host}:{}: {marker}", marker.line))?;
    let named = |name: &str| {
        let key = acceptance::key(name);
        project.concepts.iter().filter(move |found| acceptance::key(&found.name) == key)
    };
    let reads = |name: &&String| !named(name).any(|found| matches!(found.written, Some(Err(_))));
    let names: Vec<&String> = differs.names.iter().filter(reads).collect();
    let awaits = |name: &&String| {
        let gone = |gone: &str| acceptance::key(gone) == acceptance::key(name);
        named(name).any(revised) || project.gone.iter().any(|concept| gone(&concept.name))
    };
    let mut files = Vec::new();
    if differs.opening || !names.is_empty() {
        files.push(OutOfStep { file: host, awaits: !differs.opening && names.iter().all(awaits) });
    }
    for (found, file) in folder_files(project) {
        let written = project.text(&file)?.unwrap_or_default();
        if page::folder_file(concept::FILE, &written) != written {
            files.push(OutOfStep { file, awaits: revised(found) });
        }
    }
    Ok(files)
}

/// The walls of the concepts that have a `CONCEPT.md`, and each file of the project to be read, by its path from the
/// root, with its text.
pub fn sources(
    project: &Project,
    reads: impl Fn(&Path) -> bool,
) -> Result<(wall::Walls, Vec<(PathBuf, String)>), String> {
    let (walls, files) = walls(project)?;
    let mut sources = Vec::new();
    for file in files.into_iter().filter(|file| reads(file)) {
        // Python takes other encodings than UTF-8, whose imports and names read all the same.
        let content =
            std::fs::read(project.root.join(&file)).map_err(|error| format!("{}: {error}", file.display()))?;
        sources.push((file, String::from_utf8_lossy(&content).into_owned()));
    }
    Ok((walls, sources))
}

/// Reads the imports of the project's sources, and compares the walls' configuration with the folders of the
/// settings.
pub fn verify_walls(project: &Project) -> Result<(wall::Verified, Vec<OutOfStep>), String> {
    let (walls, sources) = sources(project, |file| project.settings.reads(file))?;
    let verified = walls.verify(sources.iter().map(|(file, text)| (file.as_path(), text.as_str())));
    let awaits = |folder: &PathBuf| {
        let mut concepts = project.concepts.iter();
        let found = concepts.find(|found| Path::new(&found.folder) == folder);
        // The record of a concept that is gone does not say in which folder it was.
        found.map_or(!project.gone.is_empty(), revised)
    };
    let mut differing = Vec::new();
    for tool in wall::Tool::ALL {
        let Some(differs) = walls.out_of_step(tool, project.text(tool.file())?.as_deref()) else { continue };
        let awaits = matches!(differs, wall::OutOfStep::Folders(folders) if folders.iter().all(awaits));
        differing.push(OutOfStep { file: tool.file().to_owned(), awaits });
    }
    Ok((verified, differing))
}

/// The page that the entries give: a line for each `CONCEPT.md` that reads, then the name of each concept that is
/// only proposed.
fn words(project: &Project) -> page::Page {
    let lines = project.concepts.iter().filter_map(|found| {
        let entry = found.written.as_ref()?.as_ref().ok()?;
        let line = page::Line::new(&entry.name, &found.folder, &entry.purpose, &entry.done_here);
        Some(entry.avoided.iter().fold(line, |line, avoided| {
            line.avoiding(&avoided.word, avoided.instead.as_deref(), avoided.note.as_deref())
        }))
    });
    let page = page::Page::new(&project.settings.syncs, &project.settings.shared, lines.collect());
    proposed(project).fold(page, |page, found| page.proposing(&found.name, &found.folder))
}

/// The file that holds the page, from the root: that to which `AGENTS.md` leads, where it is a link to another
/// file of the project, so that the link stays; or why there is none: what a link out of it leads to serves others.
fn host(project: &Project) -> Result<String, String> {
    let host = project.root.join(page::HOST);
    if !host.is_symlink() {
        return Ok(page::HOST.into());
    }
    let linked = host.canonicalize().ok().zip(project.root.canonicalize().ok());
    let within = linked.and_then(|(file, root)| Some(path::relative(Path::new(""), file.strip_prefix(root).ok()?)));
    within.ok_or_else(|| format!("{} is a link out of the project: put a file in its place", page::HOST))
}

/// Each concept that has a `CONCEPT.md`, and the file of its folder that imports it, from the root.
fn folder_files(project: &Project) -> impl Iterator<Item = (&Found, String)> {
    let written = project.concepts.iter().filter(|found| found.written.is_some());
    written.map(|found| (found, format!("{}/{}", found.folder, page::FOLDER_FILE)))
}

/// Each concept that has no `CONCEPT.md` yet.
fn proposed(project: &Project) -> impl Iterator<Item = &Found> {
    project.concepts.iter().filter(|found| found.written.is_none())
}

/// The walls of the concepts that have a `CONCEPT.md`, those that are only proposed told apart, and every file that
/// git sees in the project, from its root.
fn walls(project: &Project) -> Result<(wall::Walls, Vec<PathBuf>), String> {
    let files = file::below(&project.root)?;
    let files: Vec<PathBuf> =
        files.iter().filter_map(|file| file.strip_prefix(&project.root).ok().map(Path::to_owned)).collect();
    let concepts = folder_files(project).map(|(found, _)| PathBuf::from(&found.folder));
    let walls = wall::Walls::declare(concepts, &project.settings.syncs, &project.settings.shared, files.clone());
    Ok((walls.proposing(proposed(project).map(|found| PathBuf::from(&found.folder))), files))
}

/// Whether a file of the project holds this text, whatever ends its lines.
fn holds(project: &Project, file: &str, text: &str) -> Result<bool, String> {
    Ok(project.text(file)?.is_some_and(|written| digest(written.as_bytes()) == digest(text.as_bytes())))
}

/// Whether the entry of a concept, whatever is proposed, is not as the owner last accepted it.
fn revised(found: &Found) -> bool {
    match found.standing() {
        Standing::Accepted => false,
        Standing::Changed { files, .. } => files.iter().any(|file| file == concept::FILE),
        Standing::Never | Standing::Gone { .. } => true,
    }
}
