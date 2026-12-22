//! The tutorial, run as a reader follows it: every file it shows is written, every command
//! of its console blocks is run, in order, in a scratch project, and each output is compared
//! with the lines the tutorial prints under the command. A line `...` stands for any number
//! of lines, and `...` within a line for any text, such as a time. A line `> <words>` is what
//! the owner answers to `four-loops decision accept`, which then runs at a terminal.

mod common;

use common::Project;

const TUTORIAL: &str = include_str!("../docs/research/the-tool-at-0.1/tutorials/getting-started.md");

/// A step of the tutorial: a file to write, or a command with the output it prints.
enum Step {
    File { path: String, text: String },
    Command { line: String, expected: Vec<String> },
}

/// The steps of a tutorial: console blocks, whose lines that open with `$ ` are commands, and
/// files, each a block under a line that is its path alone, as in `` `src/book.rs`: ``.
fn steps(text: &str) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut lines = text.lines();
    let mut above = "";
    while let Some(line) = lines.next() {
        let Some(info) = line.strip_prefix("```") else {
            above = if line.is_empty() { above } else { line };
            continue;
        };
        let body: Vec<&str> = lines.by_ref().take_while(|line| *line != "```").collect();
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
    let (Some(first), Some(last)) = (parts.first(), parts.last()) else { return false };
    if parts.len() == 1 {
        return actual == expected;
    }
    if actual.len() < first.len() + last.len() || !actual.starts_with(first) || !actual.ends_with(last) {
        return false;
    }
    let mut middle = &actual[first.len()..actual.len() - last.len()];
    for part in &parts[1..parts.len() - 1] {
        match middle.find(part) {
            Some(at) => middle = &middle[at + part.len()..],
            None => return false,
        }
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

#[test]
fn the_tutorial_runs_as_written() {
    common::alloy();
    let project = Project::new();
    for step in steps(TUTORIAL) {
        match step {
            Step::File { path, text } => project.write(&path, &text),
            Step::Command { line, expected } => {
                let words = expected.iter().find_map(|line| line.strip_prefix("> "));
                let run = match line.strip_prefix("four-loops decision accept ").zip(words) {
                    Some((id, words)) => project.accept(id, words),
                    None => project.shell(&line),
                };
                let output = format!("{}{}", run.stdout(), run.stderr());
                let actual: Vec<&str> = output.lines().collect();
                assert!(agrees(&actual, &expected), "$ {line}\nexpected:\n{}\nactual:\n{output}", expected.join("\n"));
            }
        }
    }
}

#[test]
fn the_comparison_reads_ellipses_as_any_text() {
    assert!(matches("alloy: 9 of 9 checks passed, 120 ms", "alloy: 9 of 9 checks passed, ... ms"));
    assert!(!matches("alloy: 8 of 9 checks passed", "alloy: 9 of 9 checks passed..."));
    let expected = ["first".to_owned(), "...".to_owned(), "last".to_owned()];
    assert!(agrees(&["first", "a", "b", "last"], &expected));
    assert!(!agrees(&["first", "a"], &expected));
}
