//! The demonstration on static-sql-lineage: its concept store, in `examples/`, passes every
//! check, and a copy with the duplicate term that the performance study planted, a second
//! definition of the lineage, fails distinctness on that pair alone. The counts come from the
//! section Verdicts of the example's README, which the specification's structure gives, and
//! from the plan's acceptance criteria: 41 checks; one run for consistency and one for
//! non-vacuity; 8 pairs, told apart in fewer distinctness runs than pairs, but in some; one
//! independence run for each of the 28 fields and subset signatures; the 10 commands.

mod common;

use std::path::Path;

use common::Project;

const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/static-sql-lineage/.concepts");

/// A project holding a copy of the example store.
fn example() -> Project {
    common::alloy();
    let project = Project::new();
    copy(Path::new(EXAMPLE), &project.root().join(".concepts"));
    project
}

fn copy(from: &Path, to: &Path) {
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

/// The number that a summary line gives before a label, such as 28 in `independent 28`.
fn count(text: &str, label: &str) -> usize {
    let line = text.lines().find(|line| line.starts_with("runs:")).unwrap_or_else(|| panic!("no runs line:\n{text}"));
    let runs = line.trim_start_matches("runs: ").split("; ").next().unwrap_or_default();
    runs.split(", ").find_map(|part| part.strip_prefix(&format!("{label} "))).map_or(0, |n| n.parse().unwrap())
}

#[test]
fn the_store_of_static_sql_lineage_passes_every_check() {
    let project = example();
    let run = project.run(&["check"], "");
    let output = run.stdout();
    assert_eq!(run.code(), 0, "{output}\n{}", run.stderr());
    assert!(output.contains("passed: the store is open"), "{output}");
    assert!(output.lines().any(|line| line.starts_with("alloy: 41 of 41 checks passed")), "{output}");
    assert_eq!(count(&output, "consistent"), 1, "an instance at the scope:\n{output}");
    assert_eq!(count(&output, "not vacuous"), 1, "every concept inhabited in one run:\n{output}");
    assert_eq!(count(&output, "independent"), 28, "{output}");
    assert_eq!(count(&output, "asserted"), 10, "{output}");
    let pairs: usize = output
        .lines()
        .find_map(|line| line.strip_prefix("pairs: ")?.split(' ').next()?.parse().ok())
        .unwrap_or_else(|| panic!("no pairs line:\n{output}"));
    assert_eq!(pairs, 8, "{output}");
    let distinct = count(&output, "distinct");
    assert!(0 < distinct && distinct < pairs, "{pairs} pairs, fewer runs, but some:\n{output}");
}

#[test]
fn a_second_definition_of_the_lineage_is_found_and_only_it() {
    let project = example();
    let spec = project.root().join(".concepts/spec/kernel.als");
    let text = std::fs::read_to_string(&spec).unwrap();
    let planted = format!("{text}\nfun lineagePairs: Column -> Column {{ lineageKind.Kind }}\n");
    std::fs::write(&spec, planted).unwrap();
    let output = project.run(&["check"], "").stdout();
    let distinct: Vec<&str> = output.lines().filter(|line| line.starts_with("error: distinct:")).collect();
    assert_eq!(distinct.len(), 1, "{output}");
    assert!(
        distinct[0].starts_with("error: distinct: lineage and lineagePairs: no instance tells them apart"),
        "{output}"
    );
}
