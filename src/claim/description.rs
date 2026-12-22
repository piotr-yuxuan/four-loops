//! A file of claims as the runner describes it: its declarations with their source spans and the
//! names that they reference.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Where a declaration begins, from 1.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub struct Span {
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Sig {
    pub name: String,
    /// `one`, `lone`, `some` or `set`.
    pub multiplicity: String,
    /// Declared with `in` rather than `extends`.
    pub subset: bool,
    pub parents: Vec<String>,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Field {
    /// `Sig.field`.
    pub name: String,
    /// The field's type as Alloy prints it, such as `{this/Write->this/Relation}`.
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Function {
    pub name: String,
    pub span: Span,
    pub pred: bool,
    pub params: usize,
    /// The type of a function's value; none for a predicate.
    #[serde(default)]
    pub returns: Option<String>,
}

/// An assertion.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Paragraph {
    pub name: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CommandInfo {
    pub label: String,
    /// The assertion or the predicate that it names, whatever its label; none for a block.
    #[serde(default)]
    pub names: Option<String>,
    pub check: bool,
    /// Alloy's `expect`: 1 for an instance, 0 for none, -1 when not given.
    pub expects: i32,
    /// Its own scope, such as `for 4 but 5 State`.
    pub scope: String,
    pub span: Span,
}

/// A `var` or an operator of time, as it is written, and its line, from 1.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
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
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Description {
    /// All that speaks of time in the claims' own files.
    pub time: BTreeSet<Time>,
    pub warnings: Vec<Warning>,
    pub sigs: Vec<Sig>,
    /// The predicates and the functions, whose places here are the runner's indices of them.
    pub functions: Vec<Function>,
    pub assertions: Vec<Paragraph>,
    pub commands: Vec<CommandInfo>,
}
