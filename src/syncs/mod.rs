// SPDX-License-Identifier: EUPL-1.2
//! The synchronizations: the reactions between concepts, of which the command line is made. This
//! folder alone may import every concept.

mod agent_edits_entry;
mod agent_names_something;
mod check;
mod claim_broken;
mod claude_settings;
mod command_line;
mod entry_accepted;
mod entry_revised;
mod event_marked;
mod hook;
mod kept_in_git;
mod project;
mod question_answered;
mod recorded;
mod shell;
mod subagent_starts;
mod template;
mod terminal;
mod turn_ends;

pub use command_line::run as main;
