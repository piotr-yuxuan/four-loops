//! The verbs of the command line, one per reaction.

use std::process::ExitCode;

use clap::{Parser, Subcommand};

use super::check::Checked;
use super::project::Project;
use super::{entry_accepted, entry_revised, question_answered, terminal};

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
    /// Write again what is made from the entries: the page, the folders' files, the walls' configuration
    Page,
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
    /// Bring the owner a decision that is theirs, and keep their answer
    #[command(subcommand)]
    Question(Verb),
}

/// What is done with a question.
#[derive(Subcommand)]
enum Verb {
    /// Ask the owner: a case and its two endings, in TOML on standard input
    Ask {
        /// A few words that name the question, such as `run-ends-once`
        id: String,
        /// The claim that breaks, whose counterexample is then the case unless the input tells one
        #[arg(long, value_name = "CONCEPT.CLAIM")]
        claim: Option<String>,
    },
    /// Show a case and its endings, or every open question
    Show { id: Option<String> },
    /// Answer, as the owner and at a terminal; or record what they answered in conversation
    Answer {
        id: String,
        /// What the owner chose in conversation: `1`, `2`, `neither` or `not yet`
        #[arg(long)]
        choice: Option<String>,
        /// What they said, in their own words
        #[arg(long, requires = "choice")]
        words: Option<String>,
    },
    /// Remove a question that no longer matters
    Withdraw { id: String },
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
    eprintln!("error: {}", terminal::escaped(&reason));
    ExitCode::from(status)
}

/// Runs a command, and gives its exit status, or why it stops.
fn obey(command: Command) -> Result<u8, Stop> {
    let project = Project::here()?;
    match command {
        Command::Check { fresh } => {
            let checked = Checked::of(&project, fresh);
            terminal::show(&checked.to_string());
            Ok(checked.status())
        }
        Command::Page => entry_revised::page(&project),
        Command::Accept { concept } => entry_accepted::accept(&project, concept.as_deref()),
        Command::Decline { concept } => entry_accepted::decline(&project, &concept),
        Command::Question(Verb::Ask { id, claim }) => question_answered::ask(&project, &id, claim.as_deref()),
        Command::Question(Verb::Show { id }) => question_answered::show(&project, id.as_deref()),
        Command::Question(Verb::Answer { id, choice, words }) => match choice {
            Some(choice) => question_answered::relay(&project, &id, &choice, words),
            None => question_answered::answer(&project, &id),
        },
        Command::Question(Verb::Withdraw { id }) => question_answered::withdraw(&project, &id),
    }
}
