// SPDX-License-Identifier: EUPL-1.2
//! When a claim breaks, the owner is asked: its counterexample is the case of a question. Until somebody asks it,
//! the claim fails the check; while the question is open, it awaits the owner.

use super::check::Level;
use super::command_line::Stop;
use super::project::{Found, Project, last};
use super::{question_answered, recorded, terminal};
use crate::claim::{self, Outcome, Report, Verdict};
use crate::journal::{Event, What};
use crate::question::{Ending, Known, Question};

/// How the counterexample of a claim may end, where its asker says no better.
const ENDINGS: [&str; 2] = [
    "This cannot happen: the sentence stands, and the claims lack what forbids it.",
    "This can happen: the sentence says too much.",
];

/// What to do of a `run` that breaks because nothing satisfies it, which is a scope too small more often than a
/// question.
const NOTHING_FOUND: &str = "raise the scope, to at least one atom for each moment that it names, or mend the action \
                             that forbids one of its steps";

/// What to do of a `check` that breaks because it finds no counterexample where it expects one.
const NOTHING_BROKEN: &str = "remove `expect 1`, or mend the assertion";

/// How to ask about either, whose case the solver cannot give.
const TOLD_BY_ITS_ASKER: &str = "to ask the owner instead, write the case and its two endings in case.toml: ";

/// What to do of a claim that several concepts keep, when it breaks. No question is asked of it: where the code is wrong,
/// neither of its two endings would be true.
const TIED: &str = "look first at the code that joins these concepts, then at what this file says of that code; where the \
                    doubt is what one of them means, ask the owner about that one";

/// What to do of a `run` of theirs that finds nothing: no code is at fault.
const TIED_FOR_NOTHING: &str = "raise the scope, to at least one atom for each thing that it names; where it leaves out \
                                what the code does, to see a promise break, no promise here needs that, or something \
                                else in this file says it too";

/// What the check says of a claim that breaks, from its line on; the claim of several concepts comes with none.
pub fn told(project: &Project, found: Option<&Found>, verdict: &Verdict) -> (Level, String) {
    let check = verdict.claim.as_ref().is_some_and(|claim| claim.check);
    let Some(found) = found else {
        let (shown, advice) = match (case(verdict), check) {
            (Some(case), _) => (case, TIED),
            (None, true) => (vec![verdict.detail.clone()], NOTHING_BROKEN),
            (None, false) => (vec![verdict.detail.clone()], TIED_FOR_NOTHING),
        };
        return (Level::Error, [vec![breaks(verdict)], shown, vec![advice.into()]].concat().join("\n  "));
    };
    let mut open = question_answered::open_about(project, found);
    if let Some((id, _)) = open.find(|(_, question)| question.from == from(&verdict.subject)) {
        return (Level::Awaiting, format!("{}, asked in {id}", breaks(verdict)));
    }
    let without_case = |advice: &str| (vec![verdict.detail.clone(), advice.into()], TOLD_BY_ITS_ASKER, " < case.toml");
    let (shown, how, input) = match (case(verdict), check) {
        (Some(case), _) => (case, "", ""),
        (None, true) => without_case(NOTHING_BROKEN),
        (None, false) => without_case(NOTHING_FOUND),
    };
    let next = match verdict.subject.split_once('$') {
        Some((command, _)) => format!("name it, as `{command} <name> {{ ... }}`, to put it to the owner as a question"),
        None => {
            // The last part of a folder may name another concept, or several.
            let named = Some(last(&found.folder)).filter(|last| project.is_named(found, last)).unwrap_or(&found.folder);
            let claim = terminal::word(&format!("{named}.{}", verdict.subject));
            format!("{how}four-loops question ask <id> --claim {claim}{input}")
        }
    };
    (Level::Error, [vec![breaks(verdict)], shown, vec![next]].concat().join("\n  "))
}

/// What is known of the question that a claim raises, named as `run.EndsOnce`, when it breaks.
pub fn known(project: &Project, named: &str) -> Result<Known, Stop> {
    let unnamed = || Stop::Unable(format!("--claim {named:?} names no claim: write one such as `run.EndsOnce`"));
    let (concept, label) = named.rsplit_once('.').ok_or_else(unnamed)?;
    let found = project.concept(concept)?;
    let none = || Stop::Unable(format!("{} has no claim named {label:?} that the check tries", found.name));
    let item = found.claims.as_ref().ok_or_else(none)?;
    let report = claim::check(std::slice::from_ref(item), &project.settings.claims, false).remove(0);
    let report = report.map_err(|failure| Stop::Refused(format!("nothing is known of {named}: {failure}")))?;
    if let Some(Verdict { kind, subject, detail, .. }) = report.ended() {
        let reason = format!("{}: {subject}: {detail}", kind.word());
        return Err(Stop::Refused(format!("nobody knows whether {named} breaks: {reason}")));
    }
    let verdict = verdict(&report, label).filter(|verdict| verdict.subject == label).ok_or_else(none)?;
    // Each line is a paragraph, which a dialog keeps apart from the next.
    let case = case(verdict).map(|case| [vec![breaks(verdict)], case].concat().join("\n\n"));
    let endings = ENDINGS.map(|happens| Ending { happens: happens.into(), says: None });
    let endings = if case.is_some() { endings.into() } else { Vec::new() };
    match verdict.outcome {
        Outcome::Failed => Ok(Known { about: found.name.clone(), from: from(label), case, endings }),
        Outcome::Passed => Err(Stop::Refused(format!("{named} does not break: there is nothing to ask"))),
        Outcome::Undecided | Outcome::Unaskable => {
            Err(Stop::Refused(format!("nobody knows whether {named} breaks: {}", verdict.detail)))
        }
    }
}

/// The verdict of the claim of this name, which several commands may state, such as an assertion that is checked at two
/// scopes: it breaks when one of them breaks it, else it has no verdict while one of them has none.
pub fn verdict<'r>(report: &'r Report, claim: &str) -> Option<&'r Verdict> {
    let stating = report.verdicts.iter().filter(|verdict| verdict.claim.is_some() && name(verdict) == claim);
    stating.min_by_key(|verdict| (verdict.outcome != Outcome::Failed, verdict.outcome == Outcome::Passed))
}

/// The claim whose break raised a question, by its name, when one did: a name is one word, where whoever asks may
/// write a sentence that begins as this does.
pub fn raised(question: &Question) -> Option<&str> {
    question.from.strip_prefix(&from("")).filter(|name| !name.contains(char::is_whitespace))
}

/// What the journal is to say of a claim, once its verdict is known: that it breaks, with its counterexample, or
/// that it holds; under no concept, for one that several keep.
pub fn event(found: Option<&Found>, verdict: &Verdict) -> Option<Event> {
    let (what, said) = match verdict.outcome {
        Outcome::Passed => (What::ClaimHolds, None),
        Outcome::Failed => {
            let case = case(verdict).map(|lines| lines.join("\n"));
            (What::ClaimBroken, Some(case.unwrap_or_else(|| verdict.detail.clone())))
        }
        Outcome::Undecided | Outcome::Unaskable => return None,
    };
    let (name, concept) = (Some(name(verdict)), found.map(|found| found.name.clone()));
    Some(Event { name, concept, said, ..recorded::event(what) })
}

/// What a message calls a claim: the name of its command, or that it has none.
pub fn name(verdict: &Verdict) -> String {
    match verdict.subject.split_once('$') {
        Some((command, _)) => format!("a `{command}` without a name"),
        None => verdict.subject.clone(),
    }
}

/// Where a question says that it comes from, for a claim of this name.
fn from(label: &str) -> String {
    format!("claim {label}")
}

fn breaks(verdict: &Verdict) -> String {
    let sentence = verdict.claim.as_ref().and_then(|claim| claim.sentence.as_ref());
    let sentence = sentence.map(|sentence| format!(": \"{sentence}\"")).unwrap_or_default();
    format!("{} breaks{sentence}", name(verdict))
}

/// The lines of the case that breaks a claim; none for one that breaks because it finds nothing.
fn case(verdict: &Verdict) -> Option<Vec<String>> {
    verdict.claim.as_ref()?.counterexample.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::{Claim, Kind};

    /// As `docs/reference/claims.md` says of several commands that state one claim, whatever their order.
    #[test]
    fn a_claim_breaks_by_one_of_its_commands_and_holds_by_them_all() {
        let stated = |outcome| Verdict {
            kind: Kind::Asserted,
            subject: "Few".into(),
            line: None,
            claim: Some(Claim { check: true, sentence: None, counterexample: None }),
            outcome,
            detail: String::new(),
            conflicts: Vec::new(),
        };
        let [breaks, unknown, holds] = [Outcome::Failed, Outcome::Undecided, Outcome::Passed];
        for (outcomes, expected) in [
            ([unknown, breaks, holds], breaks),
            ([holds, unknown, breaks], breaks),
            ([holds, unknown, holds], unknown),
            ([holds, holds, holds], holds),
        ] {
            let report = Report { verdicts: outcomes.map(stated).into(), ..Report::default() };
            assert_eq!(verdict(&report, "Few").map(|verdict| verdict.outcome), Some(expected), "{outcomes:?}");
        }
    }
}
