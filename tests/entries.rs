// SPDX-License-Identifier: EUPL-1.2
//! The project that `four-loops check` finds, and the entries that it reads there. Expectations come
//! from `docs/reference/`: `settings.md` for the project and where its concepts are, `entry.md` for what
//! is wrong with an entry, `commands.md` for what the check prints and its exit statuses.

mod common;

use common::{Project, Run, entry};

/// A project with these files, beside its settings.
fn project(files: &[(&str, &str)]) -> Project {
    let project = Project::new();
    project.configure("");
    // The folder of the concepts is there, whatever the files.
    project.write("src/main.rs", "fn main() {}\n");
    for (path, text) in files {
        project.write(path, text);
    }
    project
}

/// The lines of a check, once its exit status is the one expected, but for what awaits the owner, which
/// `tests/acceptance.rs` tests, the note on the page, which `tests/page.rs` tests, and the line on the walls, which
/// `tests/walls.rs` tests: no entry here was ever accepted.
fn lines(run: &Run, status: i32) -> Vec<String> {
    let apart =
        |line: &String| ["awaiting the owner: ", "note: page: ", "walls: "].iter().any(|of| line.starts_with(of));
    let lines = run.lines(status).into_iter().filter(|line| !apart(line));
    let verdict = |line: String| match line.split_once(" the owner: `cd ") {
        Some((said, _)) => said.rsplit_once("; ").expect("the verdict comes first").0.to_owned(),
        None => line,
    };
    lines.map(verdict).collect()
}

#[test]
fn sound_entries_pass_from_any_folder_of_the_project() {
    let project =
        project(&[("src/shelf/CONCEPT.md", &entry("Shelf")), ("src/loan/late/CONCEPT.md", &entry("Late loan"))]);
    for folder in [".", "src/shelf", "src/loan/late"] {
        assert_eq!(lines(&project.shell(&format!("cd {folder} && four-loops check")), 0), ["claims: none", "passed"]);
    }
}

#[test]
fn every_problem_of_every_entry_is_given_at_once_with_its_line() {
    let words = "\n## Words to avoid\n\n- shelving: say shelf\n- rack:\n";
    let project = project(&[
        ("src/loan/CONCEPT.md", &entry("Loan").replace("## What it is not", "## What is it not")),
        ("src/shelf/CONCEPT.md", &format!("{}{words}", entry("Shelf"))),
    ]);
    let found = lines(&project.run(&["check"], ""), 1);
    let [missing, unknown, bullet, claims, verdict] = found.as_slice() else { panic!("three problems: {found:#?}") };
    assert_eq!(missing, "error: entry: src/loan/CONCEPT.md:1: no section \"What it is not\"");
    assert!(unknown.starts_with("error: entry: src/loan/CONCEPT.md:19: "), "{unknown}");
    assert!(unknown.contains("## What is it not"), "{unknown}");
    assert!(bullet.starts_with("error: entry: src/shelf/CONCEPT.md:30: \"rack:\" says nothing"), "{bullet}");
    assert_eq!([claims, verdict], ["claims: none", "failed: 3 errors"]);
}

#[test]
fn two_concepts_of_one_name_are_an_error() {
    let project = project(&[("src/shelf/CONCEPT.md", &entry("Shelf")), ("src/rack/CONCEPT.md", &entry("shelf"))]);
    let found = lines(&project.run(&["check"], ""), 1);
    assert_eq!(
        found[0],
        "error: entry: src/shelf/CONCEPT.md: a second concept named Shelf: the first is src/rack/CONCEPT.md"
    );
    assert_eq!(found[found.len() - 1], "failed: 1 error");
    project.write("src/tray/CONCEPT.md", &entry("Shelf"));
    let third = "error: entry: src/tray/CONCEPT.md: a second concept named Shelf: the first is src/rack/CONCEPT.md";
    assert_eq!(lines(&project.run(&["check"], ""), 1)[1], third);
}

#[test]
fn a_folder_with_a_proposal_alone_is_a_concept_too() {
    let project = project(&[("src/shelf/CONCEPT.proposed.md", "# Shelf\n")]);
    project.ok(&["page"]);
    let found = lines(&project.run(&["check"], ""), 1);
    assert_eq!(found[0], "error: entry: src/shelf/CONCEPT.proposed.md:1: no section \"Purpose\"");
    project.write("src/shelf/CONCEPT.md", &entry("Shelf"));
    project.ok(&["page"]);
    assert_eq!(lines(&project.run(&["check"], ""), 1), found, "the entry is read as proposed while a proposal waits");
    project.write("src/shelf/CONCEPT.proposed.md", &entry("Shelf"));
    lines(&project.run(&["check"], ""), 0);
}

/// Only the folders below the concepts' count, and of these only what git sees.
#[test]
fn an_entry_elsewhere_is_an_ordinary_file() {
    let project = project(&[
        ("template/run/CONCEPT.md", "no entry\n"),
        ("src/CONCEPT.md", "no entry\n"),
        ("src/built/run/CONCEPT.md", "no entry\n"),
        (".gitignore", "built/\n"),
    ]);
    assert_eq!(lines(&project.run(&["check"], ""), 0), ["claims: none", "passed; nothing awaits the owner"]);
}

#[test]
fn a_folder_without_settings_is_no_project() {
    let outside = Project::new();
    let run = outside.run(&["check"], "");
    assert_eq!((run.code(), run.stdout().as_str()), (2, ""));
    assert!(run.stderr().starts_with("error: no four-loops.toml in "), "{}", run.stderr());
}

/// `tests/CLAUDE.md`: each test works in a scratch folder with a repository of its own. A hook of git, or `git rebase
/// --exec`, hands down the one in which it runs.
#[test]
fn a_project_leaves_the_repository_of_whoever_runs_the_tests_as_it_is() {
    let theirs = Project::new();
    theirs.write("theirs.txt", "No test knows of this file.\n");
    theirs.commit("Theirs");
    let asked = ["log --format=%H --name-only", "ls-files --stage", "status --porcelain"];
    let state = || asked.map(|asked| theirs.git(&asked.split(' ').collect::<Vec<_>>()));
    let before = state();
    let mut tests = std::process::Command::new(std::env::current_exe().unwrap());
    let git = theirs.root().join(".git");
    tests.env("GIT_DIR", &git).env("GIT_INDEX_FILE", git.join("index")).env("GIT_WORK_TREE", theirs.root());
    let run = Run(tests.args(["--exact", "a_folder_without_settings_is_no_project"]).output().unwrap());
    assert_eq!(state(), before);
    assert!(run.stdout().contains("1 passed"), "{}", run.stdout());
}

/// A worktree, or a repository inside a project, is never taken for the project that holds it.
#[test]
fn the_search_for_a_project_stops_at_the_root_of_a_git_repository() {
    let project = project(&[("inner/README.md", "Another repository.\n")]);
    lines(&project.shell("cd inner && four-loops check"), 0);
    assert_eq!(project.shell("cd inner && git init -q && four-loops check").code(), 2);
}

#[test]
fn settings_that_do_not_read_stop_the_check_and_say_why() {
    let settings = "concepts = \"src\"\nsyncs = \"src/syncs\"\nshared = \"src/shared\"\n";
    let project = project(&[]);
    for (text, said) in [
        (format!("{settings}strict = true\n"), "strict"),
        (format!("{settings}[claims]\nshortcuts = false\n"), "shortcuts"),
        ("concepts = \"src\"\nshared = \"src/shared\"\n".into(), "`shared` and not `syncs`"),
        ("concepts = \"src\"\nsyncs = \"src/syncs\"\n".into(), "`syncs` and not `shared`"),
        (settings.replace("\"src\"", "\"../src\""), "../src"),
        (settings.replace("\"src\"", "\"/src\""), "/src"),
        (settings.replace("\"src\"", "\"code\""), "code"),
        ("concepts = ".into(), "line 1"),
    ] {
        project.write("four-loops.toml", &text);
        let run = project.run(&["check"], "");
        assert_eq!((run.code(), run.stdout().as_str()), (2, ""), "{text}");
        assert!(run.stderr().starts_with("error: four-loops.toml: "), "{}", run.stderr());
        assert!(run.stderr().contains(said), "{said}: {}", run.stderr());
    }
    project.write("four-loops.toml", &settings.replace("\"src\"", "\"./src/\""));
    lines(&project.run(&["check"], ""), 0);
}

#[test]
fn arguments_that_do_not_read_are_refused() {
    let project = project(&[]);
    for arguments in [["check", "--quick"].as_slice(), &["verify"], &[]] {
        assert_eq!(project.run(arguments, "").code(), 2, "{arguments:?}");
    }
}

/// An error is certain, whatever Alloy would have said.
#[test]
fn an_error_fails_the_check_even_when_no_alloy_is_there() {
    let project = project(&[("src/loan/CONCEPT.md", "# Loan\n"), ("src/shelf/CONCEPT.md", &entry("Shelf"))]);
    project.write("src/shelf/CONCEPT.als", "sig Shelf {}\n");
    let found = lines(&project.shell("unset FOUR_LOOPS_ALLOY_JAR; four-loops check"), 1);
    assert!(found.iter().any(|line| line.starts_with("note: claim: undecided: FOUR_LOOPS_ALLOY_JAR")), "{found:#?}");
    assert_eq!(found[found.len() - 1], "failed: 6 errors; the claims of 1 concept have no verdict");
}
