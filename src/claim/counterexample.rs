// SPDX-License-Identifier: EUPL-1.2
//! The case that breaks a claim: data as the runner gives it, then the lines that a person reads.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::description::Sig;

/// An instance that should not be: the variables of the claim, the atoms by signature, and the tuples by `Sig.field`.
#[derive(Debug, Deserialize)]
pub struct Case {
    variables: Vec<Variable>,
    atoms: BTreeMap<String, Vec<String>>,
    facts: BTreeMap<String, Vec<Vec<String>>>,
}

/// A variable of the claim, with its atoms, or its tuples such as `Run$0 -> Done$0`.
#[derive(Debug, Deserialize)]
struct Variable {
    name: String,
    value: Vec<String>,
}

/// The case as `docs/reference/claims.md` writes it, without its indentation: the variables; the
/// atoms that they name, then the others in the order of the signatures that declare them, one line each; the atoms
/// of which there is nothing to tell.
pub fn lines<'s>(case: &Case, sigs: impl IntoIterator<Item = &'s Sig>) -> Vec<String> {
    let sigs: Vec<&Sig> = sigs.into_iter().collect();
    let values = case.variables.iter().map(|variable| match variable.value.as_slice() {
        [one] => format!("{} = {one}", variable.name),
        some => format!("{} = {{{}}}", variable.name, some.join(", ")),
    });
    let values = values.collect::<Vec<_>>().join(", ");
    let of = |sig: &Sig| case.atoms.get(&sig.name).map(Vec::as_slice).unwrap_or_default();
    let mut atoms: Vec<&String> = Vec::new();
    for atom in sigs.iter().copied().flat_map(of) {
        if !atoms.contains(&atom) {
            atoms.push(atom);
        }
    }
    let named = case.variables.iter().flat_map(|variable| &variable.value).flat_map(|tuple| tuple.split(" -> "));
    let named: Vec<&str> = named.collect();
    atoms.sort_by_key(|atom| named.iter().position(|name| name == atom).unwrap_or(named.len()));
    let (mut told, mut bare) = (vec![values], Vec::new());
    for atom in atoms {
        let holders = || sigs.iter().copied().filter(|sig| of(sig).contains(atom));
        let within = holders().filter(|sig| !sig.within.is_empty()).map(|sig| format!("in {}", sig.name));
        let fields = holders().flat_map(|sig| &sig.fields).map(|field| {
            let tuples = case.facts.get(&field.name).into_iter().flatten();
            let own = tuples.filter(|tuple| tuple.first() == Some(atom)).map(|tuple| tuple[1..].join(" -> "));
            let own = own.collect::<Vec<_>>().join(", ");
            let label = field.name.rsplit('.').next().unwrap_or(&field.name);
            format!("{label} {}", if own.is_empty() { "nothing" } else { &own })
        });
        match within.chain(fields).collect::<Vec<_>>().join("; ") {
            nothing if nothing.is_empty() => bare.push(atom.as_str()),
            something => told.push(format!("{atom}: {something}")),
        }
    }
    told.push(bare.join(", "));
    told.retain(|line| !line.is_empty());
    told
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::description::Field;
    use serde_json::json;

    /// A signature with these fields; the case depends on nothing else of it.
    fn sig(name: &str, subset: bool, fields: &[&str]) -> Sig {
        let field = |field: &&str| Field { name: format!("{name}.{field}"), kind: String::new() };
        let within = if subset { vec!["Book".into()] } else { vec![] };
        Sig { name: name.into(), may_be_empty: true, within, fields: fields.iter().map(field).collect() }
    }

    fn read(case: &serde_json::Value) -> Case {
        Case::deserialize(case).unwrap()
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
        assert_eq!(lines(&read(&case), &sigs), told);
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
            lines(&read(&case), &sigs)
        };
        // `all b: Book | lone of.b`, and `all b: Book | lone Librarian`.
        let told = ["b = Book$0", "Loan$0: of Book$0", "Loan$1: of Book$0", "Book$0, Librarian$0, Librarian$1"];
        assert_eq!(case("b", "Book$0"), told);
        // `all l: Loan | lone l.of.~of`.
        assert_eq!(case("l", "Loan$0"), [["l = Loan$0"].as_slice(), &told[1..]].concat());
    }

    /// A number is a value, and no atom.
    #[test]
    fn values_and_subsets_are_told_and_a_case_may_have_no_variable() {
        let sigs = [sig("Book", false, &[]), sig("Lent", true, &["to"]), sig("Reader", false, &[])];
        let case = json!({
            "variables": [{"name": "some", "value": ["Book$0", "Book$1"]}, {"name": "none", "value": []}, {"name": "days", "value": ["3"]}],
            "atoms": {"Book": ["Book$0", "Book$1"], "Lent": ["Book$1"], "Reader": ["Reader$0", "Reader$1"]},
            "facts": {"Lent.to": [["Book$1", "Reader$0"], ["Book$1", "Reader$1"]]},
        });
        let mut case = read(&case);
        let atoms = ["Book$1: in Lent; to Reader$0, Reader$1", "Book$0, Reader$0, Reader$1"];
        assert_eq!(lines(&case, &sigs), [["some = {Book$0, Book$1}, none = {}, days = 3"].as_slice(), &atoms].concat());
        case.variables.clear();
        assert_eq!(lines(&case, &sigs), atoms);
    }
}
