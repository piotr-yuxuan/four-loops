//! The Alloy checks of a file of claims, derived from its structure:
//!
//! - consistent: an instance of every fact exists; when none does, the facts of an unsat core;
//! - not vacuous: each signature, field and parameterless function can be non-empty, tried
//!   jointly first, then one by one only when the joint run fails; some values satisfy each
//!   predicate with parameters, but one that a `run` names, which that command judges;
//! - distinct: no two fields, parameterless functions or subset signatures of one type mean
//!   the same; a pair that some instance already told apart needs no run of its own, and the
//!   rest are asked jointly, so that one unsatisfiable run proves every remaining pair the same;
//! - independent: each field, and the extent of each subset signature, can change while every
//!   other stays, in two states of a copy of the claims where they are variable; one
//!   that cannot is derivable, and belongs in a function;
//! - asserted: the file's own commands, with their `expect`; an assertion that none checks fails.
//!
//! The checks run at the settings' `scope`; a vacuous, identical or derivable verdict is run
//! again at `confirm_scope` and fails only if it still holds there. Claims are static: a `var` or
//! an operator of time is an error, and claims that hold one get no other check. A command past
//! its deadline is undecided: the runner is started again, at most three times, and the rest go
//! on. Each kind of check is a method of [`Checks`], run in that order by [`Checks::run`].

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::alloy::{Exec, Failure, Formula, Runner, Setup};
use super::counterexample::Counterexample;
use super::description::{Description, Paragraph};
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
    /// What breaks it, when it finds an instance where it wants none.
    pub counterexample: Option<Counterexample>,
}

/// The verdicts of every check, and what they took. It holds no path of the project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// Whether it was kept from an earlier check, so that Alloy was not asked.
    #[serde(skip)]
    pub cached: bool,
    pub verdicts: Vec<Verdict>,
    /// Runs of the solver, by kind of check.
    pub runs: BTreeMap<String, u32>,
    /// Pairs of candidates of the same type, which the distinctness check must tell apart.
    pub pairs: usize,
    /// Pairs of candidates that an instance found for another check told apart.
    pub reused: usize,
    /// Commands past their deadline.
    pub undecided: usize,
    /// Clauses of every translation to SAT, added up: what symbolic bounds inflate.
    pub clauses: u64,
    /// Milliseconds spent by the runner, by kind of check.
    pub time: BTreeMap<String, u128>,
    /// The slowest commands, with their milliseconds and scope, slowest first.
    pub slowest: Vec<(String, u128)>,
    /// The solver that ran, and how its native library was built.
    pub solver: String,
    /// Why the solver asked for did not run, when it did not.
    pub warning: Option<String>,
    pub milliseconds: u128,
}

impl Report {
    /// The same report for the claims of this path, which the facts in conflict are named by.
    pub fn at(mut self, path: &str) -> Report {
        for verdict in self.verdicts.iter_mut().filter(|verdict| !verdict.conflicts.is_empty()) {
            let facts: Vec<String> =
                verdict.conflicts.iter().map(|(line, text)| format!("{path}:{line} {text}")).collect();
            write!(verdict.detail, "; these conflict: {}", facts.join("; ")).expect("a string takes any text");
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
    let functions = description.functions.iter().filter(|f| !f.pred && f.params == 0).map(|f| Probe {
        name: f.name.clone(),
        expression: f.name.clone(),
        kind: f.returns.clone().unwrap_or_default(),
    });
    let subsets = description.sigs.iter().filter(|sig| sig.subset).map(|sig| Probe {
        name: sig.name.clone(),
        expression: sig.name.clone(),
        kind: format!("subset of {}", sig.parents.join(" + ")),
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

/// The pairs that an instance tells apart, from the values of its probes by name.
pub fn told_apart(pairs: &BTreeSet<(usize, usize)>, probes: &[Probe], values: &Value) -> BTreeSet<(usize, usize)> {
    let value = |index: usize| values.get(&probes[index].name).and_then(Value::as_str);
    pairs.iter().copied().filter(|&(a, b)| matches!((value(a), value(b)), (Some(x), Some(y)) if x != y)).collect()
}

fn satisfiable(answer: &Value) -> bool {
    answer.get("outcome").and_then(Value::as_str) == Some("sat")
}

/// What a run of the checks needs from its caller: how to start a runner again, and where
/// the claims are.
pub struct Context<'a> {
    pub setup: &'a Setup,
    /// The file that Alloy reads.
    pub root: &'a Path,
    /// What the file says.
    pub text: &'a str,
    pub scratch: &'a Path,
    pub description: &'a Description,
}

/// A run of the checks: the runner with the claims loaded as `main`, and what the
/// checks have learnt so far.
pub struct Checks<'a> {
    runner: &'a mut Runner,
    context: Context<'a>,
    probes: Vec<Probe>,
    /// The pairs of candidates that no instance has told apart yet.
    pairs: BTreeSet<(usize, usize)>,
    /// Whether the copy whose fields are variable is loaded, as `variable`.
    variant: bool,
    restarts: u32,
    report: Report,
}

/// A command as the checks ask for it: in which module, at which scope and trace length.
struct Ask<'s> {
    kind: Kind,
    module: &'s str,
    label: &'s str,
    formula: Formula<'s>,
    scope: u32,
    steps: u32,
    core: bool,
}

impl<'a> Checks<'a> {
    pub fn new(runner: &'a mut Runner, context: Context<'a>) -> Checks<'a> {
        let probes = probes(context.description);
        let pairs = pairs(&probes);
        let ready = &runner.ready;
        let optimised = !ready.natives.is_empty() && ready.natives.values().all(|file| file.as_str() != Some("jar"));
        let build = if ready.solver == "sat4j" {
            ""
        } else if optimised {
            " with optimised natives"
        } else {
            " with the jar's natives"
        };
        let solver = format!("{}{build}, Alloy {}", ready.solver, ready.alloy);
        let report = Report { solver, warning: ready.warning.clone(), pairs: pairs.len(), ..Report::default() };
        Checks { runner, context, probes, pairs, variant: false, restarts: 0, report }
    }

    /// Runs every check. Claims that speak of time get no other; a failed consistency check stops
    /// the rest, whose verdicts would be vacuous.
    pub fn run(mut self) -> Result<Report, Failure> {
        for time in &self.context.description.time {
            let detail = "claims know no time: state an action as a predicate over two moments, \
                          `pred act[pre, post: State, ...]`";
            self.verdict(Kind::Static, format!("`{}`", time.word), Outcome::Failed, detail).line = Some(time.line);
        }
        if !self.report.verdicts.is_empty() {
            return Ok(self.report);
        }
        let started = std::time::Instant::now();
        self.load_probes()?;
        if self.consistent()? {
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
        let named: Vec<(String, String)> = self.probes.iter().map(|p| (p.name.clone(), p.expression.clone())).collect();
        self.runner.probes("main", &named, self.context.scratch)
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

    /// Counts a command's time, and keeps the five slowest.
    fn record(&mut self, kind: Kind, label: String, ms: u128) {
        *self.report.time.entry(kind.word().to_owned()).or_default() += ms;
        self.report.slowest.push((label, ms));
        self.report.slowest.sort_by_key(|(_, ms)| std::cmp::Reverse(*ms));
        self.report.slowest.truncate(5);
    }

    /// Runs a command; after a timeout, starts the runner again and answers None, undecided.
    /// An instance found for another check tells apart the pairs whose values it separates;
    /// the distinctness check removes its own, in [`Checks::separate`].
    fn ask(&mut self, ask: &Ask) -> Result<Option<Value>, Failure> {
        *self.report.runs.entry(ask.kind.word().to_owned()).or_default() += 1;
        let request = Exec {
            module: ask.module,
            label: ask.label,
            check: false,
            scope: ask.scope,
            steps: ask.steps,
            facts_always: ask.steps > 1,
            core: ask.core,
            formula: ask.formula,
        };
        match self.runner.exec(&request) {
            Ok(answer) => {
                self.report.clauses += answer["clauses"].as_u64().unwrap_or(0);
                let ms = u128::from(answer["ms"].as_u64().unwrap_or(0));
                self.record(ask.kind, format!("{} at scope {}", ask.label, ask.scope), ms);
                let reuse = ask.kind != Kind::Distinct && ask.module == "main" && self.context.setup.settings.shortcuts;
                if reuse && satisfiable(&answer) {
                    let apart = told_apart(&self.pairs, &self.probes, &answer["probes"]);
                    self.report.reused += apart.len();
                    self.pairs = &self.pairs - &apart;
                }
                Ok(Some(answer))
            }
            Err(Failure::Deadline) => {
                self.report.undecided += 1;
                self.restart()?;
                Ok(None)
            }
            Err(error) => Err(error),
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
        self.runner.load("main", self.context.root)?;
        self.load_probes()?;
        if self.variant {
            self.runner.variant("variable", "main")?;
        }
        Ok(())
    }

    /// Whether a formula has an instance at the scope, then at the confirming scope if not:
    /// Some(true) as soon as one is found, Some(false) when none is at either, None when a
    /// run is undecided. The detail names the scope reached.
    fn confirmed(
        &mut self,
        kind: Kind,
        module: &str,
        label: &str,
        formula: Formula,
        steps: u32,
    ) -> Result<Option<bool>, Failure> {
        let settings = &self.context.setup.settings;
        let mut scopes = vec![settings.scope];
        if settings.confirm_scope > settings.scope {
            scopes.push(settings.confirm_scope);
        }
        for scope in scopes {
            let ask = Ask { kind, module, label, formula, scope, steps, core: false };
            match self.ask(&ask)? {
                None => return Ok(None),
                Some(answer) if satisfiable(&answer) => return Ok(Some(true)),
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

    /// An instance of every fact, at the scope, then at the confirming scope with an unsat
    /// core when none fits the scope: facts may need more atoms than the scope gives. A run
    /// past its deadline leaves the verdict undecided, whatever the run before it found.
    fn consistent(&mut self) -> Result<bool, Failure> {
        let settings = &self.context.setup.settings;
        let mut found = None;
        let mut asks = vec![(settings.scope, false)];
        asks.push((self.reached(), true));
        let mut answer = Value::Null;
        for (scope, core) in asks {
            let ask = Ask {
                kind: Kind::Consistent,
                module: "main",
                label: "consistent",
                formula: Formula::Expression("some univ or no univ"),
                scope,
                steps: 1,
                core,
            };
            match self.ask(&ask)? {
                None => {
                    found = None;
                    break;
                }
                Some(reply) => {
                    found = Some(satisfiable(&reply));
                    answer = reply;
                }
            }
            if found == Some(true) {
                break;
            }
        }
        let Some(found) = found else {
            let detail = self.undecided();
            self.verdict(Kind::Consistent, "the claims", Outcome::Undecided, detail);
            return Ok(false);
        };
        let scope = self.reached();
        let detail =
            if found { String::new() } else { format!("no instance satisfies every fact up to scope {scope}") };
        let core = answer["core"].as_array().into_iter().flatten().filter_map(|part| {
            let line = usize::try_from(part["line"].as_u64()?).ok()?;
            Some((line, part["text"].as_str().unwrap_or_default().to_owned()))
        });
        self.verdict(Kind::Consistent, "the claims", Outcome::of(found), detail).conflicts = core.collect();
        Ok(found)
    }

    /// Every signature that may be empty, every field and every parameterless function,
    /// jointly; one by one only if the joint run finds no instance.
    fn not_vacuous(&mut self) -> Result<(), Failure> {
        let sigs =
            self.context.description.sigs.iter().filter(|sig| !matches!(sig.multiplicity.as_str(), "one" | "some"));
        let mut subjects: Vec<(String, String)> =
            sigs.map(|sig| (sig.name.clone(), format!("some {}", sig.name))).collect();
        let terms = self.probes.iter().filter(|probe| !subjects.iter().any(|(name, _)| *name == probe.name));
        let terms: Vec<(String, String)> =
            terms.map(|probe| (probe.name.clone(), format!("some {}", probe.expression))).collect();
        subjects.extend(terms);
        if self.context.setup.settings.shortcuts {
            let joint: Vec<String> = subjects.iter().map(|(_, formula)| format!("({formula})")).collect();
            let ask = Ask {
                kind: Kind::NotVacuous,
                module: "main",
                label: "not vacuous",
                formula: Formula::Expression(&joint.join(" and ")),
                scope: self.context.setup.settings.scope,
                steps: 1,
                core: false,
            };
            if self.ask(&ask)?.as_ref().is_some_and(satisfiable) {
                self.verdict(Kind::NotVacuous, format!("{} declarations at once", subjects.len()), Outcome::Passed, "");
                return Ok(());
            }
        }
        for (subject, formula) in subjects {
            let label = format!("not vacuous: {subject}");
            let found = self.confirmed(Kind::NotVacuous, "main", &label, Formula::Expression(&formula), 1)?;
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
            .filter(|(_, function)| function.pred && function.params > 0 && !run.contains(function.name.as_str()));
        for (index, predicate) in predicates {
            let name = &predicate.name;
            let label = format!("not vacuous: {name}");
            let found = self.confirmed(Kind::NotVacuous, "main", &label, Formula::Predicate(index), 1);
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
                Err(Failure::Refused(reason)) => {
                    let reason = reason.replace(&format!("{}:", self.context.root.display()), "line ");
                    (Outcome::Unaskable, format!("Alloy cannot search for values that satisfy it: {reason}"))
                }
                Err(failure) => return Err(failure),
            };
            self.verdict(Kind::NotVacuous, name.clone(), outcome, detail).line = Some(predicate.span.line);
        }
        Ok(())
    }

    /// Asks for an instance in which one of the remaining pairs differs, until none remains
    /// or none can, at the scope then at the confirming scope: the pairs left then mean the
    /// same in every instance. Without shortcuts, each pair is asked alone. A run past its
    /// deadline leaves the pairs not yet told apart undecided.
    fn distinct(&mut self) -> Result<(), Failure> {
        let candidates = self.pairs.len() + self.report.reused;
        let settings = &self.context.setup.settings;
        let mut scopes = vec![settings.scope];
        if settings.confirm_scope > settings.scope {
            scopes.push(settings.confirm_scope);
        }
        let mut decided = true;
        for scope in scopes {
            if !decided {
                break;
            }
            let groups: Vec<Vec<(usize, usize)>> = if settings.shortcuts {
                vec![self.pairs.iter().copied().collect()]
            } else {
                self.pairs.iter().map(|pair| vec![*pair]).collect()
            };
            for group in groups {
                decided &= self.separate(group, scope)?;
            }
        }
        let same: Vec<(usize, usize)> = self.pairs.iter().copied().collect();
        for (a, b) in same {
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
        if self.pairs.is_empty() {
            self.verdict(Kind::Distinct, format!("{candidates} pairs of the same type"), Outcome::Passed, "");
        }
        Ok(())
    }

    /// Separates the pairs of a group: while one of them may differ, find an instance and
    /// drop the pairs it tells apart. False when a run passed its deadline.
    fn separate(&mut self, mut group: Vec<(usize, usize)>, scope: u32) -> Result<bool, Failure> {
        group.retain(|pair| self.pairs.contains(pair));
        while !group.is_empty() {
            let differ: Vec<String> = group
                .iter()
                .map(|&(a, b)| format!("{} != {}", self.probes[a].expression, self.probes[b].expression))
                .collect();
            let expression = differ.join(" or ");
            let ask = Ask {
                kind: Kind::Distinct,
                module: "main",
                label: "distinct",
                formula: Formula::Expression(&expression),
                scope,
                steps: 1,
                core: false,
            };
            let answer = match self.ask(&ask)? {
                None => return Ok(false),
                Some(answer) if !satisfiable(&answer) => return Ok(true),
                Some(answer) => answer,
            };
            let apart = told_apart(&self.pairs, &self.probes, &answer["probes"]);
            if apart.is_empty() {
                return Ok(true);
            }
            self.pairs = &self.pairs - &apart;
            group.retain(|pair| !apart.contains(pair));
        }
        Ok(true)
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
        subjects
            .extend(description.sigs.iter().filter(|sig| sig.subset).map(|sig| (sig.name.clone(), sig.name.clone())));
        if subjects.is_empty() {
            return Ok(());
        }
        self.runner.variant("variable", "main")?;
        self.variant = true;
        for (subject, expression) in &subjects {
            let stays = subjects.iter().filter(|(other, _)| other != subject).map(|(_, e)| format!(" and {e}' = {e}"));
            let formula = format!("{expression}' != {expression}{}", stays.collect::<String>());
            let label = format!("independent: {subject}");
            let found = self.confirmed(Kind::Independent, "variable", &label, Formula::Expression(&formula), 2)?;
            let detail = match found {
                Some(true) => "not shown derivable".into(),
                Some(false) => format!(
                    "fixed by the other declarations up to scope {}: make it a derived term, a function, or give it a fact of its own",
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
        let checked = |assertion: &&Paragraph| {
            description.commands.iter().any(|command| command.check && command.names.as_ref() == Some(&assertion.name))
        };
        // Alloy names an assertion after a `check` that is a block, with a `$`.
        let unasked = description.assertions.iter().filter(|a| !a.name.contains('$') && !checked(a));
        for assertion in unasked {
            let name = &assertion.name;
            let detail = format!("no command checks it, so that nothing tried to break it: add `check {name}`");
            self.verdict(Kind::Asserted, name.clone(), Outcome::Failed, detail).line = Some(assertion.span.line);
        }
        for (index, command) in description.commands.iter().enumerate() {
            let stated =
                description.assertions.iter().find(|a| command.check && command.names.as_ref() == Some(&a.name));
            let line = stated.map_or(command.span.line, |assertion| assertion.span.line);
            let sentence = sentence::above(self.context.text, line);
            let claim = |counterexample| Some(Claim { check: command.check, sentence, counterexample });
            *self.report.runs.entry(Kind::Asserted.word().to_owned()).or_default() += 1;
            let answer = match self.runner.command("main", index) {
                Ok(answer) => answer,
                Err(Failure::Deadline) => {
                    self.report.undecided += 1;
                    let detail = self.undecided();
                    let verdict = self.verdict(Kind::Asserted, command.label.clone(), Outcome::Undecided, detail);
                    (verdict.line, verdict.claim) = (Some(line), claim(None));
                    self.restart()?;
                    continue;
                }
                Err(error) => return Err(error),
            };
            let ms = u128::from(answer["ms"].as_u64().unwrap_or(0));
            self.record(Kind::Asserted, format!("asserted: {}, at its own scope", command.label), ms);
            let wanted = match command.expects {
                -1 => !command.check,
                expects => expects > 0,
            };
            let found = satisfiable(&answer);
            let nothing = || format!("nothing satisfies it at its scope, `{}`", command.scope);
            let detail = if wanted && !found { nothing() } else { String::new() };
            let counterexample = (found && !wanted).then(|| Counterexample::read(&answer["case"], &description.sigs));
            let counterexample = counterexample.transpose()?;
            let verdict = self.verdict(Kind::Asserted, command.label.clone(), Outcome::of(found == wanted), detail);
            (verdict.line, verdict.claim) = (Some(line), claim(counterexample));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
        let probes = [probe("a", "R"), probe("c", "R"), probe("d", "R")];
        let pairs = pairs(&probes);
        let values = json!({"a": "h1", "c": "h1", "d": "h2"});
        assert_eq!(told_apart(&pairs, &probes, &values), BTreeSet::from([(0, 2), (1, 2)]));
        assert!(told_apart(&pairs, &probes, &json!({})).is_empty());
    }
}
