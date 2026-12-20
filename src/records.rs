//! Decision records and difference records: one TOML file each, under `decisions/` and
//! `differences/`, named after their identifier.
//!
//! A decision is a ruling, proposed until the owner accepts it, or an open question, which blocks
//! what depends on it. A difference is a known place where the code
//! and the specification disagree, with its class and its disposition.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use toml::value::Datetime;

use crate::store::Concepts;

/// A ruling or an open question.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub id: String,
    pub kind: DecisionKind,
    pub status: DecisionStatus,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<Datetime>,
    /// The ruling or the question, as stated.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rationale: String,
    /// Decisions that this one cites.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cites: Vec<String>,
    /// For a superseded ruling or a settled question: the decision that did it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// Rulings that give way to this one once the owner accepts it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supersedes: Vec<String>,
    /// Names that this ruling retires, each checked for good by the hook and the sweep.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retires: Vec<Retirement>,
    /// Recorded while the store was frozen, and not yet acknowledged by the owner.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pending: bool,
    /// Each time that the owner accepted this ruling; none for one that was accepted before
    /// four-loops kept them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acceptance: Vec<Acceptance>,
}

/// The owner's acceptance of a ruling, and of the specification as they were shown it.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Acceptance {
    pub on: Datetime,
    /// What the owner answered, as they typed it.
    pub words: String,
    /// The digest of the specification, `Lock::specification`, when the acceptance is of it too:
    /// it followed this ruling, or was one that the owner had accepted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub specification: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DecisionKind {
    Ruling,
    OpenQuestion,
}

/// A ruling is proposed, accepted, superseded or withdrawn; a question is open, settled or
/// withdrawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DecisionStatus {
    Open,
    Proposed,
    Accepted,
    Settled,
    Superseded,
    Withdrawn,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Retirement {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaced_by: Option<String>,
}

impl Decision {
    /// Whether this is a ruling that the owner accepted, and that no other has superseded.
    pub fn authorises(&self) -> bool {
        self.kind == DecisionKind::Ruling && self.status == DecisionStatus::Accepted && !self.pending
    }

    /// Whether this is a ruling that the owner accepted, superseded since or not.
    pub fn taken(&self) -> bool {
        let taken = matches!(self.status, DecisionStatus::Accepted | DecisionStatus::Superseded);
        self.kind == DecisionKind::Ruling && taken
    }

    /// Whether this is a ruling that awaits the owner's acceptance.
    pub fn proposed(&self) -> bool {
        self.kind == DecisionKind::Ruling && self.status == DecisionStatus::Proposed
    }
}

/// A known divergence between code and specification.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Difference {
    pub id: String,
    pub concepts: Vec<String>,
    pub class: DifferenceClass,
    pub summary: String,
    /// Where it shows: a failing test, a scenario, a review finding, a file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<String>,
    pub disposition: Disposition,
    /// For an accepted difference: the date its acceptance ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<Datetime>,
    /// The decision that set the disposition; required for a defect of the definition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruling: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opened: Option<Datetime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<Datetime>,
    /// The change that closed it: a commit, a plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_by: Option<String>,
    /// Recorded while the store was frozen, and not yet acknowledged by the owner.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pending: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DifferenceClass {
    CodeDefect,
    DefinitionDefect,
    Aspiration,
    IntendedGap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Disposition {
    Acknowledged,
    ToRemove,
    Accepted,
    Permanent,
}

/// A problem with the records, named by the record's identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub id: String,
    pub message: String,
}

/// What the owner accepted, act by act: the acceptances of the rulings that they accepted, and none
/// that another record holds, which no command gave it.
pub fn acceptances(decisions: &[Decision]) -> impl Iterator<Item = &Acceptance> {
    decisions.iter().filter(|decision| decision.taken()).flat_map(|decision| &decision.acceptance)
}

/// The names that the rulings in force retire, each with the ruling that retires it.
pub fn retirements(decisions: &[Decision]) -> impl Iterator<Item = (&Decision, &Retirement)> {
    let accepted = decisions.iter().filter(|decision| decision.status == DecisionStatus::Accepted);
    accepted.flat_map(|decision| decision.retires.iter().map(move |retirement| (decision, retirement)))
}

/// The problems of a set of decisions: identifiers unique and well formed, statuses that fit
/// their kind, and references to decisions that exist.
pub fn decision_problems(decisions: &[Decision]) -> Vec<Problem> {
    let ids: BTreeSet<&str> = decisions.iter().map(|d| d.id.as_str()).collect();
    let mut problems = identifier_problems(decisions.iter().map(|d| d.id.as_str()));
    for decision in decisions {
        let mut problem = |message: String| problems.push(Problem { id: decision.id.clone(), message });
        let fits = match decision.kind {
            DecisionKind::Ruling => !matches!(decision.status, DecisionStatus::Open | DecisionStatus::Settled),
            DecisionKind::OpenQuestion => !matches!(
                decision.status,
                DecisionStatus::Proposed | DecisionStatus::Accepted | DecisionStatus::Superseded
            ),
        };
        if !fits {
            problem(format!("a {:?} cannot be {:?}", decision.kind, decision.status));
        }
        for cited in decision.cites.iter().chain(&decision.by).chain(&decision.supersedes) {
            if !ids.contains(cited.as_str()) {
                problem(format!("cites {cited}, which no record holds"));
            }
        }
        if decision.status == DecisionStatus::Superseded && decision.by.is_none() {
            problem("says which decision superseded it, under `by`".into());
        }
    }
    problems
}

/// The problems of the differences against the decisions, the concepts that the stores define
/// and today's date: identifiers unique and well formed, references that resolve, a ruling for
/// every defect of the definition, no acceptance past its date, permanence only for an intended
/// gap.
pub fn difference_problems(
    differences: &[Difference],
    decisions: &[Decision],
    concepts: &Concepts,
    today: Datetime,
) -> Vec<Problem> {
    let ids: BTreeSet<&str> = decisions.iter().map(|d| d.id.as_str()).collect();
    let mut problems = identifier_problems(differences.iter().map(|d| d.id.as_str()));
    for difference in differences {
        let mut problem = |message: String| problems.push(Problem { id: difference.id.clone(), message });
        difference.concepts.iter().filter_map(|concept| unknown(concept, concepts)).for_each(&mut problem);
        match &difference.ruling {
            Some(ruling) if !ids.contains(ruling.as_str()) => problem(format!("cites {ruling}, which no record holds")),
            None if difference.class == DifferenceClass::DefinitionDefect => {
                problem("is a defect of the definition: it needs a ruling or an open question, under `ruling`".into())
            }
            _ => {}
        }
        let open = difference.closed.is_none();
        match (difference.disposition, difference.until) {
            (Disposition::Accepted, None) => {
                problem("is accepted: it needs the date its acceptance ends, `until`".into())
            }
            (Disposition::Accepted, Some(until)) if open && until.to_string() < today.to_string() => {
                problem(format!("was accepted until {until}, which has passed"))
            }
            (Disposition::Permanent, _) if difference.class != DifferenceClass::IntendedGap => {
                problem("is permanent, which only an intended gap may be".into())
            }
            _ => {}
        }
    }
    problems
}

/// Why a difference cannot name a concept, if it cannot: no store defines it; or the store that
/// `<folder>: <name>` names does not; or several stores define it, and the bare name does not
/// say whose.
fn unknown(concept: &str, concepts: &Concepts) -> Option<String> {
    let (folder, name) = concept.split_once(": ").map_or((None, concept), |(folder, name)| (Some(folder), name));
    let Some(stores) = concepts.get(name) else {
        return Some(format!("names the concept {concept}, which the store does not define"));
    };
    match folder {
        Some(folder) if !stores.contains(folder) => {
            Some(format!("names {name} of {folder}, which that store does not define"))
        }
        None if stores.len() > 1 => {
            let folders: Vec<&str> = stores.iter().map(String::as_str).collect();
            Some(format!("names {name}, which several stores define, {}: write `<folder>: {name}`", folders.join(", ")))
        }
        _ => None,
    }
}

/// What an identifier of a record is, as a refusal says it.
const IDENTIFIER: &str = "a letter or a digit, then letters, digits, `.`, `_` and `-`";

/// The problems of the identifiers of one kind of record: each recorded once, and well formed.
fn identifier_problems<'a>(ids: impl Iterator<Item = &'a str>) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            problems.push(Problem { id: id.to_owned(), message: "is recorded twice".into() });
        }
        if !well_formed(id) {
            problems.push(Problem { id: id.to_owned(), message: format!("is not an identifier: {IDENTIFIER}") });
        }
    }
    problems
}

/// The identifier of a new record, or why it is not one, before it names the record's file.
pub fn identifier(id: &str) -> Result<&str, String> {
    if well_formed(id) { Ok(id) } else { Err(format!("{id:?} is not an identifier: {IDENTIFIER}")) }
}

/// Whether a text is an identifier of a record: a letter or a digit, so that a date may start
/// it, then letters, digits, `.`, `_`, `-`.
pub fn well_formed(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_alphanumeric())
        && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ruling(id: &str) -> Decision {
        Decision {
            id: id.into(),
            kind: DecisionKind::Ruling,
            status: DecisionStatus::Accepted,
            title: "t".into(),
            date: None,
            text: String::new(),
            rationale: String::new(),
            cites: vec![],
            by: None,
            supersedes: vec![],
            retires: vec![],
            pending: false,
            acceptance: vec![],
        }
    }

    fn difference(id: &str, class: DifferenceClass, disposition: Disposition) -> Difference {
        Difference {
            id: id.into(),
            concepts: vec!["Write".into()],
            class,
            summary: "s".into(),
            evidence: vec![],
            disposition,
            until: None,
            ruling: None,
            opened: None,
            closed: None,
            closed_by: None,
            pending: false,
        }
    }

    fn date(text: &str) -> Datetime {
        text.parse().unwrap()
    }

    #[test]
    fn a_record_reads_from_toml_and_refuses_unknown_fields() {
        let text = "id = \"R12\"\nkind = \"ruling\"\nstatus = \"accepted\"\ntitle = \"A contribute write keeps its target\"\n\
                    date = 2026-11-20\nretires = [{ name = \"Holder\", replaced_by = \"Piece\" }]\n";
        let decision: Decision = toml::from_str(text).unwrap();
        assert!(decision.authorises());
        assert_eq!(decision.retires[0].replaced_by.as_deref(), Some("Piece"));
        assert!(toml::from_str::<Decision>(&format!("{text}colour = \"red\"\n")).is_err());
    }

    #[test]
    fn only_an_accepted_ruling_that_is_not_pending_authorises() {
        let mut decision = ruling("R1");
        decision.pending = true;
        assert!(!decision.authorises());
        decision.pending = false;
        decision.kind = DecisionKind::OpenQuestion;
        decision.status = DecisionStatus::Open;
        assert!(!decision.authorises());
    }

    #[test]
    fn decisions_with_bad_identifiers_statuses_or_references_are_problems() {
        let mut superseded = ruling("R3");
        superseded.status = DecisionStatus::Superseded;
        let mut accepted_question = ruling("Q1");
        accepted_question.kind = DecisionKind::OpenQuestion;
        let mut citing = ruling("R2");
        citing.cites = vec!["R9".into()];
        let decisions = [ruling("R1"), ruling("R1"), ruling("-R"), superseded, accepted_question, citing];
        let problems: Vec<String> =
            decision_problems(&decisions).into_iter().map(|p| format!("{}: {}", p.id, p.message)).collect();
        assert_eq!(problems.len(), 5, "{problems:#?}");
        assert!(problems.iter().any(|p| p.starts_with("R1: is recorded twice")));
        assert!(problems.iter().any(|p| p.starts_with("-R: is not an identifier")));
        assert!(well_formed("2026-11-26-kernel") && well_formed("R12") && !well_formed("R 12"));
        assert!(problems.iter().any(|p| p.starts_with("R3: says which decision")));
        assert!(problems.iter().any(|p| p.starts_with("Q1: a OpenQuestion cannot be Accepted")));
        assert!(problems.iter().any(|p| p.starts_with("R2: cites R9")));
    }

    #[test]
    fn differences_need_rulings_dates_and_known_concepts() {
        let concepts = Concepts::from([("Write".to_owned(), BTreeSet::from([String::new()]))]);
        let decisions = [ruling("R12")];
        let mut expired = difference("D1", DifferenceClass::CodeDefect, Disposition::Accepted);
        expired.until = Some(date("2026-11-01"));
        let mut current = difference("D2", DifferenceClass::CodeDefect, Disposition::Accepted);
        current.until = Some(date("2026-12-31"));
        let definition = difference("D3", DifferenceClass::DefinitionDefect, Disposition::ToRemove);
        let permanent = difference("D4", DifferenceClass::Aspiration, Disposition::Permanent);
        let mut unknown = difference("D5", DifferenceClass::IntendedGap, Disposition::Permanent);
        unknown.concepts = vec!["Holder".into()];
        let differences = [expired, current, definition, permanent, unknown];
        let problems = difference_problems(&differences, &decisions, &concepts, date("2026-11-26"));
        let ids: Vec<&str> = problems.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["D1", "D3", "D4", "D5"], "{problems:#?}");
    }
}
