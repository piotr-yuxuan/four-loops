//! When an entry is defined or revised, all that is made from the entries is written again: the page, the file of
//! each concept's folder, and the walls' configuration. The check compares each with what would be written.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::command_line::Stop;
use super::project::{Found, Project};
use super::terminal;
use crate::acceptance::{self, Standing};
use crate::shared::{file, path};
use crate::{concept, page, wall};

/// A file made from the entries that is not what they give.
pub struct OutOfStep {
    /// From the project's root.
    pub file: String,
    /// What they give; none where that is nothing any more.
    pub text: Option<String>,
    /// Whether it is so by entries alone that await the owner.
    pub awaits: bool,
}

/// Writes again what is made from the entries, and says which files changed.
pub fn page(project: &Project) -> Result<u8, Stop> {
    let mended = write(project)?;
    if mended.is_empty() {
        terminal::show("Everything is in step with the entries: nothing is written.\n");
    }
    for OutOfStep { file, text, .. } in mended {
        terminal::show(&format!("{}: {file}\n", if text.is_some() { "written" } else { "removed" }));
    }
    Ok(0)
}

/// Writes each file made from the entries that is not what they give, removes what they give no more, and gives
/// these files.
pub fn write(project: &Project) -> Result<Vec<OutOfStep>, Stop> {
    let files = out_of_step(project)?;
    for OutOfStep { file, text, .. } in &files {
        text.as_ref().map_or_else(|| project.remove(file), |text| project.write(file, text))?;
    }
    Ok(files)
}

/// All that is to be written again; nothing while an entry does not read, while the page or a folder's file has no
/// place, or while a link stands on the way to a file.
pub fn out_of_step(project: &Project) -> Result<Vec<OutOfStep>, Stop> {
    let unread = |found: &Found| -> String {
        let problems = found.written.iter().filter_map(|entry| entry.as_ref().err()).flatten();
        let file = format!("{}/{}", found.folder, concept::FILE);
        problems.map(|problem| format!("\n{file}:{}: {}", problem.line, problem.message)).collect()
    };
    let problems: String = project.concepts.iter().map(unread).collect();
    if !problems.is_empty() {
        return Err(Stop::Refused(format!("nothing is written while an entry does not read:{problems}")));
    }
    let mut files = pages(project).map_err(|stop| match stop {
        Stop::Refused(reason) => Stop::Refused(format!("nothing is written: {reason}")),
        unable => unable,
    })?;
    files.extend(configurations(project, &project.walls()?)?);
    let linked = files.iter().try_for_each(|made| file::unlinked(&project.root, &made.file));
    linked.map_err(|reason| Stop::Refused(format!("nothing is written: {reason}")))?;
    Ok(files)
}

/// Every file that the entries give, in step or not.
pub fn made(project: &Project) -> Result<BTreeSet<String>, String> {
    let written = project.concepts.iter().filter(|found| found.written.is_some());
    let folders = written.map(|found| format!("{}/{}", found.folder, page::FOLDER_FILE));
    let walls = project.walls()?;
    let configured = wall::Tool::ALL.into_iter().filter(|tool| walls.configuration(*tool).is_some());
    let configurations = configured.map(|tool| tool.file().to_owned());
    Ok([host(&project.root)?].into_iter().chain(folders).chain(configurations).collect())
}

/// The page and the folders' files that are not what the entries give, but for the line of an entry that does not read;
/// or why one of these files has no place.
pub fn pages(project: &Project) -> Result<Vec<OutOfStep>, Stop> {
    let host = host(&project.root).map_err(Stop::Refused)?;
    let (written, page) = (project.text(&host)?.unwrap_or_default(), words(project));
    let unpaired = |marker: page::Unpaired| Stop::Refused(format!("{host}:{}: {marker}", marker.line));
    let differs = page.verify(&written).map_err(unpaired)?;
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
        let text = Some(page.put(&written).map_err(unpaired)?);
        let awaits = !differs.opening && names.iter().all(awaits);
        files.push(OutOfStep { file: host, text, awaits });
    }
    for found in project.concepts.iter().filter(|found| found.written.is_some()) {
        let file = format!("{}/{}", found.folder, page::FOLDER_FILE);
        let written = project.text(&file)?.unwrap_or_default();
        let text = page::folder_file(concept::FILE, &written);
        if text != written && project.root.join(&file).is_symlink() {
            // What it leads to may serve others, and a file in its place would part from that unseen.
            return Err(Stop::Refused(format!(
                "{file} is a link, and lacks the line `@{}`: put a file in its place",
                concept::FILE
            )));
        }
        if text != written {
            files.push(OutOfStep { file, text: Some(text), awaits: revised(found) });
        }
    }
    Ok(files)
}

/// The walls' configurations that are not what these walls give.
pub fn configurations(project: &Project, walls: &wall::Walls) -> Result<Vec<OutOfStep>, String> {
    let awaits = |folder: &PathBuf| {
        let mut concepts = project.concepts.iter();
        let found = concepts.find(|found| Path::new(&found.folder) == folder);
        // The record of a concept that is gone does not say in which folder it was.
        found.map_or(!project.gone.is_empty(), revised)
    };
    let mut files = Vec::new();
    for tool in wall::Tool::ALL {
        let Some(differs) = walls.out_of_step(tool, project.text(tool.file())?.as_deref()) else { continue };
        let awaits = matches!(differs, wall::OutOfStep::Folders(folders) if folders.iter().all(awaits));
        files.push(OutOfStep { file: tool.file().to_owned(), text: walls.configuration(tool), awaits });
    }
    Ok(files)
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
    let proposed = project.concepts.iter().filter(|found| found.written.is_none());
    proposed.fold(page, |page, found| page.proposing(&found.name, &found.folder))
}

/// The file that holds the page, from the root: that to which `AGENTS.md` leads, where it is a link to another
/// file of the project, so that the link stays; or why there is none: what a link out of it leads to serves others.
pub fn host(root: &Path) -> Result<String, String> {
    let host = root.join(page::HOST);
    if !host.is_symlink() {
        return Ok(page::HOST.into());
    }
    let linked = host.canonicalize().ok().zip(root.canonicalize().ok());
    let within = linked.and_then(|(file, root)| Some(path::relative(Path::new(""), file.strip_prefix(root).ok()?)));
    within.ok_or_else(|| format!("{} is a link out of the project: put a file in its place", page::HOST))
}

/// Whether the entry of a concept, whatever is proposed, is not as the owner last accepted it.
fn revised(found: &Found) -> bool {
    match found.standing() {
        Standing::Accepted => false,
        Standing::Changed { files, .. } => files.iter().any(|file| file == concept::FILE),
        Standing::Never => true,
    }
}
