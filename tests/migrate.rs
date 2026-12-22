//! The migration of a store from layout 1, `spec/` and `en/`, to pairs, through the binary on
//! a copy of a store that four-loops wrote in layout 1, `tests/fixtures/layout-1`: where each
//! paragraph lands, what the migration rewrites and keeps, and what it refuses, changing
//! nothing, as `docs/reference/commands.md` and the plan's decision 6 say.

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use common::Project;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/layout-1/concepts");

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

/// The number that the summary of the Alloy checks gives before a label, such as 4 in
/// `independent 4`.
fn runs(output: &str, label: &str) -> usize {
    let line = output.lines().find(|line| line.starts_with("runs:")).unwrap_or_else(|| panic!("no runs:\n{output}"));
    let runs = line.trim_start_matches("runs: ").split("; ").next().unwrap_or_default();
    runs.split(", ").find_map(|part| part.strip_prefix(&format!("{label} "))).map_or(0, |n| n.parse().unwrap())
}

/// The store of layout 1 checked with four-loops before pairs: 9 of 9 checks, 2 commands, one
/// consistency and one non-vacuity run, 4 independence runs and one pair of the same type.
/// Each paragraph lands as the plan's decision 6 says.
#[test]
fn a_store_of_layout_1_moves_to_pairs_and_checks_alike() {
    let project = fixture();
    project.ok(&["migrate", "--locale", "en-GB"]);
    let placed: [(&str, &[&str]); 5] = [
        ("relation.als", &["open util/ordering[Step] as order\n\n/*", "A small kernel of lineage", "sig Relation {}"]),
        ("column.als", &["sig Column", "fact ColumnsOfRelations"]),
        ("kind.als", &["abstract sig Kind {}", "one sig Copy, Derive extends Kind {}", "sig Step {}"]),
        ("edge.als", &["sig Edge", "fact EdgeEnds", "fact EdgesAcrossRelations", "assert NoLoop", "check NoLoop"]),
        ("edge.als", &["run Lineage { some Edge } for 3"]),
    ];
    for (file, texts) in placed {
        let text = project.read(&format!(".concepts/{file}"));
        let missing: Vec<&&str> = texts.iter().filter(|expected| !text.contains(**expected)).collect();
        assert!(missing.is_empty() && !text.contains("module "), "{file} lacks {missing:?}:\n{text}");
    }
    let absent = [".concepts/lineage.als", ".concepts/spec", ".concepts/en"].map(|path| project.root().join(path));
    assert!(absent.iter().all(|path| !path.exists()), "no file for a provisional entry, no spec/ nor en/");
    assert!(project.root().join(".concepts/lineage.en-GB.md").is_file(), "a provisional entry moves alone");
    let settings = project.read(".concepts/four-loops.toml");
    assert!(settings.contains("locale = \"en-GB\"") && !settings.contains("root"), "{settings}");
    let run = project.run(&["check"], "");
    let output = run.stdout();
    assert_eq!(run.code(), 0, "{output}\n{}", run.stderr());
    assert!(output.lines().any(|line| line.starts_with("alloy: 9 of 9 checks passed")), "{output}");
    let counts = ["asserted", "consistent", "independent", "not vacuous"].map(|label| runs(&output, label));
    assert_eq!(counts, [2, 1, 4, 1], "{output}");
    assert!(output.contains("pairs: 1 of the same type"), "{output}");
}

#[test]
fn an_entry_in_step_is_restamped_and_a_stale_one_stays_stale() {
    let project = fixture();
    let kernel = project.read(".concepts/spec/kernel.als");
    project.write(".concepts/spec/kernel.als", &kernel.replace("e.parent != e.child }", "e.parent not in e.child }"));
    relock(&project, "open");
    let migrated = project.ok(&["migrate", "--locale", "en-GB"]);
    assert!(migrated.lines().any(|line| line == "wrote edge.en-GB.md"), "{migrated}");
    for stem in ["relation", "column", "kind"] {
        assert!(migrated.lines().any(|line| line == format!("wrote {stem}.en-GB.md, restamped")), "{migrated}");
    }
    let stale: Vec<String> = (project.run(&["check"], "").stdout().lines())
        .filter(|line| line.contains("is out of step"))
        .map(str::to_owned)
        .collect();
    let [edge] = stale.as_slice() else { panic!("Edge alone is out of step: {stale:?}") };
    assert!(edge.contains("edge.en-GB.md is out of step"), "{edge}");
}

#[test]
fn a_readme_written_by_init_is_replaced_and_another_kept() {
    let project = fixture();
    let fresh = Project::new();
    fresh.ok(&["init", "--locale", "en-GB"]);
    let migrated = project.ok(&["migrate", "--locale", "en-GB"]);
    assert!(migrated.contains("wrote README.md"), "{migrated}");
    assert_eq!(project.read(".concepts/README.md"), fresh.read(".concepts/README.md"), "as `init` writes it now");
    let edited = fixture();
    let own = "# Concepts\n\nOur own words.\n";
    edited.write(".concepts/README.md", own);
    relock(&edited, "open");
    let migrated = edited.ok(&["migrate", "--locale", "en-GB"]);
    assert!(migrated.contains("kept README.md"), "{migrated}");
    assert_eq!(edited.read(".concepts/README.md"), own);
}

/// Every command but `migrate` refuses the layout before pairs, and says how to move it; the
/// hook, which cannot read such a store, refuses an edit of it and lets the rest through.
#[test]
fn every_command_but_migrate_refuses_layout_1() {
    let project = fixture();
    let commands: [&[&str]; 10] = [
        &["check"],
        &["adopt"],
        &["restore", "en/edge.md"],
        &["freeze"],
        &["open"],
        &["sweep"],
        &["diff", "HEAD"],
        &["decision", "new", "--id", "R2", "--title", "A second ruling"],
        &["home", "add", "Edge", "Edge"],
        &["write", "en/edge.md"],
    ];
    for command in commands {
        let run = project.run(command, "+++\n");
        assert_eq!(run.code(), 2, "{command:?}: {}\n{}", run.stdout(), run.stderr());
        assert!(run.stderr().contains("`four-loops migrate --locale <tag>`"), "{command:?}: {}", run.stderr());
    }
    let edit = |file: &str| {
        let input = serde_json::json!({
            "session_id": "migrate-tests",
            "cwd": project.root(),
            "hook_event_name": "PreToolUse",
            "tool_name": "Write",
            "tool_input": {"file_path": project.root().join(file), "content": "pub struct Shelf;\n"},
        });
        project.run(&["hook", "claude"], &input.to_string()).stdout()
    };
    let store = edit(".concepts/en/shelf.md");
    assert!(store.contains("\"permissionDecision\":\"deny\"") && store.contains("migrate"), "{store}");
    let code = edit("src/shelf.rs");
    assert!(!code.contains("deny") && code.contains("does not read"), "{code}");
}

#[test]
fn a_root_that_opens_another_module_is_refused_unchanged() {
    let project = fixture();
    // Named `x/kernel`, the root opens `other` from the store's top, beside `spec/`.
    let kernel = project.read(".concepts/spec/kernel.als").replace("module kernel", "module x/kernel");
    project.write(".concepts/spec/kernel.als", &kernel.replace("as order\n", "as order\nopen other\n"));
    project.write(".concepts/other.als", "module other\n\nsig Other {}\n");
    relock(&project, "open");
    let message = refused(&project);
    assert!(message.contains("the root module opens another module of the store"), "{message}");
}

#[test]
fn a_root_that_opens_another_module_privately_is_refused_unchanged() {
    let project = fixture();
    let kernel = project.read(".concepts/spec/kernel.als").replace("module kernel", "module x/kernel");
    project.write(".concepts/spec/kernel.als", &kernel.replace("as order\n", "as order\nprivate open other\n"));
    project.write(".concepts/other.als", "module other\n\nsig Other {}\n");
    relock(&project, "open");
    let message = refused(&project);
    assert!(message.contains("`private open other`"), "{message}");
}

#[test]
fn a_module_with_parameters_is_refused_unchanged() {
    let project = fixture();
    let kernel = project.read(".concepts/spec/kernel.als").replace("module kernel", "module kernel[exactly Step]");
    project.write(".concepts/spec/kernel.als", &kernel);
    relock(&project, "open");
    let message = refused(&project);
    assert!(message.contains("takes parameters"), "{message}");
    // A bracket in a comment is no parameter.
    let commented = fixture();
    let kernel = commented.read(".concepts/spec/kernel.als").replace("module kernel", "module kernel -- [draft]");
    commented.write(".concepts/spec/kernel.als", &kernel);
    relock(&commented, "open");
    commented.ok(&["migrate", "--locale", "en-GB"]);
}

/// A write that fails part-way, here on a folder where a pair's file goes, puts back every file
/// it wrote, the settings it rewrote first included, and leaves the store in layout 1.
#[test]
fn a_failed_write_puts_back_every_file() {
    let project = fixture();
    std::fs::create_dir(project.root().join(".concepts/edge.als")).unwrap();
    let message = refused(&project);
    assert!(message.contains("edge.als") && message.contains("nothing was changed"), "{message}");
    assert!(project.read(".concepts/four-loops.toml").contains("root = "), "the settings as they were");
}

/// Once the lock is recorded, the store reads in pairs: a folder of layout 1 that cannot be
/// removed stays behind, and `check` names its files as having no place.
#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_removed_is_named_by_the_check() {
    use std::os::unix::fs::PermissionsExt;
    let project = fixture();
    let en = project.root().join(".concepts/en");
    std::fs::set_permissions(&en, std::fs::Permissions::from_mode(0o555)).unwrap();
    let run = project.run(&["migrate", "--locale", "en-GB"], "");
    std::fs::set_permissions(&en, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_ne!(run.code(), 0, "{}", run.stdout());
    assert!(run.stderr().contains("the store is in pairs, and the folder has no place in it"), "{}", run.stderr());
    let check = project.run(&["check"], "").stdout();
    assert!(check.contains("en/edge.md has no place in the store"), "{check}");
}

/// The verification itself: the fixture's module placed as the migration places it reads as it
/// did; with a fact dropped from its file, it is refused before anything is written.
#[test]
fn a_placement_that_would_change_a_meaning_is_refused() {
    use four_loops::claim::alloy::{Runner, Setup};
    use four_loops::claim::description::Description;
    use four_loops::migrate;
    common::alloy();
    let cache = tempfile::tempdir().unwrap();
    let setup = Setup::from_environment(&four_loops::store::AlloySettings::default(), cache.path()).unwrap();
    let mut runner = Runner::start(&setup).unwrap();
    let kernel = Path::new(FIXTURE).join("spec/kernel.als");
    let before: Description = serde_json::from_value(runner.load("before", &kernel).unwrap()).unwrap();
    let texts: BTreeMap<String, String> =
        before.files.iter().map(|file| (file.clone(), std::fs::read_to_string(&kernel).unwrap())).collect();
    let named: BTreeMap<String, String> =
        ["Relation", "Column", "Kind", "Edge"].map(|name| (name.to_owned(), name.to_lowercase())).into();
    let text = &texts[&before.files[0]];
    let mut files = migrate::place(text, &before, &named, "kernel");
    assert!(migrate::verify(&mut runner, cache.path(), (&before, &texts), &files).is_ok());
    let edge = files["edge"].replace("fact EdgeEnds { all e: Edge | e.parent != e.child }", "");
    files.insert("edge".into(), edge);
    let refused = migrate::verify(&mut runner, cache.path(), (&before, &texts), &files).map(drop).unwrap_err();
    assert!(refused.contains("would change a meaning") && refused.contains("fact EdgeEnds"), "{refused}");
}
