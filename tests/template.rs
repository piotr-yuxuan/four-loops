// SPDX-License-Identifier: EUPL-1.2
//! `four-loops init`, in new projects and in projects that have code. Expectations come from
//! `docs/reference/template.md`, and those on the deny rules from `docs/reference/hook.md` too.

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use common::{Project, Run};
use serde_json::{Value, json};

const SETTINGS: &str = ".claude/settings.json";

/// What every project is given.
const COMMON: [&str; 19] = [
    ".claude/agents/careful-reader.md",
    ".claude/agents/cold-reader.md",
    ".claude/agents/question-reader.md",
    ".claude/settings.json",
    ".claude/skills/cold-reader/SKILL.md",
    ".claude/skills/concept-design/SKILL.md",
    ".claude/skills/concept-design/claims.md",
    ".claude/skills/concept-design/criteria.md",
    ".claude/skills/concept-design/example.md",
    ".claude/skills/open-questions/SKILL.md",
    ".claude/skills/reader-of-meaning/SKILL.md",
    "AGENTS.md",
    "CLAUDE.md",
    "docs/explanation/index.md",
    "docs/how-to/index.md",
    "docs/index.md",
    "docs/reference/index.md",
    "docs/tutorials/index.md",
    "four-loops.toml",
];

/// Runs a command in a folder of the project, `four-loops` on its `PATH`.
fn at(project: &Project, folder: &str, command: &str) -> Run {
    project.shell(&format!("mkdir -p '{folder}' && cd '{folder}' && PATH=\"$HOME/bin:$PATH\" && {command}"))
}

/// Gives the project a `clojure` that is the one on the `PATH`, told what its class path is. That one would ask Maven,
/// which would fetch Clojure from the network into the user's own `~/.m2`: the JVM heeds no `HOME`.
fn with_clojure(project: &Project) {
    let run = project.shell(
        r#"real="$(readlink -f "$(command -v clojure)")" && jar="$(ls "${real%/bin/*}"/libexec/clojure-tools-*.jar)" &&
        mkdir -p "$HOME/bin" && cd "$HOME/bin" &&
        printf '#!/bin/sh\nexec "%s" -Scp "src:test:%s" "$@"\n' "$real" "$jar" >clojure && chmod +x clojure"#,
    );
    assert_eq!(run.code(), 0, "`nix develop` brings clojure: {}", run.stderr());
}

/// Every file of the project but those of git, of its home and of a build, with its bytes or where the link leads, by its
/// path.
fn files(project: &Project) -> BTreeMap<PathBuf, Vec<u8>> {
    let apart = [".git", ".home", "target", "__pycache__"];
    let mut found = BTreeMap::new();
    let mut folders = vec![project.root().to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let entry = entry.unwrap();
            let (path, kind) = (entry.path(), entry.file_type().unwrap());
            if apart.contains(&entry.file_name().to_str().unwrap()) {
                continue;
            } else if kind.is_dir() {
                folders.push(path);
            } else {
                let link = std::fs::read_link(&path).map(|to| to.into_os_string().into_encoded_bytes());
                let content = link.or_else(|_| std::fs::read(&path)).unwrap();
                found.insert(path.strip_prefix(project.root()).unwrap().to_owned(), content);
            }
        }
    }
    found
}

/// The files that a run says it created, completed or left, as this word says.
fn told<'a>(stdout: &'a str, fate: &str) -> Vec<&'a str> {
    let begin = format!("{fate}: ");
    stdout.lines().filter_map(|line| line.strip_prefix(&begin)).collect()
}

/// A new project, in a folder whose name neither cargo nor Python takes, once `init` has made it: it holds
/// every file that is common and these, and no other; and its line for git keeps it whole.
fn new_project(language: &str, more: &[&str]) -> Project {
    let project = Project::new();
    let folder = "2026 Groceries";
    let run = at(&project, folder, &format!("git init -q && four-loops init {language}"));
    assert_eq!((run.code(), run.stderr()), (0, String::new()), "{}", run.stdout());
    let mut expected = [&COMMON, more].concat();
    expected.sort_unstable();
    let stdout = run.stdout();
    assert_eq!(told(&stdout, "created"), expected);
    let there: Vec<PathBuf> = files(&project).into_keys().filter(|file| file.starts_with(folder)).collect();
    assert_eq!(there, expected.iter().map(|file| Path::new(folder).join(file)).collect::<Vec<_>>());
    assert!(!stdout.contains("completed: ") && !stdout.contains("own check"), "{stdout}");

    let add = stdout.lines().find(|line| line.starts_with("git add ")).expect("a line for git");
    let kept = at(&project, folder, &format!("{add} && git status --porcelain -uall"));
    assert_eq!(kept.lines(0).iter().find(|line| !line.starts_with("A  ")), None);
    project
}

/// Asserts that the own check of a new project passes: its tests, which say this, then four-loops, with every
/// claim, and with the example alone for the owner to accept. Where four-loops is not installed, it says so.
fn passes_its_own_check(project: &Project, tests: &str) {
    common::alloy();
    let folder = "2026 Groceries";
    let check = at(project, folder, "make check 2>&1");
    let said = check.stdout();
    assert_eq!(check.code(), 0, "{said}");
    assert!(said.contains(tests), "{said}");
    let lines: Vec<&str> = said.lines().collect();
    assert!(lines.contains(&"awaiting the owner: acceptance: Order was never accepted"), "{said}");
    assert!(said.contains("claims: 14 of 14 checks passed"), "{said}");
    assert!(lines.last().unwrap().starts_with("passed; 1 awaits the owner: "), "{said}");
    assert!(!said.contains("note: ") && !said.contains(": page: ") && !said.contains(": wall: "), "{said}");
    let bare = at(project, folder, "sed -n 's/^\\t@if/if/p' Makefile | PATH=/nowhere /bin/sh");
    assert_eq!(bare.lines(0), ["four-loops is not installed: entries and walls not checked"]);
}

#[test]
fn a_new_rust_project_builds_passes_and_checks() {
    let more = [
        ".gitignore",
        "Cargo.toml",
        "Makefile",
        "src/lib.rs",
        "src/order/CLAUDE.md",
        "src/order/CONCEPT.als",
        "src/order/CONCEPT.md",
        "src/order/mod.rs",
        "src/shared/mod.rs",
        "src/syncs/mod.rs",
        "tests/order.rs",
    ];
    let project = new_project("rust", &more);
    passes_its_own_check(&project, "test an_order_is_paid_once ... ok");
    let read = |file: &str| project.read(&format!("2026 Groceries/{file}"));
    assert!(read("Cargo.toml").contains("name = \"project-2026-groceries\"\n"));
    assert_eq!(folders(&read("four-loops.toml")), ["src", "src/syncs", "src/shared"]);
    assert_eq!(read("CLAUDE.md"), "@AGENTS.md\n");
    assert!(read("AGENTS.md").contains("- **Order** (`src/order/`): "));
    let format = at(&project, "2026 Groceries", "cargo fmt --check");
    assert_eq!(format.code(), 0, "{}", format.stdout());
}

#[test]
fn a_new_python_project_passes_and_checks() {
    let more = [
        ".four-loops/walls/import-linter.ini",
        ".gitignore",
        "Makefile",
        "pyproject.toml",
        "src/project_2026_groceries/__init__.py",
        "src/project_2026_groceries/order/CLAUDE.md",
        "src/project_2026_groceries/order/CONCEPT.als",
        "src/project_2026_groceries/order/CONCEPT.md",
        "src/project_2026_groceries/order/__init__.py",
        "src/project_2026_groceries/shared/__init__.py",
        "src/project_2026_groceries/syncs/__init__.py",
        "tests/test_order.py",
    ];
    let project = new_project("python", &more);
    passes_its_own_check(&project, "Ran 2 tests in ");
    let read = |file: &str| project.read(&format!("2026 Groceries/{file}"));
    assert!(read("pyproject.toml").contains("name = \"project-2026-groceries\"\n"));
    let package = "src/project_2026_groceries";
    let [concepts, syncs, shared] = folders(&read("four-loops.toml"));
    assert_eq!([concepts, syncs, shared], [package, &format!("{package}/syncs"), &format!("{package}/shared")]);
    assert!(read(SETTINGS).contains(&format!("\"Edit(**/{package}/*/CONCEPT.md)\"")));
}

#[test]
fn a_new_clojure_project_passes_and_checks() {
    let more = [
        ".gitignore",
        "Makefile",
        "deps.edn",
        "src/project_2026_groceries/order/CLAUDE.md",
        "src/project_2026_groceries/order/CONCEPT.als",
        "src/project_2026_groceries/order/CONCEPT.md",
        "src/project_2026_groceries/order/core.clj",
        "test/project_2026_groceries/order_test.clj",
        "test/project_2026_groceries/tests.clj",
    ];
    let project = new_project("clojure", &more);
    with_clojure(&project);
    passes_its_own_check(&project, "Ran 2 tests containing 6 assertions.");
    let read = |file: &str| project.read(&format!("2026 Groceries/{file}"));
    let package = "src/project_2026_groceries";
    let [concepts, syncs, shared] = folders(&read("four-loops.toml"));
    assert_eq!([concepts, syncs, shared], [package, &format!("{package}/syncs"), &format!("{package}/shared")]);
    assert!(!read("deps.edn").contains(":deps") && !read("deps.edn").contains("version"));
    // Nothing names this file but the folder that it lies in.
    let wrong = "(ns wrong-test (:require [clojure.test :refer [deftest is]]))\n(deftest wrong (is (= 1 2)))\n";
    for file in ["2026 Groceries/test/wrong_test.clj", "2026 Groceries/test/deep/wrong_test.cljc"] {
        project.write(file, wrong);
        let check = at(&project, "2026 Groceries", "make check 2>&1");
        assert!(check.code() != 0 && check.stdout().contains("1 failures, 0 errors."), "{file}: {}", check.stdout());
        std::fs::remove_file(project.root().join(file)).unwrap();
    }
}

/// Each of these names would shadow what the example's own tests use, or be no name in a `use` or an `import`.
#[test]
fn a_name_that_the_language_keeps_still_gives_a_project_that_passes_its_tests() {
    let (rust, python) = (("rust", "test an_order_is_paid_once ... ok"), ("python", "Ran 2 tests in "));
    let clojure = ("clojure", "Ran 2 tests containing 6 assertions.");
    let names =
        [(rust, "test"), (rust, "Type"), (python, "async"), (python, "types"), (clojure, "java"), (clojure, "test")];
    for ((language, tests), folder) in names {
        let project = Project::new();
        with_clojure(&project);
        at(&project, folder, &format!("four-loops init {language}")).lines(0);
        let run = at(&project, folder, "make test 2>&1");
        assert_eq!(run.code(), 0, "{language}, {folder}: {}", run.stdout());
        assert!(run.stdout().contains(tests), "{language}, {folder}: {}", run.stdout());
    }
}

/// The three folders of a `four-loops.toml`: the concepts', the synchronizations', the shared one.
fn folders(settings: &str) -> [String; 3] {
    let settings: toml::Table = toml::from_str(settings).unwrap();
    ["concepts", "syncs", "shared"].map(|key| settings[key].as_str().unwrap().to_owned())
}

/// Each claim of the example says something, since it breaks once an action is spoiled, and no condition of an
/// action is one that no claim needs.
#[test]
fn each_claim_of_the_example_can_break() {
    common::alloy();
    let project = Project::new();
    at(&project, "groceries", "four-loops init rust").lines(0);
    let file = "groceries/src/order/CONCEPT.als";
    let claims = project.read(file);
    for (from, to, broken) in [
        ("  o in pre.placed and no pre.payment[o]\n", "  o in pre.placed\n", vec!["PaidOnce", "ToldLater"]),
        ("  o in pre.placed and no pre.payment[o]\n", "  no pre.payment[o]\n", vec!["PlacedFirst"]),
        ("pre.payment ++ o -> p\n", "pre.payment\n", vec!["Story", "ToldLater"]),
        ("  post.payment = pre.payment\n", "", vec!["PaidOnce", "PlacedFirst", "ToldLater"]),
    ] {
        assert_eq!(claims.matches(from).count(), 1, "{from}");
        project.write(file, &claims.replace(from, to));
        let said = at(&project, "groceries", "four-loops check").stdout();
        let named = ["PaidOnce", "PlacedFirst", "Story", "ToldLater"];
        let error = |name: &&str| {
            let mut errors = said.lines().filter(|line| line.starts_with("error: claim: "));
            errors.any(|line| line.contains(&format!(": {name}: ")) || line.contains(&format!(": {name} breaks: ")))
        };
        assert_eq!(named.into_iter().filter(error).collect::<Vec<_>>(), broken, "{to:?}:\n{said}");
    }
}

/// Settings that a project has already, with two spaces, its keys in no order of the alphabet, and one of the
/// template's rules.
const THEIRS: &str = r#"{
  "model": "opus",
  "permissions": {
    "deny": [
      "Read(.env)",
      "Edit(**/.four-loops/**)"
    ],
    "allow": [
      "Bash(make check)"
    ]
  },
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "./done.sh"
          }
        ]
      }
    ],
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "./guard.sh"
          }
        ]
      }
    ]
  },
  "env": {
    "A": "1"
  }
}
"#;

/// A project in Python with years of code: a package, instructions for agents, settings and documentation.
fn with_code() -> Project {
    let project = Project::new();
    project.write("src/groceries/__init__.py", "");
    project.write("src/groceries/run.py", "RUNS = []\n");
    project.write("pyproject.toml", "[project]\nname = \"groceries\"\n");
    project.write("Makefile", "check:\n\ttrue\n");
    project.write("docs/guide.md", "# A guide\n");
    project.write("AGENTS.md", "# Groceries\n\nRun `make check`.\n");
    project.write("CLAUDE.md", "Speak French.\n");
    project.write(SETTINGS, THEIRS);
    project.write(".claude/skills/cold-reader/SKILL.md", "Ours.\n");
    project.commit("Years of code");
    project
}

#[test]
fn a_project_that_has_code_is_told_what_became_of_each_file() {
    let project = with_code();
    let stdout = project.ok(&["init", "python"]);
    let (completed, left) = ([SETTINGS, "AGENTS.md", "CLAUDE.md"], [".claude/skills/cold-reader/SKILL.md", "docs/"]);
    assert_eq!(told(&stdout, "completed"), completed);
    assert_eq!(told(&stdout, "left as it is"), left);
    let created = COMMON
        .into_iter()
        .filter(|file| !completed.contains(file) && !left.contains(file) && !file.starts_with("docs/"));
    assert_eq!(told(&stdout, "created"), created.collect::<Vec<_>>(), "neither the example nor its build");
    assert!(stdout.contains("\nif command -v four-loops >/dev/null; then four-loops check; else echo "), "{stdout}");
}

#[test]
fn a_project_keeps_what_it_had() {
    let project = with_code();
    let before = files(&project);
    let stdout = project.ok(&["init", "python"]);
    let mut after = files(&project);
    for file in told(&stdout, "created") {
        assert!(after.remove(Path::new(file)).is_some(), "{file}");
    }
    let completed = told(&stdout, "completed");
    let differs = |file: &&PathBuf| before.get(*file) != after.get(*file);
    let differing: Vec<&PathBuf> = after.keys().filter(differs).collect();
    assert_eq!(differing, completed.iter().map(Path::new).collect::<Vec<_>>());
    assert_eq!(after.len(), before.len(), "no file is gone, and none came unsaid");

    assert!(project.read("AGENTS.md").starts_with("# Groceries\n\nRun `make check`.\n\n<!-- four-loops:page"));
    assert_eq!(project.read("CLAUDE.md"), "Speak French.\n\n@AGENTS.md\n");
    assert_eq!(
        folders(&project.read("four-loops.toml")),
        ["src/groceries", "src/groceries/syncs", "src/groceries/shared"]
    );
    assert_eq!(project.run(&["check"], "").code(), 0);
}

#[test]
fn settings_that_are_completed_keep_every_line_in_its_order() {
    let project = with_code();
    project.ok(&["init", "python"]);
    let settings = project.read(SETTINGS);
    let bare = |line: &str| line.trim_end_matches(',').to_owned();
    let mut lines = settings.lines().map(bare);
    for line in THEIRS.lines().map(bare) {
        assert!(lines.any(|there| there == line), "{line:?} is gone, or out of its order:\n{settings}");
    }
    let settings: Value = serde_json::from_str(&settings).unwrap();
    let deny = &settings["permissions"]["deny"];
    let rules = ["Edit(**/src/groceries/*/CONCEPT.md)", "Edit(**/src/groceries/*/CONCEPT.als)"];
    let owners = ["accept*", "decline*", "journal mark*"].map(|command| format!("Bash(four-loops {command})"));
    let owners = owners.each_ref().map(String::as_str);
    let expected = [&["Read(.env)", "Edit(**/.four-loops/**)"], &rules[..], &owners[..]].concat();
    assert_eq!(deny, &json!(expected), "the rule that was there is there once");
    let asked = settings["permissions"]["allow"].as_array().unwrap();
    for command in ["check", "page", "question ask", "question show", "question answer"] {
        assert!(asked.contains(&json!(format!("Bash(four-loops {command}*)"))), "{command}");
    }
    let commands = |event: &str| -> Vec<Value> {
        let entries = settings["hooks"][event].as_array().unwrap().iter();
        entries.map(|entry| entry["hooks"][0]["command"].clone()).collect()
    };
    assert_eq!(commands("PreToolUse"), ["./guard.sh", "four-loops hook claude", "four-loops hook claude"]);
    assert_eq!(commands("SubagentStart"), ["four-loops hook claude"]);
    assert_eq!(commands("Stop"), ["./done.sh", "four-loops hook claude"]);
    assert_eq!(commands("SubagentStop"), ["four-loops hook claude"]);
}

#[test]
fn a_second_init_changes_nothing() {
    for (project, language) in [(with_code(), "python"), (Project::new(), "rust"), (Project::new(), "python")] {
        project.ok(&["init", language]);
        project.commit("Take four-loops up");
        let before = files(&project);
        let stdout = project.ok(&["init", language]);
        assert_eq!(files(&project), before);
        assert!(!stdout.contains("created: ") && !stdout.contains("completed: "), "{stdout}");
        for once in ["git add", "own check", "Next, "] {
            assert!(!stdout.contains(once), "{once}: {stdout}");
        }
    }
}

/// `init` leaves a skill that is there: the guide on updating has each removed, so that each gets its new text.
#[test]
fn the_guide_on_updating_removes_every_skill() {
    let guide = include_str!("../docs/how-to/update-what-init-gave.md");
    let remove = guide.lines().find(|line| line.starts_with("$ rm -r ")).expect("the guide removes the skills");
    let mut removed: Vec<&str> = remove.split_whitespace().skip(3).collect();
    let beginning = |file: &&str| file.starts_with(".claude/skills/") || file.starts_with(".claude/agents/");
    let folder = |file: &'static str| {
        let (skill, _) = file.rsplit_once('/').unwrap();
        if skill == ".claude/agents" { file } else { skill }
    };
    let mut given: Vec<&str> = COMMON.into_iter().filter(beginning).map(folder).collect();
    given.dedup();
    removed.sort_unstable();
    assert_eq!(removed, given);
}

/// The first run may itself ask for the second, before anything is committed.
#[test]
fn the_line_for_git_of_a_second_init_keeps_what_the_first_one_made() {
    for (file, whole) in [("README.md", true), ("notes.txt", false)] {
        let project = Project::new();
        project.write("src/groceries/__init__.py", "");
        project.commit("Some code");
        project.ok(&["init", "python"]);
        project.write(file, "A project.\n");
        let settings = project.read("four-loops.toml").replace("src/groceries/syncs", "src/groceries/use_cases");
        project.write("four-loops.toml", &settings);
        let stdout = project.ok(&["init", "python"]);
        assert_eq!(told(&stdout, "completed"), ["AGENTS.md"]);
        let line = stdout.lines().find(|line| line.starts_with("git add ")).expect("a line for git");
        assert_eq!(line == "git add -A", whole, "{line}");
        project.shell(line).lines(0);
        let kept = project.git(&["ls-files"]);
        for given in COMMON {
            assert!(kept.lines().any(|file| file == given), "{given}: {line}");
        }
        assert!(!kept.contains("notes.txt"), "{line}");
    }
}

/// Such as when the three paths are set anew, to a folder that has no concept yet.
#[test]
fn a_second_init_leaves_nothing_out_of_step_with_the_entries() {
    let project = Project::new();
    project.ok(&["init", "rust"]);
    project.commit("Take four-loops up");
    let settings = project.read("four-loops.toml").replace("\"src", "\"lib");
    project.write("four-loops.toml", &settings);
    project.write("lib/README.md", "The concepts to come.\n");
    project.ok(&["init", "rust"]);
    assert_eq!(project.run(&["check"], "").code(), 0);
}

/// `docs/reference/template.md`, *What it prints*, whose paragraph is held word for word.
#[test]
fn init_says_where_the_concepts_are_to_live() {
    let page = include_str!("../docs/reference/template.md");
    let paragraph = page.lines().map(str::trim).find(|line| line.starts_with("Concepts are to live in ")).unwrap();
    let project = with_code();
    let stdout = project.ok(&["init", "python"]);
    assert_eq!(stdout.lines().filter(|line| *line == paragraph).count(), 1, "{stdout}");
    // Once, and the paths that the project's own rules ask for are then followed.
    let settings = project.read("four-loops.toml").replace("src/groceries\"", "src/groceries/domain\"");
    project.write("four-loops.toml", &settings.replace("src/groceries/syncs", "src/groceries/use_cases"));
    project.write("src/groceries/domain/album.py", "");
    let stdout = project.ok(&["init", "python"]);
    assert!(!stdout.contains("Concepts are to live"), "{stdout}");
    assert!(project.read("AGENTS.md").contains("lives in `src/groceries/use_cases/`"), "{}", project.read("AGENTS.md"));

    let project = Project::new();
    project.write("src/lib.rs", "");
    let stdout = project.ok(&["init", "rust"]);
    assert!(stdout.contains(&paragraph.replace("src/groceries", "src").replace("python", "rust")), "{stdout}");
    // A new project is given its folders, and its owner has no rules yet.
    assert!(!Project::new().ok(&["init", "python"]).contains("Concepts are to live"));
}

#[test]
fn a_package_that_cannot_be_told_is_left_to_be_set() {
    for packages in [&[][..], &["groceries", "tools"]] {
        let project = Project::new();
        project.write("src/main.py", "");
        for package in packages {
            project.write(&format!("src/{package}/__init__.py"), "");
        }
        let stdout = project.ok(&["init", "python"]);
        assert_eq!(folders(&project.read("four-loops.toml")), ["src", "src/syncs", "src/shared"]);
        for path in [
            "`concepts = \"src/groceries\"`",
            "`syncs = \"src/groceries/syncs\"`",
            "`shared = \"src/groceries/shared\"`",
        ] {
            assert!(stdout.contains(path), "{stdout}");
        }
        // Once they are set, the deny rules follow them.
        project.write("src/groceries/__init__.py", "");
        let settings = project.read("four-loops.toml").replace("\"src", "\"src/groceries");
        project.write("four-loops.toml", &settings);
        project.ok(&["init", "python"]);
        assert!(project.read(SETTINGS).contains("Edit(**/src/groceries/*/CONCEPT.md)"));
        assert_eq!(project.read("four-loops.toml"), settings);
    }
}

/// Such as a workspace of cargo, whose crates have each a `src/` of their own, or a package of Python at the root.
#[test]
fn a_project_without_src_is_told_what_to_set() {
    for (language, manifest, source, folder) in [
        ("rust", "Cargo.toml", "crates/groceries/src/lib.rs", "crates/groceries/src"),
        ("python", "pyproject.toml", "groceries/__init__.py", "groceries"),
    ] {
        let project = Project::new();
        project.write(manifest, "");
        project.write(source, "");
        let run = project.run(&["init", language], "");
        assert_eq!(run.code(), 1, "there is no folder for the page to read yet");
        let stdout = run.stdout();
        for (key, below) in [("concepts", ""), ("syncs", "/syncs"), ("shared", "/shared")] {
            assert!(stdout.contains(&format!("`{key} = \"{folder}{below}\"`")), "{stdout}");
        }
        assert!(run.stderr().contains("concepts = \"src\" names no folder"), "{}", run.stderr());
        let settings = project.read("four-loops.toml").replace("\"src", &format!("\"{folder}"));
        project.write("four-loops.toml", &settings);
        assert_eq!(told(&project.ok(&["init", language]), "created"), ["AGENTS.md"]);
    }
}

#[test]
fn a_rust_project_new_or_with_src_has_no_folder_to_set() {
    for sources in [&[][..], &["Cargo.toml", "src/lib.rs"]] {
        let project = Project::new();
        for source in sources {
            project.write(source, "");
        }
        let stdout = project.ok(&["init", "rust"]);
        assert!(!stdout.contains("`concepts = "), "{sources:?}: {stdout}");
    }
}

#[test]
fn a_makefile_that_was_there_is_to_be_given_the_line_of_the_check() {
    let project = Project::new();
    project.write("Makefile", "check:\n\ttrue\n");
    let stdout = project.ok(&["init", "rust"]);
    assert!(told(&stdout, "created").contains(&"Cargo.toml"), "it is a new project: {stdout}");
    assert_eq!(told(&stdout, "left as it is"), ["Makefile"]);
    assert!(stdout.contains("\nif command -v four-loops >/dev/null; then four-loops check; else echo "), "{stdout}");
}

/// It may have no such target, and an agent would obey.
#[test]
fn the_instructions_name_make_check_where_the_makefile_is_the_one_given() {
    let named = "Before each commit, run `make check`: the tests, then `four-loops check`.\n";
    let plain = "Before each commit, run the tests, then `four-loops check`.\n";
    for (makefile, agents, said) in
        [(false, false, named), (false, true, named), (true, false, plain), (true, true, plain)]
    {
        let project = Project::new();
        for (file, _) in [("Makefile", makefile), ("AGENTS.md", agents)].iter().filter(|(_, there)| *there) {
            project.write(file, "all:\n");
        }
        project.ok(&["init", "rust"]);
        assert!(project.read("AGENTS.md").contains(said), "Makefile: {makefile}, AGENTS.md: {agents}");
    }
}

/// Cargo refuses to build a crate below a workspace that does not know of it.
#[test]
fn a_new_rust_project_below_a_workspace_is_told_to_enter_it() {
    let project = Project::new();
    project.write("Cargo.toml", "[workspace]\nmembers = []\n");
    let stdout = at(&project, "services/groceries", "four-loops init rust").stdout();
    let manifest = project.root().canonicalize().unwrap().join("Cargo.toml");
    let line = stdout.lines().find(|line| line.contains(&manifest.display().to_string())).expect("a line for cargo");
    assert!(line.contains("add `\"services/groceries\"` to its `members`"), "{line}");
    project.write("Cargo.toml", "[workspace]\nmembers = [\"services/groceries\"]\n");
    let tests = at(&project, "services/groceries", "cargo test 2>&1");
    assert_eq!(tests.code(), 0, "{}", tests.stdout());

    // Neither a package without a workspace above it, nor a project in Python, has any to enter.
    project.write("Cargo.toml", "[package]\nname = \"groceries\"\n");
    let stdout = at(&project, "services/albums", "four-loops init rust").stdout();
    assert!(!stdout.contains("`members`"), "{stdout}");
    project.write("Cargo.toml", "[workspace]\n");
    let stdout = at(&project, "services/films", "four-loops init python").stdout();
    assert!(!stdout.contains("`members`"), "{stdout}");
}

#[test]
fn a_folder_below_the_git_root_is_told_where_to_start() {
    let project = Project::new();
    let run = at(&project, "services/groceries", "four-loops init rust");
    let folder = project.root().canonicalize().unwrap().join("services/groceries");
    let expected =
        format!("Claude Code reads .claude/settings.json only in a session that starts in {}", folder.display());
    assert_eq!(run.lines(0).last(), Some(&expected));
    assert!(!run.stdout().contains("git init"), "it is in a repository");
    let at_the_root = Project::new().ok(&["init", "rust"]);
    assert!(!at_the_root.contains("a session that starts in"), "{at_the_root}");
}

#[test]
fn a_folder_in_no_repository_is_given_one() {
    let project = Project::new();
    std::fs::remove_dir_all(project.root().join(".git")).unwrap();
    let stdout = at(&project, "groceries", "four-loops init python").stdout();
    let line = stdout.lines().find(|line| line.contains("git add ")).expect("a line for git");
    assert_eq!(line, "git init && git add -A");
    assert!(!stdout.contains("a session that starts in"), "{stdout}");
    assert_eq!(at(&project, "groceries", line).code(), 0);
}

/// The case met on 22 December 2026: a line of thirty paths, where everything there was to be added.
#[test]
fn a_new_project_is_added_to_git_whole() {
    let line = |stdout: &str| stdout.lines().find(|line| line.contains("git add ")).expect("a line for git").to_owned();
    let project = Project::new();
    assert_eq!(line(&project.ok(&["init", "python"])), "git add -A");
    let staged = project.shell("git add -A && git status --porcelain -uall").lines(0);
    assert!(staged.contains(&"A  AGENTS.md".into()) && staged.iter().all(|line| line.starts_with("A  ")), "{staged:?}");
    // Below the root of a repository, whose other files are all in git.
    let project = Project::new();
    assert_eq!(line(&at(&project, "services/groceries", "four-loops init rust").stdout()), "git add -A");
    // Something else waits, wherever it is in the repository.
    for (file, folder) in [("notes.txt", "."), ("README.md", "."), ("notes.txt", "services/groceries")] {
        let project = Project::new();
        project.write(file, "To do.\n");
        let line = line(&at(&project, folder, "four-loops init rust").stdout());
        assert!(line.starts_with("git add '") && line.contains("'AGENTS.md'") && !line.contains(file), "{line}");
        let status = at(&project, folder, &format!("{line} && git status --porcelain -uall")).lines(0);
        let left: Vec<&String> = status.iter().filter(|line| !line.starts_with("A  ")).collect();
        assert!(left.len() == 1 && left[0].ends_with(file), "{left:?}");
    }
    // Outside a repository too, where git would also add a link, and another repository as one entry.
    for (other, made) in
        [("", "true"), ("notes.txt", "touch notes.txt"), ("a-link", "ln -s .. a-link"), ("clone", "git init -q clone")]
    {
        let project = Project::new();
        std::fs::remove_dir_all(project.root().join(".git")).unwrap();
        let line = line(&at(&project, "groceries", &format!("{made} && four-loops init python")).stdout());
        let whole = line == "git init && git add -A";
        assert!(whole == other.is_empty() && line.starts_with("git init && git add "), "{other}: {line}");
        assert!(other.is_empty() || !line.contains(other), "{line}");
    }
}

/// `git add -A` would pass over it without a word.
#[test]
fn a_new_project_of_which_git_ignores_a_file_is_not_added_whole() {
    let project = Project::new();
    project.write(".gitignore", "/.claude/\n");
    project.commit("Ignore a folder");
    let stdout = project.ok(&["init", "rust"]);
    assert!(stdout.contains("\ngit add '") && !stdout.contains("git add -A"), "{stdout}");
}

#[test]
fn a_file_that_git_ignores_is_named_and_left_out_of_the_git_add() {
    let project = Project::new();
    project.write(".gitignore", "*.log\n/.claude/\n!/docs/\n");
    let stdout = project.ok(&["init", "rust"]);
    let ignored: Vec<&str> = stdout.lines().filter(|line| line.starts_with("git ignores ")).collect();
    let skills = COMMON.iter().filter(|file| file.starts_with(".claude/"));
    let expected = skills.map(|file| {
        format!("git ignores {file}, by `/.claude/` in .gitignore, line 2: no worktree or clone will have it")
    });
    assert_eq!(ignored, expected.collect::<Vec<_>>());
    let line = stdout.lines().find(|line| line.starts_with("git add ")).expect("a line for git");
    assert!(!line.contains(".claude/") && line.contains("'docs/index.md'"), "{line}");
    let status = project.shell(&format!("{line} && git status --porcelain -uall")).lines(0);
    assert!(
        status.iter().all(|line| line.starts_with("A  ") || line == " M .gitignore" || line == "?? .gitignore"),
        "{status:?}"
    );
}

/// Runs `init`, which says of this file that it lacks something and why, and does all the rest.
#[track_caller]
fn lacks(project: &Project, file: &str, reason: &str) {
    let run = project.run(&["init", "rust"], "");
    let error = run.stderr();
    assert_eq!(run.code(), 1, "{error}");
    assert!(error.lines().any(|line| line.contains(file) && line.contains(reason)), "{error}");
    assert!(told(&run.stdout(), "created").contains(&"four-loops.toml"), "the rest is done: {}", run.stdout());
}

/// Else the second run, which the first one asks for, would find sources, and give no more what is missing.
#[test]
fn a_new_project_is_given_whole_or_not_at_all() {
    for (language, blocked) in [("python", "tests/test_order.py"), ("rust", "tests/order.rs")] {
        let project = Project::new();
        project.write("tests", "Notes on the tests.\n");
        project.write("CLAUDE.md", "Speak French.\n");
        let before = files(&project);
        let run = project.run(&["init", language], "");
        assert_eq!((run.code(), run.stdout()), (1, String::new()));
        let error = run.stderr();
        assert!(error.starts_with(&format!("error: {blocked} is not created: ")), "{error}");
        let end = format!(
            "\nNothing is given, and each file that was created is removed. Mend this, then run `four-loops init \
             {language}` again.\n"
        );
        assert!(error.ends_with(&end), "{error}");
        assert_eq!(files(&project), before);

        std::fs::remove_file(project.root().join("tests")).unwrap();
        let stdout = project.ok(&["init", language]);
        let created = told(&stdout, "created");
        for file in [blocked, "Makefile", "docs/index.md", "four-loops.toml"] {
            assert!(created.contains(&file), "{file}: {stdout}");
        }
    }
}

#[test]
fn settings_that_do_not_parse_and_links_are_left_as_they_are() {
    for (settings, reason) in [("// Ours\n{}\n", "line 1"), ("{ \"hooks\": [] }\n", "`hooks` is no object")] {
        let project = Project::new();
        project.write(SETTINGS, settings);
        lacks(&project, SETTINGS, reason);
        assert_eq!(project.read(SETTINGS), settings);
    }
    // A link to a file that others may read, one that leads nowhere yet, and one of a whole folder.
    for (link, to, lacking) in [
        ("CLAUDE.md", "elsewhere/mine.md", "CLAUDE.md"),
        ("AGENTS.md", "../elsewhere.md", "AGENTS.md"),
        (SETTINGS, "../elsewhere/mine.json", SETTINGS),
        (".claude", "elsewhere", SETTINGS),
        ("src/run/CLAUDE.md", "../../elsewhere/mine.md", "src/run/CLAUDE.md"),
    ] {
        let project = Project::new();
        project.write("src/lib.rs", "pub mod run;\n");
        project.concept("run", &common::entry("Run"), None);
        project.write("elsewhere/mine.md", "Mine.\n");
        project.write("elsewhere/mine.json", "{}\n");
        std::fs::create_dir_all(project.root().join(link).parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(to, project.root().join(link)).unwrap();
        lacks(&project, lacking, "is a link");
        assert_eq!(std::fs::read_link(project.root().join(link)).unwrap(), Path::new(to));
        let elsewhere: Vec<Vec<u8>> = files(&project)
            .into_iter()
            .filter(|(file, _)| file.starts_with("elsewhere"))
            .map(|(_, text)| text)
            .collect();
        assert_eq!(elsewhere, [b"{}\n".to_vec(), b"Mine.\n".to_vec()], "{link}");
    }
}

/// Else the page would show every agent the example as one of the project's own ideas.
#[test]
fn instructions_that_were_there_say_that_order_is_an_example() {
    let project = Project::new();
    project.write("AGENTS.md", "# Groceries\n\nSpeak French.\n");
    let stdout = project.ok(&["init", "python"]);
    assert_eq!(told(&stdout, "completed"), ["AGENTS.md"]);
    let text = project.read("AGENTS.md");
    assert!(text.starts_with("# Groceries\n\nSpeak French.\n\n- The concept *Order* is an example"), "{text}");
    let (lines, page) = text.split_once("\n\n<!-- four-loops:page").expect("the page, after a blank line");
    assert!(lines.contains("run `make check`") && page.contains("- **Order** (`src/"), "{text}");
    let given = Project::new();
    given.ok(&["init", "python"]);
    let end = lines.split_once("- The concept").unwrap().1;
    assert!(given.read("AGENTS.md").contains(end), "the same lines as where there was nothing: {end}");
}

/// Between `CLAUDE.md` and `AGENTS.md`, a link says already what the import would.
#[test]
fn a_link_between_the_two_instructions_needs_nothing() {
    for (link, to) in [("CLAUDE.md", "AGENTS.md"), ("AGENTS.md", "CLAUDE.md")] {
        let project = Project::new();
        project.write(to, "# Groceries\n");
        std::os::unix::fs::symlink(to, project.root().join(link)).unwrap();
        project.ok(&["init", "rust"]);
        assert_eq!(std::fs::read_link(project.root().join(link)).unwrap(), Path::new(to));
        let text = project.read(to);
        assert!(text.starts_with("# Groceries\n\n- The concept *Order* is an example"), "{text}");
        assert!(text.ends_with("<!-- /four-loops:page -->\n"), "no import of itself: {text}");
    }
}

/// Who else reads such a page is for the owner to say, who may keep it from the others.
#[test]
fn a_page_that_lies_elsewhere_is_imported_by_no_instructions() {
    let project = with_code();
    project.write(
        "four-loops.toml",
        "concepts = \"src\"\nsyncs = \"src/syncs\"\nshared = \"src/shared\"\npage = \"CLAUDE.local.md\"\n",
    );
    let instructions = ["AGENTS.md", "CLAUDE.md"].map(|file| project.read(file));
    let run = at(&project, ".", "four-loops init python");
    assert_eq!(run.code(), 0, "{}", run.stderr());
    assert!(told(&run.stdout(), "created").contains(&"CLAUDE.local.md"), "{}", run.stdout());
    assert_eq!(["AGENTS.md", "CLAUDE.md"].map(|file| project.read(file)), instructions);
}

#[test]
fn settings_of_four_loops_that_do_not_read_stop_init() {
    let project = Project::new();
    project.write("four-loops.toml", "concepts = \"src\n");
    let before = files(&project);
    let run = project.run(&["init", "rust"], "");
    assert_eq!((run.code(), run.stdout()), (2, String::new()));
    assert!(run.stderr().starts_with("error: four-loops.toml"), "{}", run.stderr());
    assert_eq!(files(&project), before);
    assert_eq!(project.run(&["init", "cobol"], "").code(), 2);
}

/// Whether the hook refuses a call of a tool.
fn refused(project: &Project, tool: &str, tool_input: Value) -> bool {
    let answer = project.hook(&project.call(tool, tool_input));
    answer.is_some_and(|answer| answer["hookSpecificOutput"]["permissionDecision"] == "deny")
}

/// An agent that must wait for the owner's approval of `keep` could not answer what the end of its turn asks.
#[test]
fn the_settings_let_an_agent_ask_and_keep() {
    let project = Project::new();
    project.ok(&["init", "python"]);
    let settings: Value = serde_json::from_str(&project.read(SETTINGS)).unwrap();
    let allowed = settings["permissions"]["allow"].as_array().unwrap();
    for rule in ["Bash(four-loops ask *)", "Bash(four-loops keep *)"] {
        assert!(allowed.contains(&json!(rule)), "{rule}: {allowed:?}");
    }
    // Without a matcher, so that every agent's end is one.
    let hook = json!([{ "hooks": [{ "type": "command", "command": "four-loops hook claude", "timeout": 10 }] }]);
    for event in ["Stop", "SubagentStop"] {
        assert_eq!(settings["hooks"][event], hook, "{event}");
    }
}

/// Claude Code asks the hook of the tools that a matcher names, and of no other.
#[test]
fn the_settings_ask_the_hook_of_each_tool_that_it_answers() {
    let project = Project::new();
    project.ok(&["init", "rust"]);
    let settings: Value = serde_json::from_str(&project.read(SETTINGS)).unwrap();
    for (event, tools) in
        [("PreToolUse", "Edit|Write|Bash|StructuredOutput|SubagentHandback"), ("PostToolUse", "Edit|Write")]
    {
        let entries = settings["hooks"][event].as_array().unwrap().iter();
        let found: Vec<_> = entries.map(|entry| [&entry["matcher"], &entry["hooks"][0]["command"]]).collect();
        let expected = [tools, "AskUserQuestion"].map(|tools| [json!(tools), json!("four-loops hook claude")]);
        assert_eq!(found, expected.each_ref().map(|entry| entry.each_ref()), "{event}");
    }
}

/// A project that an earlier version set up gets the entry of the dialog, and keeps the others as they are.
#[test]
fn settings_without_the_dialog_get_its_entry_alone() {
    let project = Project::new();
    project.ok(&["init", "rust"]);
    let given: Value = serde_json::from_str(&project.read(SETTINGS)).unwrap();
    let mut earlier = given.clone();
    for event in ["PreToolUse", "PostToolUse"] {
        earlier["hooks"][event].as_array_mut().unwrap().truncate(1);
    }
    project.write(SETTINGS, &earlier.to_string());
    project.ok(&["init", "rust"]);
    assert_eq!(serde_json::from_str::<Value>(&project.read(SETTINGS)).unwrap(), given);
}

/// The files that these rules name: Claude Code reads them as git reads its own patterns, from the folder where the
/// session starts.
fn patterns(project: &Project, rules: &[&str]) -> ignore::gitignore::Gitignore {
    let mut patterns = ignore::gitignore::GitignoreBuilder::new(project.root());
    for rule in rules {
        patterns.add_line(None, rule).unwrap();
    }
    patterns.build().unwrap()
}

/// Claude Code asks its rules about the file that a copy would make if its target were a folder.
#[test]
fn the_deny_rules_let_the_copy_that_begins_a_proposal() {
    let project = Project::new();
    project.ok(&["init", "rust"]);
    let settings = project.read(SETTINGS);
    let rules = ["**/src/*/CONCEPT.md", "**/src/*/CONCEPT.als"];
    assert!(rules.iter().all(|rule| settings.contains(&format!("\"Edit({rule})\""))), "{settings}");
    let patterns = patterns(&project, &rules);
    for proposal in ["src/run/CONCEPT.proposed.md/CONCEPT.md", "src/run/CONCEPT.proposed.als/CONCEPT.als"] {
        assert!(!patterns.matched(proposal, false).is_ignore(), "{proposal}");
    }
    // For that, an entry that lies deeper is guarded by the hook alone.
    let deeper = "src/groceries/album/CONCEPT.md";
    assert!(!patterns.matched(deeper, false).is_ignore());
    assert!(refused(&project, "Edit", json!({ "file_path": project.root().join(deeper) })));
}

/// Claude Code reads the rules of commands as a beginning before `*`.
#[test]
fn the_deny_rules_and_the_hook_name_the_same() {
    let project = Project::new();
    project.ok(&["init", "rust"]);
    project.commit("Take four-loops up");
    project.git(&["worktree", "add", "-q", ".worktree/x"]);
    let settings: Value = serde_json::from_str(&project.read(SETTINGS)).unwrap();
    let rules: Vec<&str> =
        settings["permissions"]["deny"].as_array().unwrap().iter().map(|rule| rule.as_str().unwrap()).collect();
    let named = |tool: &str| -> Vec<&str> {
        let rules = rules.iter().filter_map(|rule| rule.strip_prefix(tool)?.strip_prefix('(')?.strip_suffix(')'));
        rules.collect()
    };
    assert_eq!(named("Edit").len() + named("Bash").len(), rules.len());

    let patterns = patterns(&project, &named("Edit"));
    for (file, owners) in [
        ("src/run/CONCEPT.md", true),
        ("src/run/CONCEPT.als", true),
        (".four-loops/accepted/run.toml", true),
        (".four-loops/questions/run-ends-once.toml", true),
        ("src/run/CONCEPT.proposed.md", false),
        ("src/run/CONCEPT.proposed.als", false),
        ("src/run/mod.rs", false),
        ("tests/other/CONCEPT.md", false),
        ("docs/CONCEPT.als", false),
        ("four-loops.toml", false),
        ("AGENTS.md", false),
    ] {
        for place in [file.to_owned(), format!(".worktree/x/{file}")] {
            assert_eq!(patterns.matched(&place, false).is_ignore(), owners, "the rules, {place}");
            let file = project.root().join(&place);
            assert_eq!(refused(&project, "Edit", json!({ "file_path": file })), owners, "the hook, {place}");
        }
    }

    let begins = |command: &str| named("Bash").iter().any(|rule| command.starts_with(rule.trim_end_matches('*')));
    for (command, owners) in [
        ("four-loops accept", true),
        ("four-loops accept run", true),
        ("four-loops decline run", true),
        ("four-loops journal mark 3 right", true),
        ("four-loops journal", false),
        ("four-loops check", false),
        ("four-loops page", false),
        ("four-loops question answer run-ends-once --choice 1", false),
    ] {
        assert_eq!(begins(command), owners, "the rules, {command}");
        assert_eq!(refused(&project, "Bash", json!({ "command": command })), owners, "the hook, {command}");
    }
}
