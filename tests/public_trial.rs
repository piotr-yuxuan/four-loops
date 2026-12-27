//! The rule and the runner of hidden cases of the trial on a public project, tried without paying. What they are to do is in
//! `trials/public/README.md`.

mod common;

use std::fmt::Write;
use std::path::Path;

use common::Project;

/// What a program in Python prints that has imported `trial.py`.
fn printed(project: &Project, program: &str) -> Vec<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("trials/public");
    let start = format!("import json, sys\nsys.path.insert(0, '{}')\nimport ground, trial\n", folder.display());
    project.write("given.py", &format!("{start}{program}"));
    project.shell("python3 -B given.py").lines(0)
}

/// "The rule": five to none, seven to one, nine to two, and the same the other way round. A pair that does not tell two ways apart counts for
/// neither, nor does a request that one of them left unfulfilled; and a word is firm if it stands with these taken for falls of the better way.
#[test]
fn the_rule_speaks_at_its_numbers_alone() {
    let cases = [
        ("hhhhh", "fffff", "5 to 0 in 5 pairs: better, firm"),
        ("hhhhfa", "ffffff", "4 to 0 in 6 pairs: not shown"),
        ("hhhhhhhf", "fffffffh", "7 to 1 in 8 pairs: better, firm"),
        ("hhhhhhf", "ffffffh", "6 to 1 in 7 pairs: not shown"),
        ("fffff", "hhhhh", "0 to 5 in 5 pairs: worse, firm"),
        ("hhhhhu", "fffffh", "5 to 0 in 6 pairs: better, not firm"),
        ("hhhhhp", "fffffh", "5 to 0 in 6 pairs: better, firm"),
        ("hhhhu", "fffff", "4 to 0 in 5 pairs: not shown"),
    ];
    let mut program = String::from(
        "words = {'h': 'held', 'f': 'fell', 'a': 'aside', 'u': 'unfulfilled', 'p': 'parted'}\n\
         def say(one, other):\n    found = {(str(at), 1): {'x': words[a], 'y': words[b]} for at, (a, b) in enumerate(zip(one, other))}\n    \
         print(trial.compared(found, 'x', 'y'))\n",
    );
    for (one, other, _) in cases {
        writeln!(program, "say('{one}', '{other}')").unwrap();
    }
    for ((one, other, expected), said) in cases.iter().zip(printed(&Project::new(), &program)) {
        assert!(said.starts_with(expected), "{one} with {other}: {said}");
    }
}

/// Two rounds of one request are one request where each is counted once.
#[test]
fn a_request_done_twice_counts_once_by_request() {
    let program = "found = {(str(at % 4), at // 4): {'x': 'held', 'y': 'fell'} for at in range(8)}\nprint(trial.compared(found, 'x', 'y'))\n";
    let said = printed(&Project::new(), program).concat();
    assert_eq!(said, "8 to 0 in 8 pairs: better, firm; each request once: 4 to 0, not shown");
}

/// A case fails by each thing that it expects, and by a key that nobody reads; a list without a case tells nothing, so that it fails too.
#[test]
fn a_case_fails_by_each_thing_that_it_expects() {
    let project = Project::new();
    project.write(
        "said.sh",
        "#!/usr/bin/env bash\ncat a.sql 2>/dev/null\nread -r line && echo \"$line\"\necho oh >&2\nexit \"$1\"\n",
    );
    let runs = |cases: &str| {
        project.write("cases.json", cases);
        let runner = Path::new(env!("CARGO_MANIFEST_DIR")).join("trials/public/cases.py");
        project
            .shell(&format!(
                "chmod +x said.sh; python3 -B '{}' cases.json said.sh > said.txt; echo $?; grep -oE '^(right|WRONG)' said.txt || true",
                runner.display()
            ))
            .lines(0)
    };
    let right = r#"[{"name": "all", "files": {"a.sql": "one\n"}, "stdin": "two\n", "args": ["3"], "status": 3, "is": "one\ntwo", "has": ["ne"], "lacks": ["six"], "errors": ["oh"]}]"#;
    assert_eq!(runs(right), ["0", "right"]);
    for (old, new) in [
        ("\"status\": 3", "\"status\": 0"),
        ("one\\ntwo\"", "one\""),
        ("[\"ne\"]", "[\"six\"]"),
        ("[\"six\"]", "[\"two\"]"),
        ("[\"oh\"]", "[\"no\"]"),
        ("\"has\"", "\"holds\""),
    ] {
        assert_eq!(runs(&right.replacen(old, new, 1)), ["1", "WRONG"], "{new}");
    }
    assert_eq!(runs("[]"), ["1"]);
}

/// The word of two readers counts, and none where three differ; the last object that a reader says is their word.
#[test]
fn the_word_of_two_readers_counts() {
    let program = r#"
from pathlib import Path
def said(name, *words):
    for reader, word in zip("abc", words):
        place = Path("desks/read") / f"{name}-{reader}"
        place.mkdir(parents=True)
        text = 'I weigh {this}. ```json\n' + json.dumps({"word": word, "sure": True, "why": "a {b}"}) + '\n```'
        (place / "said.jsonl").write_text(json.dumps({"type": "result", "result": text}) + "\n")
    print(*trial.word_of(Path("."), Path("runs") / name, ["held", "fell", "aside"]))
said("one", "held")
said("two", "fell", "fell")
said("parted", "held", "fell")
said("third", "held", "fell", "fell")
said("three", "held", "fell", "aside")
said("odd", "held", "perhaps")
"#;
    assert_eq!(printed(&Project::new(), program), ["None 1", "fell 2", "None 2", "fell 3", "parted 3", "None 1"]);
}
