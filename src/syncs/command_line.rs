//! The verbs of the command line, one per reaction.

use std::process::ExitCode;

use clap::{Parser, Subcommand};

use super::check::Checked;
use super::entry_accepted;
use super::project::Project;

#[derive(Parser)]
#[command(name = "four-loops", version, about = "Keep a project's concepts clean while coding agents write its code")]
struct CommandLine {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Say what is wrong with the project's concepts, and what awaits the owner
    Check {
        /// Ask Alloy again what the cache already knows
        #[arg(long)]
        fresh: bool,
    },
    /// Accept, as the owner and at a terminal, what awaits you: `yes` or `no` after each text
    Accept {
        /// The name or the folder of one concept, else all that awaits
        concept: Option<String>,
    },
    /// Decline, as the owner and at a terminal, the proposal of a concept, which is removed
    Decline {
        /// The name or the folder of the concept
        concept: String,
    },
}

/// Why a command stops before its end.
pub enum Stop {
    /// It refuses what is asked of it: status 1.
    Refused(String),
    /// It cannot run: status 2.
    Unable(String),
}

impl From<String> for Stop {
    fn from(reason: String) -> Stop {
        Stop::Unable(reason)
    }
}

/// Reads the command line and does what it asks. Status 1 when it refuses; 2 when it cannot: arguments
/// that do not read, no project, settings that do not read.
pub fn run() -> ExitCode {
    let (status, reason) = match obey(CommandLine::parse().command) {
        Ok(status) => return ExitCode::from(status),
        Err(Stop::Refused(reason)) => (1, reason),
        Err(Stop::Unable(reason)) => (2, reason),
    };
    eprintln!("error: {reason}");
    ExitCode::from(status)
}

/// Runs a command, and gives its exit status, or why it stops.
fn obey(command: Command) -> Result<u8, Stop> {
    let project = Project::here()?;
    match command {
        Command::Check { fresh } => {
            let checked = Checked::of(&project, fresh);
            print!("{checked}");
            Ok(checked.status())
        }
        Command::Accept { concept } => entry_accepted::accept(&project, concept.as_deref()),
        Command::Decline { concept } => entry_accepted::decline(&project, &concept),
    }
}
