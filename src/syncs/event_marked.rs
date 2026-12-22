//! The owner reads the journal of the repository in which they are, and marks an event right or wrong.
//! `docs/reference/journal.md` says what they are shown.

use std::path::{Path, PathBuf};

use super::command_line::Stop;
use super::{recorded, terminal};
use crate::journal::{self, Event, Journal, Mark, Numbered, What};
use crate::shared::git;

const NONE: &str = "no journal: this folder is in no git repository";

/// Shows what each part of the tool did and what came of it.
pub fn show() -> Result<u8, Stop> {
    let shown = read(&here()?)?.map_or_else(|| NONE.to_owned(), |journal| journal.to_string());
    terminal::show(&format!("{shown}\n"));
    Ok(0)
}

/// Marks an event, and shows it with its mark.
pub fn mark(number: usize, mark: Mark, words: Option<String>) -> Result<u8, Stop> {
    let folder = here()?;
    let command = terminal::command(&folder, &format!("journal mark {number} <right or wrong>"));
    terminal::attended(&format!("only the owner marks an event, at a terminal: ask them to run `{command}`"))?;
    let events = read(&folder)?.ok_or_else(|| Stop::Refused(NONE.into()))?.events;
    let marked = events.into_iter().find(|numbered| numbered.number == number);
    let marked = marked.ok_or_else(|| {
        Stop::Refused(format!("no event has the number {number}: `four-loops journal` shows the last ones"))
    })?;
    let event = Event { said: words.clone(), ..recorded::event(What::Mark { event: number, mark }) };
    recorded::record(&folder, event).map_err(Stop::Refused)?;
    terminal::show(&format!("{}\n", Numbered { mark: Some((mark, words)), ..marked }));
    Ok(0)
}

fn here() -> Result<PathBuf, Stop> {
    std::env::current_dir().map_err(|error| Stop::Unable(format!("the current folder: {error}")))
}

/// The journal of the repository of a folder; none outside git.
fn read(folder: &Path) -> Result<Option<Journal>, Stop> {
    let read = git::common(folder).map(|folder| journal::read(&folder)).transpose();
    read.map_err(|error| Stop::Refused(format!("the journal cannot be read: {error}")))
}
