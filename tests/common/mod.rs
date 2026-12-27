// SPDX-License-Identifier: EUPL-1.2
//! What the integration tests share: a scratch project in a git repository of its own, with
//! a home of its own, and the binary run there. Nothing reads or writes the user's git
//! configuration or home: git runs with no system or global configuration, under the
//! identity `tests@example.invalid`, and the compiled runner is cached in one folder that the
//! projects of a moment share, so that it is not compiled for each.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex, Weak};

/// A scratch project: a folder with a git repository, removed when dropped.
pub struct Project {
    folder: tempfile::TempDir,
    /// Whether the processes that the tests start there are told of no Alloy.
    pub without_alloy: bool,
    /// The folder of the project in which the processes start, from its root: empty for the root itself.
    pub within: PathBuf,
    cache: Arc<tempfile::TempDir>,
}

/// The folder in which the projects that are there at once cache the compiled runner and the results. The last one to
/// go removes it: Rust drops nothing that a static holds, and each run of the tests would leave its folder behind.
fn cache() -> Arc<tempfile::TempDir> {
    static CACHE: Mutex<Weak<tempfile::TempDir>> = Mutex::new(Weak::new());
    let mut shared = CACHE.lock().unwrap();
    shared.upgrade().unwrap_or_else(|| {
        let cache = Arc::new(tempfile::tempdir().expect("a temporary folder"));
        *shared = Arc::downgrade(&cache);
        cache
    })
}

impl Project {
    /// An empty project with a git repository and an initial commit.
    pub fn new() -> Project {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let project = Project { folder, without_alloy: false, within: PathBuf::new(), cache: cache() };
        std::fs::create_dir_all(project.home()).unwrap();
        project.git(&["init", "-q", "-b", "main"]);
        project.write("README.md", "A project.\n");
        project.commit("Start");
        project
    }

    pub fn root(&self) -> &Path {
        self.folder.path()
    }

    fn home(&self) -> PathBuf {
        self.root().join(".home")
    }

    /// Writes a file of the project, its folders created.
    pub fn write(&self, path: &str, text: &str) {
        let file = self.root().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    /// Writes `four-loops.toml`, whose concepts are below `src/`, with more of its text after that,
    /// such as a table `[claims]`; and the page, which has no line yet. An entry that nobody accepted then puts
    /// it out of step without failing the check.
    pub fn configure(&self, more: &str) {
        let folders = "concepts = \"src\"\nsyncs = \"src/syncs\"\nshared = \"src/shared\"\n";
        self.write("four-loops.toml", &format!("{folders}{more}"));
        std::fs::create_dir_all(self.root().join("src")).unwrap();
        self.ok(&["page"]);
    }

    /// Writes the settings of a project that has words and no walls, its entries below `docs/words/`, with more of their
    /// text after that; and the page.
    pub fn configure_words(&self, more: &str) {
        self.write("four-loops.toml", &format!("concepts = \"docs/words\"\n{more}"));
        self.write("docs/words/README.md", "Ada answers for these words.\n");
        self.ok(&["page"]);
    }

    /// Writes a concept's folder, `src/<folder>/`: its entry and, when it has some, its claims.
    pub fn concept(&self, folder: &str, entry: &str, claims: Option<&str>) {
        self.write(&format!("src/{folder}/CONCEPT.md"), entry);
        if let Some(claims) = claims {
            self.write(&format!("src/{folder}/CONCEPT.als"), claims);
        }
    }

    pub fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.root().join(path)).unwrap()
    }

    /// The environment of every process the tests start: a home of the project's own, git
    /// without any configuration file, the test identity, and the shared cache. What a git or a `make` that runs
    /// the tests hands down stays out, such as the repository that a hook runs in.
    fn isolate<'a>(&self, command: &'a mut Command) -> &'a mut Command {
        if self.without_alloy {
            command.env_remove("FOUR_LOOPS_ALLOY_JAR");
        }
        let outer = |name: &str| name.starts_with("GIT_") || ["MAKELEVEL", "MAKEFLAGS", "MFLAGS"].contains(&name);
        for (name, _) in std::env::vars_os().filter(|(name, _)| outer(&name.to_string_lossy())) {
            command.env_remove(name);
        }
        command
            .current_dir(self.root().join(&self.within))
            .env("HOME", self.home())
            .env("XDG_CONFIG_HOME", self.home().join(".config"))
            .env("XDG_DATA_HOME", self.home().join(".local/share"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_NAME", "Tests")
            .env("GIT_AUTHOR_EMAIL", "tests@example.invalid")
            .env("GIT_COMMITTER_NAME", "Tests")
            .env("GIT_COMMITTER_EMAIL", "tests@example.invalid")
            .env("FOUR_LOOPS_CACHE", self.cache.path())
            .env_remove("CLAUDE_CODE_SESSION_ID")
    }

    /// The lines of the repository's journal, marks included, each a JSON object; none when nothing was recorded.
    pub fn journal(&self) -> Vec<serde_json::Value> {
        let text = std::fs::read_to_string(self.root().join(".git/four-loops/journal.jsonl")).unwrap_or_default();
        let lines = text.lines().filter(|line| !line.is_empty());
        lines.map(|line| serde_json::from_str(line).expect("each line is an object")).collect()
    }

    /// The values of `what`, one for each line of the journal.
    pub fn whats(&self) -> Vec<String> {
        self.journal().iter().map(|event| event["what"].as_str().unwrap().to_owned()).collect()
    }

    /// Claude Code's event of this name, in the session `5f0c`, from the project's root, with more keys.
    pub fn event(&self, name: &str, more: serde_json::Value) -> serde_json::Value {
        let mut event = serde_json::json!({ "session_id": "5f0c", "cwd": self.root(), "hook_event_name": name });
        event.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        event
    }

    /// The event before an agent uses a tool with this input.
    pub fn call(&self, tool: &str, input: serde_json::Value) -> serde_json::Value {
        let more = serde_json::json!({
            "transcript_path": self.home().join("transcript.jsonl"),
            "permission_mode": "default",
            "tool_name": tool,
            "tool_input": input,
        });
        self.event("PreToolUse", more)
    }

    /// Makes an agent's edit by `Write` or `Edit`, after which a file, a path from the root, holds this text; and gives
    /// Claude Code's event once it is made.
    pub fn edited(&self, tool: &str, file: &str, content: &str) -> serde_json::Value {
        use serde_json::json;
        let place = self.root().join(file);
        let before = std::fs::read_to_string(&place).ok();
        self.write(file, content);
        // Of a file that it creates, `Write` says null, and `Edit` an empty text.
        let (input, before) = if tool == "Edit" {
            let old = before.unwrap_or_default();
            (json!({ "file_path": place, "old_string": old, "new_string": content }), json!(old))
        } else {
            (json!({ "file_path": place, "content": content }), json!(before))
        };
        let mut event = self.call(tool, input);
        event["hook_event_name"] = json!("PostToolUse");
        event["tool_response"] = json!({ "filePath": place, "originalFile": before });
        event
    }

    /// What Claude Code's hook answers to an input; none when it says nothing. It never fails, and says nothing on
    /// standard error.
    #[track_caller]
    pub fn hook(&self, input: &serde_json::Value) -> Option<serde_json::Value> {
        let run = self.run(&["hook", "claude"], &input.to_string());
        assert_eq!((run.code(), run.stderr()), (0, String::new()), "{input}");
        let stdout = run.stdout();
        (!stdout.is_empty()).then(|| serde_json::from_str(&stdout).expect("one JSON object"))
    }

    /// Runs git in the project; panics on failure.
    pub fn git(&self, args: &[&str]) -> String {
        let output = self.isolate(&mut Command::new("git")).args(args).output().expect("git runs");
        assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    /// Commits every change of the project.
    pub fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--no-gpg-sign", "--allow-empty", "-m", message]);
    }

    /// Runs four-loops in the project with arguments and standard input.
    pub fn run(&self, args: &[&str], input: &str) -> Run {
        self.run_to(args, input, std::process::Stdio::piped())
    }

    /// The same, its standard output going there.
    pub fn run_to(&self, args: &[&str], input: &str, output: std::process::Stdio) -> Run {
        let mut command = Command::new(env!("CARGO_BIN_EXE_four-loops"));
        self.isolate(&mut command).args(args);
        let mut child = command
            .stdin(std::process::Stdio::piped())
            .stdout(output)
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("four-loops runs");
        use std::io::Write;
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        Run(child.wait_with_output().unwrap())
    }

    /// Runs four-loops at a terminal of its own, as the owner does: `python3` opens the terminal, and what it
    /// shows is the output. Each new prompt, `> ` at the start of a line, gets the next of these lines, and the
    /// end of the input once none is left, so that no test can wait for ever. `before` is a shell command run in
    /// the project at each prompt, whose number from 1 is in `$prompt`, before the line is typed; empty for none.
    pub fn at_terminal(&self, arguments: &[&str], before: &str, lines: &[&str]) -> Run {
        let mut command = Command::new("python3");
        self.isolate(&mut command).args(["-c", TERMINAL, env!("CARGO_BIN_EXE_four-loops"), before]);
        command.arg(lines.len().to_string()).args(lines).args(arguments);
        Run(command.output().expect("python3 runs"))
    }

    /// Runs a shell command line in the project, `four-loops` on its `PATH`, as a reader of
    /// the documentation would type it.
    pub fn shell(&self, line: &str) -> Run {
        let binary = Path::new(env!("CARGO_BIN_EXE_four-loops")).parent().unwrap().to_owned();
        let path = format!("{}:{}", binary.display(), std::env::var("PATH").unwrap_or_default());
        let mut command = Command::new("sh");
        self.isolate(&mut command).arg("-c").arg(line).env("PATH", path);
        Run(command.output().expect("sh runs"))
    }

    /// The lines of a check, once its exit status is the one expected, but for what it says of the page and of
    /// the walls, which `tests/page.rs` and `tests/walls.rs` test.
    pub fn check(&self, status: i32) -> Vec<String> {
        let apart = |line: &String| [": page: ", ": wall: "].iter().any(|area| line.contains(area));
        let lines = self.run(&["check"], "").lines(status).into_iter();
        lines.filter(|line| !apart(line) && !line.starts_with("walls: ")).collect()
    }

    /// Runs four-loops and expects it to succeed.
    pub fn ok(&self, args: &[&str]) -> String {
        let run = self.run(args, "");
        assert_eq!(run.code(), 0, "four-loops {args:?}:\n{}\n{}", run.stdout(), run.stderr());
        run.stdout()
    }
}

/// A Java that counts how often it starts, with a cache of its own, which knows no claim yet.
pub struct CountedJava {
    folder: tempfile::TempDir,
}

impl CountedJava {
    pub fn new() -> CountedJava {
        use std::os::unix::fs::PermissionsExt;
        let java = CountedJava { folder: tempfile::tempdir().expect("a temporary folder") };
        let bin = java.folder.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let real = std::env::var("JAVA_HOME").map(|home| format!("{home}/bin/")).unwrap_or_default();
        let count = format!("echo start >> '{}'\n", java.folder.path().join("starts").display());
        for (tool, first) in [("java", count.as_str()), ("javac", "")] {
            let file = bin.join(tool);
            std::fs::write(&file, format!("#!/bin/sh\n{first}exec '{real}{tool}' \"$@\"\n")).unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        java
    }

    /// `four-loops check` in a project, under this Java and this cache.
    pub fn check(&self, project: &Project) -> Run {
        let folder = self.folder.path().display();
        project.shell(&format!("JAVA_HOME='{folder}' FOUR_LOOPS_CACHE='{folder}/cache' four-loops check"))
    }

    pub fn starts(&self) -> usize {
        std::fs::read_to_string(self.folder.path().join("starts")).unwrap_or_default().lines().count()
    }
}

/// A whole entry of a concept of this name, with nothing to say against it.
pub fn entry(name: &str) -> String {
    format!(
        "# {name}

## Purpose

Keep books where a reader finds them.

## Operational principle

After a book is put on a shelf, a reader finds it there.

## State

- For each shelf: its books.

## Actions

- put (book, shelf): the shelf holds the book.

## What it is not

A catalogue.

## Done here and nowhere else

Deciding where a book stands.
"
    )
}

/// Runs a program at a terminal, and gives what the terminal shows and the program's status. The arguments:
/// the program, a shell command for its prompts, the number of lines to type, these lines, then the
/// program's arguments. A program that asks for nothing and does not end is killed after two minutes. Ctrl-C ends
/// it as at the owner's terminal, even where the tests were started by a shell's `&`, which has SIGINT ignored.
const TERMINAL: &str = r#"
import os, pty, signal, subprocess, sys
program, before, count, *rest = sys.argv[1:]
lines, arguments = rest[:int(count)], rest[int(count):]
child, terminal = pty.fork()
if child == 0:
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    os.execv(program, [program, *arguments])
signal.signal(signal.SIGALRM, lambda *_: os.kill(child, signal.SIGKILL))
signal.alarm(120)
screen, prompt = b"", 0
while True:
    try:
        shown = os.read(terminal, 4096)
    except OSError:
        break
    if not shown:
        break
    screen += shown
    if screen.endswith(b"\n> "):
        prompt += 1
        subprocess.run(before, shell=True, check=True, env={**os.environ, "prompt": str(prompt)})
        os.write(terminal, lines.pop(0).encode() + b"\n" if lines else b"\x04")
sys.stdout.buffer.write(screen.replace(b"\r\n", b"\n"))
sys.exit(os.waitstatus_to_exitcode(os.waitpid(child, 0)[1]))
"#;

/// What a run of four-loops gave.
pub struct Run(pub Output);

impl Run {
    pub fn code(&self) -> i32 {
        self.0.status.code().unwrap_or(-1)
    }

    pub fn stdout(&self) -> String {
        String::from_utf8_lossy(&self.0.stdout).into_owned()
    }

    pub fn stderr(&self) -> String {
        String::from_utf8_lossy(&self.0.stderr).into_owned()
    }

    /// The lines of its output, once its exit status is the one expected.
    pub fn lines(&self, status: i32) -> Vec<String> {
        assert_eq!(self.code(), status, "{}\n{}", self.stdout(), self.stderr());
        self.stdout().lines().map(str::to_owned).collect()
    }
}

/// The first block of a page in this language.
pub fn block<'a>(page: &'a str, language: &str) -> &'a str {
    let (_, block) = page.split_once(&format!("```{language}\n")).expect("the page has such a block");
    block.split_once("\n```").expect("the block ends").0
}

/// A project with *Run*, as the page of the entry gives it, and *Importing*, whose folder holds this source,
/// `src/importing/session.py`.
pub fn run_and_importing(session: &str) -> Project {
    let project = Project::new();
    project.configure("");
    project.concept("run", block(include_str!("../../docs/reference/entry.md"), "markdown"), None);
    project.concept("importing", &entry("Importing"), None);
    project.write("src/importing/session.py", session);
    project
}

/// Whether Java and the Alloy jar are there, as `nix develop` provides them; the tests that
/// run Alloy need them, and fail with this message when they are missing.
pub fn alloy() {
    assert!(
        std::env::var_os("FOUR_LOOPS_ALLOY_JAR").is_some(),
        "FOUR_LOOPS_ALLOY_JAR is not set: run the tests in `nix develop`, which provides the JDK and the Alloy jar"
    );
}

/// Asks a question about the concept *Shelf*, whose first ending says a sentence and which recommends that
/// ending, while its second says none.
pub fn ask(project: &Project, id: &str) {
    let run = project.run(&["question", "ask", id], QUESTION);
    assert_eq!(run.code(), 0, "{}", run.stderr());
}

/// The question that `ask` asks, as its asker writes it.
pub const QUESTION: &str = r#"about = "Shelf"
from = "two readers"
case = """
Ann puts a book on the shelf of the hall. Bob, who has not seen it, looks for it in the study."""

[[ending]]
happens = "Bob does not find it."
says = "A book stands on one shelf at a time."

[[ending]]
happens = "Bob finds a second copy."

[recommendation]
ending = 1
because = "A reader who is sent to two shelves trusts neither."
"#;
