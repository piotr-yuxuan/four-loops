// SPDX-License-Identifier: EUPL-1.2
//! When an agent names something, it is told what the words of the name mean here: before, when it asks, and with
//! the result of the edit that adds the name. The journal keeps what it asked and each remark. `docs/reference/advice.md` says what it is told, which never
//! decides anything.

use std::path::Path;

use super::command_line::Stop;
use super::project::{self, Project, Settings};
use super::{recorded, terminal};
use crate::advice::{self, Edited, Holder, Item};
use crate::concept;
use crate::journal::{Event, What};
use crate::shared::path;
use crate::shared::source::{Kind, Language, Name, is_test, module};
use crate::wall;

/// Answers an agent that asks a word or a phrase before it names something; without a word, lists every name of the
/// code.
pub fn ask(project: &Project, phrase: &str) -> Result<u8, Stop> {
    let items = items(project);
    // In every folder: a project may keep its concepts in one of its layers, and its other names elsewhere.
    let code = project.code()?;
    let sources = project.sources(&code, |file| !is_test(file))?;
    let walls = project.walls_with(code);
    let mut holders = Vec::new();
    for (file, text) in &sources {
        let item = walls.as_ref().and_then(|walls| item(&items, &walls.moved(file))).map(|item| item.name.clone());
        let names = Language::of(file).into_iter().flat_map(|language| language.names(text));
        let holder = |name| Holder { file: path::relative(Path::new(""), file), item: item.clone(), name };
        holders.extend(Name::of(file).into_iter().chain(names).map(holder));
    }
    if phrase.is_empty() {
        terminal::show(&advice::list(&holders));
        return Ok(0);
    }
    // As `items` leaves them out. Where the entry itself does not read, `file` may name the proposal that mends it.
    let unread = project.concepts.iter().filter_map(|found| match &found.written {
        Some(entry) => entry.is_err().then(|| format!("{}/{}", found.folder, concept::FILE)),
        None => found.entry.is_err().then(|| found.file.clone()),
    });
    let unread = unread.map(|file| format!("{file} does not read, and nothing of it is said here\n"));
    terminal::show(&format!("{}\n{}", advice::answer(&items, phrase, &holders), unread.collect::<String>()));
    recorded::record(&project.root, Event { word: Some(phrase.into()), ..recorded::event(What::WordAsked) });
    Ok(0)
}

/// What an agent is told of an edit that it made in a file, a path without `.` or `..`, which held the text `before`:
/// what the names that it added mean here; none when there is nothing to tell. The entries are read only once a name is
/// added. The journal keeps each remark, as the event `given` says by whom it was asked for.
pub fn edited(file: &Path, before: &str, given: &Event) -> Option<String> {
    let language = Language::of(file)?;
    let root = project::root(file.parent()?)?;
    let within = path::relative(&root, file);
    let place = Path::new(&within);
    if is_test(place) || !Settings::read(&root).ok()?.reads(place) {
        return None;
    }
    let mut added = language.added(before, &String::from_utf8_lossy(&std::fs::read(file).ok()?));
    // One that held nothing is new.
    if before.is_empty() {
        added.splice(0..0, Name::of(place));
    }
    if added.is_empty() {
        return None;
    }
    let project = Project::read(&root).ok()?;
    // A proposal is not the owner's word yet.
    let items: Vec<Item> = items(&project).into_iter().filter(|item| item.proposed.is_none()).collect();
    // Python loads the file beside a folder only while that is no package.
    let package = language.inside().map(|inside| place.with_extension("").join(inside));
    let package = package.filter(|package| root.join(package).exists());
    // Without walls, no folder is where a name of the code belongs, and nothing is said of it.
    let walls = project.walls_with(package.into_iter().chain([place.to_owned()]))?;
    let syncs = &project.settings.walls.as_ref()?.syncs;
    // A file that stands for a declared folder bears that folder's name, and adds none.
    added.retain(|name| name.kind != Kind::File || !walls.declares(&module(place)));
    let lies = walls.moved(place);
    let place = match (item(&items, &lies), lies) {
        (Some(item), _) => advice::Place::Item(&item.name),
        (None, wall::Place::Synchronizations) => advice::Place::Synchronizations,
        (None, wall::Place::Shared) => advice::Place::Shared,
        (None, _) => advice::Place::Elsewhere,
    };
    let advice = advice::advise(&items, Edited { file: &within, syncs, place }, &added);
    let remark = |remark: &advice::Remark| Event {
        file: Some(within.clone()),
        line: added.iter().find(|name| name.name == remark.name).map(|name| name.line),
        name: Some(remark.name.clone()),
        word: Some(remark.word.clone()),
        concept: Some(remark.item.clone()),
        said: Some(remark.to_string()),
        ..given.clone()
    };
    advice.remarks.iter().map(remark).for_each(|given| recorded::record(&root, given));
    (!advice.is_silent()).then(|| advice.to_string())
}

/// The concepts of a project, each with its words: those of its `CONCEPT.md` or, where it is only proposed, of its
/// proposal. One whose text does not read is left out.
fn items(project: &Project) -> Vec<Item> {
    let item = |found: &project::Found| {
        let entry = found.written.as_ref().unwrap_or(&found.entry).as_ref().ok()?;
        let avoided = entry.avoided.iter();
        Some(Item {
            name: entry.name.clone(),
            folder: found.folder.clone(),
            purpose: entry.purpose.clone(),
            words: entry.words.iter().map(|word| (word.word.clone(), word.meaning.clone())).collect(),
            avoided: avoided.map(|word| (word.word.clone(), word.instead.clone(), word.note.clone())).collect(),
            text: format!("{}\n{}", entry.state, entry.actions),
            proposed: found.written.is_none().then(|| found.file.clone()),
        })
    };
    project.concepts.iter().filter_map(item).collect()
}

/// The item whose folder is this place, if one's is.
fn item<'a>(items: &'a [Item], place: &wall::Place) -> Option<&'a Item> {
    items.iter().find(|item| matches!(place, wall::Place::Concept(folder) if folder == Path::new(&item.folder)))
}
