// SPDX-License-Identifier: EUPL-1.2
//! When an entry is defined or revised, all that is made from the entries is written again: the page, the file of
//! each concept's folder, and the walls' configuration. The check compares each with what would be written.

use std::path::Path;

use super::command_line::Stop;
use super::kept_in_git::ignores;
use super::project::{Folders, Found, Project};
use super::terminal;
use crate::acceptance::{self, Standing};
use crate::shared::{file, path};
use crate::{concept, page, wall};

/// The page or a folder's file, when it is not what the entries give.
pub struct OutOfStep {
    /// From the project's root.
    pub file: String,
    /// What they give.
    pub text: String,
    /// Whether it is so by entries alone that await the owner.
    pub awaits: bool,
}

/// Writes again what is made from the entries, and says which files changed.
pub fn page(project: &Project) -> Result<u8, Stop> {
    let mended = write(project)?;
    if mended.is_empty() {
        terminal::show("Everything is in step with the entries: nothing is written.\n");
        return Ok(0);
    }
    for file in &mended {
        terminal::show(&format!("written: {file}\n"));
    }
    let kept = if mended.iter().all(|file| ignores(&project.root, file)) { "" } else { ": commit it" };
    let around = if project.settings.walls.is_some() { " or in a `CLAUDE.md`" } else { "" };
    let host = &project.settings.page;
    terminal::show(&format!(
        "This is made from the entries{kept}. What you wrote around it in `{host}`{around} stays.\n"
    ));
    Ok(0)
}

/// Writes each file made from the entries that is not what they give, and gives these files.
pub fn write(project: &Project) -> Result<Vec<String>, Stop> {
    let files = out_of_step(project)?;
    for (file, text) in &files {
        project.write(file, text)?;
    }
    Ok(files.into_iter().map(|(file, _)| file).collect())
}

/// All that is to be written again, each file, from the root, with its text; nothing while an entry does not read,
/// while the page or a folder's file has no place, or while a link stands on the way to a file.
pub fn out_of_step(project: &Project) -> Result<Vec<(String, String)>, Stop> {
    let unread = |found: &Found| -> String {
        let problems = found.written.iter().filter_map(|entry| entry.as_ref().err()).flatten();
        let file = format!("{}/{}", found.folder, concept::FILE);
        problems.map(|problem| format!("\n{file}:{}: {}", problem.line, problem.message)).collect()
    };
    let problems: String = project.concepts.iter().map(unread).collect();
    if !problems.is_empty() {
        return Err(Stop::Refused(format!("nothing is written while an entry does not read:{problems}")));
    }
    let pages = pages(project).map_err(|stop| match stop {
        Stop::Refused(reason) => Stop::Refused(format!("nothing is written: {reason}")),
        unable => unable,
    })?;
    let mut files: Vec<(String, String)> = pages.into_iter().map(|made| (made.file, made.text)).collect();
    if let Some(walls) = project.walls()? {
        files.extend(configuration(project, &walls)?.map(|text| (wall::CONFIGURATION.into(), text)));
    }
    let linked = files.iter().try_for_each(|(file, _)| file::unlinked(&project.root, file));
    linked.map_err(|reason| Stop::Refused(format!("nothing is written: {reason}")))?;
    Ok(files)
}

/// The page and the folders' files that are not what the entries give, but for the line and the file of an entry that
/// does not read; or why one of these files has no place.
pub fn pages(project: &Project) -> Result<Vec<OutOfStep>, Stop> {
    let host = host(&project.root, &project.settings.page).map_err(Stop::Refused)?;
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
        let text = page.put(&written).map_err(unpaired)?;
        let awaits = !differs.opening && names.iter().all(awaits);
        files.push(OutOfStep { file: host, text, awaits });
    }
    // Without walls no code lies beside an entry, so that no agent works in its folder.
    let holds_code = |found: &&Found| project.settings.walls.is_some() && matches!(found.written, Some(Ok(_)));
    for found in project.concepts.iter().filter(holds_code) {
        let file = format!("{}/{}", found.folder, page::FOLDER_FILE);
        let written = project.text(&file)?.unwrap_or_default();
        let text = page::folder_file(concept::FILE, &written);
        if text != written {
            file::unlinked(&project.root, &file).map_err(Stop::Refused)?;
            files.push(OutOfStep { file, text, awaits: revised(found) });
        }
    }
    Ok(files)
}

/// The walls' configuration that these walls give, when the file differs from it.
pub fn configuration(project: &Project, walls: &wall::Walls) -> Result<Option<String>, String> {
    let written = project.text(wall::CONFIGURATION)?.unwrap_or_default().replace("\r\n", "\n");
    Ok(walls.configuration().filter(|given| *given != written))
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
    let page = match &project.settings.walls {
        Some(Folders { syncs, shared }) => page::Page::new(syncs, shared, lines.collect()),
        None => page::Page::of_words(&project.settings.concepts, lines.collect()),
    };
    let proposed = project.concepts.iter().filter(|found| found.written.is_none());
    proposed.fold(page, |page, found| page.proposing(&found.name, &found.folder))
}

/// Whether `AGENTS.md` holds a page while the settings name another file for it: agents would go on reading its lines.
pub fn is_left_behind(project: &Project) -> Result<bool, String> {
    let place = |file: &str| project.root.join(file).canonicalize().ok();
    let moved = place(page::HOST) != place(&project.settings.page);
    Ok(moved && project.text(page::HOST)?.is_some_and(|text| page::text(&text).is_some()))
}

/// The file that holds the page, from the root: that to which the one that the settings name leads, where it is a link
/// to another file of the project, so that the link stays; or why there is none: what a link out of it leads to serves
/// others.
pub fn host(root: &Path, named: &str) -> Result<String, String> {
    let host = root.join(named);
    if !host.is_symlink() {
        return Ok(named.into());
    }
    let linked = host.canonicalize().ok().zip(root.canonicalize().ok());
    let within = linked.and_then(|(file, root)| Some(path::relative(Path::new(""), file.strip_prefix(root).ok()?)));
    within.ok_or_else(|| format!("{named} is a link out of the project: put a file in its place"))
}

/// Whether a concept awaits the owner for its entry, which, whatever is proposed, is not as they last accepted it.
fn revised(found: &Found) -> bool {
    match found.standing() {
        Standing::Accepted => false,
        Standing::Changed { files, .. } => found.awaits() && files.iter().any(|file| file == concept::FILE),
        Standing::Never => found.awaits(),
    }
}
