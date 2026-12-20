//! The command line of four-loops: subcommands, exit statuses and what they print.
//!
//! Exit statuses: 0 when the store passes or a change is recorded; 1 when the check finds a
//! problem or a change is refused; 2 when the command cannot run, such as no store found; 3
//! when a check is undecided, a command having passed its deadline; 4 when all that the check
//! finds is that the owner has an answer to give.

use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use four_loops::{change, check, diff, hook, migrate, page, records, store, sweep, wordnet};
use toml::value::Datetime;

use four_loops::check::Verdict;
use four_loops::records::{Decision, DecisionKind, DecisionStatus, Difference, DifferenceClass, Disposition};
use four_loops::store::{Kind, State, Store, Stores};

#[derive(Parser)]
#[command(name = "four-loops", version, about = "Keep a project's concepts clean while coding agents write its code")]
struct Cli {
    /// The project's root, which holds its root store, `.concepts/`; by default the topmost at
    /// or above the current folder, the stores below it being domains.
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Verb,
}

#[derive(Subcommand)]
enum Verb {
    /// Create `.concepts/` at the project's root, open.
    Init {
        /// The locale of the entries, a BCP 47 tag such as `en-GB` or `en-US`.
        #[arg(long)]
        locale: String,
    },
    /// Check the store: its integrity, records and translations, and the specification with Alloy.
    Check {
        /// Run Alloy again, even when the cache holds this specification's results.
        #[arg(long)]
        fresh: bool,
    },
    /// Validate and record edits made to the store by hand: the named files, or every change.
    Adopt {
        paths: Vec<PathBuf>,
        /// The ruling that a change to the specification follows, proposed or accepted.
        #[arg(long)]
        decision: Option<String>,
    },
    /// Write a file of the store from standard input, then adopt it.
    Write {
        path: PathBuf,
        /// The ruling that a change to the specification follows, proposed or accepted.
        #[arg(long)]
        decision: Option<String>,
    },
    /// Return files of the store to their recorded version.
    Restore {
        paths: Vec<PathBuf>,
        /// Put the specification and its entries back as the owner last accepted them, when they
        /// decline a draft.
        #[arg(long, conflicts_with = "paths")]
        accepted: bool,
    },
    /// Freeze the store while plans are executed: its meaning stops changing.
    Freeze,
    /// Open the store for work on concepts.
    Open,
    /// Acknowledge, as the owner, a decision or difference recorded while the store was frozen.
    Ack { id: String },
    /// Record a decision.
    #[command(subcommand)]
    Decision(DecisionVerb),
    /// Record a difference between code and specification.
    #[command(subcommand)]
    Difference(DifferenceVerb),
    /// Bind code to concepts.
    #[command(subcommand)]
    Home(HomeVerb),
    /// Run as a coding agent's hook: `four-loops hook claude` reads Claude Code's JSON.
    Hook { harness: Harness },
    /// Check every file of the tree against the vocabulary, and `code.toml` against the code.
    Sweep {
        /// Accept every current violation but advice in `baseline.toml`, as when adopting the
        /// tool; only on an open store.
        #[arg(long, conflicts_with = "prune")]
        write_baseline: bool,
        /// Remove from `baseline.toml` the entries that no longer occur.
        #[arg(long)]
        prune: bool,
    },
    /// The store's change by meaning since a git revision.
    Diff { revision: String },
    /// Move a store of `spec/` and `en/` to pairs, `<stem>.als` beside `<stem>.<locale>.md`,
    /// verifying that nothing changes meaning.
    Migrate {
        /// The locale of the entries, a BCP 47 tag such as `en-GB` or `en-US`.
        #[arg(long)]
        locale: String,
    },
    /// The stores of a file or a folder and their entries, the root's first: the entries to
    /// read before working there.
    Concepts {
        /// A file or a folder of the project; by default the current folder.
        path: Option<PathBuf>,
    },
    /// Look a word up in the wordnet that `FOUR_LOOPS_WORDNET` names, to inspire an author.
    Wordnet {
        /// A word or a phrase, such as a concept's name.
        word: String,
    },
}

#[derive(Clone, ValueEnum)]
enum Harness {
    Claude,
}

#[derive(Subcommand)]
enum DecisionVerb {
    /// Record a ruling, proposed to the owner, or an open question.
    New(NewDecision),
    /// Accept, as the owner, a proposed ruling and the specification that follows it, at a terminal.
    Accept { id: String },
    /// Settle a decision that the owner has not taken: a question becomes settled, a proposed
    /// ruling withdrawn.
    Settle {
        id: String,
        /// The accepted ruling that settles it.
        #[arg(long)]
        by: Option<String>,
    },
}

#[derive(Args)]
struct NewDecision {
    #[arg(long)]
    id: String,
    #[arg(long)]
    title: String,
    /// A ruling, proposed until the owner accepts it, or an open question.
    #[arg(long, value_enum, default_value = "ruling")]
    kind: KindArg,
    /// The ruling or the question, as stated.
    #[arg(long, default_value = "")]
    text: String,
    /// A ruling that gives way to this one, once the owner accepts it.
    #[arg(long)]
    supersedes: Vec<String>,
    /// Names this ruling retires, each `old` or `old=new`.
    #[arg(long = "retire")]
    retires: Vec<String>,
}

#[derive(Clone, ValueEnum)]
enum KindArg {
    Ruling,
    OpenQuestion,
}

#[derive(Subcommand)]
enum DifferenceVerb {
    /// Record a new difference.
    New(NewDifference),
    /// Close a difference as of today.
    Close {
        id: String,
        /// The change that closed it: a commit, a plan.
        #[arg(long)]
        by: String,
    },
}

#[derive(Args)]
struct NewDifference {
    #[arg(long)]
    id: String,
    /// A concept the difference concerns; repeat for several.
    #[arg(long = "concept", required = true)]
    concepts: Vec<String>,
    /// The class, which gives the difference's role: the code cannot or should not follow the
    /// concept yet, or the concept itself is wrong.
    #[arg(long, value_enum)]
    class: ClassArg,
    #[arg(long)]
    summary: String,
    #[arg(long, value_enum, default_value = "acknowledged")]
    disposition: DispositionArg,
    /// For an accepted difference, the date its acceptance ends: YYYY-MM-DD.
    #[arg(long)]
    until: Option<String>,
    /// The decision that set the disposition.
    #[arg(long)]
    ruling: Option<String>,
    /// Where it shows: a test, a file, a review; repeat for several.
    #[arg(long = "evidence")]
    evidence: Vec<String>,
}

#[derive(Clone, ValueEnum)]
enum ClassArg {
    /// The code cannot or should not follow the concept yet: it lags behind the specification.
    CodeDefect,
    /// The concept itself is wrong: cite an open question or a ruling with `--ruling`.
    DefinitionDefect,
    /// The code cannot or should not follow the concept yet: the specification states what it
    /// does not do yet.
    Aspiration,
    /// The code cannot or should not follow the concept yet: it leaves something out on purpose.
    IntendedGap,
}

#[derive(Clone, ValueEnum)]
enum DispositionArg {
    Acknowledged,
    ToRemove,
    Accepted,
    Permanent,
}

#[derive(Subcommand)]
enum HomeVerb {
    /// Add a type to a concept's home, in the `code.toml` of the store that has the concept.
    Add {
        concept: String,
        name: String,
        /// The folder of the domain whose concept it is, from the project's root, when several
        /// stores have one of that name.
        #[arg(long)]
        domain: Option<String>,
    },
}

fn main() -> ExitCode {
    // The hook never exits with status 2, which Claude Code reads as a refusal: a failure of
    // its own, even of its arguments, is a non-blocking error, status 1, and the edit goes on.
    let hook = std::env::args().nth(1).as_deref() == Some("hook");
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => {
            let _ = error.print();
            let code = error.exit_code();
            return ExitCode::from(if hook && code != 0 { 1 } else { u8::try_from(code).unwrap_or(2) });
        }
    };
    match run(cli) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("four-loops: {message}");
            ExitCode::from(if hook { 1 } else { 2 })
        }
    }
}

/// Today's date, against which acceptances expire.
fn today() -> Datetime {
    let date = time::OffsetDateTime::now_utc().date();
    format!("{:04}-{:02}-{:02}", date.year(), u8::from(date.month()), date.day()).parse().expect("a date")
}

fn run(cli: Cli) -> Result<bool, String> {
    if let Verb::Hook { harness: Harness::Claude } = cli.command {
        // A folder removed under the agent leaves no current folder: the input's `cwd` serves.
        return claude(&std::env::current_dir().unwrap_or_default());
    }
    let current = std::env::current_dir().map_err(|error| error.to_string())?;
    if let Verb::Init { locale } = &cli.command {
        let store = Store::at(cli.root.as_deref().unwrap_or(&current));
        change::init(&store, locale)?;
        println!("created {}", store.dir.display());
        return Ok(true);
    }
    let store = match &cli.root {
        Some(root) => Store::at(root),
        None => Store::find(&current).ok_or("no `.concepts/` here or above: `four-loops init` creates one")?,
    };
    if !store.dir.is_dir() {
        return Err(format!("{} holds no `.concepts/`", store.root.display()));
    }
    // A project's root store is its topmost: one below it is a domain's, which has no lock.
    if let Some(root) = Store::find(&store.root).filter(|found| found.root != store.root) {
        return Err(format!(
            "{} holds a domain's store of the project at {}: give `--root {}`, or none",
            store.root.display(),
            root.root.display(),
            root.root.display()
        ));
    }
    // Only the migration reads the layout before pairs: the lock says why the rest cannot.
    if store.before_pairs() && !matches!(cli.command, Verb::Migrate { .. }) {
        store.lock()?;
    }
    let relative =
        |path: &Path| store.relative(path, &current).ok_or(format!("{} is not in the store", path.display()));
    // The current folder, by its path from the project's root; the root's outside it.
    let here = current
        .strip_prefix(&store.root)
        .map_or_else(|_| String::new(), |path| path.to_string_lossy().replace('\\', "/"));
    let today = today();
    let report = |result: Result<Vec<String>, String>| match result {
        Ok(lines) => {
            lines.iter().for_each(|line| println!("{line}"));
            Ok(true)
        }
        Err(message) => {
            eprintln!("four-loops: {message}");
            Ok(false)
        }
    };
    match cli.command {
        Verb::Init { .. } | Verb::Hook { .. } => unreachable!("handled above"),
        Verb::Check { fresh } => check(&store, fresh, today),
        Verb::Adopt { paths, decision } => {
            let paths = paths.iter().map(|p| relative(p)).collect::<Result<Vec<_>, _>>()?;
            report(change::adopt(&store, &paths, decision.as_deref(), today))
        }
        Verb::Write { path, decision } => {
            let mut text = String::new();
            std::io::stdin().read_to_string(&mut text).map_err(|error| error.to_string())?;
            report(change::write(&store, &relative(&path)?, &text, decision.as_deref(), today))
        }
        Verb::Restore { accepted: true, .. } => report(change::restore_accepted(&store, today)),
        Verb::Restore { paths, .. } => {
            let paths = paths.iter().map(|p| relative(p)).collect::<Result<Vec<_>, _>>()?;
            report(change::restore(&store, &paths))
        }
        Verb::Freeze => {
            report(change::set_state(&store, State::Frozen, today).map(|()| vec!["the store is frozen".into()]))
        }
        Verb::Open => report(change::set_state(&store, State::Open, today).map(|()| vec!["the store is open".into()])),
        Verb::Ack { id } => report(change::ack(&store, &id, today)),
        Verb::Decision(DecisionVerb::Accept { id }) => report(accept(&store, &id, today)),
        Verb::Decision(DecisionVerb::Settle { id, by }) => report(change::settle(&store, &id, by.as_deref(), today)),
        Verb::Difference(DifferenceVerb::Close { id, by }) => report(change::close(&store, &id, &by, today)),
        Verb::Decision(DecisionVerb::New(new)) => report(change::new_decision(&store, decision(new), today)),
        Verb::Difference(DifferenceVerb::New(new)) => {
            report(difference(new).and_then(|d| change::new_difference(&store, d, today)))
        }
        Verb::Home(HomeVerb::Add { concept, name, domain }) => {
            report(change::add_home(&store, &concept, &name, domain.as_deref(), today))
        }
        Verb::Sweep { write_baseline, prune } => sweep(store, write_baseline, prune, today),
        Verb::Diff { revision } => diff::run(&store, &revision).map(|text| {
            print!("{text}");
            true
        }),
        Verb::Migrate { locale } => report(migrate::run(&store, &locale)),
        Verb::Concepts { path } => concepts(&store, &current.join(path.unwrap_or_default())),
        Verb::Wordnet { word } => wordnet::run(Stores::read(&store, false), &here, &word).map(|text| {
            print!("{text}");
            true
        }),
    }
}

fn decision(new: NewDecision) -> Decision {
    let (kind, status) = match new.kind {
        KindArg::Ruling => (DecisionKind::Ruling, DecisionStatus::Proposed),
        KindArg::OpenQuestion => (DecisionKind::OpenQuestion, DecisionStatus::Open),
    };
    let retires = new
        .retires
        .iter()
        .map(|retire| {
            let (name, by) =
                retire.split_once('=').map_or((retire.as_str(), None), |(name, by)| (name, Some(by.to_owned())));
            records::Retirement { name: name.to_owned(), replaced_by: by }
        })
        .collect();
    Decision {
        id: new.id,
        kind,
        status,
        title: new.title,
        date: None,
        text: new.text,
        rationale: String::new(),
        cites: vec![],
        by: None,
        supersedes: new.supersedes,
        retires,
        pending: false,
        acceptance: vec![],
    }
}

/// `four-loops decision accept`: shows the owner the ruling and what follows from it, asks for
/// their words on a line of their own, and records them; an empty line leaves the ruling as it is.
/// It asks at a terminal alone, where a person answers.
fn accept(store: &Store, id: &str, today: Datetime) -> Result<Vec<String>, String> {
    let shown = change::Proposal::read(store, id)?;
    if !std::io::stdin().is_terminal() {
        return Err(format!(
            "only the owner accepts a ruling: ask them to run `four-loops decision accept {id}` at a terminal"
        ));
    }
    let ruling = &shown.ruling;
    let said = [&ruling.text, &ruling.rationale].into_iter().filter(|text| !text.trim().is_empty()).cloned();
    let replaced = shown.replaced.iter().map(|d| format!("It takes the place of {}: {}", d.id, d.title));
    let retired = ruling.retires.iter().map(|r| match &r.replaced_by {
        Some(by) => format!("It retires the name `{}`, for `{by}`.", r.name),
        None => format!("It retires the name `{}`.", r.name),
    });
    let specification = match (shown.settled, shown.follows()) {
        (true, _) => "Nothing in the specification awaits your answer.".to_owned(),
        (_, false) => format!(
            "The specification follows another ruling, {}, and awaits your answer to that one: this one does not \
             accept it.",
            shown.lock.spec_decision.as_deref().unwrap_or("which the lock does not name")
        ),
        _ => {
            let (mut told, former, since) = match diff::accepted_revision(store)? {
                Some(revision) => {
                    ("The specification follows it.".to_owned(), Some(revision), "the last one that you accepted")
                }
                None => {
                    let files = shown.lock.files.keys().filter(|path| Kind::at(path) == Some(Kind::Spec));
                    let files: Vec<String> = files.map(|path| format!("`{path}`")).collect();
                    let whole = format!(
                        "The specification follows it, and no commit holds one that you accepted: your word is for \
                         all of it, not for its last change alone. Read it whole in the store: {}.",
                        files.join(", ")
                    );
                    (whole, diff::former_revision(store)?, "the last commit that holds another")
                }
            };
            if let Some(revision) = former {
                told += &format!(
                    " Since {since}:\n\n{}\n\n`git diff {revision} -- '*.als'` shows every line that changed, \
                     comments included.",
                    diff::run(store, &revision)?.trim()
                );
            }
            told
        }
    };
    let told = std::iter::once(format!("{id}: {}", ruling.title)).chain(said).chain(replaced).chain(retired);
    for paragraph in told.chain([specification]) {
        // A character that a terminal obeys, or that reorders a line, could hide what is accepted.
        let obeyed =
            |c: char| c.is_control() && c != '\n' || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
        let seen = |c: char| if obeyed(c) { c.escape_unicode().to_string() } else { c.to_string() };
        println!("{}\n", paragraph.trim().chars().map(seen).collect::<String>());
    }
    print!("Your words accept it, and the record keeps them. An empty line changes nothing.\n> ");
    std::io::stdout().flush().map_err(|error| error.to_string())?;
    let mut words = String::new();
    std::io::stdin().read_line(&mut words).map_err(|error| error.to_string())?;
    match words.trim() {
        "" => Err(format!("{id} is not accepted")),
        words => change::accept(store, &shown, words, today),
    }
}

fn difference(new: NewDifference) -> Result<Difference, String> {
    let until = new
        .until
        .map(|until| until.parse::<Datetime>().map_err(|error| format!("--until {until}: {error}")))
        .transpose()?;
    Ok(Difference {
        id: new.id,
        concepts: new.concepts,
        class: match new.class {
            ClassArg::CodeDefect => DifferenceClass::CodeDefect,
            ClassArg::DefinitionDefect => DifferenceClass::DefinitionDefect,
            ClassArg::Aspiration => DifferenceClass::Aspiration,
            ClassArg::IntendedGap => DifferenceClass::IntendedGap,
        },
        summary: new.summary,
        evidence: new.evidence,
        disposition: match new.disposition {
            DispositionArg::Acknowledged => Disposition::Acknowledged,
            DispositionArg::ToRemove => Disposition::ToRemove,
            DispositionArg::Accepted => Disposition::Accepted,
            DispositionArg::Permanent => Disposition::Permanent,
        },
        until,
        ruling: new.ruling,
        opened: None,
        closed: None,
        closed_by: None,
        pending: false,
    })
}

/// `four-loops check`: prints each finding, then a summary of the Alloy checks of each
/// assembly, named after its store when there are several.
fn check(store: &Store, fresh: bool, today: Datetime) -> Result<bool, String> {
    let outcome = check::run(store, &check::Options { fresh, today })?;
    for finding in &outcome.findings {
        println!("{}: {}: {}", finding.level, finding.area, finding.message);
    }
    let several = outcome.alloy.len() > 1;
    for check::Checked { store, report, cached } in &outcome.alloy {
        let name = match (several, store.as_str()) {
            (false, _) => String::new(),
            (true, "") => "the root: ".to_owned(),
            (true, folder) => format!("{folder}: "),
        };
        let passed = report.verdicts.iter().filter(|v| v.passed).count();
        let source = if *cached { "cached" } else { "ran" };
        let runs: Vec<String> = report.runs.iter().map(|(kind, n)| format!("{kind} {n}")).collect();
        println!(
            "alloy: {name}{passed} of {} checks passed in {} ms, {}, {source}",
            report.verdicts.len(),
            report.milliseconds,
            report.solver
        );
        println!("runs: {}; {} clauses", runs.join(", "), report.clauses);
        println!("pairs: {} of the same type, {} told apart by earlier instances", report.pairs, report.reused);
        if let Some(warning) = &report.warning {
            println!("warning: alloy: {warning}");
        }
    }
    let state = if store.lock()?.state == State::Open { "open" } else { "frozen" };
    // Undecided and awaiting are neither a pass nor a defect found: each has a status of its own,
    // for CI to tell apart.
    match outcome.verdict() {
        Verdict::Passed => println!("passed: the store is {state}"),
        Verdict::Failed => println!("failed: the store is {state}"),
        Verdict::Undecided => {
            let undecided: usize = outcome.alloy.iter().map(|checked| checked.report.undecided).sum();
            println!("undecided: {undecided} commands passed their deadline; raise `timeout` or lower `scope`");
            std::process::exit(3);
        }
        Verdict::Awaiting => {
            println!("awaiting the owner: the store is {state}");
            std::process::exit(4);
        }
    }
    Ok(outcome.verdict() == Verdict::Passed)
}

/// `four-loops concepts`: prints the page of concepts of a file or a folder of the project. It
/// reads the stores that the lock records, as the hook does, and writes nothing.
fn concepts(store: &Store, path: &Path) -> Result<bool, String> {
    let normal = store::normalise(path);
    let inside = normal.strip_prefix(&store.root).map_err(|_| format!("{} is not in the project", path.display()))?;
    print!("{}", page::whole(&Stores::read(store, false), &inside.to_string_lossy().replace('\\', "/"))?);
    Ok(true)
}

/// `four-loops sweep`: prints each advice, each failing violation and each entry of the
/// baseline that no longer occurs. `--write-baseline` first accepts every violation of a rule, and `--prune` first removes the entries that no longer occur, through the store.
fn sweep(store: Store, write_baseline: bool, prune: bool, today: Datetime) -> Result<bool, String> {
    let violations = sweep::violations(&Stores::read(&store, false))?;
    let rules = store.settings()?.rules;
    let path = store.path(store::BASELINE);
    let mut baseline: sweep::Baseline =
        if path.exists() { store::read_toml(&path)? } else { sweep::Baseline::default() };
    let stale: Vec<sweep::Accepted> = sweep::judge(&violations, &baseline, &rules).stale.into_iter().cloned().collect();
    let written = if write_baseline {
        baseline = sweep::baseline_of(&violations);
        let text = store.serialise(&baseline)?;
        Some(change::write_baseline(&store, &text, today))
    } else if prune && !stale.is_empty() {
        baseline.accepted.retain(|entry| !stale.contains(entry));
        let text = store.serialise(&baseline)?;
        Some(change::prune_baseline(&store, &text))
    } else {
        None
    };
    let rewritten = written.is_some();
    let lines = match written {
        Some(Err(message)) => {
            eprintln!("four-loops: {message}");
            return Ok(false);
        }
        Some(Ok(lines)) => lines,
        None => Vec::new(),
    };
    let sweep::Judged { failing, advice, .. } = sweep::judge(&violations, &baseline, &rules);
    let advice = advice.iter().map(|violation| format!("advice: {}", violation.message));
    let errors = failing.iter().map(|violation| format!("error: {}", violation.message));
    let entries = stale.iter().map(|entry| {
        if rewritten {
            format!("removed from the baseline: {} `{}`, which no longer occurs", entry.rule, entry.name)
        } else {
            format!("stale: {} `{}` no longer occurs: `four-loops sweep --prune` removes it", entry.rule, entry.name)
        }
    });
    lines.into_iter().chain(advice).chain(errors).chain(entries).for_each(|line| println!("{line}"));
    println!(
        "{}: {} violations, {} in the baseline",
        if failing.is_empty() { "passed" } else { "failed" },
        failing.len(),
        baseline.accepted.len()
    );
    Ok(failing.is_empty())
}

/// `four-loops hook claude`: reads Claude Code's JSON and answers the start of a session or of a
/// subagent, and a PreToolUse call; any other event is silent.
fn claude(current: &Path) -> Result<bool, String> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).map_err(|error| error.to_string())?;
    let input: serde_json::Value = serde_json::from_str(&text).map_err(|error| format!("hook input: {error}"))?;
    let given = |key: &str| input.get(key).and_then(serde_json::Value::as_str);
    let event = given("hook_event_name").unwrap_or("PreToolUse");
    let cwd = given("cwd").map_or_else(|| current.to_path_buf(), PathBuf::from);
    let outcome = match (event, hook::Edit::read(&input)) {
        ("SessionStart" | "SubagentStart", _) => hook::session(&cwd),
        ("PreToolUse", Some(edit)) => match hook::context(&edit, &cwd) {
            None => hook::Outcome::Silent,
            Some(Err(error)) => hook::unread(&edit, &error),
            Some(Ok(context)) => hook::before(&edit, &context, |file| std::fs::read_to_string(file).ok()),
        },
        _ => hook::Outcome::Silent,
    };
    if let Some(answer) = hook::answer(event, &outcome) {
        println!("{answer}");
    }
    Ok(true)
}
