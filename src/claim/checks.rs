// SPDX-License-Identifier: EUPL-1.2
//! The Alloy checks of a file of claims, derived from its structure:
//!
//! - consistent: an instance of every fact exists; when none does, the facts that conflict;
//! - not vacuous: each signature, field and parameterless function can be non-empty, tried
//!   jointly first, then one by one only when the joint run fails; some values satisfy each
//!   predicate with parameters, but one that a `run` names, which that command judges;
//! - distinct: no two fields, parameterless functions or subset signatures of one type mean
//!   the same; a pair that some instance already told apart needs no run of its own, and the
//!   rest are asked jointly, so that one unsatisfiable run proves every remaining pair the same;
//! - independent: each field, and the extent of each subset signature, can change while every
//!   other stays, but the fields of that signature, in two states of a copy of the claims where
//!   they are variable; one that cannot is derivable, and belongs in a function;
//! - asserted: the file's own commands, with their `expect`; an assertion that none checks fails.
//!
//! The checks run at the settings' `scope`; a vacuous, identical or derivable verdict is run
//! again at `confirm_scope` and fails only if it still holds there. Claims are static: a `var` or
//! an operator of time is an error, and claims that hold one get no other check. A command past
//! its deadline is undecided: the runner is started again, at most three times, and the rest go
//! on. Each kind of check is a method of [`Checks`], run in that order by [`Checks::run`].

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use serde::{Deserialize, Serialize};

use super::Item;
use super::alloy::{Failure, Formula, Runner, Setup, Solution};
use super::counterexample;
use super::description::{Assertion, Description, Warning};
use super::sentence;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Static,
    Consistent,
    NotVacuous,
    Distinct,
    Independent,
    Asserted,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Kind::Static => "static",
            Kind::Consistent => "consistent",
            Kind::NotVacuous => "not vacuous",
            Kind::Distinct => "distinct",
            Kind::Independent => "independent",
            Kind::Asserted => "asserted",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Passed,
    Failed,
    /// A command passed its deadline, so that nothing is known.
    Undecided,
    /// Alloy cannot run such a question, whatever the time it is given.
    Unaskable,
}

impl Outcome {
    fn of(passed: bool) -> Outcome {
        if passed { Outcome::Passed } else { Outcome::Failed }
    }

    /// From what [`Checks::confirmed`] answers.
    fn confirmed(found: Option<bool>) -> Outcome {
        found.map_or(Outcome::Undecided, Outcome::of)
    }
}

/// The verdict of one check on one subject.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    pub kind: Kind,
    /// The declaration that it is about; for a claim, its command's label, which holds a `$` when the
    /// file gives it none.
    pub subject: String,
    /// The line, from 1, of a claim, of a predicate or of a word of time.
    pub line: Option<usize>,
    /// The claim that it is about: a command of the file, and not an assertion that none checks.
    pub claim: Option<Claim>,
    pub outcome: Outcome,
    pub detail: String,
    /// The facts that contradict each other, each with its line; the detail names them once the report
    /// has its path.
    pub conflicts: Vec<(usize, String)>,
}

/// What a command of the file states, and the case that breaks it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    /// Whether it is a `check`, which is to state a sentence, and not a `run`.
    pub check: bool,
    /// The sentence that it quotes.
    pub sentence: Option<String>,
    /// The lines of the case that breaks it, when it finds an instance where it wants none.
    pub counterexample: Option<Vec<String>>,
}

/// The verdicts of every check, and what they took. It holds no path of the project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// Whether it was kept from an earlier check, so that Alloy was not asked.
    #[serde(skip)]
    pub cached: bool,
    /// Whether the search for the facts that conflict stopped at its deadline, so that another may
    /// find them, or fewer.
    #[serde(skip)]
    pub cut_short: bool,
    pub verdicts: Vec<Verdict>,
    /// What Alloy itself warns of, which fails nothing.
    pub warned: Vec<Warning>,
    /// Runs of the solver, by kind of check.
    pub runs: BTreeMap<String, u32>,
    /// The solver that ran, and how its native library was built.
    pub solver: String,
    /// Why the solver asked for did not run, when it did not.
    pub warning: Option<String>,
    pub milliseconds: u128,
}

impl Report {
    /// Whether some check has no verdict, for a command that passed its deadline.
    pub fn undecided(&self) -> bool {
        self.verdicts.iter().any(|verdict| verdict.outcome == Outcome::Undecided)
    }

    /// The check that ended the others before any claim was tried, if one did.
    pub fn ended(&self) -> Option<&Verdict> {
        let ends = |verdict: &&Verdict| matches!(verdict.kind, Kind::Static | Kind::Consistent);
        self.verdicts.iter().filter(ends).find(|verdict| verdict.outcome != Outcome::Passed)
    }

    /// The same report for the claims of this path, which the facts in conflict are named by.
    pub fn at(mut self, path: &str) -> Report {
        for verdict in self.verdicts.iter_mut().filter(|verdict| !verdict.conflicts.is_empty()) {
            let facts: Vec<String> =
                verdict.conflicts.iter().map(|(line, text)| format!("{path}:{line} {text}")).collect();
            write!(verdict.detail, "; with the declarations, these conflict: {}", facts.join("; "))
                .expect("a string takes any text");
        }
        self
    }
}

/// A candidate of the distinctness checks: a field, as `(Sig <: field)`, a parameterless
/// function, or a subset signature, with its type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    pub name: String,
    pub expression: String,
    pub kind: String,
}

/// The candidates of a file of claims: every field, every parameterless function and every
/// subset signature, the last typed by their parents.
pub fn probes(description: &Description) -> Vec<Probe> {
    let fields = description.sigs.iter().flat_map(|sig| {
        sig.fields.iter().map(move |field| Probe {
            name: field.name.clone(),
            expression: field_expression(&sig.name, &field.name),
            kind: field.kind.clone(),
        })
    });
    let functions = description
        .functions
        .iter()
        .filter(|f| f.params == 0)
        .filter_map(|f| Some(Probe { name: f.name.clone(), expression: f.name.clone(), kind: f.returns.clone()? }));
    let subsets = description.sigs.iter().filter(|sig| !sig.within.is_empty()).map(|sig| Probe {
        name: sig.name.clone(),
        expression: sig.name.clone(),
        kind: format!("subset of {}", sig.within.join(" + ")),
    });
    fields.chain(functions).chain(subsets).collect()
}

/// A field as an expression that no other field of the same label shadows.
fn field_expression(sig: &str, field: &str) -> String {
    format!("({sig} <: {})", field.rsplit('.').next().unwrap_or(field))
}

/// The pairs of candidates of one type, which the distinctness checks must tell apart.
pub fn pairs(probes: &[Probe]) -> BTreeSet<(usize, usize)> {
    let indexed = probes.iter().enumerate();
    indexed
        .flat_map(|(i, a)| {
            probes.iter().enumerate().skip(i + 1).filter(move |(_, b)| a.kind == b.kind).map(move |(j, _)| (i, j))
        })
        .collect()
}

/// The pairs that an instance does not tell apart, from the values of its probes.
pub fn alike(pairs: &BTreeSet<(usize, usize)>, values: &[String]) -> BTreeSet<(usize, usize)> {
    pairs.iter().copied().filter(|&(a, b)| values[a] == values[b]).collect()
}

/// What a run of the checks needs from its caller.
pub struct Context<'a> {
    pub setup: &'a Setup,
    pub item: &'a Item,
    pub description: &'a Description,
}

/// A run of the checks: the runner with the claims loaded, and what the checks have learnt so far.
pub struct Checks<'a> {
    runner: &'a mut Runner,
    context: Context<'a>,
    probes: Vec<Probe>,
    /// The pairs of candidates that no instance has told apart yet.
    pairs: BTreeSet<(usize, usize)>,
    restarts: u32,
    report: Report,
}

impl<'a> Checks<'a> {
    pub fn new(runner: &'a mut Runner, context: Context<'a>) -> Checks<'a> {
        let probes = probes(context.description);
        let pairs = pairs(&probes);
        let ready = &runner.ready;
        let build = match (ready.solver.as_str(), context.setup.optimised()) {
            ("minisat", Some(_)) => " with optimised natives",
            ("minisat", None) => " with the jar's natives",
            _ => "",
        };
        let solver = format!("{}{build}, Alloy {}", ready.solver, ready.alloy);
        let (warned, warning) = (context.description.warnings.clone(), ready.warning.clone());
        let report = Report { solver, warned, warning, ..Report::default() };
        Checks { runner, context, probes, pairs, restarts: 0, report }
    }

    /// Runs every check. Claims that speak of time get no other; a failed consistency check stops
    /// the rest, whose verdicts would be vacuous.
    pub fn run(mut self) -> Result<Report, Failure> {
        for time in &self.context.description.time {
            let detail = "claims know no time: state an action as a predicate over two moments, \
                          `pred act[pre, post: State, ...]`";
            self.verdict(Kind::Static, format!("`{}`", time.word), Outcome::Failed, detail).line = Some(time.line);
        }
        if self.report.ended().is_some() {
            return Ok(self.report);
        }
        let started = std::time::Instant::now();
        self.load_probes()?;
        self.consistent()?;
        if self.report.ended().is_none() {
            self.not_vacuous()?;
            self.predicates()?;
            self.distinct()?;
            self.independent()?;
            self.asserted()?;
        }
        self.report.milliseconds = started.elapsed().as_millis();
        Ok(self.report)
    }

    fn load_probes(&mut self) -> Result<(), Failure> {
        self.runner.probes(&self.probes.iter().map(|probe| probe.expression.as_str()).collect::<Vec<_>>())
    }

    /// Adds a verdict, and gives it to whoever knows more of it.
    fn verdict(
        &mut self,
        kind: Kind,
        subject: impl Into<String>,
        outcome: Outcome,
        detail: impl Into<String>,
    ) -> &mut Verdict {
        self.report.verdicts.push(Verdict {
            kind,
            subject: subject.into(),
            line: None,
            claim: None,
            outcome,
            detail: detail.into(),
            conflicts: Vec::new(),
        });
        self.report.verdicts.last_mut().expect("just added")
    }

    /// Runs a command; after a timeout, starts the runner again and answers None, undecided.
    /// Each instance found tells apart the pairs whose values it separates.
    fn ask(&mut self, kind: Kind, formula: Formula, scope: u32) -> Result<Option<Solution>, Failure> {
        *self.report.runs.entry(kind.word().to_owned()).or_default() += 1;
        let answer = self.runner.run(formula, scope);
        if let Ok(Solution { probes, .. }) = &answer
            && !probes.is_empty()
        {
            self.pairs = alike(&self.pairs, probes);
        }
        self.in_time(answer)
    }

    /// What the runner answered; none past a deadline, after which it is started again.
    fn in_time<T>(&mut self, answer: Result<T, Failure>) -> Result<Option<T>, Failure> {
        match answer {
            Err(Failure::Deadline) => self.restart().map(|()| None),
            answer => answer.map(Some),
        }
    }

    /// A new runner, with what the old one had loaded; at most three per run of the checks.
    fn restart(&mut self) -> Result<(), Failure> {
        self.restarts += 1;
        if self.restarts > 3 {
            let reason = "more than three commands passed their deadline: raise `timeout` or lower `scope`";
            return Err(Failure::Stopped(reason.into()));
        }
        *self.runner = Runner::start(self.context.setup)?;
        self.runner.load(self.context.item)?;
        self.load_probes()
    }

    /// The scopes at which a derived check is tried: that of the settings, then the larger one that confirms a failure.
    fn scopes(&self) -> Vec<u32> {
        let mut scopes = vec![self.context.setup.settings.scope, self.reached()];
        scopes.dedup();
        scopes
    }

    /// Whether a formula has an instance at the scope, then at the confirming scope if not:
    /// Some(true) as soon as one is found, Some(false) when none is at either, None when a
    /// run is undecided.
    fn confirmed(&mut self, kind: Kind, formula: Formula) -> Result<Option<bool>, Failure> {
        for scope in self.scopes() {
            match self.ask(kind, formula, scope)? {
                None => return Ok(None),
                Some(answer) if answer.found => return Ok(Some(true)),
                Some(_) => {}
            }
        }
        Ok(Some(false))
    }

    /// The largest scope at which a failing verdict was confirmed.
    fn reached(&self) -> u32 {
        self.context.setup.settings.scope.max(self.context.setup.settings.confirm_scope)
    }

    /// The detail of an undecided verdict.
    fn undecided(&self) -> String {
        format!("undecided: a command passed its deadline of {} s", self.context.setup.settings.timeout)
    }

    /// An instance of every fact, at the scope, then at the confirming scope: facts may need more atoms than
    /// the scope gives. When there is none, the facts that conflict.
    fn consistent(&mut self) -> Result<(), Failure> {
        let found = self.confirmed(Kind::Consistent, Formula::Expression("some univ or no univ"))?;
        // The facts of what is opened hold throughout, as the declarations do, and are not named.
        let (every, without) = if self.context.item.opens.is_empty() {
            ("every fact", "; the declarations alone allow none")
        } else {
            (
                "every fact of this file and of those that it opens",
                "; the declarations allow none, or a fact of what it opens",
            )
        };
        let mut conflicts = Vec::new();
        let detail = match found {
            Some(true) => String::new(),
            None => self.undecided(),
            Some(false) => {
                let scopes = self.scopes();
                let conflict = self.runner.conflict(&scopes);
                let conflict = self.in_time(conflict)?;
                self.report.cut_short = conflict.as_ref().is_none_or(|conflict| conflict.cut_short);
                let why = match &conflict {
                    None => "; which facts conflict was not found in time",
                    Some(conflict) if conflict.facts.is_empty() => without,
                    Some(_) => "",
                };
                conflicts = conflict.map(|conflict| conflict.facts).unwrap_or_default();
                format!("no instance satisfies {every} up to scope {}{why}", self.reached())
            }
        };
        self.verdict(Kind::Consistent, "the claims", Outcome::confirmed(found), detail).conflicts = conflicts;
        Ok(())
    }

    /// Every signature that may be empty, every field and every parameterless function,
    /// jointly; one by one only if the joint run finds no instance.
    fn not_vacuous(&mut self) -> Result<(), Failure> {
        let sigs = self.context.description.sigs.iter().filter(|sig| sig.may_be_empty);
        let mut subjects: Vec<(String, String)> =
            sigs.map(|sig| (sig.name.clone(), format!("some {}", sig.name))).collect();
        let terms = self.probes.iter().filter(|probe| !subjects.iter().any(|(name, _)| *name == probe.name));
        let terms: Vec<(String, String)> =
            terms.map(|probe| (probe.name.clone(), format!("some {}", probe.expression))).collect();
        subjects.extend(terms);
        let joint = subjects.iter().map(|(_, formula)| format!("({formula})")).collect::<Vec<_>>().join(" and ");
        let answer = self.ask(Kind::NotVacuous, Formula::Expression(&joint), self.context.setup.settings.scope)?;
        if answer.is_some_and(|answer| answer.found) {
            self.verdict(Kind::NotVacuous, format!("{} declarations at once", subjects.len()), Outcome::Passed, "");
            return Ok(());
        }
        for (subject, formula) in subjects {
            let found = self.confirmed(Kind::NotVacuous, Formula::Expression(&formula))?;
            let detail = match found {
                Some(true) => String::new(),
                Some(false) => format!("no instance has it non-empty, up to scope {}", self.reached()),
                None => self.undecided(),
            };
            self.verdict(Kind::NotVacuous, subject, Outcome::confirmed(found), detail);
        }
        Ok(())
    }

    /// Each predicate with parameters, but those that a `run` names: some values satisfy it. One that
    /// nothing satisfies would make every claim about it hold for nothing. Alloy refuses some that a
    /// `check` may use, such as one that quantifies over sets, which costs no other verdict.
    fn predicates(&mut self) -> Result<(), Failure> {
        let description = self.context.description;
        let run: BTreeSet<&str> =
            description.commands.iter().filter(|command| !command.check).filter_map(|c| c.names.as_deref()).collect();
        let predicates = description
            .functions
            .iter()
            .enumerate()
            .filter(|(_, f)| f.returns.is_none() && f.params > 0 && !run.contains(f.name.as_str()));
        for (index, predicate) in predicates {
            let name = &predicate.name;
            let found = self.confirmed(Kind::NotVacuous, Formula::Predicate(index));
            let (outcome, detail) = match found {
                Ok(Some(true)) => (Outcome::Passed, String::new()),
                Ok(Some(false)) => (
                    Outcome::Failed,
                    format!(
                        "nothing satisfies it up to scope {}, so that every claim about it holds for nothing; where \
                         that is meant, `run {name} expect 0` says so",
                        self.reached()
                    ),
                ),
                Ok(None) => (Outcome::Undecided, self.undecided()),
                Err(Failure::Refused(at, reason)) => {
                    let place = at.map(|(line, column)| format!("line {line}:{column}: ")).unwrap_or_default();
                    (Outcome::Unaskable, format!("Alloy cannot search for values that satisfy it: {place}{reason}"))
                }
                Err(failure) => return Err(failure),
            };
            self.verdict(Kind::NotVacuous, name.clone(), outcome, detail).line = Some(predicate.line);
        }
        Ok(())
    }

    /// Asks for an instance in which one of the remaining pairs differs, until none remains
    /// or none can, at the scope then at the confirming scope: the pairs left then mean the
    /// same in every instance. A run past its deadline leaves them undecided.
    fn distinct(&mut self) -> Result<(), Failure> {
        let mut decided = true;
        for scope in self.scopes() {
            let mut separating = decided;
            while separating && !self.pairs.is_empty() {
                let left = self.pairs.len();
                let expression = |index: usize| &self.probes[index].expression;
                let differ: Vec<String> =
                    self.pairs.iter().map(|&(a, b)| format!("{} != {}", expression(a), expression(b))).collect();
                decided = self.ask(Kind::Distinct, Formula::Expression(&differ.join(" or ")), scope)?.is_some();
                separating = self.pairs.len() < left;
            }
        }
        if self.pairs.is_empty() {
            self.verdict(Kind::Distinct, "each pair of the same type", Outcome::Passed, "");
        }
        for (a, b) in std::mem::take(&mut self.pairs) {
            let subject = format!("{} and {}", self.probes[a].name, self.probes[b].name);
            let (outcome, detail) = match decided {
                true => (
                    Outcome::Failed,
                    format!("no instance tells them apart, up to scope {}: one idea is declared twice", self.reached()),
                ),
                false => (Outcome::Undecided, self.undecided()),
            };
            self.verdict(Kind::Distinct, subject, outcome, detail);
        }
        Ok(())
    }

    /// Each field, and the extent of each subset signature, changes while every other field
    /// and subset signature stays, in two states of the copy where they are all variable,
    /// with every fact always.
    fn independent(&mut self) -> Result<(), Failure> {
        let description = self.context.description;
        let mut subjects: Vec<(String, String)> = description
            .sigs
            .iter()
            .flat_map(|sig| sig.fields.iter().map(|f| (f.name.clone(), field_expression(&sig.name, &f.name))))
            .collect();
        let subsets = description.sigs.iter().filter(|sig| !sig.within.is_empty());
        subjects.extend(subsets.map(|sig| (sig.name.clone(), sig.name.clone())));
        for (subject, expression) in &subjects {
            // The fields of a subset signature go with its atoms, and so may change with it.
            let own = format!("{subject}.");
            let stays = subjects.iter().filter(|(other, _)| other != subject && !other.starts_with(&own));
            let stays = stays.map(|(_, e)| format!(" and {e}' = {e}"));
            let formula = format!("{expression}' != {expression}{}", stays.collect::<String>());
            let found = self.confirmed(Kind::Independent, Formula::Change(&formula))?;
            let detail = match found {
                Some(true) => "not shown derivable".into(),
                Some(false) => format!(
                    "fixed by the other declarations up to scope {}: make it a function, or loosen the fact that fixes it",
                    self.reached()
                ),
                None => self.undecided(),
            };
            self.verdict(Kind::Independent, subject.clone(), Outcome::confirmed(found), detail);
        }
        Ok(())
    }

    /// The file's own commands, one request each: a run expects an instance and a
    /// check none, unless the command says otherwise with `expect`. A command past its
    /// deadline is undecided, and the others still run. An assertion that no `check` names, by whatever
    /// label, fails: it was never asked.
    fn asserted(&mut self) -> Result<(), Failure> {
        let description = self.context.description;
        let checked = |assertion: &&Assertion| {
            description.commands.iter().any(|command| command.check && command.names.as_ref() == Some(&assertion.name))
        };
        // Alloy names an assertion after a `check` that is a block, with a `$`.
        let unasked = description.assertions.iter().filter(|a| !a.name.contains('$') && !checked(a));
        for assertion in unasked {
            let name = &assertion.name;
            let detail = format!("no command checks it, so that nothing tried to break it: add `check {name}`");
            self.verdict(Kind::Asserted, name.clone(), Outcome::Failed, detail).line = Some(assertion.line);
        }
        for (index, command) in description.commands.iter().enumerate() {
            let stated =
                description.assertions.iter().find(|a| command.check && command.names.as_ref() == Some(&a.name));
            let line = stated.map_or(command.line, |assertion| assertion.line);
            let sentence = sentence::above(&self.context.item.text, line);
            let claim = |counterexample| Some(Claim { check: command.check, sentence, counterexample });
            *self.report.runs.entry(Kind::Asserted.word().to_owned()).or_default() += 1;
            let answer = self.runner.command(index);
            let Some(answer) = self.in_time(answer)? else {
                let detail = self.undecided();
                let verdict = self.verdict(Kind::Asserted, command.label.clone(), Outcome::Undecided, detail);
                (verdict.line, verdict.claim) = (Some(line), claim(None));
                continue;
            };
            let wanted = match command.expects {
                -1 => !command.check,
                expects => expects > 0,
            };
            let scope = &command.scope;
            let (detail, counterexample) = match (answer.found, wanted, command.check) {
                (true, false, _) => {
                    let shown = || description.sigs.iter().chain(&description.opened);
                    (String::new(), answer.case.map(|case| counterexample::lines(&case, shown())))
                }
                (false, true, false) => (format!("nothing satisfies it at its scope, `{scope}`"), None),
                (false, true, true) => {
                    (format!("the assertion holds at its scope, `{scope}`, where a counterexample was expected"), None)
                }
                _ => (String::new(), None),
            };
            let verdict =
                self.verdict(Kind::Asserted, command.label.clone(), Outcome::of(answer.found == wanted), detail);
            (verdict.line, verdict.claim) = (Some(line), claim(counterexample));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe(name: &str, kind: &str) -> Probe {
        Probe { name: name.into(), expression: name.into(), kind: kind.into() }
    }

    #[test]
    fn pairs_are_candidates_of_one_type() {
        let probes = [probe("a", "R"), probe("b", "S"), probe("c", "R"), probe("d", "R")];
        assert_eq!(pairs(&probes), BTreeSet::from([(0, 2), (0, 3), (2, 3)]));
    }

    #[test]
    fn an_instance_tells_apart_the_pairs_whose_values_differ() {
        let values = ["h1", "h1", "h2"].map(str::to_owned);
        assert_eq!(alike(&BTreeSet::from([(0, 1), (0, 2), (1, 2)]), &values), BTreeSet::from([(0, 1)]));
    }
}
