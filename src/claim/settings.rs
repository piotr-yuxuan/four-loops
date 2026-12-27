// SPDX-License-Identifier: EUPL-1.2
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
    /// The SAT solver, by Alloy's identifier: `minisat` or `sat4j`.
    pub solver: String,
    /// The deadline of one command, in seconds; past it, the verdict is undecided.
    pub timeout: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { scope: 3, confirm_scope: 5, solver: "minisat".into(), timeout: 60 }
    }
}
