//! The migration of a store from layout 1, `spec/` and `en/`, to pairs, through the binary on
//! a copy of a store that four-loops wrote in layout 1, `tests/fixtures/layout-1`: where each
//! paragraph lands, what the migration rewrites and keeps, and what it refuses, changing
//! nothing, as `docs/reference/commands.md` and the plan's decision 6 say.

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use common::Project;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/layout-1/.concepts");

/// A project holding a copy of the store of layout 1, committed.
fn fixture() -> Project {
    common::alloy();
    let project = Project::new();
    common::copy(Path::new(FIXTURE), &project.root().join(".concepts"));
    project.commit("A store of layout 1");
    project
}

/// Every file of a folder, by its path in the folder, with its content; the lock and the
/// cache left out.
fn listing(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(current) = folders.pop() {
        for item in std::fs::read_dir(&current).unwrap() {
            let path = item.unwrap().path();
            let relative = path.strip_prefix(folder).unwrap().to_string_lossy().replace('\\', "/");
            if relative == "concepts.lock" || relative == ".cache" {
                continue;
            }
            if path.is_dir() {
                folders.push(path);
            } else {
                files.insert(relative, std::fs::read(&path).unwrap());
            }
        }
    }
    files
}

/// Records the store's files as they are in a lock of layout 1, in a state, as four-loops
/// before pairs wrote it: so that a test may change the store, then migrate it.
fn relock(project: &Project, state: &str) {
    let folder = project.root().join(".concepts");
    let files: String = listing(&folder)
        .iter()
        .map(|(path, content)| format!("\"{path}\" = \"{}\"\n", four_loops::store::file_digest(content)))
        .collect();
    let lock = format!("version = 1\nstate = \"{state}\"\nspec_decision = \"R1\"\n\n[files]\n{files}");
    project.write(".concepts/concepts.lock", &lock);
}

/// Runs the migration and expects it to fail, changing no file of the store; its message.
fn refused(project: &Project) -> String {
    let folder = project.root().join(".concepts");
    let (before, lock) = (listing(&folder), project.read(".concepts/concepts.lock"));
    let run = project.run(&["migrate", "--locale", "en-GB"], "");
    assert_ne!(run.code(), 0, "refused:\n{}", run.stdout());
    assert_eq!(listing(&folder), before, "no file changed");
    assert_eq!(project.read(".concepts/concepts.lock"), lock, "the lock is as it was");
    run.stderr()
}

#[test]
fn short_annotations_are_rewritten_and_prose_is_not() {
    let project = fixture();
    project.ok(&["migrate", "--locale", "en-GB"]);
    let column = project.read(".concepts/column.als");
    assert!(column.contains("--@ four-loops/decision: R1\nfact ColumnsOfRelations"), "{column}");
    let kind = project.read(".concepts/kind.als");
    assert!(kind.contains("--@ four-loops/aux\nsig Step {}"), "{kind}");
    let relation = project.read(".concepts/relation.als");
    assert!(relation.contains("`--@ decision: <id>` names the ruling"), "the prose is kept:\n{relation}");
    for stem in ["relation", "column", "kind", "edge"] {
        let text = project.read(&format!(".concepts/{stem}.als"));
        let short = text.lines().map(str::trim).find(|l| l.starts_with("--@ decision") || l.starts_with("--@ aux"));
        assert_eq!(short, None, "{stem}.als:\n{text}");
    }
}

#[test]
fn a_frozen_store_migrates_and_stays_frozen() {
    let project = fixture();
    relock(&project, "frozen");
    project.ok(&["migrate", "--locale", "en-GB"]);
    let lock = project.read(".concepts/concepts.lock");
    assert!(lock.contains("version = 2") && lock.contains("state = \"frozen\""), "{lock}");
    assert!(lock.contains("\"edge.als\"") && lock.contains("\"edge.en-GB.md\""), "{lock}");
    assert!(!lock.contains("spec/") && !lock.contains("en/"), "{lock}");
}

#[test]
fn a_store_that_differs_from_its_lock_is_refused_unchanged() {
    let project = fixture();
    project.write(".concepts/en/edge.md", &project.read(".concepts/en/edge.md").replace("reaches", "feeds"));
    let message = refused(&project);
    assert!(message.contains("en/edge.md differs from the lock"), "{message}");
}

#[test]
fn a_store_of_several_modules_is_refused_unchanged() {
    let project = fixture();
    project.write(".concepts/spec/other.als", "module other\n\nsig Other {}\n");
    relock(&project, "open");
    let message = refused(&project);
    assert!(message.contains("a store of one module migrates"), "{message}");
}
