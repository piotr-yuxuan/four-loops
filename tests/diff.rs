//! The kernel diff: what changed in the store by meaning since a git revision, as the plan's
//! decision 10 and the guide to reviews say: declarations of the specification, records,
//! entries and homes added, changed or removed, and the state.

mod common;

use common::Project;

const BEFORE: &str = "sig Relation { columns: set Column }\nsig Column {}\n\
                      fact OneHome { all c: Column | lone columns.c }\nfun base: set Relation { Relation }\n";

const AFTER: &str = "sig Relation { columns: set Column }\nsig Column {}\nsig Write { target: one Relation }\n\
                     fact OneHome { all c: Column | one columns.c }\n";

/// The section of a diff under the heading `## <title>`, up to the next heading.
#[track_caller]
fn section(diff: &str, title: &str) -> String {
    let start = diff.find(&format!("## {title}\n")).unwrap_or_else(|| panic!("no section {title}:\n{diff}"));
    let rest = &diff[start..];
    rest[..rest[3..].find("\n## ").map_or(rest.len(), |end| end + 3)].to_owned()
}

/// The English entry of a concept, with its summary.
fn entry(concept: &str, summary: &str) -> String {
    format!("+++\nconcept = \"{concept}\"\ntier = \"kernel\"\n+++\n\n# {concept}\n\n{summary}\n")
}

#[test]
fn the_diff_names_what_changed_by_meaning() {
    common::alloy();
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    project.write(".concepts/four-loops.toml", "locale = \"en-GB\"\n");
    project.write(".concepts/concepts.als", BEFORE);
    project.write(
        ".concepts/decisions/R1.toml",
        "id = \"R1\"\nkind = \"ruling\"\nstatus = \"accepted\"\ntitle = \"The first kernel\"\n",
    );
    project.write(".concepts/code.toml", "[concept.Relation]\nhome = [\"Name\"]\n");
    project.write(".concepts/column.en-GB.md", &entry("Column", "A named place for values."));
    project.write(
        ".concepts/decisions/Q1.toml",
        "id = \"Q1\"\nkind = \"open-question\"\nstatus = \"open\"\ntitle = \"Are views relations?\"\n",
    );
    project.commit("The store as it was");

    project.write(".concepts/concepts.als", AFTER);
    project.write(
        ".concepts/decisions/R2.toml",
        "id = \"R2\"\nkind = \"ruling\"\nstatus = \"accepted\"\ntitle = \"Writes enter the kernel\"\n",
    );
    project.write(
        ".concepts/decisions/R1.toml",
        "id = \"R1\"\nkind = \"ruling\"\nstatus = \"superseded\"\ntitle = \"The first kernel\"\nby = \"R2\"\n",
    );
    std::fs::remove_file(project.root().join(".concepts/decisions/Q1.toml")).unwrap();
    project.write(".concepts/column.en-GB.md", &entry("Column", "A named place for the values of a row."));
    project.write(".concepts/relation.en-GB.md", &entry("Relation", "A named set of rows."));
    project.write(
        ".concepts/code.toml",
        "[concept.Relation]\nhome = [\"Name\", \"RelationName\"]\n\n[concept.Column]\nhome = [\"Column\"]\n",
    );

    let diff = project.ok(&["diff", "HEAD"]);
    let expected = [
        ("Specification", "- added sig `Write`"),
        ("Specification", "- changed fact `OneHome`"),
        ("Specification", "- removed fun `base`"),
        ("Translations", "- added relation.en-GB.md: A named set of rows."),
        ("Translations", "- changed column.en-GB.md: A named place for the values of a row.\n  - it was: "),
        ("Decisions", "- added R2"),
        ("Decisions", "- changed R1"),
        ("Decisions", "- removed Q1"),
        ("Homes", "- changed Relation: Name, RelationName"),
        ("Homes", "- added Column: Column"),
    ];
    for (title, line) in expected {
        assert!(section(&diff, title).contains(line), "{title}: {line}:\n{diff}");
    }
    assert!(!section(&diff, "Specification").contains("`Column`"), "an unchanged declaration is not listed:\n{diff}");
}

#[test]
fn freezing_the_store_is_a_change_of_its_state() {
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    project.commit("The store, open");
    project.ok(&["freeze"]);
    let diff = project.ok(&["diff", "HEAD"]);
    assert!(section(&diff, "State").contains("frozen"), "{diff}");
}

#[test]
fn since_a_revision_before_the_store_everything_in_it_is_added() {
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    project.ok(&["decision", "new", "--id", "R1", "--title", "The first ruling"]);
    project.write(".concepts/relation.en-GB.md", &entry("Relation", "A named set of rows."));
    let diff = project.ok(&["diff", "HEAD"]);
    assert!(section(&diff, "Decisions").contains("- added R1"), "{diff}");
    assert!(section(&diff, "Translations").contains("- added relation.en-GB.md"), "{diff}");
    assert!(!diff.contains("- changed") && !diff.contains("- removed"), "{diff}");
}

#[test]
fn a_revision_that_git_does_not_know_is_an_error() {
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    let run = project.run(&["diff", "no-such-revision"], "");
    assert_eq!(run.code(), 2, "{}", run.stdout());
    assert!(run.stderr().contains("git knows no revision no-such-revision"), "{}", run.stderr());
}

#[test]
fn a_comment_or_a_new_line_is_no_change_by_meaning() {
    common::alloy();
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    project.write(".concepts/four-loops.toml", "locale = \"en-GB\"\n");
    project.write(".concepts/concepts.als", BEFORE);
    project.commit("The store as it was");
    let commented = BEFORE.replace(
        "fact OneHome { all c: Column | lone columns.c }",
        "-- One home.\nfact OneHome {\n  all c: Column | lone columns.c -- at most\n}",
    );
    project.write(".concepts/concepts.als", &commented);
    let diff = project.ok(&["diff", "HEAD"]);
    assert!(!diff.contains("## Specification"), "{diff}");
}

#[test]
fn a_store_below_the_top_of_the_repository_is_read_at_the_revision() {
    let project = Project::new();
    project.ok(&["--root", "sub", "init", "--locale", "en-GB"]);
    project.ok(&["--root", "sub", "decision", "new", "--id", "R1", "--title", "The first ruling"]);
    // A name that git quotes unless asked not to.
    project.write(
        "sub/.concepts/réseau.en-GB.md",
        "+++\nconcept = \"Network\"\ntier = \"kernel\"\n+++\n\n# Network\n\nLinks.\n",
    );
    project.ok(&["--root", "sub", "adopt"]);
    project.commit("The store in a subfolder");
    project.ok(&["--root", "sub", "decision", "new", "--id", "R2", "--title", "A second ruling"]);
    let run = project.shell("cd sub && four-loops diff HEAD");
    assert_eq!(run.code(), 0, "{}", run.stderr());
    let diff = run.stdout();
    // Only R2 is new: R1, the entry and the state are as they were at HEAD.
    assert!(diff.contains("- added R2"), "{diff}");
    assert!(!diff.contains("R1") && !diff.contains("réseau") && !diff.contains("## State"), "{diff}");
}

/// Each store's declarations, entries and homes are compared in a section of their own, named
/// after the store when the project has several; the root's unchanged ones say nothing.
#[test]
fn a_change_in_a_domain_is_shown_under_its_store() {
    common::alloy();
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    project.write(".concepts/concepts.als", BEFORE);
    project.write("src/engine/.concepts/plan.als", "sig Plan { reads: set Relation }\n");
    project.write("src/engine/.concepts/plan.en-GB.md", &entry("Plan", "An order of writes."));
    project.commit("The stores as they were");
    project.write("src/engine/.concepts/plan.als", "sig Plan { reads: set Relation, writes: set Relation }\n");
    project.write("src/engine/.concepts/plan.en-GB.md", &entry("Plan", "An order of reads and writes."));
    project.write("src/engine/.concepts/code.toml", "[concept.Plan]\nhome = [\"Plan\"]\n");
    let diff = project.ok(&["diff", "HEAD"]);
    let specification = section(&diff, "Specification of src/engine");
    assert!(specification.contains("- changed sig `Plan`: sig Plan { reads: set Relation, writes:"), "{diff}");
    let translations = section(&diff, "Translations of src/engine");
    assert!(
        translations.contains("- changed src/engine/.concepts/plan.en-GB.md: An order of reads and writes."),
        "{diff}"
    );
    assert!(section(&diff, "Homes of src/engine").contains("- added Plan: Plan"), "{diff}");
    assert!(!diff.contains("of the root"), "the root's declarations did not change: {diff}");
}
