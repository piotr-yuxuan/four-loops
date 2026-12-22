//! `four-loops check`: all that is wrong with a project's concepts, as `docs/reference/commands.md` says
//! it. It writes nothing in the project.

use std::collections::BTreeMap;
use std::fmt;

use super::project::Project;
use crate::claim::{self, Failure};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The check fails until it is mended.
    Error,
    /// Something to know, which fails nothing.
    Note,
}

/// One line of the check. The message names the file, with its line when it has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub level: Level,
    /// The part of the project that it is about: `entry` or `claim`.
    pub area: &'static str,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let level = match self.level {
            Level::Error => "error",
            Level::Note => "note",
        };
        write!(f, "{level}: {}: {}", self.area, self.message)
    }
}

/// What a check gives. Shown, it is the findings, the line on the claims, then the verdict.
#[derive(Debug, Default)]
pub struct Checked {
    pub findings: Vec<Finding>,
    /// The line on the claims, without its `claims: `.
    pub claims: String,
    /// The number of concepts of which some claim has no verdict.
    pub undecided: usize,
}

impl Checked {
    /// Checks a project; `fresh` asks Alloy again what the cache knows.
    pub fn of(project: &Project, fresh: bool) -> Checked {
        let mut checked = Checked::default();
        checked.entries(project);
        checked.claims(project, fresh);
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
            match &found.concept.entry {
                Err(problems) => {
                    for problem in problems {
                        self.found(
                            Level::Error,
                            "entry",
                            format!("{}:{}: {}", found.file, problem.line, problem.message),
                        );
                    }
                }
                Ok(entry) => {
                    if let Some(first) = named.insert(entry.name.to_lowercase(), &found.file) {
                        let message =
                            format!("{}: a second concept named {}: the first is {first}", found.file, entry.name);
                        self.found(Level::Error, "entry", message);
                    }
                }
            }
        }
    }

    /// Each check of the claims that failed or has no verdict, and the line that counts them.
    fn claims(&mut self, project: &Project, fresh: bool) {
        let items: Vec<claim::Item> = project.concepts.iter().filter_map(|found| found.claims.clone()).collect();
        if items.is_empty() {
            self.claims = "none".into();
            return;
        }
        let (mut passed, mut checks, mut milliseconds, mut solver, mut ran) = (0, 0, 0, None, false);
        for (item, report) in items.iter().zip(claim::check(&items, &project.settings.claims, fresh)) {
            match report {
                Ok(report) => {
                    passed += self.verdicts(&item.path, &report);
                    checks += report.verdicts.len();
                    milliseconds += report.milliseconds;
                    solver = Some(report.solver);
                    ran |= !report.cached;
                }
                Err(Failure::Refused(reason)) => {
                    // Alloy says where, but for what lies in no place of the text.
                    let placed = reason.starts_with(&item.path);
                    let message = if placed { reason } else { format!("{}: {reason}", item.path) };
                    self.found(Level::Error, "claim", message);
                }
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
        let source = if ran { "ran" } else { "cached" };
        self.claims = match solver {
            Some(solver) => format!("{passed} of {checks} checks passed in {milliseconds} ms, {solver}, {source}"),
            None => "not checked".into(),
        };
    }

    /// The findings of one report of the claims; the number of its checks that passed.
    fn verdicts(&mut self, path: &str, report: &claim::Report) -> usize {
        for verdict in &report.verdicts {
            let level = match verdict.outcome {
                claim::Outcome::Passed => continue,
                claim::Outcome::Failed => Level::Error,
                claim::Outcome::Undecided | claim::Outcome::Unaskable => Level::Note,
            };
            // A claim takes its line when `EndsOnce breaks` tells it, with its sentence and its case.
            let line = verdict.line.filter(|_| verdict.kind != claim::Kind::Asserted);
            let path = line.map_or_else(|| path.to_owned(), |line| format!("{path}:{line}"));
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
        writeln!(f, "claims: {}", self.claims)?;
        let counted = |count: usize, one: &str| format!("{count} {one}{}", if count == 1 { "" } else { "s" });
        let undecided = format!("the claims of {} have no verdict", counted(self.undecided, "concept"));
        match (self.errors(), self.undecided) {
            (0, 0) => writeln!(f, "passed"),
            (0, _) => writeln!(f, "undecided: {undecided}"),
            (errors, 0) => writeln!(f, "failed: {}", counted(errors, "error")),
            (errors, _) => writeln!(f, "failed: {}; {undecided}", counted(errors, "error")),
        }
    }
}
