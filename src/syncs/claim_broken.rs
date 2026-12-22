//! When a claim breaks, the owner is asked: its counterexample is the case of a question. Until somebody asks it,
//! the claim fails the check; while the question is open, it awaits the owner.

use super::check::Level;
use super::command_line::Stop;
use super::project::{Found, Project};
use super::terminal;
use crate::acceptance;
use crate::claim::{self, Kind, Outcome, Verdict};
use crate::question::{Ending, Known, Question};

/// How the case of a claim that breaks may end, where its asker says no better.
const ENDINGS: [&str; 2] = [
    "This cannot happen: the sentence stands, and the claims lack what forbids it.",
    "This can happen: the sentence says too much.",
];

/// What the check says of a claim that breaks, from its line on.
pub fn told(project: &Project, found: &Found, item: &claim::Item, verdict: &Verdict) -> (Level, String) {
    let about = |question: &Question| {
        question.answer.is_none()
            && question.from == from(&verdict.subject)
            && acceptance::key(&question.about) == acceptance::key(&found.item.name)
    };
    let mut questions = project.questions.iter();
    if let Some((id, _)) = questions.find(|(_, question)| question.as_ref().is_ok_and(about)) {
        return (Level::Awaiting, format!("{}, asked in {id}", breaks(verdict)));
    }
    let next = match verdict.subject.split_once('$') {
        Some((command, _)) => format!("name it, as `{command} <name> {{ ... }}`, to put it to the owner as a question"),
        None => {
            // The last part of a folder may name another concept, or several.
            let own = |concept: &Found| concept.concept.folder == found.concept.folder;
            let named = if project.concept(&item.name).is_ok_and(own) { &item.name } else { &found.concept.folder };
            let claim = format!("{named}.{}", verdict.subject);
            let plain = claim.chars().all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c));
            format!("four-loops question ask <id> --claim {}", if plain { claim } else { terminal::quoted(&claim) })
        }
    };
    let shown = case(verdict).unwrap_or_else(|| vec![verdict.detail.clone()]);
    (Level::Error, [vec![breaks(verdict)], shown, vec![next]].concat().join("\n  "))
}

/// What is known of the question that a claim raises, named as `run.EndsOnce`, when it breaks.
pub fn known(project: &Project, named: &str) -> Result<Known, Stop> {
    let unnamed = || Stop::Unable(format!("--claim {named:?} names no claim: write one such as `run.EndsOnce`"));
    let (concept, label) = named.rsplit_once('.').ok_or_else(unnamed)?;
    let found = project.concept(concept)?;
    let none = || Stop::Unable(format!("{} has no claim named {label:?} that the check tries", found.item.name));
    let item = found.claims.as_ref().ok_or_else(none)?;
    let report = claim::check(std::slice::from_ref(item), &project.settings.claims, false).remove(0);
    let report = report.map_err(|failure| Stop::Refused(format!("nothing is known of {named}: {failure}")))?;
    // Either of these ends the check before any claim is tried.
    let ends = |verdict: &&Verdict| {
        matches!(verdict.kind, Kind::Static | Kind::Consistent) && verdict.outcome != Outcome::Passed
    };
    if let Some(Verdict { kind, subject, detail, .. }) = report.verdicts.iter().find(ends) {
        let reason = format!("{}: {subject}: {detail}", kind.word());
        return Err(Stop::Refused(format!("nobody knows whether {named} breaks: {reason}")));
    }
    let mut verdicts = report.verdicts.iter().filter(|verdict| verdict.claim.is_some() && verdict.subject == label);
    // Two commands may bear one name, such as an assertion that is checked at two scopes.
    let first = verdicts.clone().next().ok_or_else(none)?;
    let verdict = verdicts.find(|verdict| verdict.outcome == Outcome::Failed).unwrap_or(first);
    match verdict.outcome {
        Outcome::Failed => Ok(Known {
            about: found.item.name.clone(),
            from: from(label),
            case: case(verdict).map(|case| [vec![breaks(verdict)], case].concat().join("\n")),
            endings: ENDINGS.map(|happens| Ending { happens: happens.into(), says: None }).into(),
        }),
        Outcome::Passed => Err(Stop::Refused(format!("{named} does not break: there is nothing to ask"))),
        Outcome::Undecided | Outcome::Unaskable => {
            Err(Stop::Refused(format!("nobody knows whether {named} breaks: {}", verdict.detail)))
        }
    }
}

/// Whether a question came from a claim that breaks.
pub fn raised(question: &Question) -> bool {
    question.from.starts_with(&from(""))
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
    verdict.claim.as_ref()?.counterexample.as_ref().map(claim::Counterexample::lines)
}
