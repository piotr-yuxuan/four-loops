//! The verbs of the command line, one per reaction.

use std::process::ExitCode;

use clap::{Parser, Subcommand};

use super::check::Checked;
use super::project::Project;

#[derive(Parser)]
#[command(name = "four-loops", version, about = "Keep a project's concepts clean while coding agents write its code")]
struct CommandLine {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Say what is wrong with the project's concepts: their entries and their claims
    Check {
        /// Ask Alloy again what the cache already knows
        #[arg(long)]
        fresh: bool,
    },
}

/// Reads the command line and does what it asks. Status 2 when it cannot: arguments that do not read,
/// no project, settings that do not read.
pub fn run() -> ExitCode {
    match obey(CommandLine::parse().command) {
        Ok(status) => ExitCode::from(status),
        Err(reason) => {
            eprintln!("error: {reason}");
            ExitCode::from(2)
        }
    }
}

/// Runs a command, and gives its exit status, or why it cannot run.
fn obey(command: Command) -> Result<u8, String> {
    match command {
        Command::Check { fresh } => {
            let checked = Checked::of(&Project::here()?, fresh);
            print!("{checked}");
            Ok(checked.status())
        }
    }
}
