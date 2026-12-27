// SPDX-License-Identifier: EUPL-1.2
//! When an agent edits an entry, its claims or what four-loops keeps, the edit is refused, and the agent
//! is told how to propose instead: only the owner accepts. `docs/reference/hook.md` says what is refused.

use std::path::{Path, PathBuf};

use super::project::{self, Settings};
use super::shell::Simple;
use super::terminal;
use crate::shared::path;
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

/// The answer to an edit of a file, a path without `.` or `..`: its name and its place decide. In the folder of the
/// concepts itself, which is no concept's, only what leads on into one of theirs is refused, as a link or a shell's `mv`.
pub fn edits(file: &Path, leads_on: bool) -> Answer {
    let (root, settings) = match guarded(file.parent().unwrap_or(file)) {
        Ok(project) => project,
        Err(answer) => return answer,
    };
    let place = path::relative(&root, file);
    if kept(Path::new(&place)) {
        return Answer::Refused(kept_by_four_loops(&place));
    }
    let (folder, name) = place.rsplit_once('/').unwrap_or(("", &place));
    if folder == settings.concepts && !leads_on || !Path::new(&place).starts_with(&settings.concepts) || !owned(name) {
        return Answer::Silent;
    }
    let proposal = Path::new(folder).join(acceptance::proposal_of(name));
    let accept = terminal::command(&root, &format!("accept {}", terminal::quoted(folder)));
    Answer::Refused(format!(
        "only the owner changes {place}. Write its whole new text to {}, then ask the owner to run, at a terminal: {accept}",
        proposal.display()
    ))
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
            return matches!(edits(&path::normalize(word), true), Answer::Refused(_));
        }
        kept(word) || word.file_name().is_some_and(|name| owned(&name.to_string_lossy()))
    };
    let commands = Simple::read(line);
    let writes = |there: bool| {
        commands.iter().any(|command| command.writes(|word| owners(word) && kept(Path::new(word)) == there))
    };
    if writes(false) {
        return Answer::Refused(format!(
            "only the owner changes an entry or its claims. Write the whole new text to {} or {}, beside the file that \
             it is to replace, then ask the owner to run `four-loops accept` at a terminal",
            acceptance::proposal_of(concept::FILE),
            acceptance::proposal_of(claim::FILE),
        ));
    }
    if writes(true) {
        return Answer::Refused(format!(
            "{}. For a copy of the project to try something in, commit, then run `git clone`",
            kept_by_four_loops(&format!("{KEPT}/"))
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

/// Why an agent writes nothing in this place, where four-loops keeps what it keeps.
fn kept_by_four_loops(place: &str) -> String {
    format!(
        "four-loops alone writes {place}: `four-loops question` asks a question, and withdraws one to be asked anew, and \
         an acceptance is the owner's"
    )
}

/// Whether a file of this name in a concept's folder is the owner's to write.
fn owned(name: &str) -> bool {
    [concept::FILE, claim::FILE].contains(&name)
}

/// Whether a path lies in the folder of what four-loops keeps, or is that folder.
fn kept(path: &Path) -> bool {
    path.components().any(|part| part.as_os_str() == KEPT)
}
