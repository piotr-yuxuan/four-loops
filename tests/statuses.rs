//! The exit statuses of a command that cannot do its work, as docs/reference gives them:
//! `check` reports a specification that does not parse, and Java that does not run, as
//! findings, status 1, and stops with status 2 when it has no Alloy jar, or a folder of
//! native solvers that is not one (commands.md, checks.md). The hook gives status 0 with
//! every decision, and 1 when it fails itself, its reason on standard error, never 2, which
//! Claude Code reads as a refusal (hook.md).

mod common;

use common::Project;

/// A project whose store holds a specification, written but not adopted: its check also
/// reports the store's integrity, which these tests leave aside.
fn store(spec: &str) -> Project {
    common::alloy();
    let project = Project::new();
    project.ok(&["init"]);
    project.write(".concepts/spec/concepts.als", spec);
    project
}

#[test]
fn java_that_does_not_run_is_a_finding_of_the_check() {
    let project = store("module concepts\nsig A {}\n");
    let run = project.shell("JAVA_HOME=/nonexistent four-loops check");
    assert_eq!(run.code(), 1, "{}\n{}", run.stdout(), run.stderr());
    let finding = "error: specification: cannot run /nonexistent/bin/";
    assert!(run.stdout().lines().any(|line| line.starts_with(finding)), "{}", run.stdout());
}

#[test]
fn a_specification_that_does_not_parse_is_a_finding_of_the_check() {
    let run = store("module concepts\nsig A {\n").run(&["check"], "");
    assert_eq!(run.code(), 1, "{}\n{}", run.stdout(), run.stderr());
    let finding = |line: &str| line.starts_with("error: specification: ") && line.contains("concepts.als:");
    assert!(run.stdout().lines().any(finding), "the error names its file and position:\n{}", run.stdout());
}

#[test]
fn the_check_cannot_start_without_a_jar_or_with_natives_that_are_no_folder() {
    let project = store("module concepts\nsig A {}\n");
    for line in [
        "unset FOUR_LOOPS_ALLOY_JAR; four-loops check",
        "FOUR_LOOPS_ALLOY_JAR=/nonexistent/alloy6.jar four-loops check",
        "FOUR_LOOPS_ALLOY_NATIVE=/nonexistent four-loops check",
    ] {
        let run = project.shell(line);
        assert_eq!(run.code(), 2, "{line}:\n{}\n{}", run.stdout(), run.stderr());
    }
}

#[test]
fn a_failure_of_the_hook_itself_is_status_1_with_its_reason_on_standard_error() {
    let project = Project::new();
    for (args, input) in [(&["hook", "claude"][..], "garbage"), (&["hook", "claude", "--unknown"][..], "{}")] {
        let run = project.run(args, input);
        assert_eq!(run.code(), 1, "{args:?}:\n{}\n{}", run.stdout(), run.stderr());
        assert_eq!(run.stdout(), "", "{args:?}: nothing on standard output");
        assert!(!run.stderr().trim().is_empty(), "{args:?}: a reason on standard error");
    }
}
