// SPDX-License-Identifier: EUPL-1.2
//! A file of claims as the runner describes it: its declarations, each with its line, from 1, where a finding names it.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Sig {
    pub name: String,
    /// Declared neither `one` nor `some`.
    pub may_be_empty: bool,
    /// The signatures of which it is a subset, when it is declared with `in` rather than `extends`; else none.
    pub within: Vec<String>,
    pub fields: Vec<Field>,
}

#[derive(Debug, Deserialize)]
pub struct Field {
    /// `Sig.field`.
    pub name: String,
    /// The field's type as Alloy prints it, such as `{this/Write->this/Relation}`.
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, Deserialize)]
pub struct Function {
    pub name: String,
    pub line: usize,
    pub params: usize,
    /// The type of a function's value; none for a predicate.
    pub returns: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Assertion {
    pub name: String,
    pub line: usize,
}

#[derive(Debug, Deserialize)]
pub struct CommandInfo {
    pub label: String,
    /// The assertion or the predicate that it names, whatever its label; none for a block.
    pub names: Option<String>,
    pub check: bool,
    /// Alloy's `expect`: 1 for an instance, 0 for none, -1 when not given.
    pub expects: i32,
    /// Its own scope, such as `for 4 but 5 State`.
    pub scope: String,
    pub line: usize,
}

/// A `var` or an operator of time, as it is written, and its line, from 1.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub struct Time {
    pub line: usize,
    pub word: String,
}

/// What Alloy finds odd in claims that it accepts, such as a join that is always empty, and where, from 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Warning {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

/// What the runner says of a parsed file of claims.
#[derive(Debug, Deserialize)]
pub struct Description {
    /// All that speaks of time in the claims.
    pub time: BTreeSet<Time>,
    pub warnings: Vec<Warning>,
    pub sigs: Vec<Sig>,
    /// Those of the texts that the claims open, which a case shows and of which no check is made.
    pub opened: Vec<Sig>,
    /// The predicates and the functions, whose places here are the runner's indices of them.
    pub functions: Vec<Function>,
    pub assertions: Vec<Assertion>,
    pub commands: Vec<CommandInfo>,
}
