//! The owner accepts an entry and its claims, or declines a proposal, at a terminal: they are shown exactly
//! what they accept, and what they were shown is what is written. What else follows from an acceptance is
//! `after`.

use std::collections::BTreeSet;
use std::path::Path;

use super::check::{Checked, NOT_CHECKED};
use super::command_line::Stop;
use super::project::{Found, Gone, Project, git};
use super::{entry_revised, question_answered, recorded, terminal};
use crate::acceptance::{self, Said, Standing};
use crate::journal::{Event, What};
use crate::shared::day::today;
use crate::shared::path;
use crate::{claim, concept};

/// Writes again what is made from the entries that the owner accepted: the page, the folders' files, the walls'
/// configuration. It is called after each acceptance, one that ends included, and once a concept that was only
/// proposed is declined, with the project read again.
/// It gives the files that it changed, which the line for git then keeps too. An acceptance stands even where
/// nothing can be written, such as while another entry does not read.
pub fn after(project: &Project) -> Result<entry_revised::Mended, String> {
    match entry_revised::write(project) {
        Ok(mended) => Ok(mended),
        Err(Stop::Unable(reason)) => Err(reason),
        Err(Stop::Refused(reason)) => {
            terminal::show(&format!("The page and the walls stay as they were, {reason}\n"));
            Ok(entry_revised::Mended::default())
        }
    }
}

/// Something of which the owner has a word to say.
#[derive(Clone, Copy)]
enum Matter<'p> {
    Concept(&'p Found),
    Gone(&'p Gone),
}

/// What a command changed, for the line that keeps it in git.
#[derive(Default)]
struct Changed {
    /// What the owner accepted and declined, for the message of the commit: names, or `that Run is gone`.
    accepted: Vec<String>,
    declined: Vec<String>,
    /// The files that git is to keep and those that are gone, from the root.
    written: BTreeSet<String>,
    removed: BTreeSet<String>,
}

/// Goes through all that awaits the owner, or one concept, and takes their word on each. The status is 1
/// when something could not be put to them, or changed while they read. The project is read again for each
/// concept, which an answer before it may have changed, and once more when the owner answered.
pub fn accept(project: &Project, named: Option<&str>) -> Result<u8, Stop> {
    attended(project)?;
    let mut places: Vec<String> = waiting(project).iter().map(|matter| matter.place().to_owned()).collect();
    if let Some(name) = named {
        let place = matter(project, name)?.place();
        places.retain(|waiting| waiting == place);
    }
    if places.is_empty() {
        terminal::show(&format!("Nothing awaits you here.\n{}", elsewhere(project)));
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
                Ok(shown) => terminal::show(&format!("{shown}\n{}\n", matter.answers())),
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
    match matter(project, named)? {
        Matter::Concept(found) => changed.declined(project, found, None)?,
        Matter::Gone(_) => terminal::show("There is no proposal to decline: it still awaits you.\n"),
    }
    changed.kept(&project.root);
    Ok(0)
}

fn attended(project: &Project) -> Result<(), Stop> {
    let command = terminal::command(&project.root, "accept");
    terminal::attended(&format!("only the owner accepts or declines, at a terminal: ask them to run `{command}`"))
}

/// All that awaits the owner: the concepts that are gone, whose names are free once the owner ends their
/// acceptance, then the others.
fn waiting(project: &Project) -> Vec<Matter<'_>> {
    let concepts = project.concepts.iter().filter(|found| found.awaits()).map(Matter::Concept);
    project.gone.iter().map(Matter::Gone).chain(concepts).collect()
}

/// The concept that is gone under this name, or the one of this name or of this folder, in any case.
fn matter<'p>(project: &'p Project, named: &str) -> Result<Matter<'p>, Stop> {
    let record = acceptance::path(&acceptance::key(named));
    let gone = project.gone.iter().find(|gone| record == gone.file).map(Matter::Gone);
    gone.map_or_else(|| project.concept(named).map(Matter::Concept), Ok)
}

/// Refuses, with the reason, a concept that cannot be put to the owner: its entry has problems, or it would take
/// the name of another, or of one that is gone and whose acceptance the owner did not end.
fn acceptable(project: &Project, found: &Found) -> Result<(), String> {
    let Ok(entry) = &found.concept.entry else {
        return Err(format!("it does not read.\n{}", found.problems().join("\n")));
    };
    let key = acceptance::key(&entry.name);
    if project.gone.iter().any(|gone| gone.file == acceptance::path(&key)) {
        return Err(format!(
            "{} is the name of a concept that is gone. End its acceptance first: `four-loops accept {key}`.",
            entry.name
        ));
    }
    let others = project.concepts.iter().filter(|other| other.concept.folder != found.concept.folder);
    let mut bearers = others.filter(|other| acceptance::key(&other.item.name) == key);
    bearers.next().map_or(Ok(()), |other| {
        Err(format!("{} is already the name of the concept in {}/.", entry.name, other.concept.folder))
    })
}

impl<'p> Matter<'p> {
    /// What tells one from another: its folder, or its record.
    fn place(&self) -> &'p str {
        match self {
            Matter::Concept(found) => &found.concept.folder,
            Matter::Gone(gone) => &gone.file,
        }
    }

    fn name(&self) -> &'p str {
        match self {
            Matter::Concept(found) => &found.item.name,
            Matter::Gone(gone) => &gone.name,
        }
    }

    fn title(&self) -> String {
        match self {
            Matter::Concept(found) => format!("{}, in {}/", found.item.name, found.concept.folder),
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
            Matter::Gone(_) => "`yes` ends its acceptance. Anything else changes nothing.",
        }
    }

    /// Whether what was shown to the owner is still what the files hold, and theirs to accept.
    fn stands(&self, now: &Project) -> bool {
        match self {
            Matter::Concept(found) => {
                let mut concepts = now.concepts.iter().filter(|other| other.concept.folder == found.concept.folder);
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
    /// changes. An error says why the concept cannot be put to them.
    fn shown(&self, project: &Project) -> Result<String, String> {
        let found = match self {
            Matter::Concept(found) => found,
            Matter::Gone(Gone { accepted: Ok(accepted), .. }) => {
                return Ok(format!("You accepted it on {}, and its entry is gone since.\n", accepted.on));
            }
            Matter::Gone(Gone { file, .. }) => {
                return Ok(format!(
                    "{file} does not read, and no entry bears this name: to end the acceptance removes it.\n"
                ));
            }
        };
        acceptable(project, found)?;
        let (standing, item) = (found.standing(), &found.item);
        let mut shown = claims(project, found)?;
        shown.push_str(&match &standing {
            Standing::Accepted => "It stands as you last accepted it.\n".into(),
            Standing::Never => "You have not accepted it yet.\n".into(),
            Standing::Gone { since } => format!("You accepted it on {since}, and its entry was gone since.\n"),
            Standing::Changed { since, files } => {
                let gone = files.iter().filter(|file| !item.files.contains_key(*file));
                let gone: String = gone.map(|file| format!("{file} is no longer there.\n")).collect();
                format!("It changed since you accepted it on {since}: {}.\n{gone}", files.join(", "))
            }
        });
        if let Some(id) = question_answered::open_about(project, found) {
            shown.push_str(&format!(
                "A question about it is open, {id}: answer it first, since your answer may change this text.\n"
            ));
        }
        let proposed = item.proposal.keys().map(|file| acceptance::proposal_of(file)).collect::<Vec<_>>().join(", ");
        shown.push_str(&match (item.proposal.is_empty(), standing == Standing::Accepted) {
            (true, _) => "This is its whole text.\n".to_owned(),
            (false, true) => format!("A proposal waits, {proposed}: these are the lines that it changes.\n"),
            (false, false) => format!("A proposal waits, {proposed}: this is the whole text with it.\n"),
        });
        Ok(shown + &text(found))
    }
}

/// The text that the owner accepts: the lines that a proposal changes over files that stand as they last accepted
/// them, else each file whole. A line that stays may belong elsewhere once another one goes or comes above it,
/// such as a heading: the whole text then follows the lines.
fn text(found: &Found) -> String {
    let item = &found.item;
    let entry = |line: &str| line.starts_with('#');
    let claims = |line: &str| line.starts_with(|c: char| !c.is_whitespace());
    let texts: Vec<(String, String)> = if found.standing() == Standing::Accepted {
        let changes = |(file, text): (&String, &String)| {
            let before = item.files.get(file).map(String::as_str).unwrap_or_default();
            let of_entry = file == concept::FILE;
            let changes = acceptance::changes(before, text, if of_entry { entry } else { claims });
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
    texts.into_iter().map(|(file, text)| format!("\n---- {file}\n{}\n", shown(&text))).collect()
}

/// Whether the claims of a concept hold, as they would be accepted, with what the check finds of them. Claims that
/// do not read are refused, with the reason.
fn claims(project: &Project, found: &Found) -> Result<String, String> {
    if found.claims.is_none() {
        return Ok("It has no claims.\n".into());
    }
    let checked = Checked::of_claims(project, found);
    let findings: String = checked.findings.iter().map(|finding| format!("{finding}\n")).collect();
    let holds = match checked.status() {
        1 if checked.claims == NOT_CHECKED => return Err(format!("its claims do not read.\n{}", findings.trim_end())),
        _ if !checked.broken.is_empty() => format!("Its claims do not all hold ({})", checked.broken.join(", ")),
        0 => "Its claims hold".into(),
        3 => "Nobody knows whether its claims hold".into(),
        _ => "Something else is wrong with its claims".into(),
    };
    Ok(format!("{holds}: {}.\n{findings}", checked.claims))
}

impl Changed {
    /// Does what the owner said of one matter.
    fn said(&mut self, project: &Project, matter: Matter, said: Said) -> Result<(), String> {
        match (said, matter) {
            (Said::Yes(words), Matter::Concept(found)) => self.accepted(project, found, words)?,
            (Said::Yes(_), Matter::Gone(gone)) => self.ended(project, gone)?,
            (Said::No(reason), Matter::Concept(found)) => self.declined(project, found, reason.as_deref())?,
            (Said::No(_), Matter::Gone(_)) => terminal::show("There is no proposal to decline: it still awaits you.\n"),
            (Said::Nothing, _) => terminal::show("Neither yes nor no: nothing changed, and it still awaits you.\n"),
        }
        Ok(())
    }

    /// Accepts a concept as it was shown: each proposal takes the place of its file, then the digests are
    /// recorded, so that an interruption leaves it awaiting the owner. The files accepted are kept with
    /// their record, which says nothing without them.
    fn accepted(&mut self, project: &Project, found: &Found, words: Option<String>) -> Result<(), String> {
        let Ok(entry) = &found.concept.entry else { return Err(format!("{} does not read", found.file)) };
        let within = |file: &str| format!("{}/{file}", found.concept.folder);
        for (file, text) in &found.item.proposal {
            project.write(&within(file), text)?;
        }
        let (record, former) = (acceptance::path(&entry.name), acceptance::path(&found.item.name));
        project.write(&record, &found.item.accept(&entry.name, today(), words.clone()).text())?;
        // From here on the concept is accepted, and the line for git holds it whatever fails below, the journal
        // included.
        self.accepted.push(entry.name.clone());
        let accepted = recorded::event(What::EntryAccepted);
        recorded::record(&project.root, Event { concept: Some(entry.name.clone()), said: words, ..accepted }).ok();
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

    /// Ends the acceptance of a concept whose entry is gone.
    fn ended(&mut self, project: &Project, gone: &Gone) -> Result<(), String> {
        project.remove(&gone.file)?;
        self.removed.insert(gone.file.clone());
        self.accepted.push(format!("that {} is gone", gone.name));
        terminal::show(&format!("Ended: the acceptance of {}.\n", gone.name));
        self.followed(project)
    }

    /// Declines a proposal, which is removed; where none waits, nothing changes. The reason is printed back, and
    /// no file of the project keeps it: the journal does.
    fn declined(&mut self, project: &Project, found: &Found, reason: Option<&str>) -> Result<(), String> {
        let name = &found.item.name;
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
        // The proposal is gone, whether the journal can say so or not.
        recorded::record(&project.root, Event { concept, said, ..recorded::event(What::EntryDeclined) }).ok();
        let reason = reason.map(|reason| format!(" Your reason: {reason}")).unwrap_or_default();
        terminal::show(&format!("Declined: the proposal of {name} is removed, and {still}.{reason}\n"));
        // The page names a concept that is only proposed.
        if found.written.is_none() { self.followed(project) } else { Ok(()) }
    }

    fn remove_proposal(&mut self, project: &Project, found: &Found) -> Result<(), String> {
        let proposal = |file: &String| format!("{}/{}", found.concept.folder, acceptance::proposal_of(file));
        let proposals: Vec<String> = found.item.proposal.keys().map(proposal).collect();
        proposals.iter().try_for_each(|proposal| project.remove(proposal))?;
        self.removed.extend(proposals);
        Ok(())
    }

    /// Runs `after` on the project as the owner's word leaves it.
    fn followed(&mut self, project: &Project) -> Result<(), String> {
        let mended = after(&Project::read(&project.root)?)?;
        self.written.extend(mended.written);
        self.removed.extend(mended.removed);
        Ok(())
    }

    /// Prints the line that keeps in git what changed, and that alone, whatever else is staged. While a merge or
    /// a pick is under way, git takes no commit of some files alone, and in a rebase such a commit would take the
    /// place of the one that is replayed: the line then adds them to it. A removed file that git does not track is
    /// no path that it knows. Outside git there is no such line.
    fn kept(mut self, root: &Path) {
        // A round may write again a file that it removed: one concept took the name that another left.
        self.removed.retain(|file| !self.written.contains(file));
        let files = self.written.iter().chain(&self.removed).map(String::as_str);
        let asked: Vec<&str> = ["--literal-pathspecs", "ls-files", "-z", "--"].into_iter().chain(files).collect();
        let Some(tracked) = git(root, &asked) else { return };
        self.removed.retain(|file| tracked.split('\0').any(|tracked| tracked == file));
        let quoted =
            |files: &BTreeSet<String>| files.iter().map(|file| format!(" {}", terminal::quoted(file))).collect();
        let (written, removed): (String, String) = (quoted(&self.written), quoted(&self.removed));
        if written.is_empty() && removed.is_empty() {
            return;
        }
        let command = format!("git -C {}", terminal::quoted(&root.to_string_lossy()));
        let head = |head: &&str| git(root, &["rev-parse", "-q", "--verify", head]).is_some();
        // Git keeps a rebase under way in a folder, of one name or the other, and has neither of these heads then.
        let folder = |folder: &&str| {
            let place = git(root, &["rev-parse", "--git-path", folder]);
            place.is_some_and(|place| root.join(place.trim_end_matches('\n')).is_dir())
        };
        if ["MERGE_HEAD", "CHERRY_PICK_HEAD"].iter().any(head) || ["rebase-merge", "rebase-apply"].iter().any(folder) {
            terminal::show(
                "\nA merge, a rebase or a pick is under way. This line adds it there, and the commit that ends it \
                 keeps it.\nWhere git has none to make, as in a rebase stopped at `break`, you commit it yourself.\n\n",
            );
            terminal::show(&format!("{command} add --{written}{removed}\n"));
            return;
        }
        let add = if written.is_empty() { String::new() } else { format!("{command} add --{written} && ") };
        terminal::show("\nThis line keeps it in git, without which no other worktree has it:\n\n");
        terminal::show(&format!("{add}{command} commit{} --{written}{removed}\n", self.message()));
    }

    /// The message of the commit, as the arguments of `git commit`: what the owner did to one concept or, under a
    /// title that stays short, to several.
    fn message(&self) -> String {
        let acts = [("accept", &self.accepted), ("decline", &self.declined)];
        let acts: Vec<_> = acts.into_iter().filter(|(_, names)| !names.is_empty()).collect();
        let named: Vec<String> = acts.iter().map(|(verb, names)| format!("{verb} {}", names.join(", "))).collect();
        let counted: Vec<String> = acts.iter().map(|(verb, names)| format!("{verb} {}", names.len())).collect();
        let title = match (self.accepted.len() + self.declined.len(), counted.as_slice()) {
            (1, _) => None,
            (_, [counted]) => Some(format!("{counted} concepts")),
            (total, counted) => Some(format!("{} of {total} concepts", counted.join(" and "))),
        };
        let argument = |mut text: String| {
            text.replace_range(..1, &text[..1].to_uppercase());
            format!(" -m {}", terminal::quoted(&text))
        };
        title.into_iter().chain([named.join("; ")]).map(argument).collect()
    }
}

/// A line for each other worktree of the repository in which something awaits the owner, with the command
/// that they run there.
fn elsewhere(project: &Project) -> String {
    let place = git(&project.root, &["rev-parse", "--show-toplevel", "--show-prefix"]).unwrap_or_default();
    let mut lines = place.lines();
    let (here, prefix) = (lines.next().unwrap_or_default(), lines.next().unwrap_or_default());
    let listed = git(&project.root, &["worktree", "list", "--porcelain", "-z"]).unwrap_or_default();
    let roots = listed.split("\0\0").filter_map(|worktree| {
        let mut attributes = worktree.split('\0');
        let folder = attributes.next()?.strip_prefix("worktree ").filter(|folder| *folder != here)?;
        let prunable = attributes.any(|attribute| attribute.starts_with("prunable"));
        (!prunable).then(|| path::normalize(&Path::new(folder).join(prefix)))
    });
    let waiting = roots.filter_map(|root| {
        // Neither a bare repository nor a worktree without settings holds a project to read.
        let other = Project::read(&root).ok()?;
        let names: Vec<&str> = waiting(&other).iter().map(Matter::name).collect();
        let command = terminal::command(&root, "accept");
        (!names.is_empty()).then(|| format!("In another worktree, {} awaits you: `{command}`\n", names.join(", ")))
    });
    waiting.collect()
}
