//! How the claims are checked: the table `[claims]` of `four-loops.toml`.

use serde::Deserialize;

/// Each key that is left out has its default.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// The scope of every derived check: atoms per signature.
    pub scope: u32,
    /// The scope at which a vacuous, identical or derivable verdict is confirmed before it
    /// fails: a smaller scope may lack the atoms that would refute it.
    pub confirm_scope: u32,
    /// The SAT solver, by Alloy's identifier: `minisat`, `glucose`, `sat4j`.
    pub solver: String,
    /// The deadline of one command, in seconds; past it, the verdict is undecided.
    pub timeout: u32,
    /// Joint non-vacuity and the reuse of instances across checks. No project sets it: false runs
    /// every item alone, for the tests that compare the verdicts.
    #[serde(skip)]
    pub shortcuts: bool,
    /// Pardinus's symbolic bounds, which Alloy 6.2 adds to every field and make it quadratic in the
    /// number of relations. No project sets it: Alloy 5.1 had none, and the tests compare.
    #[serde(skip)]
    pub symbolic_bounds: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let solver = "minisat".into();
        Settings { scope: 3, confirm_scope: 5, solver, timeout: 60, shortcuts: true, symbolic_bounds: false }
    }
}
