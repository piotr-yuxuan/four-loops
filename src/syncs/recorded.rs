//! What happens is recorded in the journal, here and nowhere else: `docs/reference/journal.md` says what and when.
//! Whoever does something that the journal keeps goes on when it cannot be written.

use std::collections::BTreeMap;
use std::path::Path;

use time::OffsetDateTime;

use super::check::Checked;
use crate::journal::{self, Event, Journal, What};
use crate::shared::git;

/// The variable that names the session of Claude Code to what its shell runs.
const SESSION: &str = "CLAUDE_CODE_SESSION_ID";

/// An event that happens now.
pub fn event(what: What) -> Event {
    Event::new(OffsetDateTime::now_utc(), what)
}

/// Records an event in the project of this root, whether the journal can keep it or not: what happened stands.
pub fn record(root: &Path, event: Event) {
    try_record(root, event).ok();
}

/// Records an event in the project of this root, or for a mark in the repository of this folder; nothing outside
/// git. An event that names no session gets that of the shell which runs the command, where it tells one. An error
/// says why nothing is recorded, to whoever asked for the line itself.
pub fn try_record(root: &Path, event: Event) -> Result<(), String> {
    let Some(folder) = git::common(root) else { return Ok(()) };
    let here = || std::env::var(SESSION).ok().filter(|session| !session.is_empty());
    let session = event.session.clone().or_else(here);
    let root = (!matches!(event.what, What::Mark { .. })).then(|| root.to_string_lossy().into_owned());
    let event = Event { session, root, ..event };
    journal::append(&folder, &event).map_err(|error| format!("the journal cannot be written: {error}"))
}

/// The journal of the repository of a folder, none outside git; or why it cannot be read.
pub fn read(folder: &Path) -> Result<Option<Journal>, String> {
    let read = git::common(folder).map(|folder| journal::read(&folder)).transpose();
    read.map_err(|error| format!("the journal cannot be read: {error}"))
}

/// Records the remarks of one edit, given in the project of this root, but for each that was given to the same agent
/// before and has no end yet: an edit that was refused and is tried again gives no other remark.
pub fn given(root: &Path, remarks: Vec<Event>) {
    if remarks.is_empty() {
        return;
    }
    let journal = read(root).ok().flatten().unwrap_or_default();
    let open = journal::open(&journal.events);
    for remark in remarks {
        let remark = Event { root: Some(root.to_string_lossy().into_owned()), ..remark };
        if !open.iter().any(|open| open.is_of(&remark)) {
            record(root, remark);
        }
    }
}

/// Records what a check found of the claims and of the imports, where the last line on that claim or on that import
/// says otherwise: a change, and never a run.
pub fn changes(root: &Path, checked: &Checked) {
    let Ok(Some(journal)) = read(root) else { return };
    let here = Some(root.to_string_lossy());
    let subject = |event: &Event| (event.file.clone(), event.concept.clone(), event.name.clone());
    let wrong = |event: &Event| matches!(event.what, What::ClaimBroken | What::WallCrossed);
    let mut before = BTreeMap::new();
    for event in journal.events.into_iter().map(|numbered| numbered.event) {
        let checked = matches!(event.what, What::ClaimBroken | What::ClaimHolds | What::WallCrossed | What::WallMended);
        if checked && event.root.as_deref() == here.as_deref() {
            before.insert(subject(&event), event);
        }
    }
    let mut found = BTreeMap::new();
    let crossings = checked.crossings.iter().flatten();
    // Two commands may state one claim: it breaks when either does.
    for event in checked.claimed.iter().chain(crossings) {
        if wrong(event) || !found.contains_key(&subject(event)) {
            found.insert(subject(event), event.clone());
        }
    }
    if checked.crossings.is_some() {
        for (subject, crossed) in before.iter().filter(|(_, event)| event.what == What::WallCrossed) {
            let Event { file, line, name, concept, .. } = crossed.clone();
            let mended = || Event { file, line, name, concept, ..event(What::WallMended) };
            found.entry(subject.clone()).or_insert_with(mended);
        }
    }
    for (subject, event) in found {
        if wrong(&event) != before.get(&subject).is_some_and(wrong) {
            record(root, event);
        }
    }
}
