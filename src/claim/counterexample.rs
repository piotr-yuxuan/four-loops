//! The case that breaks a claim: data as the runner gives it, then the lines that a person reads.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::description::Sig;

/// An instance that should not be: the claim's variables, then every atom, in the order of the
/// signatures that declare them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counterexample {
    pub variables: Vec<Variable>,
    pub atoms: Vec<Atom>,
}

/// A variable of the claim, with its atoms, or its tuples such as `Run$0 -> Done$0`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variable {
    pub name: String,
    pub value: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Atom {
    pub name: String,
    /// The subset signatures that hold it.
    pub within: Vec<String>,
    /// Each field that it has, by its label, with what the field gives it: tuples such as
    /// `Run$0 -> Done$0`.
    pub fields: Vec<(String, Vec<String>)>,
}

/// What the runner answers: the atoms by signature, the tuples by `Sig.field`.
#[derive(Deserialize)]
struct Case {
    variables: Vec<Variable>,
    atoms: BTreeMap<String, Vec<String>>,
    facts: BTreeMap<String, Vec<Vec<String>>>,
}

impl Counterexample {
    /// Reads the runner's `case`, by the signatures of the claims.
    pub fn read(case: &Value, sigs: &[Sig]) -> Result<Counterexample, String> {
        let case: Case = Case::deserialize(case).map_err(|error| format!("the runner's counterexample: {error}"))?;
        let of = |sig: &Sig| case.atoms.get(&sig.name).map(Vec::as_slice).unwrap_or_default();
        let mut atoms: Vec<Atom> = Vec::new();
        for name in sigs.iter().flat_map(of) {
            if atoms.iter().any(|atom| atom.name == *name) {
                continue;
            }
            let holders = || sigs.iter().filter(|sig| of(sig).contains(name));
            let fields = holders().flat_map(|sig| &sig.fields).map(|field| {
                let tuples = case.facts.get(&field.name).into_iter().flatten();
                let own = tuples.filter(|tuple| tuple.first() == Some(name)).map(|tuple| tuple[1..].join(" -> "));
                (field.name.rsplit('.').next().unwrap_or(&field.name).to_owned(), own.collect())
            });
            atoms.push(Atom {
                name: name.clone(),
                within: holders().filter(|sig| sig.subset).map(|sig| sig.name.clone()).collect(),
                fields: fields.collect(),
            });
        }
        Ok(Counterexample { variables: case.variables, atoms })
    }

    /// The case as `docs/reference/claims.md` writes it, without its indentation: the variables; the
    /// atoms that they name, then the others, one line each; the atoms of which there is nothing to tell. Where
    /// the variables name moments, any other is left out, unless a field leads to it.
    pub fn lines(&self) -> Vec<String> {
        let values = self.variables.iter().map(|variable| match variable.value.as_slice() {
            [one] => format!("{} = {one}", variable.name),
            some => format!("{} = {{{}}}", variable.name, some.join(", ")),
        });
        let values = values.collect::<Vec<_>>().join(", ");
        let named: Vec<&str> =
            self.variables.iter().flat_map(|variable| &variable.value).flat_map(|tuple| tuple.split(" -> ")).collect();
        let place = |atom: &&Atom| named.iter().position(|name| *name == atom.name).unwrap_or(named.len());
        let mut atoms: Vec<&Atom> = self.atoms.iter().collect();
        atoms.sort_by_key(place);
        // The solver fills its scope with moments, atoms of `State`: where the claim names some, the others are
        // no part of it. Any other atom may be what breaks the claim, though no variable names it.
        let is_moment = |name: &str| name.starts_with("State$");
        let names_moments = named.iter().any(|name| is_moment(name));
        let tuples: Vec<&String> =
            self.atoms.iter().flat_map(|atom| &atom.fields).flat_map(|(_, tuples)| tuples).collect();
        let is_led_to = |name: &str| tuples.iter().any(|tuple| tuple.split(" -> ").any(|atom| atom == name));
        atoms.retain(|Atom { name, .. }| {
            !names_moments || !is_moment(name) || named.contains(&name.as_str()) || is_led_to(name)
        });
        let (told, bare): (Vec<&Atom>, Vec<&Atom>) =
            atoms.into_iter().partition(|atom| !(atom.within.is_empty() && atom.fields.is_empty()));
        let bare = bare.iter().map(|atom| atom.name.as_str()).collect::<Vec<_>>().join(", ");
        let told = told.iter().map(|atom| {
            let within = atom.within.iter().map(|sig| format!("in {sig}"));
            let fields = atom.fields.iter().map(|(field, tuples)| match tuples.as_slice() {
                [] => format!("{field} nothing"),
                some => format!("{field} {}", some.join(", ")),
            });
            format!("{}: {}", atom.name, within.chain(fields).collect::<Vec<_>>().join("; "))
        });
        std::iter::once(values).chain(told).chain([bare]).filter(|line| !line.is_empty()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::description::{Field, Span};
    use serde_json::json;

    /// A signature with these fields; the case depends on nothing else of it.
    fn sig(name: &str, subset: bool, fields: &[&str]) -> Sig {
        let span = Span { file: String::new(), line: 1, column: 1, end_line: 1, end_column: 1 };
        let field = |field: &&str| Field {
            name: format!("{name}.{field}"),
            span: span.clone(),
            kind: String::new(),
            var: false,
        };
        Sig {
            name: name.into(),
            span: span.clone(),
            is_abstract: false,
            multiplicity: "set".into(),
            var: false,
            subset,
            parents: vec![],
            fields: fields.iter().map(field).collect(),
            refs: vec![],
        }
    }

    /// The case of `docs/reference/claims.md`, *A claim that breaks*.
    #[test]
    fn a_case_is_told_as_the_reference_writes_it() {
        let sigs = [
            sig("Work", false, &[]),
            sig("Outcome", false, &[]),
            sig("Done", false, &[]),
            sig("Failed", false, &[]),
            sig("Interrupted", false, &[]),
            sig("Run", false, &["work"]),
            sig("State", false, &["started", "outcome"]),
        ];
        let case = json!({
            "variables": [
                {"name": "pre", "value": ["State$1"]},
                {"name": "post", "value": ["State$2"]},
                {"name": "r", "value": ["Run$0"]},
            ],
            "atoms": {
                "Work": ["Work$0"], "Outcome": ["Done$0", "Failed$0", "Interrupted$0"], "Interrupted": ["Interrupted$0"], "Done": ["Done$0"], "Failed": ["Failed$0"],
                "Run": ["Run$0"], "State": ["State$0", "State$1", "State$2"],
            },
            "facts": {
                "Run.work": [["Run$0", "Work$0"]],
                "State.started": [["State$1", "Run$0"], ["State$2", "Run$0"]],
                "State.outcome": [["State$1", "Run$0", "Failed$0"], ["State$2", "Run$0", "Done$0"]],
            },
        });
        let page = include_str!("../../docs/reference/claims.md");
        let (_, told) = page.split_once("EndsOnce breaks: \"A run ends once.\"\n").unwrap();
        let told: Vec<&str> = told.lines().map_while(|line| line.strip_prefix("  ")).collect();
        let (question, told) = told.split_last().unwrap();
        assert!(question.starts_with("four-loops question ask"), "the last line is no part of the case");
        assert_eq!(Counterexample::read(&case, &sigs).unwrap().lines(), told);
    }

    /// The case met on 22 December 2026: two moments that no story could hold filled half of the case.
    #[test]
    fn a_case_leaves_out_what_the_claim_does_not_touch() {
        let sigs = [
            sig("Work", false, &[]),
            sig("Run", false, &["work", "after"]),
            sig("Idle", true, &[]),
            sig("State", false, &["started"]),
        ];
        let case = json!({
            "variables": [{"name": "s", "value": ["State$2"]}],
            "atoms": {
                "Work": ["Work$0", "Work$1"], "Run": ["Run$0", "Run$1", "Run$2"], "Idle": ["Run$2"],
                "State": ["State$0", "State$1", "State$2"],
            },
            "facts": {
                "State.started": [["State$0", "Run$2"], ["State$1", "Run$0"], ["State$2", "Run$0"], ["State$2", "7"]],
                "Run.work": [["Run$0", "Work$0"], ["Run$1", "Work$0"], ["Run$2", "Work$1"]],
                // From one to the other and back.
                "Run.after": [["Run$0", "Run$1"], ["Run$1", "Run$0"], ["Run$2", "Run$0"]],
            },
        });
        let mut case = Counterexample::read(&case, &sigs).unwrap();
        let told = [
            "s = State$2",
            "State$2: started Run$0, 7",
            "Run$0: work Work$0; after Run$1",
            "Run$1: work Work$0; after Run$0",
            "Run$2: in Idle; work Work$1; after Run$0",
            "Work$0, Work$1",
        ];
        assert_eq!(case.lines(), told);
        // Where the claim names no moment, any of them may be what breaks it.
        for value in [vec![], vec!["3".into()], vec!["Run$0".into()]] {
            case.variables[0].value = value;
            assert_eq!(case.lines().len(), 8, "{:#?}", case.lines());
        }
    }

    /// `next` leads from one moment to another, so that the line of the first speaks of the second.
    #[test]
    fn a_case_keeps_a_moment_to_which_a_field_leads() {
        let case = json!({
            "variables": [{"name": "s", "value": ["State$0"]}],
            "atoms": {"State": ["State$0", "State$1", "State$2"]},
            "facts": {"State.next": [["State$0", "State$1"]]},
        });
        let case = Counterexample::read(&case, &[sig("State", false, &["next"])]).unwrap();
        assert_eq!(case.lines(), ["s = State$0", "State$0: next State$1", "State$1: next nothing"]);
    }

    /// What breaks each of these claims is an atom that no variable names, and to which nothing leads.
    #[test]
    fn a_case_keeps_the_atoms_that_break_the_claim() {
        let sigs = [sig("Book", false, &[]), sig("Loan", false, &["of"]), sig("Librarian", false, &[])];
        let case = |name: &str, value: &str| {
            let case = json!({
                "variables": [{"name": name, "value": [value]}],
                "atoms": {
                    "Book": ["Book$0"], "Loan": ["Loan$0", "Loan$1"], "Librarian": ["Librarian$0", "Librarian$1"],
                },
                "facts": {"Loan.of": [["Loan$0", "Book$0"], ["Loan$1", "Book$0"]]},
            });
            Counterexample::read(&case, &sigs).unwrap().lines()
        };
        // `all b: Book | lone of.b`, and `all b: Book | lone Librarian`.
        let told = ["b = Book$0", "Loan$0: of Book$0", "Loan$1: of Book$0", "Book$0, Librarian$0, Librarian$1"];
        assert_eq!(case("b", "Book$0"), told);
        // `all l: Loan | lone l.of.~of`.
        assert_eq!(case("l", "Loan$0"), [["l = Loan$0"].as_slice(), &told[1..]].concat());
    }

    #[test]
    fn values_and_subsets_are_told_and_a_case_may_have_no_variable() {
        let sigs = [sig("Book", false, &[]), sig("Lent", true, &["to"]), sig("Reader", false, &[])];
        let case = json!({
            "variables": [{"name": "some", "value": ["Book$0", "Book$1"]}, {"name": "none", "value": []}],
            "atoms": {"Book": ["Book$0", "Book$1"], "Lent": ["Book$1"], "Reader": ["Reader$0", "Reader$1"]},
            "facts": {"Lent.to": [["Book$1", "Reader$0"], ["Book$1", "Reader$1"]]},
        });
        let mut case = Counterexample::read(&case, &sigs).unwrap();
        let atoms = ["Book$1: in Lent; to Reader$0, Reader$1", "Book$0, Reader$0, Reader$1"];
        assert_eq!(case.lines(), [["some = {Book$0, Book$1}, none = {}"].as_slice(), &atoms].concat());
        case.variables.clear();
        assert_eq!(case.lines(), atoms);
    }
}
