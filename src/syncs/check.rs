// SPDX-License-Identifier: EUPL-1.2
//! `four-loops check`: all that is wrong with a project's concepts, as `docs/reference/commands.md` says
//! it. It writes nothing in the project's tree.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use super::claim_broken;
use super::command_line::Stop;
use super::entry_revised::{self, OutOfStep};
use super::kept_in_git::ignores;
use super::project::{Found, Gone, Project, SETTINGS};
use super::question_answered::{self, Left};
use super::{recorded, terminal};
use crate::acceptance::{self, Standing};
use crate::claim::{self, Failure};
use crate::journal::{Event, What};
use crate::page;
use crate::question::Question;
use crate::shared::file;
use crate::shared::source::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The check fails until it is mended.
    Error,
    /// The owner has something to say, which fails nothing.
    Awaiting,
    /// Something to know, which fails nothing.
    Note,
}

/// One line of the check. The message names the file, with its line when it has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub level: Level,
    /// The part of the project that it is about: `entry`, `acceptance`, `page`, `wall`, `claim` or `question`.
    pub area: &'static str,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let level = match self.level {
            Level::Error => "error",
            Level::Awaiting => "awaiting the owner",
            Level::Note => "note",
        };
        write!(f, "{level}: {}: {}", self.area, self.message)
    }
}

/// What stands in the line on the claims when Alloy gave no verdict at all.
pub const NOT_CHECKED: &str = "not checked";

/// What follows it in the output of a check, whose reader may take a claim for something that the code is held to.
const NOT_KNOWN: &str = ": whether the sentences of each text hold together is not known";

/// What a check gives. Shown, it is the findings, the line on the claims, that on the walls, then the verdict.
#[derive(Debug, Default)]
pub struct Checked {
    pub findings: Vec<Finding>,
    /// The line on the claims, without its `claims: `.
    pub claims: String,
    /// The number of sentences of the entries that a `check` of their claims quotes, whole or in part.
    pub quoted: usize,
    /// The line on the walls, without its `walls: `.
    pub walls: String,
    /// The number of concepts of which some claim has no verdict.
    pub undecided: usize,
    /// The commands by which the owner answers what awaits them, in the order in which to run them. The first is
    /// whole; the other runs where it left them.
    pub commands: Vec<String>,
    /// That each claim with a verdict breaks, or that it holds: the journal is to say so, if that is a change.
    pub claimed: Vec<Event>,
    /// The same for each import that crosses a wall; none when the imports were not read.
    pub crossings: Option<Vec<Event>>,
}

impl Checked {
    /// Checks a project; `fresh` asks Alloy again what the cache knows.
    pub fn of(project: &Project, fresh: bool) -> Checked {
        let mut checked = Checked::default();
        checked.entries(project);
        checked.acceptances(project);
        checked.page(project);
        checked.walls(project);
        let of_concepts = project.concepts.iter().filter_map(|found| Some((Some(found), found.claims.clone()?)));
        checked.claims(project, of_concepts.chain(project.ties.iter().map(|ties| (None, ties.clone()))), fresh);
        checked.questions(project);
        checked.answered_by(project);
        checked
    }

    /// Checks the claims of one concept alone, as proposed.
    pub fn of_claims(project: &Project, found: &Found) -> Checked {
        let mut checked = Checked::default();
        checked.claims(project, found.claims.iter().map(|claims| (Some(found), claims.clone())), false);
        checked
    }

    /// The exit status: 1 for an error, else 3 for a claim without a verdict, else 0.
    pub fn status(&self) -> u8 {
        match (self.errors(), self.undecided) {
            (0, 0) => 0,
            (0, _) => 3,
            _ => 1,
        }
    }

    fn errors(&self) -> usize {
        self.findings.iter().filter(|finding| finding.level == Level::Error).count()
    }

    fn found(&mut self, level: Level, area: &'static str, message: String) {
        let finding = Finding { level, area, message };
        if !self.findings.contains(&finding) {
            self.findings.push(finding);
        }
    }

    /// The problems of each entry, and the names that two concepts share, whatever their case.
    fn entries(&mut self, project: &Project) {
        let mut named: BTreeMap<String, &str> = BTreeMap::new();
        for found in &project.concepts {
            for problem in found.problems() {
                self.found(Level::Error, "entry", problem);
            }
            let Ok(entry) = &found.entry else { continue };
            let first = *named.entry(acceptance::key(&entry.name)).or_insert(&found.file);
            if first != found.file {
                let message = format!("{}: a second concept named {}: the first is {first}", found.file, entry.name);
                self.found(Level::Error, "entry", message);
            }
        }
    }

    /// How each concept stands against what the owner accepted.
    fn acceptances(&mut self, project: &Project) {
        for found in &project.concepts {
            if let Some(Err(reason)) = &found.accepted {
                let (file, key) = (acceptance::path(&found.name), acceptance::key(&found.name));
                let message = format!("{file} does not read: {reason}: `four-loops accept {key}` mends it");
                self.found(Level::Error, "acceptance", message);
            }
        }
        for found in project.concepts.iter().filter(|found| found.awaits()) {
            let (name, item) = (&found.name, &found.item);
            let within = |files: Vec<String>| {
                files.iter().map(|file| format!("{}/{file}", found.folder)).collect::<Vec<_>>().join(", ")
            };
            let message = match found.standing() {
                _ if !item.proposal.is_empty() => {
                    let files = item.proposal.keys().map(|file| acceptance::proposal_of(file)).collect();
                    format!("{name} has a proposal: {}", within(files))
                }
                Standing::Changed { since, files } => format!("{name} changed since {since}: {}", within(files)),
                _ if found.accepted.is_some() => format!("{name} is to be accepted again: its record does not read"),
                _ => format!("{name} was never accepted"),
            };
            self.found(Level::Awaiting, "acceptance", message);
        }
        for Gone { name, file, accepted } in &project.gone {
            let (level, message) = match accepted {
                Ok(accepted) => (Level::Awaiting, format!("{name} is gone, accepted on {}", accepted.on)),
                Err(reason) => {
                    // The name of a file that four-loops did not write may hold anything.
                    let removes = format!("`four-loops accept {}` removes it", terminal::word(name));
                    (Level::Error, format!("{file} does not read: {reason}: {removes}"))
                }
            };
            self.found(level, "acceptance", message);
        }
    }

    /// The page and the folders' files that are not what the entries give, and a page that is left in another file.
    fn page(&mut self, project: &Project) {
        match entry_revised::is_left_behind(project) {
            Ok(false) => {}
            Ok(true) => {
                let message = format!(
                    "{} still holds a page, while {SETTINGS} names {} for it: take out all that stands from one marker \
                     to the other, which agents go on reading",
                    page::HOST,
                    project.settings.page
                );
                self.found(Level::Error, "page", message);
            }
            Err(reason) => self.found(Level::Error, "page", reason),
        }
        let files = match entry_revised::pages(project) {
            Ok(files) => files,
            Err(Stop::Refused(reason) | Stop::Unable(reason)) => return self.found(Level::Error, "page", reason),
        };
        let (waiting, stale): (Vec<_>, Vec<_>) = files.into_iter().partition(|file| file.awaits);
        // The owner's `accept` writes them all, and so does `four-loops page`: it is said once.
        if let Some(OutOfStep { file, .. }) = waiting.first() {
            let kept = if ignores(&project.root, file) { "" } else { " and commit what it writes" };
            let message = format!(
                "{file} is out of step with an entry that awaits the owner, whose `accept` writes it again. For a new \
                 concept, run `four-loops page` now{kept}, so that other agents find it"
            );
            self.found(Level::Note, "page", message);
        }
        for OutOfStep { file, .. } in stale {
            self.found(Level::Error, "page", out_of_step(project, &file));
        }
        let answers = page::who_answers(&project.settings.concepts);
        if project.settings.walls.is_none() && !project.root.join(&answers).is_file() {
            let message =
                format!("{answers} is missing, where the page sends agents to know who answers for the words");
            self.found(Level::Note, "page", message);
        }
    }

    /// The imports that cross a wall, the code that is beside its folder, and the walls' configuration.
    fn walls(&mut self, project: &Project) {
        let read = || -> Result<_, String> {
            let Some(walls) = project.walls()? else { return Ok(None) };
            // A source in Clojure says itself which namespace it is, wherever it lies.
            let is_clojure = |file: &Path| Language::of(file) == Some(Language::Clojure);
            let sources = project.sources(walls.sources(), |file| project.settings.reads(file) || is_clojure(file))?;
            let texts = || sources.iter().map(|(file, text)| (file.as_path(), text.as_str()));
            let walls = walls.knowing(texts());
            let verified = walls.verify(texts().filter(|(file, _)| project.settings.reads(file)));
            Ok(Some((verified, entry_revised::configuration(project, &walls)?)))
        };
        let (verified, configuration) = match read() {
            Ok(Some(verified)) => verified,
            Ok(None) => {
                self.walls = format!("none, since {SETTINGS} names no folder for them");
                return;
            }
            Err(reason) => {
                self.found(Level::Error, "wall", reason);
                self.walls = "not read".into();
                return;
            }
        };
        if configuration.is_some() {
            // Another tool reads it, on a server: this check applies the walls by itself.
            let file = crate::wall::CONFIGURATION;
            let message = file::unlinked(&project.root, file).err().unwrap_or_else(|| out_of_step(project, file));
            self.found(Level::Note, "wall", message);
        }
        self.walls = verified.to_string();
        for line in verified.said {
            self.found(Level::Error, "wall", line);
        }
        for crossing in &verified.crossings {
            let (file, line, name) = (Some(crossing.file.clone()), Some(crossing.line), Some(crossing.path.clone()));
            let of = |found: &&Found| crossing.concept() == Some(Path::new(&found.folder));
            let concept = project.concepts.iter().find(of).map(|found| found.name.clone());
            let crossed = Event { file, line, name, concept, ..recorded::event(What::WallCrossed) };
            self.crossings.get_or_insert_default().push(crossed);
        }
        self.crossings.get_or_insert_default();
        for note in verified.notes {
            self.found(Level::Note, "wall", note);
        }
    }

    /// The questions that are open, and the answers from which something is still to follow.
    fn questions(&mut self, project: &Project) {
        for (id, question) in &project.questions {
            let question = match question {
                Ok(question) => question,
                Err(reason) => {
                    let message = format!("{} does not read: {reason}", crate::question::path(id));
                    self.found(Level::Error, "question", message);
                    continue;
                }
            };
            match question_answered::left(project, question) {
                Left::Nothing => {}
                Left::Owner(reason) => {
                    self.found(Level::Awaiting, "question", format!("{id}{reason}"));
                }
                Left::Sentence(sentence) => {
                    let message = format!(
                        "{id} was answered, and no entry holds yet \"{sentence}\": write it in the proposal of \
                         an entry, with the claim that states it"
                    );
                    self.found(Level::Note, "question", message);
                }
            }
        }
    }

    /// The commands by which the owner answers what was found to await them: one for the first question and one for
    /// the acceptances. A question about a text that waits comes before them, since its answer may change that
    /// text; any other comes after.
    fn answered_by(&mut self, project: &Project) {
        let waiting = project.concepts.iter().filter(|found| found.awaits());
        let before = waiting.flat_map(|found| question_answered::open_about(project, found)).map(|(id, _)| id).min();
        let owed = |question: &Question| matches!(question_answered::left(project, question), Left::Owner(_));
        let mut questions = project.questions.iter();
        let first = questions.find(|(_, question)| question.as_ref().is_ok_and(owed)).map(|(id, _)| id.as_str());
        let question = before.or(first).map(|id| format!("question answer {id}"));
        let waits = |finding: &Finding| finding.level == Level::Awaiting && finding.area == "acceptance";
        let accept = self.findings.iter().any(waits).then(|| "accept".to_owned());
        let ordered = if before.is_some() { [question, accept] } else { [accept, question] };
        let mut arguments = ordered.into_iter().flatten();
        self.commands.extend(arguments.next().map(|first| terminal::command(&project.root, &first)));
        self.commands.extend(arguments.map(|then| format!("four-loops {then}")));
    }

    /// Each check of these files of claims that failed or has no verdict, and the line that counts them. Each comes with
    /// its concept, or with none when it is that of several.
    fn claims<'p>(
        &mut self,
        project: &Project,
        claimed: impl Iterator<Item = (Option<&'p Found>, claim::Item)>,
        fresh: bool,
    ) {
        let (concepts, items): (Vec<Option<&Found>>, Vec<claim::Item>) = claimed.unzip();
        if items.is_empty() {
            self.claims = "none".into();
            return;
        }
        let (mut passed, mut checks, mut milliseconds, mut solver, mut ran) = (0, 0, 0, None, false);
        let reports = claim::check(&items, &project.settings.claims, fresh);
        for ((found, item), report) in concepts.into_iter().zip(&items).zip(reports) {
            match report {
                Ok(report) => {
                    passed += self.verdicts(project, found, item, &report);
                    checks += report.verdicts.len();
                    milliseconds += report.milliseconds;
                    solver = Some(report.solver);
                    ran |= !report.cached;
                }
                Err(refused @ Failure::Refused(..)) => self.found(Level::Error, "claim", refused.to_string()),
                Err(Failure::Missing(reason)) => {
                    self.undecided += 1;
                    self.found(Level::Note, "claim", format!("undecided: {reason}"));
                }
                Err(failure) => {
                    self.undecided += 1;
                    self.found(Level::Note, "claim", format!("{}: undecided: {failure}", item.path));
                }
            }
        }
        self.claims = match solver.map(|solver| (solver, fresh, ran)) {
            // What Alloy ran with, for whoever asks it again to measure it.
            Some((solver, true, _)) => format!("{passed} of {checks} checks passed in {milliseconds} ms, {solver}"),
            Some((_, _, true)) => format!("{passed} of {checks} checks passed in {milliseconds} ms"),
            Some(_) => format!("{passed} of {checks} checks passed"),
            None => NOT_CHECKED.into(),
        };
    }

    /// The findings of one report of the claims; the number of its checks that passed.
    fn verdicts(
        &mut self,
        project: &Project,
        found: Option<&Found>,
        item: &claim::Item,
        report: &claim::Report,
    ) -> usize {
        for verdict in &report.verdicts {
            let place = verdict.line.map_or_else(|| item.path.clone(), |line| format!("{}:{line}", item.path));
            if let Some(claim) = &verdict.claim {
                self.sentence(project, found, &format!("{place}: {}", claim_broken::name(verdict)), claim);
            }
            let (level, said) = match verdict.outcome {
                claim::Outcome::Passed => continue,
                claim::Outcome::Failed if verdict.claim.is_some() => claim_broken::told(project, found, verdict),
                outcome => {
                    let level = if outcome == claim::Outcome::Failed { Level::Error } else { Level::Note };
                    (level, format!("{}: {}: {}", verdict.kind.word(), verdict.subject, verdict.detail))
                }
            };
            self.found(level, "claim", format!("{place}: {said}"));
        }
        let claims = report.verdicts.iter().filter(|verdict| verdict.claim.is_some()).map(claim_broken::name);
        let stated = BTreeSet::from_iter(claims).into_iter().filter_map(|name| claim_broken::verdict(report, &name));
        self.claimed.extend(stated.filter_map(|verdict| claim_broken::event(found, verdict)));
        let checks = report.verdicts.iter().filter_map(|verdict| verdict.claim.as_ref()).filter(|claim| claim.check);
        let quotations = checks.filter_map(|claim| claim.sentence.as_deref());
        let entry = found.and_then(|found| found.entry.as_ref().ok());
        self.quoted += entry.map_or(0, |entry| entry.quoted(quotations));
        for claim::Warning { line, column, message } in &report.warned {
            self.found(Level::Note, "claim", format!("{}:{line}:{column}: Alloy warns: {message}", item.path));
        }
        if let Some(warning) = &report.warning {
            self.found(Level::Note, "claim", warning.clone());
        }
        self.undecided += usize::from(report.undecided());
        report.verdicts.iter().filter(|verdict| verdict.outcome == claim::Outcome::Passed).count()
    }

    /// Holds a claim, named by its place, to the entry as proposed, where the sentence that it quotes must stand; one that
    /// several concepts keep, to the entry of any. A sentence that only a proposal changes fails nothing: the claims are
    /// to follow it.
    fn sentence(&mut self, project: &Project, found: Option<&Found>, claimed: &str, claim: &claim::Claim) {
        let among = found.map_or_else(|| project.concepts.iter().collect(), |found| vec![found]);
        let entries: Result<Vec<_>, _> = among.iter().map(|found| found.entry.as_ref()).collect();
        let Ok(entries) = entries else { return };
        let Some(sentence) = &claim.sentence else {
            if claim.check {
                let message =
                    format!("{claimed} quotes no sentence: quote, in the comment above it, the one that it states");
                self.found(Level::Note, "claim", message);
            }
            return;
        };
        if entries.iter().any(|entry| entry.holds(sentence)) {
            return;
        }
        let stood = among.iter().find(|found| matches!(&found.written, Some(Ok(entry)) if entry.holds(sentence)));
        let (level, why) = match (stood, found) {
            (Some(stood), _) => {
                let claims = found.map_or(claim::TIES.into(), |_| acceptance::proposal_of(claim::FILE));
                (Level::Note, format!("which {} changes: state the new sentence in {claims}", stood.file))
            }
            (None, Some(found)) => {
                let drifted = "does not hold: the claims and the entry have drifted apart";
                (Level::Error, format!("which {} {drifted}", found.file))
            }
            (None, None) => {
                (Level::Error, "which no entry holds: the claims and the entries have drifted apart".into())
            }
        };
        self.found(level, "claim", format!("{claimed} states \"{sentence}\", {why}"));
    }
}

/// What is said of a file that is not what the entries give, and that `four-loops page` mends.
fn out_of_step(project: &Project, file: &str) -> String {
    let kept = if ignores(&project.root, file) { "" } else { ", then commit what it writes" };
    format!("{file} is out of step with the entries: run `four-loops page`{kept}")
}

impl fmt::Display for Checked {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for finding in &self.findings {
            writeln!(f, "{finding}")?;
        }
        let unknown = if self.claims == NOT_CHECKED { NOT_KNOWN } else { "" };
        writeln!(f, "claims: {}{unknown}\nwalls: {}", self.claims, self.walls)?;
        let counted = |count: usize, one: &str| format!("{count} {one}{}", if count == 1 { "" } else { "s" });
        let undecided = format!("the claims of {} have no verdict", counted(self.undecided, "concept"));
        match (self.errors(), self.undecided) {
            (0, 0) if self.commands.is_empty() => write!(f, "passed; nothing awaits the owner"),
            (0, 0) => write!(f, "passed"),
            (0, _) => write!(f, "undecided: {undecided}"),
            (errors, 0) => write!(f, "failed: {}", counted(errors, "error")),
            (errors, _) => write!(f, "failed: {}; {undecided}", counted(errors, "error")),
        }?;
        if !self.commands.is_empty() {
            // A claim that breaks awaits the owner by its question.
            let asks = |finding: &&Finding| finding.level == Level::Awaiting && finding.area != "claim";
            let count = self.findings.iter().filter(asks).count();
            let s = if count == 1 { "s" } else { "" };
            write!(f, "; {count} await{s} the owner: `{}`", self.commands.join("`, then `"))?;
        }
        writeln!(f)
    }
}
