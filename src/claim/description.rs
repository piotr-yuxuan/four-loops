//! A file of claims as the runner describes it: its declarations with their source spans and the
//! names that they reference.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Where a declaration sits: a file and a range of lines and columns, from 1, inclusive.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub struct Span {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Sig {
    pub name: String,
    pub span: Span,
    #[serde(rename = "abstract")]
    pub is_abstract: bool,
    /// `one`, `lone`, `some` or `set`.
    pub multiplicity: String,
    pub var: bool,
    /// Declared with `in` rather than `extends`.
    pub subset: bool,
    pub parents: Vec<String>,
    pub fields: Vec<Field>,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Field {
    /// `Sig.field`.
    pub name: String,
    pub span: Span,
    /// The field's type as Alloy prints it, such as `{this/Write->this/Relation}`.
    #[serde(rename = "type")]
    pub kind: String,
    pub var: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Function {
    pub name: String,
    pub span: Span,
    pub pred: bool,
    pub params: usize,
    /// The type of a function's value; none for a predicate.
    #[serde(default)]
    pub returns: Option<String>,
    pub refs: Vec<String>,
}

/// A fact or an assertion.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Paragraph {
    pub name: String,
    pub span: Span,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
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
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub struct Time {
    pub line: usize,
    pub word: String,
}

/// What the runner says of a parsed file of claims.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Description {
    /// The claims' own files, absolute; library modules left out.
    pub files: Vec<String>,
    /// All that speaks of time in the claims' own files.
    pub time: BTreeSet<Time>,
    pub sigs: Vec<Sig>,
    /// The predicates and the functions, whose places here are the runner's indices of them.
    pub functions: Vec<Function>,
    pub facts: Vec<Paragraph>,
    pub assertions: Vec<Paragraph>,
    pub commands: Vec<CommandInfo>,
}
