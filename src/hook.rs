//! Claude Code's hook: at the start of a session, give the agent the page of concepts; before
//! an edit, refuse what would dilute the concepts, or show the agent the concepts that the file
//! serves.
//!
//! The hook reads one JSON object on standard input and answers with one JSON object, or
//! nothing when it has nothing to say. It decides from the edit, the file as it is, and the
//! store's vocabulary; it never runs Alloy, so that it answers in milliseconds.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::adapter;
use crate::guidance;
use crate::page;
use crate::rules::{Context, Violation};
use crate::store::{self, Change, State, Store, Stores};

/// What the hook answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing to say: no output at all.
    Silent,
    /// Refuse the tool call, with the reason that the agent reads.
    Deny(String),
    /// Let the tool call through, and put this text in front of the agent.
    Inform(String),
}

/// The edit that a tool call makes, read from the hook's input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// Replace each `old` by its `new`, once or everywhere, in order.
    Replace { file: PathBuf, edits: Vec<(String, String, bool)> },
    /// Write the whole file.
    Write { file: PathBuf, content: String },
    /// A shell command, read into its simple commands.
    Shell { commands: Vec<Simple> },
}

impl Edit {
    /// The edit of a tool call, from the hook's input, or None for a tool the hook ignores.
    pub fn read(input: &Value) -> Option<Edit> {
        let tool = input.get("tool_input")?;
        let text = |key: &str| tool.get(key).and_then(Value::as_str).map(str::to_owned);
        let file = || text("file_path").map(PathBuf::from);
        let replace = |edit: &Value| {
            let field = |key: &str| edit.get(key).and_then(Value::as_str).map(str::to_owned);
            Some((field("old_string")?, field("new_string")?, edit.get("replace_all") == Some(&Value::Bool(true))))
        };
        match input.get("tool_name")?.as_str()? {
            "Edit" => Some(Edit::Replace { file: file()?, edits: vec![replace(tool)?] }),
            "MultiEdit" => {
                let edits = tool.get("edits")?.as_array()?.iter().map(replace).collect::<Option<Vec<_>>>()?;
                Some(Edit::Replace { file: file()?, edits })
            }
            "Write" => Some(Edit::Write { file: file()?, content: text("content")? }),
            "Bash" => Some(Edit::Shell { commands: Simple::parse(&text("command")?) }),
            _ => None,
        }
    }

    /// The file that the edit changes, if it changes one.
    pub fn file(&self) -> Option<&Path> {
        match self {
            Edit::Replace { file, .. } | Edit::Write { file, .. } => Some(file),
            Edit::Shell { .. } => None,
        }
    }

    /// The file's text after the edit, from its text before; None when an edit's old text is
    /// not in the file, which the tool itself refuses.
    pub fn apply(&self, before: &str) -> Option<String> {
        match self {
            Edit::Write { content, .. } => Some(content.clone()),
            Edit::Shell { .. } => None,
            Edit::Replace { edits, .. } => edits.iter().try_fold(before.to_owned(), |text, (old, new, all)| {
                if old.is_empty() || !text.contains(old.as_str()) {
                    None
                } else if *all {
                    Some(text.replace(old.as_str(), new))
                } else {
                    Some(text.replacen(old.as_str(), new, 1))
                }
            }),
        }
    }
}

/// The characters of a page that the hook gives: Claude Code replaces a context of more than
/// 10,000 by its first 2,000 and the path of a file.
const PAGE: usize = 9_900;

/// The answer at the start of a session or of a subagent, in the folder where it starts: the
/// page of that folder's stores, or why they do not read; silence where there is no store.
pub fn session(current: &Path) -> Outcome {
    let Some(store) = Store::find(current) else { return Outcome::Silent };
    let inside = current.strip_prefix(&store.root).unwrap_or(Path::new("")).to_string_lossy().replace('\\', "/");
    Outcome::Inform(match page::within(&Stores::read(&store, false), &inside, PAGE) {
        Ok(page) => format!("the page that `four-loops concepts` prints.\n\n{page}"),
        Err(error) => format!("the concept store does not read ({error}): run `four-loops check`"),
    })
}

/// The stores of a file, or the root's for a shell command, read for the hook from the root's
/// lock and the folders on the file's path, never by a walk of the tree: None when no store
/// holds it, an error when the stores do not read.
pub fn context(edit: &Edit, current: &Path) -> Option<Result<Context, String>> {
    let start = edit.file().and_then(Path::parent).unwrap_or(current);
    let store = Store::find(start)?;
    let inside = edit.file().and_then(|file| file.strip_prefix(&store.root).ok());
    let path = inside.map_or_else(String::new, |path| path.to_string_lossy().replace('\\', "/"));
    Some(Context::read(Stores::read(&store, false), &path))
}

/// The decision when the store does not read: refuse an edit of the store, which four-loops
/// repairs; tell the agent that an edit of Rust code goes unchecked, the adapted files being
/// unknown; let everything else through, commands included, so that the store can be repaired.
pub fn unread(edit: &Edit, error: &str) -> Outcome {
    match edit.file() {
        Some(file) if in_store(file) => Outcome::Deny(format!(
            "The concept store does not read ({error}). Repair it with four-loops: `four-loops check` names \
             what is wrong, and `four-loops write <path> < file` or `four-loops restore <path>` mends a file."
        )),
        Some(file) if file.extension().is_some_and(|extension| extension == "rs") => {
            Outcome::Inform(format!("the concept store does not read ({error}): run `four-loops check`"))
        }
        _ => Outcome::Silent,
    }
}

/// The decision before a tool call: refuse what would dilute the concepts; else, when an edit
/// adds an item to a file that concepts claim, put their meaning and operations in front of
/// the agent, to steer it towards reuse, with any advice. `read` gives a file's current text.
pub fn before(edit: &Edit, context: &Context, read: impl Fn(&Path) -> Option<String>) -> Outcome {
    let file = match edit {
        Edit::Shell { commands } => {
            let refusal = commands.iter().find_map(Simple::refusal);
            return refusal.map_or(Outcome::Silent, |reason| Outcome::Deny(reason.to_owned()));
        }
        Edit::Replace { file, .. } | Edit::Write { file, .. } => file,
    };
    let Some(path) = context.project_path(file) else { return Outcome::Silent };
    if in_store(Path::new(&path)) {
        let relative = path.trim_start_matches(".concepts/");
        if context.stores.root().frozen().unwrap_or(false)
            && let Some(refusal) = store::refusal(State::Frozen, &Change::Edited(relative.to_owned()), None, None)
        {
            return Outcome::Deny(refusal);
        }
        return Outcome::Deny(format!(
            "The concept store changes only through four-loops, so that every change is validated and \
             recorded. To keep the rest of the file byte for byte, copy it out of `.concepts/`, edit the copy, \
             then run `four-loops write {relative} < copy`, adding `--decision <id>` for the specification, \
             citing the ruling, proposed or accepted, that it follows."
        ));
    }
    let old = read(file).unwrap_or_default();
    let Some(new) = edit.apply(&old) else { return Outcome::Silent };
    let (violations, concepts) = if context.adapted(&path) {
        let (before, after) = adapter::edited(&old, &new);
        let added = adapter::added(&before, &after, |d| (d.kind, d.scope.clone(), d.name.clone()));
        // Only an item that the agent names steers: not a name inside an item, test code or a
        // member of a trait implementation.
        let steers = added.iter().any(|d| d.kind.is_item() && !d.test && !d.fixed);
        let concepts = if steers { context.vocabulary.concepts_of_path(&path) } else { Vec::new() };
        let violations = context.declarations(&path, added.iter().copied());
        let edited = guidance::Edited { path: &path, text: &new, after: &after, added: &added };
        (guidance::guide(context, &edited, violations), concepts)
    } else if context.worded(&path) {
        // A retired name counts by the lines that hold it: a line moved or changed is not new.
        // Uses on lines left unchanged, wherever they moved, are matched first, so that those left
        // over, which are refused, are on lines that the edit wrote.
        let uses = |text: &str| {
            let lines: Vec<&str> = text.lines().collect();
            context.text(&path, text).into_iter().map(|v| (lines[v.line - 1].to_owned(), v)).collect::<Vec<_>>()
        };
        let (before, after) = (uses(&old), uses(&new));
        let kept = |(line, v): &(String, Violation)| (line.clone(), v.name.clone());
        let (gone, written) = (adapter::added(&after, &before, kept), adapter::added(&before, &after, kept));
        let brought = adapter::added(&gone, &written, |(_, v)| v.name.clone());
        (brought.into_iter().map(|(_, v)| v.clone()).collect(), Vec::new())
    } else {
        (Vec::new(), Vec::new())
    };
    let (advice, refusals): (Vec<Violation>, Vec<Violation>) =
        violations.into_iter().partition(|v| !context.rules.refuses(v.rule));
    let advice = advice.into_iter().map(|v| v.message);
    if !refusals.is_empty() {
        return Outcome::Deny(refusals.into_iter().map(|v| v.message).chain(advice).collect::<Vec<_>>().join("\n"));
    }
    let steering = concepts.into_iter().map(|concept| {
        let summary = context.entry(concept).map_or_else(String::new, |(_, entry)| entry.summary());
        let operations: String = (context.code.concept.get(concept).into_iter())
            .flat_map(|binding| &binding.operations)
            .map(|operation| format!("\n  - {operation}"))
            .collect();
        let reuse = if operations.is_empty() { "" } else { "\nReuse its operations before writing another:" };
        format!("{path} belongs to {concept}: {summary}{reuse}{operations}")
    });
    let lines: Vec<String> = steering.chain(advice).collect();
    if lines.is_empty() { Outcome::Silent } else { Outcome::Inform(lines.join("\n")) }
}

/// One simple command of a shell command line: its words, quotes removed, and the files that
/// its output redirections write.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Simple {
    words: Vec<String>,
    outputs: Vec<String>,
}

/// What a word of a simple command is, by the operator before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Argument,
    /// The file that an output redirection writes.
    Output,
    /// What an input redirection or a here-string reads, which the command does not write.
    Input,
    /// The line that ends a heredoc's body; true for `<<-`, which takes the tabs off the
    /// start of the body's lines.
    Delimiter(bool),
}

/// The shell's operators, each before those that start it, with the role that each gives the
/// next word, or None for one that ends a simple command.
const OPERATORS: [(&str, Option<Role>); 18] = [
    ("&>>", Some(Role::Output)),
    ("<<-", Some(Role::Delimiter(true))),
    ("<<<", Some(Role::Input)),
    ("&&", None),
    ("||", None),
    ("&>", Some(Role::Output)),
    (">>", Some(Role::Output)),
    (">|", Some(Role::Output)),
    (">&", Some(Role::Output)),
    ("<<", Some(Role::Delimiter(false))),
    ("<&", Some(Role::Input)),
    (";", None),
    ("|", None),
    ("&", None),
    ("(", None),
    (")", None),
    (">", Some(Role::Output)),
    ("<", Some(Role::Input)),
];

/// The shell's reserved words that may stand before a command's name.
const RESERVED: [&str; 10] = ["!", "{", "if", "then", "else", "elif", "do", "while", "until", "time"];

/// git's options that take the next argument as their value, before its subcommand.
const GIT_VALUED: [&str; 6] = ["-C", "-c", "--git-dir", "--work-tree", "--namespace", "--config-env"];

/// A shell command line as it is read: the simple commands so far, the word being read and
/// its role, and the heredocs whose bodies start at the next line.
struct Reader {
    commands: Vec<Simple>,
    word: Option<String>,
    role: Role,
    heredocs: Vec<(String, bool)>,
}

impl Reader {
    /// Files the word being read, if any, by its role.
    fn end_word(&mut self) {
        let Some(word) = self.word.take() else { return };
        let command = self.commands.last_mut().expect("a simple command is being read");
        match self.role {
            Role::Argument => command.words.push(word),
            Role::Output => command.outputs.push(word),
            Role::Input => {}
            Role::Delimiter(tabs) => self.heredocs.push((word, tabs)),
        }
        self.role = Role::Argument;
    }

    /// Ends the word being read and the simple command.
    fn end_command(&mut self) {
        self.end_word();
        self.role = Role::Argument;
        self.commands.push(Simple::default());
    }
}

impl Simple {
    /// The simple commands of a shell command line, split on `&&`, `||`, `;`, `|`, `&`,
    /// parentheses and newlines. Words split on blanks, with single and double quotes and
    /// backslashes honoured; comments and the bodies of heredocs are left out.
    pub fn parse(line: &str) -> Vec<Simple> {
        let mut reader =
            Reader { commands: vec![Simple::default()], word: None, role: Role::Argument, heredocs: Vec::new() };
        let mut at = 0;
        while let Some(c) = line[at..].chars().next() {
            if let Some((operator, role)) = OPERATORS.iter().find(|(operator, _)| line[at..].starts_with(operator)) {
                at += operator.len();
                // Digits right before a redirection name a file descriptor, not a word.
                let digits = reader
                    .word
                    .as_deref()
                    .is_some_and(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit()));
                if digits && role.is_some() {
                    reader.word = None;
                }
                match role {
                    Some(role) => {
                        reader.end_word();
                        reader.role = *role;
                    }
                    None => reader.end_command(),
                }
                continue;
            }
            at += c.len_utf8();
            match c {
                ' ' | '\t' => reader.end_word(),
                '\n' => {
                    reader.end_command();
                    // Each heredoc's body runs from the next line to the line that is its delimiter;
                    // with no such line, as after the shift of `$((1<<2))`, there is no body.
                    at = reader.heredocs.drain(..).fold(at, |start, (delimiter, tabs)| {
                        let mut lines = line[start..].split_inclusive('\n').scan(start, |end, text| {
                            *end += text.len();
                            Some((*end, text))
                        });
                        let last = lines.find(|(_, text)| {
                            text.trim_end_matches(['\n', '\r']).trim_start_matches(|c| tabs && c == '\t') == delimiter
                        });
                        last.map_or(start, |(end, _)| end)
                    });
                }
                '#' if reader.word.is_none() => at += line[at..].find('\n').unwrap_or(line.len() - at),
                '\\' => {
                    // A backslash keeps the next character as it is, and joins a line to the next.
                    let next = line[at..].chars().next();
                    at += next.map_or(0, char::len_utf8);
                    if let Some(next) = next.filter(|next| *next != '\n') {
                        reader.word.get_or_insert_default().push(next);
                    }
                }
                '\'' | '"' => {
                    // The word runs on to the closing quote, which a backslash escapes in double quotes.
                    let mut escaped = false;
                    let end = (line[at..].char_indices())
                        .find(|&(_, d)| {
                            let closes = d == c && !escaped;
                            escaped = c == '"' && d == '\\' && !escaped;
                            closes
                        })
                        .map_or(line.len(), |(offset, _)| at + offset);
                    reader.word.get_or_insert_default().push_str(&line[at..end]);
                    at = line.len().min(end + 1);
                }
                _ => reader.word.get_or_insert_default().push(c),
            }
        }
        reader.end_command();
        reader.commands.retain(|command| *command != Simple::default());
        reader.commands
    }

    /// Why the command is refused, if it is: it writes into the store outside four-loops, or
    /// runs a command of four-loops that only the owner runs. Its words are evidence, not
    /// prevention: the store's check finds what they miss.
    pub fn refusal(&self) -> Option<&'static str> {
        // The command's name, its first word that is no assignment and no reserved word, by
        // its last component; then its arguments.
        let mut words = self.words.iter().map(String::as_str).skip_while(|word| {
            RESERVED.contains(word)
                || word.split_once('=').is_some_and(|(name, _)| {
                    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                })
        });
        let name = words.next().map(|word| word.rsplit('/').next().unwrap_or(word));
        let arguments: Vec<&str> = words.collect();
        // Where its subcommand is: the first argument that is no option and no value of one of
        // the options that take the next argument.
        let subcommand = |valued: &[&str]| {
            (0..arguments.len())
                .find(|&at| !arguments[at].starts_with('-') && (at == 0 || !valued.contains(&arguments[at - 1])))
        };
        let stored = |word: &&str| in_store(Path::new(word));
        // `-i` or `--in-place`, or `i` among short options before one that takes a value.
        let in_place = |word: &&str| {
            word.starts_with("--in-place")
                || word.strip_prefix('-').is_some_and(|flags| {
                    !flags.starts_with('-') && flags.chars().take_while(|c| !"efl".contains(*c)).any(|c| c == 'i')
                })
        };
        let writes = match name {
            Some("tee" | "rm" | "touch" | "truncate") => arguments.iter().any(stored),
            // Into the destination, the last operand.
            Some("cp" | "mv" | "install" | "ln") => {
                arguments.iter().rev().find(|a| !a.starts_with('-')).is_some_and(stored)
            }
            Some("sed") => arguments.iter().any(in_place) && arguments.iter().any(stored),
            // Its pathspecs, and the folder that `-C` or `--work-tree` runs it in, given apart
            // or after `=`; not the values of `-c`, which are no paths.
            Some("git") => subcommand(&GIT_VALUED).is_some_and(|at| {
                let options = &arguments[..at];
                let apart =
                    options.windows(2).filter(|pair| matches!(pair[0], "-C" | "--work-tree")).map(|pair| pair[1]);
                let mut folders = apart.chain(options.iter().filter_map(|option| option.strip_prefix("--work-tree=")));
                matches!(arguments[at], "checkout" | "restore")
                    && (arguments[at + 1..].iter().any(stored) || folders.any(|folder| stored(&folder)))
            }),
            _ => false,
        };
        if writes || self.outputs.iter().any(|output| in_store(Path::new(output))) {
            return Some(
                "This command would write into `.concepts/` outside four-loops, which the store's check would then \
                 report as tampering. Use `four-loops write <path> < file`, `four-loops adopt` or `four-loops restore`.",
            );
        }
        let verb = |of: &[&str]| arguments.iter().copied().find(|argument| of.contains(argument));
        let owners = match subcommand(&["--root"]).map(|at| arguments[at]) {
            Some("open" | "ack") => true,
            Some("decision") => verb(&["new", "accept", "settle"]) == Some("accept"),
            Some("sweep") => arguments.contains(&"--write-baseline"),
            _ => false,
        };
        (name == Some("four-loops") && owners).then_some(
            "Only the owner accepts a ruling, opens the concept store, acknowledges records and accepts a baseline: \
             ask them to run this command themselves.",
        )
    }
}

/// Whether a path is `.concepts/` or in it: one of its components is the store's folder.
fn in_store(path: &Path) -> bool {
    path.components().any(|component| component.as_os_str() == store::DIR)
}

/// The JSON that Claude Code reads for the outcome of a call of the hook on an event, or None
/// for silence. A refusal denies the tool call with its reason; context comes without a
/// permission decision, so that Claude Code's own permission flow is unchanged.
pub fn answer(event: &str, outcome: &Outcome) -> Option<Value> {
    match outcome {
        Outcome::Silent => None,
        Outcome::Deny(reason) => Some(json!({
            "hookSpecificOutput": {
                "hookEventName": event,
                "permissionDecision": "deny",
                "permissionDecisionReason": format!("four-loops: {reason}"),
            }
        })),
        Outcome::Inform(text) => Some(json!({
            "hookSpecificOutput": {
                "hookEventName": event,
                "additionalContext": format!("four-loops: {text}"),
            }
        })),
    }
}
