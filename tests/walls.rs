// SPDX-License-Identifier: EUPL-1.2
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
const STALE: &str = "note: wall: .four-loops/walls/import-linter.ini is out of step with the entries: run \
                     `four-loops page`, then commit what it writes";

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
             A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A \
             value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.",
            "walls: 5 files and 3 imports read, 1 file in no concept's folder: src/main.rs",
        ]
    );
}

/// In Clojure a file beside a concept's folder is in it, and a name leads where the files of the whole project say.
#[test]
fn check_fails_on_what_crosses_in_clojure() {
    let files = |importing| {
        [
            ("src/gallery/run.clj", "(ns gallery.run (:require [gallery.importing.reader :as reader]))\n"),
            ("src/gallery/importing/reader.clj", importing),
            ("src/gallery/run/Timer.java", "package gallery.run;\npublic class Timer {}\n"),
            ("java/gallery/run/Clock.java", "package gallery.run;\npublic class Clock {}\n"),
            ("test/gallery/run_test.clj", "(ns gallery.run-test (:require [gallery.run :as run]))\n"),
        ]
    };
    let crossing = "(ns gallery.importing.reader\n  (:require [gallery.run :as run])\n  (:import (gallery.run Clock\n    \
                    Timer)))\n(= ending :gallery.run/failed)\n#:gallery.run{:ending 1}\n(let [{:keys [gallery.run/ending]} \
                    run])\n(require '[gallery.run :as-alias later])\n";
    let project = project(["gallery/run", "gallery/importing"], &files(crossing));
    let lines = said(&project, 1);
    assert_eq!(lines.len(), 3, "{lines:?}");
    let begins = [
        "error: wall: src/gallery/importing/reader.clj:2: 6 imports cross the wall between importing and run: \
         `gallery.run`, :4 `gallery.run.Timer`, :5 `:gallery.run/failed`, :6 `#:gallery.run`, :7 `gallery.run/ending`, \
         :8 `gallery.run`.",
        "error: wall: src/gallery/run.clj:1: `gallery.importing.reader` crosses the wall between run and importing.",
        "walls: 2 files and 8 imports read, 0 files in no concept's folder",
    ];
    for (line, begin) in lines.iter().zip(begins) {
        assert!(line.starts_with(begin), "{line}");
    }
    project.write("src/gallery/run.clj", "(ns gallery.run)\n");
    project.write("src/gallery/importing/reader.clj", "(ns gallery.importing.reader (:import (gallery.run Clock)))\n");
    assert_eq!(said(&project, 0), ["walls: 2 files and 1 import read, 0 files in no concept's folder"]);
}

#[test]
fn what_lies_in_no_folder_of_the_settings_is_not_read() {
    let project = rust("use crate::shared::day;\n");
    project.write("tests/importing.rs", "use crate::run::Outcome;\n");
    project.write("src/built/mod.rs", "use crate::run::Outcome;\n");
    project.write(".gitignore", "built/\n");
    assert_eq!(said(&project, 0), ["walls: 5 files and 3 imports read, 1 file in no concept's folder: src/main.rs"]);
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
            "walls: 3 files and 2 imports read, 3 files in no concept's folder: src/importing.rs, src/main.rs, src/run.rs",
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

/// The folders of the synchronizations and of the shared values, beside that of the concepts and not below it. What lies
/// beside that one is read as well, `src/ideas.rs`, and has no concept's folder to go to.
#[test]
fn code_beside_a_folder_of_the_settings_is_noted_wherever_that_lies() {
    let project = Project::new();
    project.configure("");
    project.write("four-loops.toml", "concepts = \"src/ideas\"\nsyncs = \"src/syncs\"\nshared = \"src/shared\"\n");
    project.write("src/main.rs", "mod ideas;\nmod shared;\nmod syncs;\n");
    project.write("src/ideas.rs", "pub mod run;\n");
    project.write("src/ideas/run/mod.rs", "pub struct Outcome;\n");
    project.write("src/ideas/run/CONCEPT.md", &entry("Run"));
    for folder in ["shared", "syncs"] {
        project.write(&format!("src/{folder}.rs"), "use crate::ideas::run::Outcome;\n");
    }
    project.ok(&["page"]);
    assert_eq!(
        said(&project, 0),
        [
            "note: wall: src/shared.rs: the code of the shared folder is not in its folder yet: 1 of its imports will \
             cross a wall once it is src/shared/mod.rs",
            "note: wall: src/syncs.rs: the code of the synchronizations is not in its folder yet: 0 of its imports will \
             cross a wall once it is src/syncs/mod.rs",
            "walls: 4 files and 2 imports read, 3 files in no concept's folder: src/ideas.rs, src/shared.rs, src/syncs.rs",
        ]
    );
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
    let advice = "A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in \
                  src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not \
                  copy the type.";
    assert_eq!(
        found[1],
        format!(
            "note: wall: src/tools/queue/__init__.py:3: `tools.loan.Loans` will cross the wall between queue and loan \
             once the owner accepts both. {advice}"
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
             once the owner accepts queue. A reaction of one"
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
    let line = project.at_terminal(&["accept"], "", &["yes", "yes"]).lines(0).pop().unwrap();
    assert!(line.contains(CONTRACTS), "{line}");
    let said = said(&project, 0);
    assert_eq!(said.len(), 2, "with the counts, and the configuration in step: {said:#?}");
    assert_eq!(
        said[0],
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
fn a_configuration_out_of_step_is_a_note_and_fails_nothing() {
    let project = python();
    let place = project.root().join(CONTRACTS);
    let mended = || {
        assert_eq!(said(&project, 0)[0], STALE);
        assert!(project.ok(&["page"]).contains(&format!("written: {CONTRACTS}\n")));
        assert_eq!(said(&project, 0).len(), 1, "the counts alone");
        project.read(CONTRACTS)
    };
    let whole = project.read(CONTRACTS);
    project.write(CONTRACTS, &whole.replace("type = forbidden", "type = layers"));
    assert_eq!(mended(), whole);
    std::fs::remove_file(&place).unwrap();
    assert_eq!(mended(), whole);
    // Behind an entry that the owner has not accepted yet.
    project.concept("gallery/late", &entry("Late loan"), None);
    project.ok(&["page"]);
    project.write("src/gallery/late/__init__.py", "");
    assert!(mended().contains("gallery.late"));
    // Once the last concept has gone, nothing is to be written, whatever is a package, and what is there stays.
    for folder in ["shared", "syncs"] {
        project.write(&format!("src/{folder}/__init__.py"), "");
    }
    std::fs::remove_dir_all(project.root().join("src/gallery/late")).unwrap();
    project.ok(&["page"]);
    let whole = project.read(CONTRACTS);
    std::fs::remove_dir_all(project.root().join("src/gallery")).unwrap();
    assert_eq!(said(&project, 0).len(), 1, "the counts alone");
    assert!(!project.ok(&["page"]).contains(CONTRACTS), "nothing is written there");
    assert_eq!(project.read(CONTRACTS), whole);
}

/// What a link leads to may serve other projects.
#[test]
fn a_configuration_reached_through_a_link_is_not_written() {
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
        let refusal = format!("{link} is a link, and it lacks what four-loops needs there.");
        let note = &said(&project, 1)[0];
        assert!(note.starts_with(&format!("note: wall: {refusal}")), "{note}");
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

/// Its code may import as it likes, and nothing is written for a tool that would forbid it.
#[test]
fn a_project_that_names_no_syncs_and_no_shared_has_no_walls() {
    let project = Project::new();
    project.configure_words("");
    project.write("docs/words/run/CONCEPT.md", &entry("Run"));
    project.write("docs/words/run/__init__.py", "from ..importing import source\n");
    project.write("docs/words/importing/CONCEPT.md", &entry("Importing"));
    project.write("docs/words/importing/__init__.py", "");
    // A folder that nobody may read, such as a volume of root's, matters to nobody who reads no import.
    project.shell("mkdir data && chmod 000 data").lines(0);
    project.ok(&["page"]);
    assert_eq!(said(&project, 0), ["walls: none, since four-loops.toml names no folder for them"]);
    assert!(!project.root().join(CONTRACTS).exists());
    project.shell("rmdir data").lines(0);
}

/// The guide on taking only a part shows three trees. In each, one idea has its text, the other code stays where it is, and
/// the check passes; only the first has no walls.
#[test]
fn each_tree_of_the_guide_on_taking_a_part_leaves_the_other_code_alone() {
    let guide = include_str!("../docs/how-to/take-only-a-part.md");
    let settings: Vec<&str> = guide.split("```toml\n").skip(1).filter_map(|rest| rest.split("```").next()).collect();
    let words = ["docs/words", "src/groceries/domain", "src"];
    assert_eq!(settings.len(), words.len());
    for (settings, words) in settings.into_iter().zip(words) {
        let project = Project::new();
        project.write("four-loops.toml", settings);
        project.write("docs/words/README.md", "Ada answers for these words.\n");
        project.write(&format!("{words}/order/CONCEPT.md"), &entry("Order"));
        for file in ["__init__", "basket", "order"] {
            project.write(&format!("src/groceries/{file}.py"), "from groceries import basket, order\n");
        }
        project.ok(&["page"]);
        let said = said(&project, 0);
        assert_eq!(said.last().unwrap().starts_with("walls: none"), words == "docs/words", "{said:?}");
        assert!(!said.iter().any(|line| line.starts_with("error")), "{said:?}");
    }
}
