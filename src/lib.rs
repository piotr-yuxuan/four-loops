//! four-loops keeps a project's concepts clean while coding agents write its code: a store
//! of concepts with a formal specification in Alloy 6, its checks, the commands that change
//! it, and the hook that guards an agent's edits. `src/main.rs` is its command line.

pub mod adapter;
pub mod alloy;
pub mod assembly;
pub mod change;
pub mod check;
pub mod checks;
pub mod diff;
pub mod guidance;
pub mod hook;
pub mod migrate;
pub mod page;
pub mod records;
pub mod rules;
pub mod spec;
pub mod store;
pub mod sweep;
pub mod translation;
pub mod vocabulary;
pub mod wordnet;
