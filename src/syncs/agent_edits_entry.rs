//! When an agent edits an entry, its claims or what four-loops keeps, the edit is refused, and the agent
//! is told how to propose instead: only the owner accepts. The journal keeps each proposal. `docs/reference/hook.md` says what is refused.

use std::path::{Path, PathBuf};

use super::project::{self, Settings};
use super::shell::Simple;
use super::{recorded, terminal};
use crate::journal::Event;
use crate::shared::{file, path};
use crate::{acceptance, claim, concept, question};

/// The folder of all that four-loops keeps in a project.
const KEPT: &str = ".four-loops";

/// What an agent is answered.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    Silent,
    /// What it is about to do does not happen, for this reason.
    Refused(String),
    /// Whatever it does happens, and it is told this.
    Told(String),
    /// Its turn does not end before it did this.
    Held(String),
    /// What it asks the owner is put to them in these words.
    Put(question::Dialog),
    /// The owner replied to it: they are told the first text, and it the second.
    Kept(String, String),
}

/// The answer to an edit of a file, a path without `.` or `..`: its name and its place decide.
pub fn edits(file: &Path) -> Answer {
    let (root, settings) = match guarded(file.parent().unwrap_or(file)) {
        Ok(project) => project,
        Err(answer) => return answer,
    };
    let place = path::relative(&root, file);
    if kept(Path::new(&place)) {
        return Answer::Refused(format!(
            "four-loops alone writes {place}: a question is asked by `four-loops question ask`, and an acceptance is \
             the owner's"
        ));
    }
    let (folder, name) = place.rsplit_once('/').unwrap_or(("", &place));
    if !Path::new(&place).starts_with(&settings.concepts) || !owned(name) {
        return Answer::Silent;
    }
    let proposal = Path::new(folder).join(acceptance::proposal_of(name));
    let accept = terminal::command(&root, &format!("accept {}", terminal::quoted(folder)));
    Answer::Refused(format!(
        "only the owner changes {place}. Write its whole new text to {}, then ask the owner to run, at a terminal: {accept}",
        proposal.display()
    ))
}

/// Records the proposal that an agent wrote in this file, a path without `.` or `..`, if the file is one and held
/// nothing before.
pub fn proposed(proposal: &Path, before: &str, proposed: Event) {
    let (folder, name) = (proposal.parent().unwrap_or(proposal), proposal.file_name().unwrap_or_default());
    let proposes = |owned: &&str| *name == *acceptance::proposal_of(owned);
    if ![concept::FILE, claim::FILE].iter().any(proposes) || !before.is_empty() {
        return;
    }
    let Ok((root, settings)) = guarded(folder) else { return };
    let place = path::relative(&root, proposal);
    if !Path::new(&place).starts_with(&settings.concepts) {
        return;
    }
    // The title is that of the entry, else that of its proposal, which may be this very file.
    let entries = [concept::FILE.to_owned(), acceptance::proposal_of(concept::FILE)];
    let texts = entries.iter().filter_map(|entry| file::read(&folder.join(entry)).ok());
    let title = texts.filter_map(|text| concept::title(&text).map(str::to_owned)).next();
    let concept = title.unwrap_or_else(|| folder.file_name().unwrap_or_default().to_string_lossy().into_owned());
    recorded::record(&root, Event { file: Some(place), concept: Some(concept), ..proposed });
}

/// The answer to a shell's command line run in this folder. A word that is no whole path counts by its name alone,
/// since a command may have changed the folder; so does one of which the shell replaces a part.
pub fn runs(line: &str, folder: &Path) -> Answer {
    if let Err(answer) = guarded(folder) {
        return answer;
    }
    let owners = |word: &str| {
        let whole = !word.contains(['*', '?', '[', '{', '$']);
        let word = Path::new(word);
        if whole && word.is_absolute() {
            return matches!(edits(&path::normalize(word)), Answer::Refused(_));
        }
        kept(word) || word.file_name().is_some_and(|name| owned(&name.to_string_lossy()))
    };
    let commands = Simple::read(line);
    if commands.iter().any(|command| command.writes(owners)) {
        return Answer::Refused(format!(
            "only the owner changes an entry or its claims, and four-loops alone writes {KEPT}/. Write the whole new \
             text to {} or {}, beside the file that it is to replace, then ask the owner to run `four-loops accept` \
             at a terminal",
            acceptance::proposal_of(concept::FILE),
            acceptance::proposal_of(claim::FILE),
        ));
    }
    let owners = |command: &Simple| match command.runs("four-loops")?[..] {
        ["accept", ..] => Some("accept"),
        ["decline", ..] => Some("decline"),
        ["journal", "mark", ..] => Some("journal mark"),
        _ => None,
    };
    commands.iter().find_map(owners).map_or(Answer::Silent, |verb| {
        Answer::Refused(format!(
            "only the owner accepts, declines or marks an event: ask them to run `four-loops {verb}` themselves, at a \
             terminal"
        ))
    })
}

/// The project of a folder, its root and its settings; or the answer to whatever happens there, when the
/// folder is in no project or its settings do not read, which blocks nothing, so that they can be mended.
fn guarded(folder: &Path) -> Result<(PathBuf, Settings), Answer> {
    let root = project::root(folder).ok_or(Answer::Silent)?;
    match Settings::read(&root) {
        Ok(settings) => Ok((root, settings)),
        Err(reason) => {
            // TOML gives the place on its first line and the problem on its last, and quotes the text between.
            let (place, rest) = reason.split_once('\n').unwrap_or((&reason, ""));
            let problem = rest.lines().last().map_or_else(String::new, |problem| format!(": {problem}"));
            Err(Answer::Told(format!(
                "nothing guards this project's entries until its settings read: {place}{problem}"
            )))
        }
    }
}

/// Whether a file of this name in a concept's folder is the owner's to write.
fn owned(name: &str) -> bool {
    [concept::FILE, claim::FILE].contains(&name)
}

/// Whether a path lies in the folder of what four-loops keeps, or is that folder.
fn kept(path: &Path) -> bool {
    path.components().any(|part| part.as_os_str() == KEPT)
}
