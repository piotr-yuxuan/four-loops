//! The tutorials, each run as a reader follows it, from an empty folder: every file that the page shows is
//! written, every command of its console blocks is run, in order, and what each prints is compared with what the
//! page shows under it. The page is the contract, and `docs/CLAUDE.md` says how to write one:
//!
//! - a file is a block under a line that is its path alone, as in `` `src/book.py`: ``; it is shown whole, and
//!   shown whole again when the reader changes it;
//! - `$ cd <folder>` moves the reader there, for all that follows;
//! - in an output, a line `...` stands for any lines, and `...` within a line for any text, such as a time;
//! - a line `> yes` is what the owner types when the command, one of four-loops, prompts for it. One command may
//!   prompt several times;
//! - a block of `mermaid` is a drawing, which nobody runs.

mod common;

use common::Project;

/// A step of a tutorial: a file to write, or a command with the output that it prints.
enum Step {
    File { path: String, text: String },
    Command { line: String, expected: Vec<String> },
}

/// The steps of a page: the commands of its console blocks, whose lines open with `$ `, and every other block, a
/// file under its name.
fn steps(page: &str) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut lines = page.lines();
    let mut above = "";
    while let Some(line) = lines.next() {
        let Some(info) = line.strip_prefix("```") else {
            above = if line.is_empty() { above } else { line };
            continue;
        };
        let body: Vec<&str> = lines.by_ref().take_while(|line| *line != "```").collect();
        if info == "mermaid" {
            continue;
        }
        let named = std::mem::take(&mut above).strip_prefix('`').and_then(|line| line.strip_suffix("`:"));
        if info != "console" {
            let path = named.unwrap_or_else(|| panic!("a block of {info} under no name of a file: {body:?}"));
            steps.push(Step::File { path: path.to_owned(), text: body.join("\n") + "\n" });
            continue;
        }
        for line in body {
            match line.strip_prefix("$ ") {
                Some(command) => steps.push(Step::Command { line: command.to_owned(), expected: vec![] }),
                None => match steps.last_mut() {
                    Some(Step::Command { expected, .. }) => expected.push(line.to_owned()),
                    _ => panic!("output before any command: {line}"),
                },
            }
        }
    }
    steps
}

/// Whether a line matches an expected one, where `...` stands for any text.
fn matches(actual: &str, expected: &str) -> bool {
    let parts: Vec<&str> = expected.split("...").collect();
    let [first, middle @ .., last] = parts.as_slice() else { return actual == expected };
    let Some(mut rest) = actual.strip_prefix(first).and_then(|rest| rest.strip_suffix(last)) else { return false };
    for part in middle {
        let Some(at) = rest.find(part) else { return false };
        rest = &rest[at + part.len()..];
    }
    true
}

/// Whether actual lines match expected ones, where a line `...` stands for any lines.
fn agrees(actual: &[&str], expected: &[String]) -> bool {
    match expected.split_first() {
        None => actual.is_empty(),
        Some((first, rest)) if first == "..." => (0..=actual.len()).any(|skip| agrees(&actual[skip..], rest)),
        Some((first, rest)) => {
            actual.split_first().is_some_and(|(line, others)| matches(line, first) && agrees(others, rest))
        }
    }
}

/// Follows a page to its end; panics at the first command that does not print what the page says.
fn follow(page: &str) {
    let mut project = Project::new();
    for step in steps(page) {
        let (line, expected) = match step {
            Step::File { path, text } => {
                project.write(&project.within.join(path).to_string_lossy(), &text);
                continue;
            }
            Step::Command { line, expected } => (line, expected),
        };
        if let Some(folder) = line.strip_prefix("cd ") {
            project.within.push(folder);
            continue;
        }
        let typed: Vec<&str> = expected.iter().filter_map(|line| line.strip_prefix("> ")).collect();
        let run = match line.strip_prefix("four-loops ") {
            Some(arguments) if !typed.is_empty() => {
                project.at_terminal(&arguments.split_whitespace().collect::<Vec<_>>(), "", &typed)
            }
            // Both outputs as they come.
            _ => project.shell(&format!("exec 2>&1\n{line}")),
        };
        let output = run.stdout();
        let actual: Vec<&str> = output.lines().collect();
        assert!(agrees(&actual, &expected), "$ {line}\nexpected:\n{}\nactual:\n{output}", expected.join("\n"));
    }
}

/// It needs no Alloy, as it tells its reader.
#[test]
fn your_first_word_runs_as_written() {
    follow(include_str!("../docs/tutorials/your-first-word.md"));
}

#[test]
fn a_new_project_in_python_runs_as_written() {
    common::alloy();
    follow(include_str!("../docs/tutorials/a-new-project-in-python.md"));
}

#[test]
fn an_existing_project_in_rust_runs_as_written() {
    common::alloy();
    follow(include_str!("../docs/tutorials/an-existing-project-in-rust.md"));
}

/// It is how the reader of the install guide tells this build from the one that it replaces.
#[test]
fn the_install_guide_shows_the_version_of_this_build() {
    let shown = format!("$ four-loops --version\n{}", Project::new().ok(&["--version"]));
    // Above that heading, the guide shows the version that this one replaces.
    let (_, after) = include_str!("../docs/how-to/install-four-loops.md").split_once("## See that it works").unwrap();
    assert!(after.contains(&shown), "{shown}");
}

#[test]
fn a_page_is_followed_file_by_file_and_command_by_command() {
    let entry = common::entry("Shelf");
    let page = format!(
        "# Shelves

```console
$ mkdir library
$ cd library
```

`four-loops.toml`:

```toml
concepts = \"src\"
syncs = \"src/syncs\"
shared = \"src/shared\"
```

`src/shelf/CONCEPT.md`:

```markdown
{entry}```

What becomes of it, drawn:

```mermaid
flowchart LR
entry --> accepted
```

What awaits, then what is said twice at the terminal:

```console
$ four-loops accept
...
> later
...
$ four-loops accept shelf

Shelf, in src/shelf/ (1 of 1)
...
> yes, as we said
Accepted: Shelf.
...
$ ls no-such-file; cat src/shelf/CONCEPT.md | head -1
ls: ...no-such-file...
# Shelf
```
"
    );
    follow(&page);
}

#[test]
#[should_panic(expected = "$ echo two")]
fn a_page_whose_output_is_wrong_is_refused() {
    follow("```console\n$ echo one\none\n$ echo two\nthree\n```\n");
}

#[test]
fn the_comparison_reads_ellipses_as_any_text() {
    assert!(matches("alloy: 9 of 9 checks passed, 120 ms", "alloy: 9 of 9 checks passed, ... ms"));
    assert!(!matches("alloy: 8 of 9 checks passed", "alloy: 9 of 9 checks passed..."));
    assert!(!matches("one line more", "one line"));
    assert!(!matches("aba", "ab...ba"), "no text counts twice");
    assert!(matches("a, then b, then c", "a...b...c") && !matches("a, then c", "a...b...c"));
    let expected = ["first".to_owned(), "...".to_owned(), "last".to_owned()];
    assert!(agrees(&["first", "a", "b", "last"], &expected));
    assert!(!agrees(&["first", "a"], &expected));
    assert!(!agrees(&["first", "last", "more"], &expected));
}
