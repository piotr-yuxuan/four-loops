//! The walls as `four-loops check` finds them crossed, and their configuration for import-linter, written by
//! `four-loops page`. Expectations come from `docs/reference/walls.md`; each form of an import is a unit test of
//! `src/wall/`.

mod common;

use common::{Project, entry};

const CONTRACTS: &str = ".four-loops/walls/import-linter.ini";

/// A project with these files, whose concepts *Run* and *Importing* the owner accepted in these folders of `src/`.
fn project(folders: [&str; 2], files: &[(&str, &str)]) -> Project {
    let project = Project::new();
    project.configure("");
    for (path, text) in files {
        project.write(path, text);
    }
    for (folder, name) in folders.into_iter().zip(["Run", "Importing"]) {
        project.concept(folder, &entry(name), None);
    }
    let run = project.at_terminal(&["accept"], "", &["yes", "yes"]);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    project
}

/// A crate whose *importing* imports what is given.
fn rust(imports: &str) -> Project {
    project(
        ["run", "importing"],
        &[
            ("src/main.rs", "mod importing;\nmod run;\nmod shared;\nmod syncs;\npub struct Held;\n"),
            ("src/run/mod.rs", "pub struct Outcome;\n"),
            ("src/importing/mod.rs", imports),
            ("src/shared/mod.rs", "pub fn day() {}\n"),
            ("src/syncs/mod.rs", "use crate::{importing, run::Outcome};\n"),
        ],
    )
}

/// What a check says of the walls, with the line of its counts, once its exit status is the one expected.
fn said(project: &Project, status: i32) -> Vec<String> {
    let lines = project.run(&["check"], "").lines(status);
    lines.into_iter().filter(|line| line.contains(": wall: ") || line.starts_with("walls: ")).collect()
}

/// What a check says of a configuration that is not what the walls give.
const STALE: &str = "error: wall: .four-loops/walls/import-linter.ini is out of step with the entries: `four-loops page` \
                     writes it again";

/// A package whose *run* and *importing* import nothing.
fn python() -> Project {
    let packages = [("src/gallery/run/__init__.py", ""), ("src/gallery/importing/__init__.py", "")];
    project(["gallery/run", "gallery/importing"], &packages)
}

#[test]
fn check_fails_on_an_import_that_crosses_and_says_where_it_belongs() {
    let project = rust("//! The import.\n\nuse crate::run::Outcome;\n");
    assert_eq!(
        said(&project, 1),
        [
            "error: wall: src/importing/mod.rs:3: `crate::run::Outcome` crosses the wall between importing and run. \
             If this is a reaction of one to the other, it belongs in src/syncs/; if it is a name or a value without \
             meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. \
             Do not copy the type.",
            "walls: 5 files and 3 imports read, 1 file in no concept's folder",
        ]
    );
}

#[test]
fn what_lies_in_no_folder_of_the_settings_is_not_read() {
    let project = rust("use crate::shared::day;\n");
    project.write("tests/importing.rs", "use crate::run::Outcome;\n");
    project.write("src/built/mod.rs", "use crate::run::Outcome;\n");
    project.write(".gitignore", "built/\n");
    assert_eq!(said(&project, 0), ["walls: 5 files and 3 imports read, 1 file in no concept's folder"]);
}

#[test]
fn a_source_in_another_encoding_is_read() {
    let project = project(["gallery/run", "gallery/importing"], &[("src/gallery/run/__init__.py", "")]);
    let source = b"# -*- coding: latin-1 -*-\n# \xe9t\xe9\nfrom gallery.run import Outcome\n";
    std::fs::write(project.root().join("src/gallery/importing/session.py"), source).unwrap();
    let found = said(&project, 1);
    assert!(found[0].starts_with("error: wall: src/gallery/importing/session.py:3: "), "{found:#?}");
}

#[test]
fn code_beside_its_folder_is_noted_and_does_not_fail() {
    let project = project(
        ["run", "importing"],
        &[
            ("src/main.rs", "mod importing;\nmod run;\n"),
            ("src/run.rs", "use crate::importing::Session;\n"),
            ("src/importing.rs", "use crate::run::Outcome;\nuse std::fmt;\n"),
        ],
    );
    assert_eq!(
        said(&project, 0),
        [
            "note: wall: src/importing.rs: the code of importing is not in its folder yet: 1 of its imports will cross \
             a wall once it is src/importing/mod.rs",
            "note: wall: src/run.rs: the code of run is not in its folder yet: 1 of its imports will cross a wall once \
             it is src/run/mod.rs",
            "walls: 3 files and 2 imports read, 3 files in no concept's folder",
        ]
    );
}

#[test]
fn python_code_beside_its_folder_is_noted_and_does_not_fail() {
    let project = project(
        ["gallery/run", "gallery/importing"],
        &[
            ("src/gallery/__init__.py", ""),
            ("src/gallery/run.py", "class Outcome: ...\n"),
            ("src/gallery/importing.py", "import json\nfrom gallery.run import Outcome\n"),
        ],
    );
    let found = said(&project, 0);
    let note = "note: wall: src/gallery/importing.py: the code of importing is not in its folder yet: 1 of its \
                imports will cross a wall once it is src/gallery/importing/__init__.py";
    assert_eq!(found[0], note, "{found:#?}");
    assert_eq!(found.len(), 3, "a note for each file, then the counts: {found:#?}");
}

/// A package whose *queue* and *shared* import *loan*, and where *queue* imports what the root holds; no entry is
/// there yet.
fn queue_that_imports_loan() -> Project {
    let project = Project::new();
    project.configure("");
    for (path, text) in [
        ("src/tools/__init__.py", "LIMIT = 3\n"),
        ("src/tools/queue/__init__.py", "import json\n\nfrom tools.loan import Loans\nfrom tools import LIMIT\n"),
        ("src/tools/loan/__init__.py", "class Loans: ...\n"),
        ("src/shared/__init__.py", "from tools.loan import Loans\n"),
    ] {
        project.write(path, text);
    }
    project
}

/// The case met on 22 December 2026: the check passed, and would have failed once the owner accepted both.
#[test]
fn an_import_between_proposed_concepts_is_told_and_fails_nothing() {
    let project = queue_that_imports_loan();
    project.write("src/tools/loan/CONCEPT.proposed.md", &entry("Loan"));
    project.write("src/tools/queue/CONCEPT.proposed.md", &entry("Queue"));
    // A concept whose folder holds its proposal alone.
    project.write("src/tools/late/CONCEPT.proposed.md", &entry("Late loan"));
    let found = said(&project, 0);
    let advice = "If this is a reaction of one to the other, it belongs in src/syncs/; if it is a name or a value \
                  without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization \
                  hands it over. Do not copy the type.";
    assert_eq!(
        found[1],
        format!(
            "note: wall: src/tools/queue/__init__.py:3: `tools.loan.Loans` will cross the wall between queue and loan \
             once the owner accepts them. {advice}"
        ),
        "{found:#?}"
    );
    let alone = [
        "note: wall: src/shared/__init__.py:1: `tools.loan.Loans` will cross the wall between the shared folder and \
         loan once the owner accepts loan. ",
        "note: wall: src/tools/queue/__init__.py:4: `tools.LIMIT` will go round the walls once the owner \
         accepts queue, through the root, src/tools/__init__.py. ",
    ];
    assert!(found[0].starts_with(alone[0]) && found[2].starts_with(alone[1]), "{found:#?}");
    assert_eq!(found.len(), 4, "then the counts: {found:#?}");
    // What was told comes true.
    assert_eq!(project.at_terminal(&["accept"], "", &["yes", "yes", "yes"]).code(), 0);
    let crossings = said(&project, 1);
    let crossings = crossings.iter().filter(|line| line.starts_with("error: wall: src/")).count();
    assert_eq!(crossings, 3);
}

#[test]
fn an_import_of_a_written_concept_by_a_proposed_one_is_told() {
    let project = queue_that_imports_loan();
    project.write("src/shared/__init__.py", "");
    project.concept("tools/loan", &entry("Loan"), None);
    assert_eq!(project.at_terminal(&["accept"], "", &["yes"]).code(), 0);
    assert_eq!(said(&project, 0).len(), 1, "the counts alone");
    project.write("src/tools/queue/CONCEPT.proposed.md", &entry("Queue"));
    let found = said(&project, 0);
    assert!(
        found[0].starts_with(
            "note: wall: src/tools/queue/__init__.py:3: `tools.loan.Loans` will cross the wall between queue and loan \
             once the owner accepts queue. If this is a reaction"
        ),
        "{found:#?}"
    );
}

/// Its imports cross nothing before the acceptance nor after it, so that no crossing is to be told of.
#[test]
fn code_beside_the_folder_of_a_proposed_concept_is_told_once_it_is_accepted() {
    let project = Project::new();
    project.configure("");
    project.write("src/tools/__init__.py", "");
    project.write("src/tools/loan/__init__.py", "class Loans: ...\n");
    project.write("src/tools/queue.py", "from tools.loan import Loans\n");
    project.write("src/tools/loan/CONCEPT.proposed.md", &entry("Loan"));
    project.write("src/tools/queue/CONCEPT.proposed.md", &entry("Queue"));
    assert_eq!(said(&project, 0).len(), 1, "the counts alone");
    assert_eq!(project.at_terminal(&["accept"], "", &["yes", "yes"]).code(), 0);
    assert_eq!(
        said(&project, 0)[0],
        "note: wall: src/tools/queue.py: the code of queue is not in its folder yet: 1 of its imports will cross a wall \
         once it is src/tools/queue/__init__.py"
    );
}

#[test]
fn the_configuration_is_written_for_python_alone() {
    assert!(!rust("use crate::shared::day;\n").root().join(".four-loops/walls").exists());
    assert!(python().root().join(CONTRACTS).exists());
}

#[test]
fn a_configuration_edited_by_hand_is_out_of_step() {
    let project = python();
    let whole = project.read(CONTRACTS);
    for edited in [whole.replace("type = forbidden", "type = layers"), String::new()] {
        project.write(CONTRACTS, &edited);
        assert_eq!(said(&project, 1)[0], STALE, "{edited}");
        project.ok(&["page"]);
        assert_eq!(project.read(CONTRACTS), whole);
    }
}

/// A folder's name may hold what the file itself writes between two folders.
#[test]
fn a_folder_whose_name_holds_a_comma_is_in_step_once_the_page_is_written() {
    let files = [("src/salt, pepper/__init__.py", ""), ("src/importing/__init__.py", "")];
    let project = project(["salt, pepper", "importing"], &files);
    assert_eq!(said(&project, 0).len(), 1, "the counts alone");
    std::fs::remove_file(project.root().join(CONTRACTS)).unwrap();
    assert_eq!(said(&project, 1)[0], STALE);
    assert_eq!(project.ok(&["page"]), format!("written: {CONTRACTS}\n"));
    assert_eq!(said(&project, 0).len(), 1, "the counts alone");
}

#[test]
fn a_configuration_that_lacks_what_awaits_the_owner_does_not_fail() {
    let project = python();
    project.write("src/gallery/late/__init__.py", "");
    project.concept("gallery/late", &entry("Late loan"), None);
    let awaits = format!(
        "awaiting the owner: wall: {CONTRACTS} is out of step with an entry that awaits them: their `accept` writes it \
         again, as `four-loops page` does"
    );
    assert_eq!(said(&project, 0)[0], awaits);
    assert_eq!(project.at_terminal(&["accept"], "", &["yes"]).code(), 0);
    assert_eq!(said(&project, 0).len(), 1, "the counts alone");
    // An accepted concept that moves awaits nobody.
    project.git(&["add", "-A"]);
    project.git(&["mv", "src/gallery/late", "src/gallery/overdue"]);
    assert_eq!(said(&project, 1)[0], STALE);
}

#[test]
fn a_configuration_of_a_concept_that_is_gone_awaits_the_owner() {
    let project = python();
    std::fs::remove_file(project.root().join("src/gallery/run/CONCEPT.md")).unwrap();
    let found = said(&project, 0);
    assert!(found[0].starts_with(&format!("awaiting the owner: wall: {CONTRACTS} is out of step")), "{found:#?}");
}

#[test]
fn a_configuration_that_would_hold_no_rule_is_removed() {
    let project = python();
    for folder in ["run", "importing"] {
        std::fs::remove_file(project.root().join(format!("src/gallery/{folder}/__init__.py"))).unwrap();
    }
    assert_eq!(said(&project, 1)[0], STALE);
    assert_eq!(project.ok(&["page"]), format!("removed: {CONTRACTS}\n"));
    assert!(!project.root().join(CONTRACTS).exists());
    assert_eq!(said(&project, 0).len(), 1, "the counts alone");
    project.write(CONTRACTS, "[importlinter]\n");
    assert_eq!(said(&project, 0).len(), 1, "a file that four-loops did not write");
    project.ok(&["page"]);
    assert_eq!(project.read(CONTRACTS), "[importlinter]\n");
}

/// What a link leads to may serve other projects.
#[test]
fn a_configuration_reached_through_a_link_is_neither_written_nor_removed() {
    for (link, file) in [(CONTRACTS, "import-linter.ini"), (".four-loops/walls", "rules/import-linter.ini")] {
        let project = python();
        let place = project.root().join(link);
        project.shell(&format!("mkdir ours && mv {link} ours/{}", file.split('/').next().unwrap())).lines(0);
        let ours = project.root().join("ours").join(file.split('/').next().unwrap());
        std::os::unix::fs::symlink(&ours, &place).unwrap();
        assert_eq!(project.ok(&["page"]), "Everything is in step with the entries: nothing is written.\n");
        let (ours, edited) = (format!("ours/{file}"), "# Written by hand\n");
        project.write(&ours, edited);
        std::fs::remove_file(project.root().join("src/gallery/run/CLAUDE.md")).unwrap();
        assert_eq!(said(&project, 1)[0], STALE);
        let refusal = format!("{link} is a link, and it lacks what four-loops needs there.");
        let page = project.run(&["page"], "");
        assert_eq!((page.code(), page.stdout()), (1, String::new()));
        assert!(page.stderr().starts_with(&format!("error: nothing is written: {refusal}")), "{}", page.stderr());
        // An acceptance stands all the same, and says it.
        project.concept("gallery/late", &entry("Late loan"), None);
        let screen = project.at_terminal(&["accept"], "", &["yes"]).stdout();
        assert!(screen.contains("Accepted: Late loan.") && screen.contains(&refusal), "{screen}");
        let init = project.run(&["init", "python"], "");
        assert!(init.code() == 1 && init.stderr().contains(&refusal), "{}", init.stderr());
        assert!(place.is_symlink() && project.read(&ours) == edited, "{link}");
        assert!(!project.root().join("src/gallery/run/CLAUDE.md").exists(), "nothing at all is written");
    }
}

/// The last concept is gone: once the owner says so, its walls go too, and the line for git knows it.
#[test]
fn accept_removes_a_configuration_that_would_hold_no_rule() {
    let project = python();
    project.commit("Define run and importing");
    std::fs::remove_file(project.root().join("src/gallery/run/CONCEPT.md")).unwrap();
    std::fs::remove_file(project.root().join("src/gallery/importing/CONCEPT.md")).unwrap();
    let found = said(&project, 0);
    assert!(found[0].starts_with(&format!("awaiting the owner: wall: {CONTRACTS} is out of step")), "{found:#?}");
    let run = project.at_terminal(&["accept"], "", &["yes", "yes"]);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    assert!(!project.root().join(CONTRACTS).exists());
    assert_eq!(project.shell(run.stdout().lines().last().unwrap()).code(), 0, "{}", run.stdout());
    assert_eq!(project.git(&["ls-files", ".four-loops"]), "");
}
