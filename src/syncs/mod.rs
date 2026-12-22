//! The synchronizations: the reactions between concepts, of which the command line is made. This
//! folder alone may import every concept.

mod check;
mod command_line;
mod entry_accepted;
mod project;
mod question_answered;
mod shell;
mod terminal;

pub use command_line::run as main;
