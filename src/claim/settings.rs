//! How the claims are checked: the scopes, the solver and its deadline.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SpecSettings {
    /// The scope of every generated check: atoms per signature.
    #[serde(default = "default_scope")]
    pub scope: u32,
    /// The scope at which a vacuous, identical or derivable verdict is confirmed before it
    /// fails: a smaller scope may lack the atoms that would refute it.
    #[serde(default = "default_confirm_scope")]
    pub confirm_scope: u32,
    /// Joint non-vacuity and the reuse of instances across checks; false runs every item
    /// alone, for comparison.
    #[serde(default = "default_true")]
    pub shortcuts: bool,
}

impl Default for SpecSettings {
    fn default() -> Self {
        SpecSettings { scope: default_scope(), confirm_scope: default_confirm_scope(), shortcuts: true }
    }
}

fn default_scope() -> u32 {
    3
}

fn default_confirm_scope() -> u32 {
    5
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AlloySettings {
    /// The SAT solver, by Alloy's identifier: `minisat`, `glucose`, `sat4j`.
    #[serde(default = "default_solver")]
    pub solver: String,
    /// Pardinus's symbolic bounds, which Alloy 6.2 adds to every field and make it quadratic
    /// in the number of relations; off by default, as Alloy 5.1 had none.
    #[serde(default)]
    pub symbolic_bounds: bool,
    /// The deadline of one command, in seconds; past it, the verdict is undecided.
    #[serde(default = "default_timeout")]
    pub timeout: u32,
}

impl Default for AlloySettings {
    fn default() -> Self {
        AlloySettings { solver: default_solver(), symbolic_bounds: false, timeout: default_timeout() }
    }
}

fn default_solver() -> String {
    "minisat".into()
}

fn default_timeout() -> u32 {
    60
}
