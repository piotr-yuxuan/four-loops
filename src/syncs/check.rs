//! `four-loops check`: all that is wrong with a project's concepts, as `docs/reference/commands.md` says
//! it. It writes nothing in the project.

use std::collections::BTreeMap;
use std::fmt;

use super::entry_revised::{self, OutOfStep};
use super::project::{Found, Project};
use super::question_answered::{self, Left};
use super::terminal;
use crate::acceptance::{self, Standing};
use crate::claim::{self, Failure};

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

/// What a check gives. Shown, it is the findings, the line on the claims, that on the walls, then the verdict.
#[derive(Debug, Default)]
pub struct Checked {
    pub findings: Vec<Finding>,
    /// The line on the claims, without its `claims: `.
    pub claims: String,
    /// The line on the walls, without its `walls: `.
    pub walls: String,
    /// The number of concepts of which some claim has no verdict.
    pub undecided: usize,
    /// The whole command by which the owner answers what awaits them, when something does.
    pub command: Option<String>,
}

impl Checked {
    /// Checks a project; `fresh` asks Alloy again what the cache knows.
    pub fn of(project: &Project, fresh: bool) -> Checked {
        let mut checked = Checked::default();
        checked.entries(project);
        checked.acceptances(project);
        checked.page(project);
        checked.walls(project);
        let items: Vec<&claim::Item> = project.concepts.iter().filter_map(|found| found.claims.as_ref()).collect();
        checked.claims(&project.settings.claims, &items, fresh);
        checked.questions(project);
        checked
    }

    /// Checks the claims of one concept alone, as proposed.
    pub fn of_claims(project: &Project, found: &Found) -> Checked {
        let mut checked = Checked::default();
        checked.claims(&project.settings.claims, &found.claims.iter().collect::<Vec<_>>(), false);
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

    /// Something that awaits the owner, and the arguments of the command that answers it: the last line
    /// gives the first of these commands.
    fn awaits(&mut self, project: &Project, area: &'static str, message: String, arguments: &str) {
        self.found(Level::Awaiting, area, message);
        self.command.get_or_insert_with(|| terminal::command(&project.root, arguments));
    }

    /// The problems of each entry, and the names that two concepts share, whatever their case.
    fn entries(&mut self, project: &Project) {
        let mut named: BTreeMap<String, &str> = BTreeMap::new();
        for found in &project.concepts {
            for problem in found.problems() {
                self.found(Level::Error, "entry", problem);
            }
            let Ok(entry) = &found.concept.entry else { continue };
            if let Some(first) = named.insert(acceptance::key(&entry.name), &found.file) {
                let message = format!("{}: a second concept named {}: the first is {first}", found.file, entry.name);
                self.found(Level::Error, "entry", message);
            }
        }
    }

    /// How each concept stands against what the owner accepted. An entry that does not read awaits nobody
    /// yet: it is an error first.
    fn acceptances(&mut self, project: &Project) {
        let records = project.concepts.iter().map(|found| (acceptance::path(&found.item.name), &found.accepted));
        let unread = records.filter_map(|(file, accepted)| Some((file, accepted.as_ref()?.as_ref().err()?)));
        let gone = project.gone.iter().filter_map(|gone| Some((gone.file.clone(), gone.accepted.as_ref().err()?)));
        for (file, reason) in unread.chain(gone) {
            let key = file.rsplit('/').next().unwrap_or_default().trim_end_matches(".toml");
            let message = format!("{file} does not read: {reason}: `four-loops accept {key}` mends it");
            self.found(Level::Error, "acceptance", message);
        }
        for found in project.concepts.iter().filter(|found| found.awaits() && found.concept.entry.is_ok()) {
            let (name, item) = (&found.item.name, &found.item);
            let within = |files: Vec<String>| {
                files.iter().map(|file| format!("{}/{file}", found.concept.folder)).collect::<Vec<_>>().join(", ")
            };
            let message = match found.standing() {
                _ if !item.proposal.is_empty() => {
                    let files = item.proposal.keys().map(|file| acceptance::proposal_of(file)).collect();
                    format!("{name} has a proposal: {}", within(files))
                }
                Standing::Changed { since, files } => format!("{name} changed since {since}: {}", within(files)),
                _ => format!("{name} was never accepted"),
            };
            self.awaits(project, "acceptance", message, "accept");
        }
        for gone in &project.gone {
            if let Ok(accepted) = &gone.accepted {
                let message = format!("{} is gone, accepted on {}", gone.name, accepted.on);
                self.awaits(project, "acceptance", message, "accept");
            }
        }
    }

    /// The page and the folders' files that are not what the entries give.
    fn page(&mut self, project: &Project) {
        match entry_revised::verify_page(project) {
            Ok(files) => self.out_of_step("page", files),
            Err(reason) => self.found(Level::Error, "page", reason),
        }
    }

    /// The imports that cross a wall, the code that is beside its folder, and the walls' configuration.
    fn walls(&mut self, project: &Project) {
        let (verified, files) = match entry_revised::verify_walls(project) {
            Ok(verified) => verified,
            Err(reason) => {
                self.found(Level::Error, "wall", reason);
                self.walls = "not read".into();
                return;
            }
        };
        self.out_of_step("wall", files);
        for crossing in &verified.crossings {
            self.found(Level::Error, "wall", crossing.to_string());
        }
        self.walls = verified.to_string();
        for note in verified.notes {
            self.found(Level::Note, "wall", note);
        }
    }

    fn out_of_step(&mut self, area: &'static str, files: Vec<OutOfStep>) {
        for OutOfStep { file, awaits } in files {
            let (level, by) = if awaits {
                (
                    Level::Awaiting,
                    "an entry that awaits them: their `accept` writes it again, as `four-loops page` does",
                )
            } else {
                (Level::Error, "the entries: `four-loops page` writes it again")
            };
            self.found(level, area, format!("{file} is out of step with {by}"));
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
                    self.awaits(project, "question", format!("{id}{reason}"), &format!("question answer {id}"));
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

    /// Each check of the claims that failed or has no verdict, and the line that counts them. Claims that Alloy would
    /// misread are an error of which it is not asked, so that they are one without it too.
    fn claims(&mut self, settings: &claim::Settings, items: &[&claim::Item], fresh: bool) {
        if items.is_empty() {
            self.claims = "none".into();
            return;
        }
        let misread = items.iter().filter_map(|item| item.misread());
        self.findings.extend(misread.map(|message| Finding { level: Level::Error, area: "claim", message }));
        let items: Vec<_> = items.iter().filter(|item| item.misread().is_none()).collect();
        let setup = match claim::Setup::from_environment(settings) {
            Ok(setup) => setup,
            Err(reason) => {
                self.found(Level::Note, "claim", format!("undecided: {reason}"));
                self.undecided = items.len();
                self.claims = NOT_CHECKED.into();
                return;
            }
        };
        let (mut passed, mut checks, mut milliseconds, mut solver, mut ran) = (0, 0, 0, None, false);
        for item in items {
            match claim::check(&setup, item, fresh) {
                Ok((report, cached)) => {
                    passed += self.verdicts(&item.path, &report);
                    checks += report.verdicts.len();
                    milliseconds += report.milliseconds;
                    solver = Some(report.solver);
                    ran |= !cached;
                }
                Err(Failure::Refused(reason)) => {
                    // Alloy says where, but for what lies in no place of the text.
                    let placed = reason.starts_with(&item.path);
                    let message = if placed { reason } else { format!("{}: {reason}", item.path) };
                    self.found(Level::Error, "claim", message);
                }
                Err(failure) => {
                    self.undecided += 1;
                    self.found(Level::Note, "claim", format!("{}: undecided: {failure}", item.path));
                }
            }
        }
        let source = if ran { "ran" } else { "cached" };
        self.claims = match solver {
            Some(solver) => format!("{passed} of {checks} checks passed in {milliseconds} ms, {solver}, {source}"),
            None => NOT_CHECKED.into(),
        };
    }

    /// The findings of one report of the claims; the number of its checks that passed.
    fn verdicts(&mut self, path: &str, report: &claim::Report) -> usize {
        for verdict in &report.verdicts {
            let level = match verdict.outcome {
                claim::Outcome::Passed => continue,
                claim::Outcome::Failed => Level::Error,
                claim::Outcome::Undecided => Level::Note,
            };
            let message = format!("{path}: {}: {}: {}", verdict.kind.word(), verdict.subject, verdict.detail);
            self.found(level, "claim", message);
        }
        if let Some(warning) = &report.warning {
            self.found(Level::Note, "claim", warning.clone());
        }
        self.undecided += usize::from(report.undecided > 0);
        report.verdicts.iter().filter(|verdict| verdict.outcome == claim::Outcome::Passed).count()
    }
}

impl fmt::Display for Checked {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for finding in &self.findings {
            writeln!(f, "{finding}")?;
        }
        writeln!(f, "claims: {}\nwalls: {}", self.claims, self.walls)?;
        let counted = |count: usize, one: &str| format!("{count} {one}{}", if count == 1 { "" } else { "s" });
        let undecided = format!("the claims of {} have no verdict", counted(self.undecided, "concept"));
        match (self.errors(), self.undecided) {
            (0, 0) => write!(f, "passed"),
            (0, _) => write!(f, "undecided: {undecided}"),
            (errors, 0) => write!(f, "failed: {}", counted(errors, "error")),
            (errors, _) => write!(f, "failed: {}; {undecided}", counted(errors, "error")),
        }?;
        if let Some(command) = &self.command {
            // What is only out of step until the owner accepts an entry asks nothing more of them.
            let asks =
                |finding: &&Finding| finding.level == Level::Awaiting && !["page", "wall"].contains(&finding.area);
            let count = self.findings.iter().filter(asks).count();
            write!(f, "; {count} await{} the owner: `{command}`", if count == 1 { "s" } else { "" })?;
        }
        writeln!(f)
    }
}
