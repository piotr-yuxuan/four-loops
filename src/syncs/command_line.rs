// SPDX-License-Identifier: EUPL-1.2
//! The verbs of the command line, one per reaction.

use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

use super::check::Checked;
use super::project::Project;
use super::{
    agent_names_something, entry_accepted, entry_revised, event_marked, hook, question_answered, recorded, template,
    terminal, turn_ends,
};
use crate::journal::Mark;
use crate::shared::source::Language;

#[derive(Parser)]
#[command(name = "four-loops", version, about = "Keep a project's concepts clean while coding agents write its code")]
struct CommandLine {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Give the current folder, a new project or one with years of code, all that four-loops needs
    Init { language: Language },
    /// Say what is wrong with the project's concepts, and what awaits the owner
    Check {
        /// Ask Alloy again what the cache already knows
        #[arg(long)]
        fresh: bool,
    },
    /// Say what a word means here and which names hold it, before you name something
    Ask {
        /// A word, or a phrase of several; without one, every name of the code is listed
        #[arg(value_name = "WORD")]
        phrase: Vec<String>,
    },
    /// Say why a name stays, on which you were given a remark
    Keep {
        /// The name, as the remark gives it
        name: String,
        /// Why it stays, between single quotes
        why: String,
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
    /// Show what each part of four-loops did, and what came of it
    Journal {
        #[command(subcommand)]
        judge: Option<Judge>,
    },
    /// Answer a coding agent's hook: one event in JSON on standard input
    Hook { agent: Agent },
}

/// A coding agent whose hooks are answered.
#[derive(Clone, ValueEnum)]
enum Agent {
    /// Claude Code
    Claude,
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
    /// Show a case and its endings, or every question that awaits the owner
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

/// How the owner judges what the journal shows.
#[derive(Subcommand)]
enum Judge {
    /// Mark an event right or wrong, as the owner and at a terminal
    Mark {
        /// The number of the event, as the journal shows it
        number: usize,
        mark: Mark,
        /// Why, in your own words
        words: Vec<String>,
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
/// that do not read, no project, settings that do not read. The hook has no status 2, which Claude Code
/// takes for a refusal of whatever the agent does.
pub fn run() -> ExitCode {
    let line = CommandLine::try_parse().unwrap_or_else(|error| {
        if error.exit_code() == 2 && std::env::args_os().nth(1).is_some_and(|verb| verb == "hook") {
            eprint!("{error}");
            std::process::exit(1);
        }
        error.exit()
    });
    let (status, reason) = match obey(line.command) {
        Ok(status) => return ExitCode::from(status),
        Err(Stop::Refused(reason)) => (1, reason),
        Err(Stop::Unable(reason)) => (2, reason),
    };
    eprintln!("error: {}", terminal::escaped(&reason));
    ExitCode::from(status)
}

/// Runs a command, and gives its exit status, or why it stops.
fn obey(command: Command) -> Result<u8, Stop> {
    match command {
        Command::Init { language } => template::init(language),
        Command::Check { fresh } => {
            let project = Project::here()?;
            let checked = Checked::of(&project, fresh);
            terminal::show(&checked.to_string());
            recorded::changes(&project.root, &checked);
            Ok(checked.status())
        }
        Command::Ask { phrase } => agent_names_something::ask(&Project::here()?, &phrase.join(" ")),
        Command::Keep { name, why } => turn_ends::keep(&Project::here()?, &name, &why),
        Command::Page => entry_revised::page(&Project::here()?),
        Command::Accept { concept } => entry_accepted::accept(&Project::here()?, concept.as_deref()),
        Command::Decline { concept } => entry_accepted::decline(&Project::here()?, &concept),
        Command::Question(Verb::Ask { id, claim }) => question_answered::ask(&Project::here()?, &id, claim.as_deref()),
        Command::Question(Verb::Show { id }) => question_answered::show(&Project::here()?, id.as_deref()),
        Command::Question(Verb::Answer { id, choice, words }) => match choice {
            Some(choice) => question_answered::relay(&Project::here()?, &id, &choice, words),
            None => question_answered::answer(&Project::here()?, &id),
        },
        Command::Question(Verb::Withdraw { id }) => question_answered::withdraw(&Project::here()?, &id),
        Command::Journal { judge: None } => event_marked::show(),
        Command::Journal { judge: Some(Judge::Mark { number, mark, words }) } => {
            event_marked::mark(number, mark, Some(words.join(" ")).filter(|words| !words.is_empty()))
        }
        Command::Hook { agent: Agent::Claude } => hook::claude().map(|()| 0).map_err(Stop::Refused),
    }
}
