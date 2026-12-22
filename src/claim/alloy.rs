//! The Java runner that drives Alloy 6.2, behind a narrow contract.
//!
//! The runner is one Java file embedded in this binary. On first use it is compiled with the
//! JDK's `javac` against the Alloy jar into the cache, then run as one child process for every
//! item of a check, so that the JVM starts once. A request is one line of tab-separated
//! words, which the head of the Java file lists; its answer is one line, a JSON object, whose `error` is a
//! refusal, such as claims that do not parse, `at` its line and column. Standard output carries
//! the protocol only. A command past its deadline halts the JVM with status 3, which this
//! side reads as a timeout; the caller may start a new runner. Only this module knows the
//! protocol.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::counterexample::Case;
use super::description::Description;
use super::settings::Settings;
use crate::shared::digest::digest;

const SOURCE: &str = include_str!("java/FourLoopsRunner.java");
/// This module, which phrases every request: a change to it may change the answers as much
/// as a change to the runner may.
const PROTOCOL: &str = include_str!("alloy.rs");
const CLASS: &str = "FourLoopsRunner";
/// The path by which Alloy knows the claims, and may name them in a refusal; no file is there.
pub const PLACE: &str = "/claims/CONCEPT.als";
/// The native solvers that Alloy 6.2 loads from a file named by `alloy.native.lib.<name>`.
const NATIVES: [&str; 2] = ["minisat", "glucose"];

/// Where Java and Alloy are, and how the runner solves.
#[derive(Debug, Clone)]
pub struct Setup {
    pub java: PathBuf,
    pub javac: PathBuf,
    pub jar: PathBuf,
    /// The folder of the compiled runner and of the cached reports.
    pub cache: PathBuf,
    pub settings: Settings,
    /// The folder of optimised native solvers, where there is one.
    pub native: Option<PathBuf>,
}

impl Setup {
    /// Java, Alloy and the optimised solvers, each by itself: where its variable says
    /// (`JAVA_HOME`, `FOUR_LOOPS_ALLOY_JAR`, `FOUR_LOOPS_ALLOY_NATIVE`), else where the link that
    /// `make install` made in the user's data folder leads, that of `XDG_DATA_HOME` before the one below
    /// their home. Only the solvers may be missing. The cache, which every project and worktree shares,
    /// is where `FOUR_LOOPS_CACHE` says, or else `four-loops/` in the user's own.
    pub fn from_environment(settings: &Settings) -> Result<Setup, String> {
        let named = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
        // The user's folders of a kind: the one that its variable names, then the one below their home.
        let users = |name: &str, below: &str| {
            let absolute = |name: &str| named(name).filter(|folder| folder.is_absolute());
            let folders = [absolute(name), absolute("HOME").map(|home| home.join(below))];
            let mut folders: Vec<_> = folders.into_iter().flatten().map(|folder| folder.join("four-loops")).collect();
            folders.dedup();
            folders
        };
        // A project's own shell may move the data folder, and `make install` then made its links at home.
        let data = users("XDG_DATA_HOME", ".local/share");
        // Where a link leads, so that what is cached follows it when it changes.
        let linked = |link: &str| data.iter().find_map(|folder| folder.join(link).canonicalize().ok());
        let missing = |what: &str, variable: &str| {
            let looked: Vec<String> = data.iter().map(|folder| format!(" in {}", folder.display())).collect();
            let looked = looked.join(" or");
            format!("{variable} does not name {what}, and `make install` of four-loops has linked none{looked}")
        };
        let cache = named("FOUR_LOOPS_CACHE")
            .or_else(|| users("XDG_CACHE_HOME", ".cache").into_iter().next())
            .ok_or("no folder for the cache: FOUR_LOOPS_CACHE names one, or HOME the user's home")?;
        let jar = named("FOUR_LOOPS_ALLOY_JAR")
            .or_else(|| linked("alloy/share/alloy/alloy6.jar"))
            .ok_or_else(|| missing("the Alloy 6.2 jar", "FOUR_LOOPS_ALLOY_JAR"))?;
        if !jar.is_file() {
            return Err(format!("FOUR_LOOPS_ALLOY_JAR names {}, which is not a file", jar.display()));
        }
        let native = named("FOUR_LOOPS_ALLOY_NATIVE").or_else(|| linked("natives"));
        if let Some(folder) = native.as_ref().filter(|folder| !folder.is_dir()) {
            return Err(format!("FOUR_LOOPS_ALLOY_NATIVE names {}, which is not a folder", folder.display()));
        }
        let jdk = named("JAVA_HOME").or_else(|| linked("jdk")).ok_or_else(|| missing("a JDK", "JAVA_HOME"))?;
        let bin = jdk.join("bin");
        Ok(Setup { java: bin.join("java"), javac: bin.join("javac"), jar, cache, settings: settings.clone(), native })
    }

    /// A digest of what decides the runner's answers: its source and the requests that this
    /// module phrases, the jar, the solving settings and the native solvers. A cached result
    /// holds only under the same one. Files count by path, size and time of change, so that
    /// a check of unchanged claims stays fast; a jar of the nix store changes its path with
    /// its content anyway.
    pub fn fingerprint(&self) -> String {
        let natives: Vec<String> = self.natives().map(|(_, file)| stamp(&file)).collect();
        format!("{}\n{PROTOCOL}\n{:?}\n{}", self.compiled(), self.settings, natives.join(","))
    }

    /// The optimised solvers that are there, each with the name by which Alloy loads it.
    fn natives(&self) -> impl Iterator<Item = (&'static str, PathBuf)> {
        let files =
            self.native.iter().flat_map(|folder| NATIVES.map(|name| (name, folder.join(format!("lib{name}.so")))));
        files.filter(|(_, file)| file.is_file())
    }

    /// Whether every native solver that may run is an optimised one.
    pub fn optimised(&self) -> bool {
        self.natives().count() == NATIVES.len()
    }

    /// A digest of what the compiled runner depends on: its source and the jar it was
    /// compiled against.
    fn compiled(&self) -> String {
        digest(format!("{SOURCE}\n{}", stamp(&self.jar)).as_bytes())
    }

    /// Compiles the runner into the cache unless it is there: into a folder of its own, then
    /// renamed into place, so that two first runs cannot see half a class.
    fn classes(&self) -> Result<PathBuf, String> {
        let classes = self.cache.join(format!("runner-{}", &self.compiled()[7..19]));
        if classes.join(format!("{CLASS}.class")).is_file() {
            return Ok(classes);
        }
        std::fs::create_dir_all(&self.cache).map_err(|error| format!("{}: {error}", self.cache.display()))?;
        let building = tempfile::tempdir_in(&self.cache).map_err(|error| error.to_string())?;
        let source = building.path().join(format!("{CLASS}.java"));
        std::fs::write(&source, SOURCE).map_err(|error| format!("{}: {error}", source.display()))?;
        let output = Command::new(&self.javac)
            .args(["--release", "17", "-nowarn", "-encoding", "UTF-8", "-cp"])
            .arg(&self.jar)
            .arg("-d")
            .arg(building.path())
            .arg(&source)
            .output()
            .map_err(|error| {
                format!("cannot run {}: {error}; four-loops needs a JDK 17 or later", self.javac.display())
            })?;
        if !output.status.success() {
            let message = String::from_utf8_lossy(&output.stderr);
            // Its place is left out, whose folder is another each time: the reason is the same for every item.
            let error = message.lines().find_map(|line| line.split_once("error: "));
            let first = error.map_or_else(|| message.lines().next().unwrap_or_default(), |(_, error)| error);
            return Err(format!(
                "{} cannot compile the runner against {}; four-loops needs a JDK 17 or later and the jar of Alloy \
                 6.2: {first}",
                self.javac.display(),
                self.jar.display()
            ));
        }
        // Another check may have put its own there meanwhile: `building` then removes this one.
        match std::fs::rename(building.path(), &classes) {
            Err(error) if !classes.join(format!("{CLASS}.class")).is_file() => {
                Err(format!("{}: {error}", classes.display()))
            }
            _ => Ok(classes),
        }
    }
}

/// What the runner says when it starts.
#[derive(Debug, Default, Deserialize)]
pub struct Ready {
    pub alloy: String,
    /// The solver that runs: the one asked for, or SAT4J when its native library did not load.
    pub solver: String,
    pub warning: Option<String>,
}

/// Why the runner gave no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// Alloy refuses what it is asked, such as claims that do not parse: where in them, by line and column, and why.
    /// Without a place, the reason says all.
    Refused(Option<(usize, usize)>, String),
    /// A command passed its deadline, after which the runner is gone.
    Deadline,
    /// Java did not start, or stopped: nothing is decided.
    Stopped(String),
    /// The environment gives no Alloy to ask, whatever the item.
    Missing(String),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Failure::Refused(Some((line, column)), reason) => write!(f, "{line}:{column}: {reason}"),
            Failure::Refused(None, reason) | Failure::Stopped(reason) | Failure::Missing(reason) => f.write_str(reason),
            Failure::Deadline => f.write_str("a command passed its deadline"),
        }
    }
}

impl From<String> for Failure {
    fn from(reason: String) -> Failure {
        Failure::Stopped(reason)
    }
}

/// The runner as a child process with its temporary folder; dropping it ends both.
pub struct Runner {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    pub ready: Ready,
    /// Alloy's home and temporary files, removed with the runner.
    scratch: tempfile::TempDir,
}

/// What four-loops asks of the claims, beside their own commands.
#[derive(Debug, Clone, Copy)]
pub enum Formula<'a> {
    /// Whether an instance of every fact satisfies an expression of Alloy.
    Expression(&'a str),
    /// Whether two states, in which every field may differ, satisfy an expression, every fact in both.
    Change(&'a str),
    /// Whether some values satisfy a predicate, by its index in the description. The runner builds the
    /// question from the parsed predicate.
    Predicate(usize),
}

/// What Alloy finds for a command.
#[derive(Debug, Deserialize)]
pub struct Solution {
    /// Whether it found an instance.
    pub found: bool,
    /// The value of each probe in that instance, as a digest.
    #[serde(default)]
    pub probes: Vec<String>,
    /// The instance itself, for a command of the claims.
    pub case: Option<Case>,
}

/// The facts that no instance satisfies together.
#[derive(Debug, Deserialize)]
pub struct Conflict {
    /// The line and the text of each.
    pub facts: Vec<(usize, String)>,
    /// Whether the search for them stopped at its deadline, so that some may not be needed.
    pub cut_short: bool,
}

impl Runner {
    /// Compiles the runner if its class is not cached, and starts it.
    pub fn start(setup: &Setup) -> Result<Runner, Failure> {
        let classes = setup.classes().map_err(Failure::Missing)?;
        let scratch =
            tempfile::Builder::new().prefix("runner-").tempdir_in(&setup.cache).map_err(|error| error.to_string())?;
        let mut command = Command::new(&setup.java);
        command
            .arg(format!("-Duser.home={}", scratch.path().display()))
            .arg(format!("-Djava.io.tmpdir={}", scratch.path().display()))
            .arg("-XX:+UseSerialGC")
            .arg("-XX:-UsePerfData")
            // Alloy's translation recurses deeply on large formulas.
            .arg("-Xss16m")
            .arg("-Dorg.slf4j.simpleLogger.defaultLogLevel=error")
            // Probing these two writes files into the temporary folder, 12 MB, and four-loops never uses them.
            .args(["-Dalloy.native.exe.plingeling=NO", "-Dalloy.native.exe.electrod=NO"])
            // Java would tell of its own crash in a file of the current folder, which is the project's.
            .arg(format!("-XX:ErrorFile={}", scratch.path().join("crash.log").display()));
        for (name, file) in setup.natives() {
            command.arg(format!("-Dalloy.native.lib.{name}={}", file.display()));
        }
        command
            .arg("-cp")
            .arg(format!("{}:{}", classes.display(), setup.jar.display()))
            .arg(CLASS)
            .arg(&setup.settings.solver)
            .arg(setup.settings.timeout.to_string());
        let log = std::fs::File::create(scratch.path().join("stderr.log")).map_err(|error| error.to_string())?;
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::from(log))
            .spawn()
            .map_err(|error| format!("cannot run {}: {error}", setup.java.display()))?;
        let input = child.stdin.take().expect("piped");
        let output = BufReader::new(child.stdout.take().expect("piped"));
        let mut runner = Runner { child, input, output, ready: Ready::default(), scratch };
        runner.ready = runner.answer()?;
        Ok(runner)
    }

    /// Sends one request, whose words hold no tab nor newline, and reads its answer.
    fn request<T: DeserializeOwned>(&mut self, words: &[&str]) -> Result<T, Failure> {
        writeln!(self.input, "{}", words.join("\t")).and_then(|()| self.input.flush()).map_err(|_| self.death())?;
        self.answer()
    }

    fn answer<T: DeserializeOwned>(&mut self) -> Result<T, Failure> {
        let mut line = String::new();
        // Native solvers, such as Glucose, write to standard output behind Java's back.
        while !line.starts_with('{') {
            line.clear();
            if self.output.read_line(&mut line).map_err(|error| error.to_string())? == 0 {
                return Err(self.death());
            }
        }
        let unread = |error| format!("the runner's answer `{}`: {error}", line.trim());
        let value: Value = serde_json::from_str(&line).map_err(unread)?;
        if let Some(reason) = value["error"].as_str() {
            let at = Option::deserialize(&value["at"]).map_err(unread)?;
            return Err(Failure::Refused(at, reason.to_owned()));
        }
        Ok(T::deserialize(value).map_err(unread)?)
    }

    /// Why the runner stopped answering: a deadline halts it with status 3, a full heap with 4;
    /// any other end quotes the last lines the JVM wrote on its standard error.
    fn death(&mut self) -> Failure {
        match self.child.wait().ok().and_then(|status| status.code()) {
            Some(3) => Failure::Deadline,
            Some(4) => Failure::Stopped("the runner ran out of memory".into()),
            code => {
                let log = std::fs::read_to_string(self.scratch.path().join("stderr.log")).unwrap_or_default();
                let lines: Vec<&str> = log.lines().filter(|line| !line.contains(" INFO ")).collect();
                let tail = lines[lines.len().saturating_sub(5)..].join(" | ");
                Failure::Stopped(format!("the runner stopped (status {code:?}): {tail}"))
            }
        }
    }

    /// Parses a text of claims, in place of the former, and describes it.
    pub fn load(&mut self, text: &str) -> Result<Description, Failure> {
        let line = text.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t");
        self.request(&["load", &line])
    }

    /// Sets the expressions whose values are given for every instance that [`Runner::run`] finds.
    pub fn probes(&mut self, expressions: &[&str]) -> Result<(), Failure> {
        self.request::<Value>(&[&["probes"], expressions].concat()).map(drop)
    }

    /// Asks one formula, at a scope; see [`Failure::Deadline`].
    pub fn run(&mut self, formula: Formula, scope: u32) -> Result<Solution, Failure> {
        let scope = scope.to_string();
        match formula {
            Formula::Expression(expression) => self.request(&["run", &scope, expression]),
            Formula::Change(expression) => self.request(&["change", &scope, expression]),
            Formula::Predicate(index) => self.request(&["holds", &scope, &index.to_string()]),
        }
    }

    /// The facts that no instance satisfies together at any of these scopes, once none satisfies them all.
    pub fn conflict(&mut self, scopes: &[u32]) -> Result<Conflict, Failure> {
        let scopes = scopes.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        self.request(&["conflict", &scopes])
    }

    /// Runs one of the claims' own commands, as declared, by its index in the description.
    pub fn command(&mut self, index: usize) -> Result<Solution, Failure> {
        self.request(&["command", &index.to_string()])
    }
}

/// A file as a cache key sees it: its path, size and time of last change.
fn stamp(file: &Path) -> String {
    let metadata = std::fs::metadata(file).ok();
    let size = metadata.as_ref().map_or(0, std::fs::Metadata::len);
    let changed = metadata.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    format!("{}:{size}:{}", file.display(), changed.map_or(0, |d| d.as_nanos()))
}

impl Drop for Runner {
    /// Lets Java end by itself, which removes a file that it makes in the user's temporary folder; kills it when it
    /// has not after two seconds. Waited for, it is gone before the folder of the runner is removed.
    fn drop(&mut self) {
        let _ = writeln!(self.input, "quit").and_then(|()| self.input.flush());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while std::time::Instant::now() < deadline {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
