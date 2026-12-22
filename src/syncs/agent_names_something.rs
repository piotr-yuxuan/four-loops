//! When an agent names something, it is told what the words of the name mean here: before, when it asks, and with
//! the result of the edit that adds the name. The journal keeps what it asked and each remark. `docs/reference/advice.md` says what it is told, which never
//! decides anything.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::command_line::Stop;
use super::entry_revised;
use super::project::{self, Project, Settings};
use super::{recorded, terminal};
use crate::advice::{self, Edited, Holder, Item};
use crate::journal::{Event, What};
use crate::shared::path;
use crate::shared::source::{Language, Name, is_test};
use crate::wall::{self, Walls};

/// Answers an agent that asks a word or a phrase before it names something; without a word, lists every name of the
/// code.
pub fn ask(project: &Project, phrase: &str) -> Result<u8, Stop> {
    let items = items(project);
    // In every folder: a project may keep its concepts in one of its layers, and its other names elsewhere.
    let (walls, sources) = entry_revised::sources(project, |file| Language::of(file).is_some() && !is_test(file))?;
    let mut holders = Vec::new();
    for (file, text) in &sources {
        let item = item(&items, &walls.place(file)).map(|item| item.name.clone());
        let names = Language::of(file).into_iter().flat_map(|language| language.names(text));
        let holder = |name| Holder { file: path::relative(Path::new(""), file), item: item.clone(), name };
        holders.extend(Name::of(file).into_iter().chain(names).map(holder));
    }
    if phrase.is_empty() {
        terminal::show(&advice::list(&holders));
        return Ok(0);
    }
    terminal::show(&format!("{}\n", advice::answer(&items, phrase, &holders)));
    recorded::record(&project.root, Event { word: Some(phrase.into()), ..recorded::event(What::WordAsked) }).ok();
    Ok(0)
}

/// What an agent is told of an edit of a file, a path without `.` or `..`, that a tool is about to make with this
/// input: what the names that it adds mean here; none when there is nothing to tell. The entries are read only once
/// a name is added. The journal keeps each remark, as the event `given` says by whom it was asked for.
pub fn edits(file: &Path, tool: &str, input: &Value, given: &Event) -> Option<String> {
    let language = Language::of(file)?;
    let root = project::root(file.parent()?)?;
    let within = path::relative(&root, file);
    let place = Path::new(&within);
    if is_test(place) || !Settings::read(&root).ok()?.reads(place) {
        return None;
    }
    let before = match std::fs::read(file) {
        Ok(content) => Some(String::from_utf8_lossy(&content).into_owned()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => return None,
    };
    let after = after(tool, input, before.as_deref())?;
    let mut added = language.added(before.as_deref().unwrap_or_default(), &after);
    if before.is_none() {
        added.splice(0..0, Name::of(place));
    }
    if added.is_empty() {
        return None;
    }
    let project = Project::read(&root).ok()?;
    // A proposal is not the owner's word yet.
    let items: Vec<Item> = items(&project).into_iter().filter(|item| item.proposed.is_none()).collect();
    // Python loads the file beside a folder only while that is no package.
    let package = place.with_extension("").join("__init__.py");
    let sources = [Some(place.to_owned()), root.join(&package).exists().then_some(package)];
    let folders = items.iter().map(|item| PathBuf::from(&item.folder));
    let Settings { syncs, shared, .. } = &project.settings;
    let lies = Walls::declare(folders, syncs, shared, sources.into_iter().flatten()).moved(place);
    let place = match (item(&items, &lies), lies) {
        (Some(item), _) => advice::Place::Item(&item.name),
        (None, wall::Place::Synchronizations) => advice::Place::Synchronizations,
        (None, wall::Place::Shared) => advice::Place::Shared,
        (None, _) => advice::Place::Elsewhere,
    };
    let advice = advice::advise(&items, Edited { file: &within, syncs, shared, place }, &added);
    for remark in &advice.remarks {
        let line = added.iter().find(|name| name.name == remark.name).map(|name| name.line);
        let (name, word, concept) = (remark.name.clone(), remark.word.clone(), remark.item.clone());
        let about = Event { name: Some(name), word: Some(word), concept: Some(concept), ..given.clone() };
        recorded::given(&root, Event { file: Some(within.clone()), line, said: Some(remark.to_string()), ..about });
    }
    (!advice.is_silent()).then(|| advice.to_string())
}

/// The text of a file once a tool has made its edit, from the text before, none for a file that does not exist;
/// none when the tool refuses the edit, or changes no text.
fn after(tool: &str, input: &Value, before: Option<&str>) -> Option<String> {
    let replaced = |text: Option<String>, edit: &Value| {
        let (old, new) = (edit["old_string"].as_str()?, edit["new_string"].as_str()?);
        if old.is_empty() {
            return text.is_none().then(|| new.to_owned());
        }
        let text = text?;
        let found = text.matches(old).count();
        (found == 1 || (found > 1 && edit["replace_all"] == true)).then(|| text.replace(old, new))
    };
    let before = before.map(str::to_owned);
    match tool {
        "Write" => input["content"].as_str().map(str::to_owned),
        "Edit" => replaced(before, input),
        "MultiEdit" => {
            let mut edits = input["edits"].as_array()?.iter();
            edits.try_fold(before, |text, edit| replaced(text, edit).map(Some)).flatten()
        }
        _ => None,
    }
}

/// The concepts of a project, each with its words: those of its `CONCEPT.md` or, where it is only proposed, of its
/// proposal. One whose text does not read is left out.
fn items(project: &Project) -> Vec<Item> {
    let item = |found: &project::Found| {
        let entry = found.written.as_ref().unwrap_or(&found.concept.entry).as_ref().ok()?;
        let avoided = entry.avoided.iter();
        Some(Item {
            name: entry.name.clone(),
            folder: found.concept.folder.clone(),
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
