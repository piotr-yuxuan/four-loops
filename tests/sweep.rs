//! The sweep: `four-loops sweep` checks every file of the tree against the vocabulary, and
//! `code.toml` against the code. A violation fails it, with exit status 1, unless
//! `baseline.toml` accepts it by rule and name. The baseline only shrinks: an entry that no
//! longer occurs is reported, `--prune` removes it, and only `--write-baseline`, on an open
//! store, adds entries.

mod common;

use common::Project;

/// Relation's English entry: provisional, so that the store needs no specification.
const RELATION: &str = "+++\nconcept = \"Relation\"\ntier = \"kernel\"\n+++\n\n# Relation\n\nA named set of rows.\n";

/// Relation's home and operation, and the file that it claims.
const CODE: &str = "[concept.Relation]\nhome = [\"Relation\"]\n\
    operations = [\"Relation::read: reads one relation\"]\npaths = [\"src/relation.rs\"]\n";

const SOURCE: &str =
    "pub struct Relation;\n\nimpl Relation {\n    pub fn read() -> Self {\n        Relation\n    }\n}\n";

/// A project whose store four-loops made and recorded with `code` as its code binding, its rules
/// about names refusing, and the source files given, by path.
fn project(code: &str, sources: &[(&str, &str)]) -> Project {
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    project.write(".concepts/four-loops.toml", common::REFUSING);
    project.write(".concepts/relation.en-GB.md", RELATION);
    project.write(".concepts/code.toml", code);
    project.ok(&["adopt"]);
    for (path, text) in sources {
        project.write(path, text);
    }
    project
}

/// The entries of `baseline.toml`, each `rule name`, in order; each entry holds its rule and
/// its name, and nothing else.
fn baseline(project: &Project) -> Vec<String> {
    let table: toml::Table = toml::from_str(&project.read(".concepts/baseline.toml")).expect("baseline.toml reads");
    let entries = table.get("accepted").and_then(toml::Value::as_array).cloned().unwrap_or_default();
    let mut found: Vec<String> = (entries.iter())
        .map(|entry| {
            let entry = entry.as_table().expect("an entry is a table");
            assert_eq!(entry.keys().collect::<Vec<_>>(), ["name", "rule"], "{entry}");
            format!("{} {}", entry["rule"].as_str().unwrap(), entry["name"].as_str().unwrap())
        })
        .collect();
    found.sort();
    found
}

/// The output of a sweep that fails.
#[track_caller]
fn fails(project: &Project) -> String {
    let run = project.run(&["sweep"], "");
    assert_eq!(run.code(), 1, "{}\n{}", run.stdout(), run.stderr());
    run.stdout()
}

fn remove(project: &Project, path: &str) {
    std::fs::remove_file(project.root().join(path)).unwrap();
}

/// The violations of a project, each `rule name`: the entries of the baseline that
/// `--write-baseline` writes, which accepts them all.
fn violations(project: &Project) -> Vec<String> {
    project.ok(&["sweep", "--write-baseline"]);
    baseline(project)
}

#[test]
fn the_baseline_accepts_what_it_lists_by_rule_and_name() {
    let project = project(CODE, &[("src/relation.rs", SOURCE), ("src/stray.rs", "pub struct Stray;\n")]);
    assert!(fails(&project).contains("Stray"));
    project.ok(&["sweep", "--write-baseline"]);
    assert_eq!(baseline(&project), ["homeless Stray"]);
    project.ok(&["sweep"]);
    remove(&project, "src/stray.rs");
    project.write("src/moved.rs", "pub struct Stray;\n");
    project.ok(&["sweep"]);
    project.write("src/other.rs", "pub struct Other;\n");
    let output = fails(&project);
    assert!(output.contains("Other") && !output.contains("Stray"), "{output}");
}

#[test]
fn a_rule_that_the_settings_do_not_raise_advises_and_passes() {
    let sources =
        [("src/relation.rs", SOURCE), ("src/stray.rs", "pub struct Stray;\n"), ("src/b.rs", "pub struct Stray;\n")];
    let project = project(CODE, &sources);
    let refuse = |rules: &str| {
        project.write(".concepts/four-loops.toml", &format!("locale = \"en-GB\"\n\n[rules]\nrefuse = [{rules}]\n"));
        project.ok(&["adopt"]);
    };
    refuse("\"defined-twice\"");
    let output = fails(&project);
    assert!(output.lines().any(|l| l.starts_with("advice: ") && l.contains("belongs to no concept")), "{output}");
    assert!(output.lines().any(|l| l.starts_with("error: ") && l.contains("defined 2 times")), "{output}");
    refuse("");
    let output = project.ok(&["sweep"]);
    assert_eq!(output.lines().filter(|line| line.starts_with("advice: ")).count(), 3, "{output}");
    assert!(output.ends_with("passed: 0 violations, 0 in the baseline\n"), "{output}");
    project.ok(&["sweep", "--write-baseline"]);
    assert_eq!(baseline(&project), ["defined-twice Stray", "homeless Stray"]);
    let output = project.ok(&["sweep"]);
    assert!(!output.contains("Stray"), "an accepted advice is told no more: {output}");
    project.write(".concepts/code.toml", &CODE.replace("home = [\"Relation\"]", "home = [\"Relation\", \"Gone\"]"));
    project.ok(&["adopt"]);
    assert!(fails(&project).contains("`Gone`"), "a home that names no type always fails");
}

#[test]
fn an_entry_that_no_longer_occurs_is_reported() {
    let project = project(CODE, &[("src/relation.rs", SOURCE), ("src/stray.rs", "pub struct Stray;\n")]);
    project.ok(&["sweep", "--write-baseline"]);
    remove(&project, "src/stray.rs");
    let output = project.ok(&["sweep"]);
    assert!(output.lines().any(|line| line.contains("homeless") && line.contains("Stray")), "{output}");
    assert_eq!(baseline(&project), ["homeless Stray"]);
}

#[test]
fn prune_removes_the_entries_that_no_longer_occur() {
    let sources =
        [("src/relation.rs", SOURCE), ("src/stray.rs", "pub struct Stray;\n"), ("src/kept.rs", "pub struct Kept;\n")];
    let project = project(CODE, &sources);
    project.ok(&["sweep", "--write-baseline"]);
    assert_eq!(baseline(&project), ["homeless Kept", "homeless Stray"]);
    // The baseline that the owner approved, against which a removal is judged.
    project.commit("Accept the baseline");
    remove(&project, "src/stray.rs");
    project.ok(&["sweep", "--prune"]);
    assert_eq!(baseline(&project), ["homeless Kept"]);
    assert!(!project.ok(&["sweep"]).contains("Stray"));
    // The store recorded the change: its check finds nothing made outside four-loops.
    project.ok(&["check"]);
}

/// The baseline that `--write-baseline` recorded is the one a prune starts from, committed or
/// not, in either state of the store.
#[test]
fn prune_follows_a_baseline_written_and_not_yet_committed() {
    let sources =
        [("src/relation.rs", SOURCE), ("src/stray.rs", "pub struct Stray;\n"), ("src/kept.rs", "pub struct Kept;\n")];
    for frozen in [false, true] {
        let project = project(CODE, &sources);
        project.ok(&["sweep", "--write-baseline"]);
        if frozen {
            project.ok(&["freeze"]);
        }
        remove(&project, "src/stray.rs");
        project.ok(&["sweep", "--prune"]);
        assert_eq!(baseline(&project), ["homeless Kept"], "frozen: {frozen}");
        project.ok(&["check"]);
    }
}

/// A prune records only entries that the owner approved: a baseline changed by hand, and not
/// adopted, is refused and left as it is.
#[test]
fn prune_refuses_a_baseline_changed_by_hand() {
    let project = project(CODE, &[("src/relation.rs", SOURCE), ("src/stray.rs", "pub struct Stray;\n")]);
    project.ok(&["sweep", "--write-baseline"]);
    project.write("src/new.rs", "pub struct New;\n");
    let edited =
        format!("{}\n[[accepted]]\nrule = \"homeless\"\nname = \"New\"\n", project.read(".concepts/baseline.toml"));
    project.write(".concepts/baseline.toml", &edited);
    remove(&project, "src/stray.rs");
    let lock = project.read(".concepts/concepts.lock");
    let run = project.run(&["sweep", "--prune"], "");
    assert_eq!(run.code(), 1, "{}", run.stdout());
    assert_eq!(project.read(".concepts/baseline.toml"), edited);
    assert_eq!(project.read(".concepts/concepts.lock"), lock);
}

#[test]
fn writing_a_baseline_on_a_frozen_store_fails() {
    let project = project(CODE, &[("src/relation.rs", SOURCE), ("src/stray.rs", "pub struct Stray;\n")]);
    project.ok(&["freeze"]);
    let run = project.run(&["sweep", "--write-baseline"], "");
    assert_eq!(run.code(), 1, "{}", run.stdout());
    assert!(run.stderr().contains("frozen"), "{}", run.stderr());
    assert!(!project.root().join(".concepts/baseline.toml").exists());
}

#[test]
fn a_home_that_names_no_type_is_a_violation() {
    let code = CODE.replace("home = [\"Relation\"]", "home = [\"Relation\", \"Ghost\"]");
    let project = project(&code, &[("src/relation.rs", SOURCE)]);
    assert!(fails(&project).contains("Ghost"));
    assert_eq!(violations(&project), ["unknown-home Ghost"]);
}

/// Functions of an impl, of a trait's impl and of a trait, a free function, and a function for
/// the tests alone.
const FUNCTIONS: &str = r#"pub struct Relation;

impl Relation {
    pub fn read() -> Self {
        Relation
    }
}

impl std::fmt::Display for Relation {
    fn fmt(&self, _: &mut std::fmt::Formatter) -> std::fmt::Result {
        Ok(())
    }
}

pub trait Reads {
    fn reads(&self);
}

pub fn relations_of() {}

#[cfg(test)]
mod tests {
    pub fn fixture() {}
}
"#;

#[test]
fn an_operation_that_names_no_function_is_a_violation() {
    let operations = [
        "Relation::read: reads one relation",
        "Relation::fmt: shows one relation",
        "Reads::reads: reads",
        "relations_of: lists the relations of a query",
        // A function that the type lacks, a free function that does not exist, a function of
        // a type named as a free one, and a function for the tests alone.
        "Relation::write: writes one relation",
        "relations_in: lists the relations of a file",
        "read: reads one relation",
        "fixture: builds a relation for the tests",
    ];
    let code = format!(
        "[concept.Relation]\nhome = [\"Relation\", \"Reads\"]\noperations = {operations:?}\npaths = [\"src/relation.rs\"]\n"
    );
    let project = project(&code, &[("src/relation.rs", FUNCTIONS)]);
    let output = fails(&project);
    assert!(output.contains("Relation::write") && output.contains("relations_in"), "{output}");
    let expected = [
        "unknown-operation Relation::write",
        "unknown-operation fixture",
        "unknown-operation read",
        "unknown-operation relations_in",
    ];
    assert_eq!(violations(&project), expected);
}

#[test]
fn a_type_defined_twice_outside_tests_is_a_violation() {
    let tests = "\n#[cfg(test)]\nmod tests {\n    struct Relation;\n}\n";
    let project = project(CODE, &[("src/relation.rs", &format!("{SOURCE}{tests}"))]);
    project.ok(&["sweep"]);
    project.write("src/other.rs", "pub mod inner {\n    pub struct Relation;\n}\n");
    assert!(fails(&project).contains("Relation"));
    assert_eq!(violations(&project), ["defined-twice Relation"]);
}

/// The sweep never reads a wordnet: with the fixture set, a tree whose names hold `table`, a
/// synonym that the fixture gives Relation's name, is reported byte for byte as with none.
#[test]
fn the_sweep_reports_alike_with_or_without_a_wordnet() {
    let project = project(CODE, &[("src/relation.rs", SOURCE), ("src/other.rs", "pub struct TableName;\n")]);
    let wordnet = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/wordnet.xml");
    let without = project.shell("unset FOUR_LOOPS_WORDNET; four-loops sweep");
    let with = project.shell(&format!("FOUR_LOOPS_WORDNET='{wordnet}' four-loops sweep"));
    assert!(without.stdout().contains("TableName"), "{}", without.stdout());
    assert_eq!((with.code(), with.stdout(), with.stderr()), (without.code(), without.stdout(), without.stderr()));
}

/// The engine's Plan, which avoids `queue`, and claims and homes its domain's `plan.rs`.
const ENGINE_PLAN: &str =
    "+++\nconcept = \"Plan\"\ntier = \"kernel\"\navoid = [\"queue\"]\n+++\n\n# Plan\n\nAn order.\n";
const ENGINE_CODE: &str = "[concept.Plan]\nhome = [\"Plan\"]\npaths = [\"plan.rs\"]\n";

/// The project of `project`, with a ruling that retires `Holder`, and two sibling domains
/// recorded by the root's lock, each with a concept Plan of its own that homes `Plan`: the
/// engine's avoids `queue`, the answer's nothing; then the sources given.
fn domains(sources: &[(&str, &str)]) -> Project {
    let project = project(CODE, &[("src/relation.rs", SOURCE)]);
    let ruling = "id = \"R1\"\nkind = \"ruling\"\nstatus = \"accepted\"\ntitle = \"Pieces replace holders\"\n\
                  retires = [{ name = \"Holder\", replaced_by = \"Piece\" }]\n";
    project.write(".concepts/decisions/R1.toml", ruling);
    project.write("src/engine/.concepts/plan.en-GB.md", ENGINE_PLAN);
    project.write("src/engine/.concepts/code.toml", ENGINE_CODE);
    project.write("src/answer/.concepts/plan.en-GB.md", &ENGINE_PLAN.replace("avoid = [\"queue\"]\n", ""));
    project.write("src/answer/.concepts/code.toml", ENGINE_CODE);
    // A ruling that the owner took before four-loops is committed, then adopted.
    project.commit("Write the stores");
    project.ok(&["adopt"]);
    for (path, text) in sources {
        project.write(path, text);
    }
    project
}

/// Each file is judged by its own stores: a word that a domain avoids in its sibling's file is
/// nothing, a retired name is refused everywhere, and each store's `code.toml` is checked
/// against the files that it covers, a domain's named by its path from the project's root.
#[test]
fn each_file_is_judged_by_its_own_stores() {
    let queued = "pub struct Plan;\n\npub fn queue_writes() {}\n";
    let project = domains(&[("src/engine/plan.rs", queued), ("src/answer/plan.rs", "pub fn holder_count() {}\n")]);
    let output = fails(&project);
    assert!(output.contains("src/engine/plan.rs:3: `queue_writes` uses `queue`"), "{output}");
    assert!(!output.contains("src/answer/plan.rs:3"), "{output}");
    assert!(output.contains("src/answer/plan.rs:1: `holder_count` uses `Holder`"), "{output}");
    let unknown = "error: src/answer/.concepts/code.toml: the home of Plan names `Plan`, which no adapted file defines";
    assert!(output.contains(unknown), "{output}");
    assert_eq!(violations(&project), ["rejected queue_writes", "retired holder_count", "unknown-home Plan"]);
}

#[test]
fn one_name_in_two_sibling_domains_is_not_defined_twice() {
    let plan = "pub struct Plan;\n";
    let project = domains(&[("src/engine/plan.rs", plan), ("src/answer/plan.rs", plan)]);
    project.ok(&["sweep"]);
}

#[test]
fn one_name_in_a_domain_and_above_it_is_defined_twice() {
    let plan = "pub struct Plan;\n";
    let project = domains(&[("src/engine/plan.rs", plan), ("src/answer/plan.rs", plan), ("src/plan.rs", plan)]);
    let output = fails(&project);
    let twice = "src/engine/plan.rs:1: `Plan` is defined 3 times outside tests, at src/answer/plan.rs:1, \
                 src/engine/plan.rs:1, src/plan.rs:1";
    assert!(output.contains(twice), "{output}");
    assert_eq!(violations(&project), ["defined-twice Plan", "homeless Plan"]);
}

/// Two types of one name in sibling domains are defined twice when a home of a store above both
/// names the type, as the hook's guidance says (`Stores::related`).
#[test]
fn a_home_of_a_store_above_both_makes_sibling_types_defined_twice() {
    let plan = "pub struct Plan;\n";
    let project = domains(&[("src/engine/plan.rs", plan), ("src/answer/plan.rs", plan)]);
    project.ok(&["sweep"]);
    let homed = CODE.replace("home = [\"Relation\"]", "home = [\"Relation\", \"Plan\"]");
    assert_eq!(project.run(&["write", "code.toml"], &homed).code(), 0);
    let output = fails(&project);
    assert!(output.contains("`Plan` is defined 2 times outside tests, at src/answer/plan.rs:1, src/engine/plan.rs:1"));
    assert_eq!(violations(&project), ["defined-twice Plan"]);
}

/// An avoided word's `allow` names a concept of its entry's store or of a store below: the
/// root's word is free in the files of a domain's concept, and judged elsewhere.
#[test]
fn an_allowed_word_is_free_in_the_files_of_a_concept_below() {
    let slots = "pub struct Plan;\n\npub fn slot_count() {}\n";
    let project = domains(&[
        ("src/engine/plan.rs", slots),
        ("src/relation.rs", &format!("{SOURCE}\npub fn slot_count() {{}}\n")),
    ]);
    let relation = RELATION.replace("+++\n\n", "avoid = [{ word = \"slot\", allow = [\"Plan\"] }]\n+++\n\n");
    assert_eq!(project.run(&["write", "relation.en-GB.md"], &relation).code(), 0);
    let output = fails(&project);
    assert!(output.contains("src/relation.rs:9: `slot_count` uses `slot`"), "{output}");
    assert!(!output.contains("src/engine/plan.rs:3"), "{output}");
    assert_eq!(violations(&project), ["rejected slot_count", "unknown-home Plan"]);
}
