// SPDX-License-Identifier: EUPL-1.2
//! The owner accepts an entry and its claims, or declines a proposal, at a terminal: they are shown exactly
//! what they accept, and what they were shown is what is written.

use super::check::{Checked, NOT_CHECKED};
use super::command_line::Stop;
use super::entry_revised;
use super::kept_in_git::{self, Changed};
use super::project::{Found, Gone, Project};
use super::{question_answered, recorded, terminal};
use crate::acceptance::{self, Said, Standing};
use crate::journal::{Event, What};
use crate::shared::day::today;
use crate::{claim, concept};

/// What the owner may do beside answering, while another matter waits after this one.
const STOP: &str = " Ctrl-D stops here, and keeps what you accepted.";

/// Something of which the owner has a word to say.
#[derive(Clone, Copy)]
enum Matter<'p> {
    Concept(&'p Found),
    Gone(&'p Gone),
}

/// Goes through all that awaits the owner, or one concept, and takes their word on each. The status is 1
/// when something could not be put to them, or changed while they read. The project is read again for each
/// concept, which an answer before it may have changed, and once more when the owner answered.
pub fn accept(project: &Project, named: Option<&str>) -> Result<u8, Stop> {
    attended(project)?;
    let mut places: Vec<String> = waiting(project).iter().map(|matter| matter.place().to_owned()).collect();
    let mut of = String::new();
    if let Some(name) = named {
        let matter = matter(project, name)?;
        places.retain(|waiting| waiting == matter.place());
        of = format!(" of {}", matter.name());
    }
    if places.is_empty() {
        terminal::show(&format!("Nothing{of} awaits you here.\n{}", elsewhere(project)));
        return Ok(0);
    }
    let mut changed = Changed::default();
    let mut round = || -> Result<u8, Stop> {
        let mut status = 0;
        for (number, place) in (1..).zip(&places) {
            let project = Project::read(&project.root)?;
            let Some(matter) = waiting(&project).into_iter().find(|matter| matter.place() == place) else { continue };
            terminal::show(&format!("\n{} ({number} of {})\n\n", matter.title(), places.len()));
            match matter.shown(&project) {
                Ok((shown, warned)) => {
                    let stop = if number < places.len() { STOP } else { "" };
                    terminal::show(&format!("{shown}\n{warned}{}{stop}\n", matter.answers()));
                }
                Err(refusal) => {
                    terminal::show(&format!("It cannot be accepted: {refusal}\n"));
                    status = 1;
                    continue;
                }
            }
            let Some(line) = terminal::ask()? else { break };
            let (said, now) = (Said::read(&line), Project::read(&project.root)?);
            if said != Said::Nothing && !matter.stands(&now) {
                let name = matter.name();
                terminal::show(&format!(
                    "The files of {name} changed while you read: nothing is accepted or declined.\n"
                ));
                status = 1;
                continue;
            }
            changed.said(&now, matter, said)?;
        }
        Ok(status)
    };
    // An error ends the round, and what the owner accepted before it is kept all the same.
    let status = round();
    changed.kept(&project.root);
    status
}

/// Declines the proposal of a concept.
pub fn decline(project: &Project, named: &str) -> Result<u8, Stop> {
    attended(project)?;
    let mut changed = Changed::default();
    changed.said(project, matter(project, named)?, Said::No(None))?;
    changed.kept(&project.root);
    Ok(0)
}

fn attended(project: &Project) -> Result<(), Stop> {
    let command = terminal::command(&project.root, "accept");
    terminal::attended(&format!("only the owner accepts or declines, at a terminal: ask them to run `{command}`"))
}

/// All that awaits the owner: the concepts that are gone, whose names are free once the owner ends their
/// acceptance, then the others; and those that would, did their entry read, to say why they cannot be accepted.
fn waiting(project: &Project) -> Vec<Matter<'_>> {
    let concepts = project.concepts.iter().filter(|found| found.item.awaits(found.record()));
    project.gone.iter().map(Matter::Gone).chain(concepts.map(Matter::Concept)).collect()
}

/// The concept that is gone under this name, or the one of this name or of this folder, in any case.
fn matter<'p>(project: &'p Project, named: &str) -> Result<Matter<'p>, Stop> {
    let record = acceptance::path(named);
    let gone = project.gone.iter().find(|gone| gone.file == record || gone.name == named).map(Matter::Gone);
    gone.map_or_else(|| project.concept(named).map(Matter::Concept), Ok)
}

/// Refuses, with the reason, a concept that cannot be put to the owner: its entry has problems, or it would take
/// the name of another, or of one that is gone and whose acceptance the owner did not end.
fn acceptable(project: &Project, found: &Found) -> Result<(), String> {
    let Ok(entry) = &found.entry else {
        return Err(format!("it does not read.\n{}", found.problems().join("\n")));
    };
    let key = acceptance::key(&entry.name);
    if project.gone.iter().any(|gone| gone.file == acceptance::path(&key)) {
        return Err(format!(
            "{} is the name of a concept that is gone. End its acceptance first: `four-loops accept {key}`.",
            entry.name
        ));
    }
    // One that is only proposed has no name yet that another may not take, unless an acceptance of that name may be its
    // own: its `CONCEPT.md` is then gone.
    let own = found.written.is_some() && acceptance::key(&found.name) == key;
    let named = |other: &&Found| other.written.is_some() || (other.accepted.is_some() && !own);
    let others = project.concepts.iter().filter(|other| other.folder != found.folder).filter(named);
    let mut bearers = others.filter(|other| acceptance::key(&other.name) == key);
    bearers
        .next()
        .map_or(Ok(()), |other| Err(format!("{} is already the name of the concept in {}/.", entry.name, other.folder)))
}

impl<'p> Matter<'p> {
    /// What tells one from another: its folder, or its record.
    fn place(&self) -> &'p str {
        match self {
            Matter::Concept(found) => &found.folder,
            Matter::Gone(gone) => &gone.file,
        }
    }

    fn name(&self) -> &'p str {
        match self {
            Matter::Concept(found) => &found.name,
            Matter::Gone(gone) => &gone.name,
        }
    }

    fn title(&self) -> String {
        match self {
            Matter::Concept(found) => format!("{}, in {}/", found.name, found.folder),
            Matter::Gone(gone) => gone.name.clone(),
        }
    }

    /// What the owner may answer.
    fn answers(&self) -> &'static str {
        match self {
            Matter::Concept(found) if !found.item.proposal.is_empty() => {
                "`yes` accepts it, `no` declines the proposal, each with words after it if you like. Anything else changes nothing."
            }
            Matter::Concept(_) => "`yes` accepts it, with words after it if you like. Anything else changes nothing.",
            Matter::Gone(Gone { accepted: Ok(_), .. }) => "`yes` ends its acceptance. Anything else changes nothing.",
            Matter::Gone(_) => "`yes` removes this file. Anything else changes nothing.",
        }
    }

    /// Whether what was shown to the owner is still what the files hold, and theirs to accept.
    fn stands(&self, now: &Project) -> bool {
        match self {
            Matter::Concept(found) => {
                let mut concepts = now.concepts.iter().filter(|other| other.folder == found.folder);
                let same = |other: &Found| other.item == found.item && other.accepted == found.accepted;
                concepts.any(same) && acceptable(now, found).is_ok()
            }
            Matter::Gone(gone) => {
                now.gone.iter().any(|other| other.file == gone.file && other.accepted == gone.accepted)
            }
        }
    }

    /// What the owner is to judge: whether the claims hold, why the concept awaits them, whether a question about it
    /// is open, then its text, or, for a proposal over files that stand as they last accepted them, the lines that it
    /// changes. Then what of this is to be said again where they answer, since the text may fill several screens: that
    /// not all claims hold, or that a question is open. An error says why the concept cannot be put to them.
    fn shown(&self, project: &Project) -> Result<(String, String), String> {
        let found = match self {
            Matter::Concept(found) => found,
            Matter::Gone(Gone { accepted: Ok(accepted), .. }) => {
                return Ok((
                    format!("You accepted it on {}, and its entry is gone since.\n", accepted.on),
                    String::new(),
                ));
            }
            Matter::Gone(Gone { file, accepted: Err(reason), .. }) => {
                let shown =
                    format!("{file} does not read: {reason}.\nNo concept bears its name, and it accepts nothing.\n");
                return Ok((shown, String::new()));
            }
        };
        acceptable(project, found)?;
        let (standing, item) = (found.standing(), &found.item);
        let (mut shown, mut warned) = claims(project, found)?;
        shown.push_str(&match &standing {
            Standing::Accepted => "It stands as you last accepted it.\n".into(),
            Standing::Never if found.accepted.is_some() => "The record of your acceptance does not read.\n".into(),
            Standing::Never => "You have not accepted it yet.\n".into(),
            Standing::Changed { since, files } => {
                let gone = files.iter().filter(|file| !item.files.contains_key(*file));
                let gone: String = gone.map(|file| format!("{file} is no longer there.\n")).collect();
                format!("It changed since you accepted it on {since}: {}.\n{gone}", files.join(", "))
            }
        });
        if let Some((id, _)) = question_answered::open_about(project, found).next() {
            let open = format!(
                "A question about it is open, {id}: answer it first, since your answer may change this text.\n"
            );
            shown.push_str(&open);
            warned.push_str(&open);
        }
        let proposed = item.proposal.keys().map(|file| acceptance::proposal_of(file)).collect::<Vec<_>>().join(", ");
        shown.push_str(&match (item.proposal.is_empty(), standing == Standing::Accepted) {
            (true, _) => "This is its whole text.\n".to_owned(),
            (false, true) => format!("A proposal waits, {proposed}: these are the lines that it changes.\n"),
            (false, false) => format!("A proposal waits, {proposed}: this is the whole text with it.\n"),
        });
        Ok((shown + &text(found), warned))
    }
}

/// The text that the owner accepts: the lines that a proposal changes over files that stand as they last accepted
/// them, else each file whole. A line that stays may belong elsewhere once another one goes or comes above it,
/// such as a heading: the whole text then follows the lines.
fn text(found: &Found) -> String {
    let item = &found.item;
    let texts: Vec<(String, String)> = if found.standing() == Standing::Accepted {
        let changes = |(file, text): (&String, &String)| {
            let before = item.files.get(file).map(String::as_str).unwrap_or_default();
            let of_entry = file == concept::FILE;
            let changes = acceptance::changes(before, text, if of_entry { concept::heads } else { claim::heads });
            let divides = if of_entry { concept::divides } else { claim::divides };
            let changed = |line: &String| line.strip_prefix("- ").or(line.strip_prefix("+ ")).is_some_and(divides);
            let mut shown: String = changes.iter().map(|line| terminal::escaped(line) + "\n").collect();
            if changes.is_empty() {
                shown = "(no line changes)".into();
            } else if !before.is_empty() && changes.iter().any(changed) {
                shown.push_str(&format!("\nThese lines may change what others belong to. The whole text:\n\n{text}"));
            }
            (file.clone(), shown)
        };
        item.proposal.iter().map(changes).collect()
    } else {
        item.as_proposed().into_iter().collect()
    };
    // Each line and each text is escaped before an end of line follows it, which would hide a carriage return.
    let shown = |text: &str| terminal::escaped(text).trim_end_matches('\n').to_owned();
    // Where the claims alone change, they are all that the owner has to judge.
    let entry = texts.iter().any(|(file, _)| file == concept::FILE);
    let heading = |file: &str| if entry && file == claim::FILE { ", for the solver: you need not read it" } else { "" };
    texts.into_iter().map(|(file, text)| format!("\n---- {file}{}\n{}\n", heading(&file), shown(&text))).collect()
}

/// Whether the claims of a concept hold, as they would be accepted, and how many of its sentences they quote, or what the
/// check finds of them; then the first of these lines again, unless they hold. Claims that do not read are refused, with
/// the reason.
fn claims(project: &Project, found: &Found) -> Result<(String, String), String> {
    if found.claims.is_none() {
        return Ok(("It has no claims.\n".into(), String::new()));
    }
    let checked = Checked::of_claims(project, found);
    let findings: String = checked.findings.iter().map(|finding| format!("{finding}\n")).collect();
    let broken = checked.claimed.iter().filter(|event| event.what == What::ClaimBroken);
    let broken = broken.filter_map(|event| event.name.as_deref()).collect::<Vec<_>>().join(", ");
    let holds = match checked.status() {
        1 if checked.claims == NOT_CHECKED => return Err(format!("its claims do not read.\n{}", findings.trim_end())),
        // A claim that finds nothing may lack scope alone, so that this is no more than likely.
        _ if !broken.is_empty() => format!("its sentences may not all hold together ({broken})"),
        0 => "its claims hold".into(),
        3 => "nobody knows whether its sentences hold together".into(),
        _ => "something else is wrong with its claims".into(),
    };
    let holds =
        format!("{}, {holds}", if found.item.proposal.is_empty() { "As it stands" } else { "With the proposal" });
    let (warned, more) = match (checked.status(), broken.is_empty()) {
        // Not how many checks passed, which would sound as if the whole text had been tried.
        (0, true) => {
            (String::new(), format!("no case was found against them. They quote {} of its sentences", checked.quoted))
        }
        (_, true) => (format!("{holds}.\n"), checked.claims),
        (_, false) => (format!("{holds}. The lines above the text say more.\n"), checked.claims),
    };
    Ok((format!("{holds}: {more}.\n{findings}"), warned))
}

impl Changed {
    /// Does what the owner said of one matter.
    fn said(&mut self, project: &Project, matter: Matter, said: Said) -> Result<(), String> {
        match (said, matter) {
            (Said::Yes(words), Matter::Concept(found)) => self.accept(project, found, words)?,
            (Said::Yes(_), Matter::Gone(gone)) => self.end(project, gone)?,
            (Said::No(reason), Matter::Concept(found)) => self.decline(project, found, reason.as_deref())?,
            (Said::No(_), Matter::Gone(_)) => terminal::show("There is no proposal to decline: it still awaits you.\n"),
            (Said::Nothing, _) => terminal::show("Neither yes nor no: nothing changed, and it still awaits you.\n"),
        }
        Ok(())
    }

    /// Accepts a concept as it was shown: each proposal takes the place of its file, then the digests are
    /// recorded, so that an interruption leaves it awaiting the owner. The files accepted are kept with
    /// their record, which says nothing without them.
    fn accept(&mut self, project: &Project, found: &Found, words: Option<String>) -> Result<(), String> {
        let Ok(entry) = &found.entry else { return Err(format!("{} does not read", found.file)) };
        let within = |file: &str| format!("{}/{file}", found.folder);
        for (file, text) in &found.item.proposal {
            project.write(&within(file), text)?;
        }
        let (record, former) = (acceptance::path(&entry.name), acceptance::path(&found.name));
        project.write(&record, &found.item.accept(&entry.name, today(), words.clone()).text())?;
        // From here on the concept is accepted, and the line for git holds it whatever fails below.
        self.accepted.push(entry.name.clone());
        let accepted = recorded::event(What::EntryAccepted);
        recorded::record(&project.root, Event { concept: Some(entry.name.clone()), said: words, ..accepted });
        self.written.extend(found.item.as_proposed().keys().map(|file| within(file)));
        self.written.insert(record.clone());
        if let Standing::Changed { files, .. } = found.standing() {
            let gone = files.iter().filter(|file| !found.item.files.contains_key(*file));
            self.removed.extend(gone.map(|file| within(file)));
        }
        if former != record && found.accepted.is_some() {
            project.remove(&former)?;
            self.removed.insert(former);
        }
        self.remove_proposal(project, found)?;
        self.written.extend(question_answered::follow(project, found)?);
        terminal::show(&format!("Accepted: {}.\n", entry.name));
        self.followed(project)
    }

    /// Ends the acceptance of a concept whose entry is gone, or removes a record that does not read, which accepts
    /// nothing.
    fn end(&mut self, project: &Project, gone: &Gone) -> Result<(), String> {
        project.remove(&gone.file)?;
        self.removed.insert(gone.file.clone());
        if gone.accepted.is_ok() {
            self.accepted.push(format!("that {} is gone", gone.name));
            terminal::show(&format!("Ended: the acceptance of {}.\n", gone.name));
        } else {
            self.unread += 1;
            terminal::show(&format!("Removed: {}.\n", gone.file));
        }
        self.followed(project)
    }

    /// Declines a proposal, which is removed; where none waits, nothing changes. The reason is printed back, and
    /// no file of the project keeps it: the journal does.
    fn decline(&mut self, project: &Project, found: &Found, reason: Option<&str>) -> Result<(), String> {
        let name = &found.name;
        let still = if found.standing() == Standing::Accepted {
            "it stands as you last accepted it"
        } else if found.item.files.is_empty() {
            "it has no entry"
        } else {
            "its text still awaits you"
        };
        if found.item.proposal.is_empty() {
            terminal::show(&format!("{name} has no proposal to decline: nothing changed, and {still}.\n"));
            return Ok(());
        }
        self.remove_proposal(project, found)?;
        self.declined.push(name.clone());
        let (concept, said) = (Some(name.clone()), reason.map(str::to_owned));
        recorded::record(&project.root, Event { concept, said, ..recorded::event(What::EntryDeclined) });
        let reason = reason.map(|reason| format!(" Your reason: {reason}")).unwrap_or_default();
        terminal::show(&format!("Declined: the proposal of {name} is removed, and {still}.{reason}\n"));
        // The page names a concept that is only proposed.
        if found.written.is_none() { self.followed(project) } else { Ok(()) }
    }

    fn remove_proposal(&mut self, project: &Project, found: &Found) -> Result<(), String> {
        let proposal = |file: &String| format!("{}/{}", found.folder, acceptance::proposal_of(file));
        let proposals: Vec<String> = found.item.proposal.keys().map(proposal).collect();
        proposals.iter().try_for_each(|proposal| project.remove(proposal))?;
        self.removed.extend(proposals);
        Ok(())
    }

    /// Writes again what is made from the entries, as the owner's word leaves the project: the page, the folders'
    /// files, the walls' configuration. That word stands even where nothing can be written, such as while another
    /// entry does not read.
    fn followed(&mut self, project: &Project) -> Result<(), String> {
        let project = Project::read(&project.root)?;
        let named = |found: &Found| {
            let (entry, proposal) = (found.item.files.keys().cloned(), found.item.proposal.keys());
            let proposed = proposal.filter(|_| found.written.is_none()).map(|file| acceptance::proposal_of(file));
            let files = entry.chain(proposed).map(|file| (format!("{}/{file}", found.folder), found.name.clone()));
            files.collect::<Vec<_>>()
        };
        match entry_revised::write(&project) {
            Ok(files) => {
                if !files.is_empty() {
                    self.named = project.concepts.iter().flat_map(named).collect();
                }
                self.written.extend(files);
            }
            Err(Stop::Refused(reason)) => {
                terminal::show(&format!("The page and the walls stay as they were, {reason}\n"));
            }
            Err(Stop::Unable(reason)) => return Err(reason),
        }
        Ok(())
    }
}

/// A line for each other worktree of the repository in which something awaits the owner, with the command
/// that they run there.
fn elsewhere(project: &Project) -> String {
    let waiting = kept_in_git::worktrees(&project.root).into_iter().filter_map(|root| {
        // Neither a bare repository nor a worktree without settings holds a project to read.
        let other = Project::read(&root).ok()?;
        let awaits = |matter: &&Matter| !matches!(matter, Matter::Concept(found) if !found.awaits());
        let names: Vec<&str> = waiting(&other).iter().filter(awaits).map(Matter::name).collect();
        let command = terminal::command(&root, "accept");
        (!names.is_empty()).then(|| format!("In another worktree, {} awaits you: `{command}`\n", names.join(", ")))
    });
    waiting.collect()
}
