//! What the integration tests share: a scratch project in a git repository of its own, with
//! a home of its own, and the binary run there. Nothing reads or writes the user's git
//! configuration or home: git runs with no system or global configuration, under the
//! identity `tests@example.invalid`, and the compiled runner is cached in one folder per run
//! of the tests, so that it is compiled once.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

/// The settings of a store whose every rule about names refuses; by default they advise.
pub const REFUSING: &str =
    "locale = \"en-GB\"\n\n[rules]\nrefuse = [\"retired\", \"rejected\", \"homeless\", \"defined-twice\"]\n";

/// A scratch project: a folder with a git repository, removed when dropped.
pub struct Project {
    folder: tempfile::TempDir,
}

/// The folder in which every test of this run caches the compiled runner and the results.
fn cache() -> &'static Path {
    static CACHE: OnceLock<tempfile::TempDir> = OnceLock::new();
    CACHE.get_or_init(|| tempfile::tempdir().expect("a temporary folder")).path()
}

impl Project {
    /// An empty project with a git repository and an initial commit.
    pub fn new() -> Project {
        let project = Project { folder: tempfile::tempdir().expect("a temporary folder") };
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

    pub fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.root().join(path)).unwrap()
    }

    /// The environment of every process the tests start: a home of the project's own, git
    /// without any configuration file, the test identity, and the shared cache.
    fn isolate<'a>(&self, command: &'a mut Command) -> &'a mut Command {
        command
            .current_dir(self.root())
            .env("HOME", self.home())
            .env("XDG_CONFIG_HOME", self.home().join(".config"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_NAME", "Tests")
            .env("GIT_AUTHOR_EMAIL", "tests@example.invalid")
            .env("GIT_COMMITTER_NAME", "Tests")
            .env("GIT_COMMITTER_EMAIL", "tests@example.invalid")
            .env("FOUR_LOOPS_CACHE", cache())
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
        let mut command = Command::new(env!("CARGO_BIN_EXE_four-loops"));
        self.isolate(&mut command).args(args);
        let mut child = command
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("four-loops runs");
        use std::io::Write;
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        Run(child.wait_with_output().unwrap())
    }

    /// Runs `four-loops decision accept` at a terminal of its own, as the owner does, and answers
    /// with these words on a line: `python3` opens the terminal, and what it shows is the output.
    pub fn accept(&self, id: &str, words: &str) -> Run {
        let mut command = Command::new("python3");
        self.isolate(&mut command).args(["-c", TERMINAL, env!("CARGO_BIN_EXE_four-loops"), words]);
        Run(command.args(["decision", "accept", id]).output().expect("python3 runs"))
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

    /// Runs four-loops and expects it to succeed.
    pub fn ok(&self, args: &[&str]) -> String {
        let run = self.run(args, "");
        assert_eq!(run.code(), 0, "four-loops {args:?}:\n{}\n{}", run.stdout(), run.stderr());
        run.stdout()
    }
}

/// Runs a program, `argv[1]`, with the arguments after `argv[2]`, at a terminal where `argv[2]` is
/// typed once the program shows its prompt, `> `, and gives what the terminal shows and the
/// program's status.
const TERMINAL: &str = r#"
import os, pty, sys
program, words, *arguments = sys.argv[1:]
child, terminal = pty.fork()
if child == 0:
    os.execv(program, [program, *arguments])
screen, asked = b"", False
while True:
    try:
        shown = os.read(terminal, 4096)
    except OSError:
        break
    if not shown:
        break
    screen += shown
    if screen.endswith(b"\n> ") and not asked:
        asked = True
        os.write(terminal, words.encode() + b"\n")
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
}

/// Copies a store, or any folder, its cache left out.
pub fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for item in std::fs::read_dir(from).unwrap() {
        let path = item.unwrap().path();
        let name = path.file_name().unwrap();
        if name == ".cache" {
            continue;
        }
        if path.is_dir() { copy(&path, &to.join(name)) } else { std::fs::copy(&path, to.join(name)).map(drop).unwrap() }
    }
}

/// Whether Java and the Alloy jar are there, as `nix develop` provides them; the tests that
/// run Alloy need them, and fail with this message when they are missing.
pub fn alloy() {
    assert!(
        std::env::var_os("FOUR_LOOPS_ALLOY_JAR").is_some(),
        "FOUR_LOOPS_ALLOY_JAR is not set: run the tests in `nix develop`, which provides the JDK and the Alloy jar"
    );
}
