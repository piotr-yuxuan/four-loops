//! The synchronizations: the reactions between concepts, of which the command line is made. This
//! folder alone may import every concept.

use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(name = "four-loops", version, about = "Keep a project's concepts clean while coding agents write its code")]
struct CommandLine {}

/// Reads the command line and does what it asks: status 2 when it does not read.
pub fn main() -> ExitCode {
    CommandLine::parse();
    ExitCode::SUCCESS
}
