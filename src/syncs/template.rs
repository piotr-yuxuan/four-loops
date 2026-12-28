// SPDX-License-Identifier: EUPL-1.2
//! When a project takes four-loops up, whether it is new or has years of code, it is given the files that it
//! lacks, and those that it has are completed, never replaced. `docs/reference/template.md` lists them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use clap::ValueEnum;
use include_dir::{Dir, File, include_dir};

use super::command_line::Stop;
use super::entry_revised;
use super::kept_in_git::git;
use super::project::{Project, SETTINGS, Settings};
use super::{claude_settings, terminal};
use crate::page;
use crate::shared::source::Language;
use crate::shared::{file, path};

/// The files of a project: `common/` for each, `new/` and the folder of its language for one without sources.
static TEMPLATE: Dir = include_dir!("$CARGO_MANIFEST_DIR/template");

/// This repository's own skills, and the agents that two of them start.
static SKILLS: Dir = include_dir!("$CARGO_MANIFEST_DIR/.claude/skills");
const READERS: [(&str, &str); 3] = [
    ("careful-reader.md", include_str!("../../.claude/agents/careful-reader.md")),
    ("cold-reader.md", include_str!("../../.claude/agents/cold-reader.md")),
    ("question-reader.md", include_str!("../../.claude/agents/question-reader.md")),
];

const CLAUDE_SETTINGS: &str = ".claude/settings.json";

/// The files that, like a source, show that a project is not new.
const MANIFESTS: [&str; 6] = ["Cargo.toml", "pyproject.toml", "setup.py", "deps.edn", "bb.edn", "shadow-cljs.edn"];

/// The line of a project's own check, which passes where four-loops is not installed.
const CHECK: &str = "if command -v four-loops >/dev/null; then four-loops check; else echo \"four-loops is not \
                     installed: entries and walls not checked\"; fi";

/// The names that no crate can bear, in lower case: the keywords of Rust 2024, those that it reserves, and the
/// crates that come with the compiler.
const RUST_KEEPS: &str = "
    abstract as async await become box break const continue crate do dyn else enum extern false final fn for gen if
    impl in let loop macro match mod move mut override priv pub ref return self static struct super trait true try
    type typeof unsafe unsized use virtual where while yield
    alloc core proc_macro std test";

/// The names that no package can bear, in lower case: the keywords of Python and the modules of its library, as
/// `sys.stdlib_module_names` of Python 3.14 gives them. A package of such a name takes the module's place.
const PYTHON_KEEPS: &str = "
    and as assert async await break class continue def del elif else except finally for from global if import in is
    lambda nonlocal not or pass raise return try while with yield
    abc annotationlib antigravity argparse array ast asyncio atexit base64 bdb binascii bisect builtins bz2
    calendar cmath cmd code codecs codeop collections colorsys compileall compression concurrent configparser
    contextlib contextvars copy copyreg csv ctypes curses dataclasses datetime dbm decimal difflib dis doctest email
    encodings ensurepip enum errno faulthandler fcntl filecmp fileinput fnmatch fractions ftplib functools gc
    genericpath getopt getpass gettext glob graphlib grp gzip hashlib heapq hmac html http idlelib imaplib importlib
    inspect io ipaddress itertools json keyword linecache locale logging lzma mailbox marshal math mimetypes mmap
    modulefinder msvcrt multiprocessing netrc nt ntpath nturl2path numbers opcode operator optparse os pathlib pdb
    pickle pickletools pkgutil platform plistlib poplib posix posixpath pprint profile pstats pty pwd py_compile
    pyclbr pydoc pydoc_data pyexpat queue quopri random re readline reprlib resource rlcompleter runpy sched secrets
    select selectors shelve shlex shutil signal site smtplib socket socketserver sqlite3 sre_compile sre_constants
    sre_parse ssl stat statistics string stringprep struct subprocess symtable sys sysconfig syslog tabnanny tarfile
    tempfile termios textwrap this threading time timeit tkinter token tokenize tomllib trace traceback tracemalloc
    tty turtle turtledemo types typing unicodedata unittest urllib uuid venv warnings wave weakref webbrowser winreg
    winsound wsgiref xml xmlrpc zipapp zipfile zipimport zlib zoneinfo";

/// The names below which no project puts its namespaces: the JVM allows no class in `java`, and the two others are
/// those of Clojure itself.
const CLOJURE_KEEPS: &str = "java clojure cljs";

/// What became of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fate {
    Created,
    Completed,
    Left,
}

impl fmt::Display for Fate {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Fate::Created => "created",
            Fate::Completed => "completed",
            Fate::Left => "left as it is",
        })
    }
}

/// What a file that is there becomes, from its text; or why nothing can be added to it.
type Completion<'a> = &'a dyn Fn(&str) -> Result<String, String>;

/// What a project is given.
struct Given {
    root: PathBuf,
    /// The file that holds the page.
    host: String,
    /// By their paths from the root.
    files: BTreeMap<String, Fate>,
    /// Why some file lacks what four-loops needs there.
    problems: Vec<String>,
}

/// Gives the current folder all that four-loops needs, and says what became of each file. Status 1 when some
/// file could not be given or completed; the others are all the same.
pub fn init(language: Language) -> Result<u8, Stop> {
    let root = std::env::current_dir().map_err(|error| format!("the current folder: {error}"))?;
    let files: Vec<String> = file::below(&root)?.iter().map(|file| path::relative(&root, file)).collect();
    let taken_up = root.join(SETTINGS).exists();
    let is_code = |file: &String| {
        Language::of(Path::new(file)).is_some() || MANIFESTS.contains(&file.rsplit('/').next().unwrap_or(file))
    };
    let new = !taken_up && !files.iter().any(is_code);
    let name = root.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let package = named(language, &name, "_");
    let verb = language.to_possible_value().expect("each language is a value of the command line");
    let verb = verb.get_name();
    let (concepts, folders, host) = match taken_up {
        true => {
            let settings = Settings::read(&root)?;
            (settings.concepts, String::new(), settings.page)
        }
        false => {
            let (concepts, folders) = concepts(language, verb, new, &package, &files);
            (concepts, folders, page::HOST.to_owned())
        }
    };
    let within = if concepts.is_empty() { String::new() } else { format!("{concepts}/") };
    // A Makefile that was there may hold no such target.
    let make = if root.join("Makefile").exists() { "" } else { "`make check`: " };
    let fill = |text: &str| {
        let text = text.replace("{{concepts}}/", &within).replace("{{concepts}}", &concepts);
        let text = text.replace("{{name}}", &named(language, &name, "-"));
        text.replace("{{package}}", &package).replace("{{check}}", CHECK).replace("{{make}}", make)
    };
    let mut given = Given { root, host, files: BTreeMap::new(), problems: Vec::new() };
    if new {
        given.template(&["new", verb], fill);
        // With half of them there, the next run would find sources, and take the project for one that has code.
        if !given.problems.is_empty() {
            for (file, _) in given.files.iter().filter(|(_, fate)| **fate == Fate::Created) {
                std::fs::remove_file(given.root.join(file)).map_err(|error| format!("{file}: {error}"))?;
            }
            return Err(given.to_mend("Nothing is given, and each file that was created is removed. ", verb));
        }
        // Instructions that somebody wrote say nothing of the example, which the page will show beside their own ideas.
        if given.files.get(page::HOST) == Some(&Fate::Left)
            && let Ok(host) = entry_revised::host(&given.root, &given.host)
        {
            let text = TEMPLATE.get_file("new/AGENTS.md.tmpl").and_then(File::contents_utf8);
            let list = text.and_then(|text| text.find("\n- ").map(|start| fill(text[start..].trim())));
            let list = list.expect("the template's instructions hold a list");
            given.give(&host, "", Some(&|written| Ok(page::added(written, &list))));
        }
    }
    given.template(&["common"], fill);
    given.instructions();
    given.say(verb, new, &folders)
}

/// The folder of the concepts of a project that four-loops does not know yet, and what is to be said of the choice:
/// in Rust, `src/`; in Python, the one package there; in Clojure, the first folder there that holds more than one name;
/// `src/` too where it cannot be told which folder holds the code.
fn concepts(language: Language, verb: &str, new: bool, package: &str, files: &[String]) -> (String, String) {
    if new {
        let concepts = match language {
            Language::Rust => "src".to_owned(),
            Language::Python | Language::Clojure => format!("src/{package}"),
        };
        return (concepts, String::new());
    }
    let chosen = |concepts: String| {
        let told = format!(
            "\nConcepts are to live in `{concepts}/`, reactions between them in `{concepts}/syncs/`, shared names in \
             `{concepts}/shared/`, as `{SETTINGS}` and the page in `{}` now say. Where your project has rules of its own \
             on where code goes, set the three paths by them, then run `four-loops init {verb}` again.\n",
            page::HOST
        );
        (concepts, told)
    };
    // One such as the folder may be.
    let untold = |such: &str| {
        let told = format!(
            "\n{SETTINGS} says `concepts = \"src\"`, since it cannot be told which folder holds the code. If it is \
             another, such as {such}, set the three paths there, `concepts = \"{such}\"`, `syncs = \
             \"{such}/syncs\"` and `shared = \"{such}/shared\"`, then run `four-loops init {verb}` again.\n"
        );
        ("src".to_owned(), told)
    };
    let src = files.iter().any(|file| file.starts_with("src/"));
    match language {
        Language::Rust if src => chosen("src".into()),
        Language::Rust => untold("crates/groceries/src"),
        Language::Python => {
            let packages = files.iter().filter_map(|file| file.strip_prefix("src/")?.strip_suffix("/__init__.py"));
            let packages: Vec<&str> = packages.filter(|package| !package.contains('/')).collect();
            let [package] = packages[..] else { return untold(if src { "src/groceries" } else { "groceries" }) };
            chosen(format!("src/{package}"))
        }
        Language::Clojure => {
            let sources = files.iter().map(Path::new).filter(|file| Language::of(file) == Some(language));
            let sources: Vec<PathBuf> = sources.map(|file| file.with_extension("")).collect();
            // The one name that a folder holds, when it is that of a folder, whether or not a file bears it too.
            let only = |folder: &PathBuf| {
                let within = sources.iter().filter_map(|source| source.strip_prefix(folder).ok());
                let names: BTreeSet<_> = within.clone().filter_map(|source| source.iter().next()).collect();
                let deep = within.clone().any(|source| source.iter().nth(1).is_some());
                names.first().filter(|_| names.len() == 1 && deep).map(|name| folder.join(name))
            };
            match std::iter::successors(only(&"src".into()), only).last() {
                Some(folder) => chosen(path::relative(Path::new(""), &folder)),
                None => untold("src/groceries"),
            }
        }
    }
}

/// A name that cargo, Python and Clojure take, made of a folder's: its ASCII letters and digits in lower case, with this
/// between them where it holds anything else, and `project` before what is no name or is the language's own.
fn named(language: Language, folder: &str, between: &str) -> String {
    let folder = folder.to_lowercase();
    let words: Vec<&str> = folder.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty()).collect();
    let name = words.join(between);
    let kept = match language {
        Language::Rust => RUST_KEEPS,
        Language::Python => PYTHON_KEEPS,
        Language::Clojure => CLOJURE_KEEPS,
    };
    // As the code would name it, whatever stands between the words.
    let code = words.join("_");
    let kept = kept.split_whitespace().any(|kept| kept == code);
    match name.chars().next() {
        None => "project".into(),
        Some(first) if kept || first.is_ascii_digit() => format!("project{between}{name}"),
        Some(_) => name,
    }
}

/// The files below a folder that the binary holds.
fn embedded(folder: &'static Dir) -> Vec<&'static File<'static>> {
    folder.files().chain(folder.dirs().flat_map(embedded)).collect()
}

impl Given {
    /// Gives the files of these parts of the template, filled in. The pages of `docs/` are for a project that has no
    /// such folder.
    fn template(&mut self, parts: &[&str], fill: impl Fn(&str) -> String) {
        let documented = self.root.join("docs").exists();
        for part in parts {
            let part = TEMPLATE.get_dir(part).expect("the template has this part");
            for embedded in embedded(part) {
                let place = embedded.path().strip_prefix(part.path()).unwrap_or(embedded.path());
                let place = path::relative(Path::new(""), place).replace("dot-", ".");
                let place = fill(place.trim_end_matches(".tmpl"));
                let text = fill(embedded.contents_utf8().expect("the template is text"));
                if place == CLAUDE_SETTINGS {
                    self.give(&place, &text, Some(&|written: &str| claude_settings::completed(written, &text)));
                } else if documented && place.starts_with("docs/") {
                    // One that is as an earlier run gave it is named, for the line for git.
                    let given = file::read(&self.root.join(&place)).is_ok_and(|written| written == text);
                    self.files.insert(if given { place } else { "docs/".into() }, Fate::Left);
                } else {
                    self.give(&place, &text, None);
                }
            }
        }
    }

    /// Gives an agent the skills and the agents that two of them start; the page and the folders' files, made from the
    /// entries that are there; and `CLAUDE.md`, through which Claude Code reads the page of an `AGENTS.md`. Who reads a
    /// page that lies elsewhere is for the owner to say, who may keep it from the others.
    fn instructions(&mut self) {
        for skill in embedded(&SKILLS) {
            let place = format!(".claude/skills/{}", path::relative(Path::new(""), skill.path()));
            self.give(&place, skill.contents_utf8().expect("a skill is text"), None);
        }
        for (file, reader) in READERS {
            self.give(&format!(".claude/agents/{file}"), reader, None);
        }
        if let Err(Stop::Refused(reason) | Stop::Unable(reason)) = self.page() {
            self.problems.push(reason);
        }
        if self.host != page::HOST {
            return;
        }
        let place = |file: &str| self.root.join(file).canonicalize().ok();
        if place(page::FOLDER_FILE).is_some_and(|file| Some(file) == place(page::HOST)) {
            self.files.insert(page::FOLDER_FILE.into(), Fate::Left);
            return;
        }
        let import = |written: &str| Ok(page::importing(page::HOST, written));
        self.give(page::FOLDER_FILE, &page::importing(page::HOST, ""), Some(&import));
    }

    /// Writes what is made from the entries, as `four-loops page` does.
    fn page(&mut self) -> Result<(), Stop> {
        for (file, text) in entry_revised::out_of_step(&Project::read(&self.root)?)? {
            let there = self.root.join(&file).exists();
            self.write(&file, &text).map_err(|reason| format!("{file} is not written: {reason}"))?;
            if self.files.get(&file) != Some(&Fate::Created) {
                let written = if there { Fate::Completed } else { Fate::Created };
                self.files.insert(file, written);
            }
        }
        self.files.entry(self.host.clone()).or_insert(Fate::Left);
        Ok(())
    }

    /// Gives a file: its whole text where it is missing; else what `completed` makes of the text that it has.
    fn give(&mut self, file: &str, whole: &str, completed: Option<Completion>) {
        let place = self.root.join(file);
        let there = place.exists();
        let fate = match completed {
            _ if !there => self.write(file, whole).map(|()| Fate::Created),
            None => Ok(Fate::Left),
            Some(completed) => file::read(&place).and_then(|written| match completed(&written)? {
                text if text == written => Ok(Fate::Left),
                text => self.write(file, &text).map(|()| Fate::Completed),
            }),
        };
        if there || fate.is_ok() {
            self.files.insert(file.into(), *fate.as_ref().unwrap_or(&Fate::Left));
        }
        if let Err(reason) = fate {
            let fate = if there { "left as it is" } else { "not created" };
            self.problems.push(format!("{file} is {fate}: {reason}"));
        }
    }

    /// Writes a file whole, unless it is reached through a link.
    fn write(&self, file: &str, text: &str) -> Result<(), String> {
        file::unlinked(&self.root, file)?;
        file::put(&self.root.join(file), text.as_bytes()).map_err(|error| error.to_string())
    }

    /// What there is to know for git, the root of whose repository is this: the files that it ignores, and the
    /// line that keeps the others: `git add -A` where that adds nothing else and passes over none.
    fn for_git(&self, repository: Option<&Path>) -> String {
        let files: Vec<&str> = self.files.keys().map(String::as_str).collect();
        let asked = [&["-c", "core.quotePath=false", "check-ignore", "-v", "--"], files.as_slice()].concat();
        let answer = git(&self.root, &asked).unwrap_or_default();
        // Each line gives the file of the rule, its line, the rule, then the file that it is about.
        let rules = answer.lines().filter_map(|line| {
            let (rule, file) = line.rsplit_once('\t')?;
            let mut place = rule.splitn(3, ':');
            Some((file, place.next()?, place.next()?, place.next()?))
        });
        let ignored: Vec<_> = rules.filter(|(_, _, _, rule)| !rule.starts_with('!')).collect();
        let mut said = String::from(if ignored.is_empty() { "" } else { "\n" });
        for (file, from, line, rule) in &ignored {
            said +=
                &format!("git ignores {file}, by `{rule}` in {from}, line {line}: no worktree or clone will have it\n");
        }
        // What git does not hold as it is, of these places: another run may have made it, or somebody.
        let lacks = |places: &[&str]| {
            let asked = [&["ls-files", "-z", "--others", "--modified", "--exclude-standard", "--"], places].concat();
            let answer = git(&self.root, &asked).unwrap_or_default();
            answer.split_terminator('\0').map(str::to_owned).collect::<Vec<String>>()
        };
        let files: Vec<&str> = files.into_iter().filter(|file| *file != "docs/").collect();
        let written = match repository {
            Some(_) => lacks(&files),
            None => files.into_iter().filter(|file| self.root.join(file).exists()).map(str::to_owned).collect(),
        };
        if !written.is_empty() {
            let (begin, alone) = if repository.is_none() {
                // Links and other repositories too, which `file::below` leaves out: git would add them.
                let mut there = ignore::WalkBuilder::new(&self.root).standard_filters(false).build();
                let is_new = |entry: ignore::DirEntry| {
                    entry.file_type().is_some_and(|kind| kind.is_dir())
                        || written.contains(&path::relative(&self.root, entry.path()))
                };
                ("git init && ", there.all(|entry| entry.is_ok_and(is_new)))
            } else {
                ("", lacks(&[":/"]).len() == written.len())
            };
            let listed = || written.iter().map(|file| format!(" {}", terminal::quoted(file))).collect::<String>();
            let added = if alone && ignored.is_empty() { " -A".into() } else { listed() };
            said += &format!("\nThis line stages what is new here, for you to commit:\n\n{begin}git add{added}\n");
        }
        said
    }

    /// Says what became of each file, what is to be said of the concepts' folders, and what is left to do: status 1
    /// when that is to mend a problem.
    fn say(self, verb: &str, new: bool, folders: &str) -> Result<u8, Stop> {
        let mut said: String = self.files.iter().map(|(file, fate)| format!("{fate}: {file}\n")).collect();
        let repository = self.root.ancestors().find(|folder| folder.join(".git").exists());
        said += &self.for_git(repository);
        let first = self.files.get(SETTINGS) == Some(&Fate::Created);
        if first && (!new || self.files.get("Makefile") == Some(&Fate::Left)) {
            said += &format!("\nAdd this line to the project's own check, if it is not there yet:\n\n{CHECK}\n");
        }
        // Cargo looks for a workspace in every folder above a crate, past the root of a git repository.
        let is_workspace = |folder: &&Path| {
            let manifest = file::read(&folder.join("Cargo.toml")).unwrap_or_default();
            toml::from_str::<toml::Table>(&manifest).is_ok_and(|manifest| manifest.contains_key("workspace"))
        };
        if self.files.get("Cargo.toml") == Some(&Fate::Created)
            && let Some(workspace) = self.root.ancestors().skip(1).find(is_workspace)
        {
            said += &format!(
                "\nCargo builds nothing here until the workspace of {} takes this folder in: add `\"{}\"` to its \
                 `members`, unless its `members` or its `exclude` cover it already.\n",
                workspace.join("Cargo.toml").display(),
                path::relative(workspace, &self.root)
            );
        }
        said += folders;
        if first {
            said += "\nNext, once that is committed, start a new session of Claude Code here, since one that runs already \
                     has no hook, and ask for the skill concept-design: it leads you to the project's own concepts.\n";
        }
        if repository.is_some_and(|repository| repository != self.root) {
            let root = self.root.display();
            said += &format!("\nClaude Code reads {CLAUDE_SETTINGS} only in a session that starts in {root}\n");
        }
        terminal::show(&said);
        if self.problems.is_empty() {
            return Ok(0);
        }
        Err(self.to_mend("", verb))
    }

    /// The refusal that names each problem, says this of what was done, and asks for another run.
    fn to_mend(&self, done: &str, verb: &str) -> Stop {
        let problems = self.problems.join("\nerror: ");
        Stop::Refused(format!("{problems}\n{done}Mend this, then run `four-loops init {verb}` again."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_is_named_after_its_folder_as_cargo_and_python_take_it() {
        for (folder, name, package) in [
            ("photos", "photos", "photos"),
            ("My photos", "my-photos", "my_photos"),
            ("photos.v2", "photos-v2", "photos_v2"),
            ("2026-photos", "project-2026-photos", "project_2026_photos"),
            ("(Été) -- photos_", "t-photos", "t_photos"),
            ("照片", "project", "project"),
        ] {
            for language in [Language::Rust, Language::Python, Language::Clojure] {
                let given = (named(language, folder, "-"), named(language, folder, "_"));
                assert_eq!(given, (name.into(), package.into()), "{folder}");
            }
        }
    }

    #[test]
    fn a_name_that_the_language_keeps_is_that_of_no_project() {
        let (rust, python, clojure) = (Language::Rust, Language::Python, Language::Clojure);
        for (language, folder, name, package) in [
            (rust, "test", "project-test", "project_test"),
            (rust, "Core", "project-core", "project_core"),
            (rust, "fn", "project-fn", "project_fn"),
            (rust, "proc macro", "project-proc-macro", "project_proc_macro"),
            (python, "async", "project-async", "project_async"),
            (python, "calendar", "project-calendar", "project_calendar"),
            (python, "py-compile", "project-py-compile", "project_py_compile"),
            (clojure, "Java", "project-java", "project_java"),
            (clojure, "cljs", "project-cljs", "project_cljs"),
            // Each language keeps its own names alone, and only whole.
            (clojure, "test", "test", "test"),
            (rust, "calendar", "calendar", "calendar"),
            (python, "core", "core", "core"),
            (rust, "test photos", "test-photos", "test_photos"),
        ] {
            let given = (named(language, folder, "-"), named(language, folder, "_"));
            assert_eq!(given, (name.into(), package.into()), "{folder}");
        }
    }

    /// The first folder below `src/` that holds more than one name, whether or not a file bears a folder's name beside it.
    #[test]
    fn the_folder_of_a_project_in_clojure_is_told_by_its_sources() {
        for (files, folder) in [
            (vec!["src/groceries/order.clj", "src/groceries/basket/core.clj"], Some("src/groceries")),
            (vec!["src/com/groceries/main.clj"], Some("src/com/groceries")),
            (vec!["src/com/groceries.clj", "src/com/groceries/order.clj"], Some("src/com/groceries")),
            (vec!["src/groceries/a.clj", "src/other/b.cljs"], None),
            (vec!["src/groceries.clj"], None),
            (vec!["groceries/order.clj", "src/order/page.py"], None),
        ] {
            let files: Vec<String> = files.into_iter().map(str::to_owned).collect();
            let (concepts, told) = concepts(Language::Clojure, "clojure", false, "unused", &files);
            assert_eq!(concepts, folder.unwrap_or("src"), "{files:?}");
            assert_eq!(told.contains("it cannot be told which folder holds the code"), folder.is_none(), "{told}");
        }
    }
}
