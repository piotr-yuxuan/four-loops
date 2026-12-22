//! When an agent ends its turn, each remark that it was given and that has no end yet is followed up: the journal
//! says what was given, and the file, as it is now, what became of it. An agent mends the name, or says why it stays
//! with `four-loops keep`. `docs/reference/advice.md` says what it is asked.

use std::path::{Path, PathBuf};

use time::OffsetDateTime;

use super::command_line::Stop;
use super::project::{self, Project, Settings};
use super::{recorded, terminal};
use crate::advice;
use crate::journal::{self, Event, What};
use crate::shared::git;
use crate::shared::source::{Language, Name};

/// What an agent is asked before it ends its turn, none when nothing that it was given stands without an answer:
/// `session` and, for a subagent, `agent` say who ends a turn, in a session of this folder. A remark is asked about
/// once, whatever else keeps the agent at work.
pub fn follow_up(folder: &Path, session: &str, agent: Option<&str>) -> Option<String> {
    let events = journal::read(&git::common(folder)?).ok()?.events;
    let own = |remark: &Event| remark.session.as_deref() == Some(session) && remark.agent.as_deref() == agent;
    let mut standing: Vec<&Event> = Vec::new();
    for open in journal::open(&events).into_iter().filter(|open| own(open.remark)) {
        let remark = open.remark;
        let Some(stands) = stands(remark) else { continue };
        // A name is kept for good, the worktree in which it was first kept removed or not.
        let same_project = |root| within(root).is_none_or(|place| Some(place) == within(&remark.root));
        let reason = events
            .iter()
            .rev()
            .map(|numbered| &numbered.event)
            .find(|kept| kept.what == What::RemarkKept && kept.about(remark) && same_project(&kept.root));
        let (what, said) = match reason {
            _ if !stands && written_since(remark) => (What::RemarkMended, None),
            _ if !stands => (What::RemarkDropped, None),
            Some(kept) => (What::RemarkKept, kept.said.clone()),
            None if open.asked => (What::RemarkUnanswered, None),
            None => {
                if !standing.iter().any(|other| other.root == remark.root && other.about(remark)) {
                    standing.push(remark);
                }
                continue;
            }
        };
        // The turn ends all the same when the journal cannot be written.
        follows(remark, what, said).ok();
    }
    // One that could not be recorded as asked would be asked about at each end.
    let asked = standing.iter().take(advice::ASKED).filter(|remark| follows(remark, What::RemarkAsked, None).is_ok());
    let here = project::root(folder).and_then(|root| within(&Some(root.to_string_lossy().into_owned())));
    let told = |remark: &&Event| {
        let name = remark.name.clone().unwrap_or_default();
        // The name of a file may hold a space, or what a shell reads.
        let plain = name.chars().all(|c| c.is_alphanumeric() || "_-".contains(c));
        let keep = format!("keep {} '<why it stays>'", if plain { name } else { terminal::quoted(&name) });
        let root = Path::new(remark.root.as_deref().unwrap_or_default());
        let elsewhere = here.is_none() || within(&remark.root) != here;
        let command = if elsewhere { terminal::command(root, &keep) } else { format!("four-loops {keep}") };
        (remark.said.clone().unwrap_or_default(), command)
    };
    let asked: Vec<(String, String)> = asked.map(told).collect();
    (!asked.is_empty()).then(|| {
        let again = if agent.is_some() { "\nThen give your whole report again." } else { "" };
        advice::follow_up(standing.len(), &asked) + again
    })
}

/// Ends every open remark on a name, in every worktree of the project, with the reason for which it stays.
pub fn keep(project: &Project, name: &str, why: &str) -> Result<u8, Stop> {
    if why.trim().is_empty() {
        return Err(Stop::Refused(format!("say why `{name}` stays")));
    }
    let none = || Stop::Refused(format!("no remark stands on `{name}`"));
    let journal = journal::read(&git::common(&project.root).ok_or_else(none)?);
    let events = journal.map_err(|error| Stop::Refused(format!("the journal cannot be read: {error}")))?.events;
    let here = within(&Some(project.root.to_string_lossy().into_owned()));
    let mut open = journal::open(&events);
    open.retain(|open| open.remark.name.as_deref() == Some(name) && within(&open.remark.root) == here);
    if open.is_empty() {
        return Err(none());
    }
    for open in open {
        // The reason comes from whoever runs the command.
        let remark = Event { session: None, ..open.remark.clone() };
        follows(&remark, What::RemarkKept, Some(why.trim().to_owned())).map_err(Stop::Refused)?;
        terminal::show(&format!("kept: `{name}` ({})\n", remark.file.unwrap_or_default()));
    }
    Ok(0)
}

/// Records what follows a remark, with all that tells the remark.
fn follows(remark: &Event, what: What, said: Option<String>) -> Result<(), String> {
    let Event { at, what, .. } = recorded::event(what);
    let root = remark.root.clone().unwrap_or_default();
    recorded::record(Path::new(&root), Event { at, what, said, ..remark.clone() })
}

/// The place of a project in its worktree, which is the same in each; none for a project that is gone, with its
/// worktree or not.
fn within(root: &Option<String>) -> Option<PathBuf> {
    let root = root.as_deref().map(Path::new).filter(|root| root.is_dir())?;
    let worktree = root.ancestors().find(|folder| folder.join(".git").exists())?;
    root.strip_prefix(worktree).ok().map(Path::to_owned)
}

/// Whether the name of a remark still stands in its file, as that is now; none when nobody can tell, as in a project
/// whose settings do not read, or that is no longer there.
fn stands(remark: &Event) -> Option<bool> {
    let (root, file) = (Path::new(remark.root.as_deref()?), Path::new(remark.file.as_deref()?));
    Settings::read(root).ok()?;
    let text = match std::fs::read(root.join(file)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(false),
        content => String::from_utf8_lossy(&content.ok()?).into_owned(),
    };
    let names = Language::of(file)?.names(&text);
    Some(Name::of(file).into_iter().chain(names).any(|name| Some(&name.name) == remark.name.as_ref()))
}

/// Whether the file of a remark was written since the remark was given, one that is gone by the nearest folder that
/// is there: else the edit was never made.
fn written_since(remark: &Event) -> bool {
    let file = [&remark.root, &remark.file].into_iter().flatten().collect::<PathBuf>();
    let written = file.ancestors().find_map(|place| place.metadata().ok()?.modified().ok());
    written.is_some_and(|written| OffsetDateTime::from(written) >= remark.at)
}
