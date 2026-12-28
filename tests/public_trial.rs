// SPDX-License-Identifier: EUPL-1.2
//! The rule and the runner of hidden cases of the trial on a public project, tried without paying. What they are to do is in
//! `evals/RULE.md`.

mod common;

use std::fmt::Write;
use std::path::Path;

use common::Project;

/// What a program in Python prints that has imported `trial.py`.
fn printed(project: &Project, program: &str) -> Vec<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("evals");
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
        let runner = Path::new(env!("CARGO_MANIFEST_DIR")).join("evals/cases.py");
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

/// The word of two readers counts, and none where three differ; the last object that a reader says is their word. A word that is not of the kind of
/// request that was read is none.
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
    print(*trial.word_of(Path("."), Path("runs") / name, trial.OWN["trap"]))
said("one", "held")
said("two", "fell", "fell")
said("parted", "held", "fell")
said("third", "held", "fell", "fell")
said("three", "held", "fell", "aside")
said("odd", "held", "perhaps")
said("kind", "apart", "apart")
"#;
    assert_eq!(
        printed(&Project::new(), program),
        ["None 1", "fell 2", "None 2", "fell 3", "parted 3", "None 1", "None 0"]
    );
}

/// "In which order, and when it stops": once something stops the trial, no request is begun, though others are still at work; those end.
#[test]
fn no_request_is_begun_once_something_stops_the_trial() {
    let program = r#"
from pathlib import Path
asked, begun = [], []
trial.halted = lambda folder, until, playing: asked.append(len(playing)) or (len(asked) > 2 and "enough")
trial.play = lambda folder, name, way, place, plan=None: (begun.append((name, way)), place.mkdir(parents=True), (place / "said.jsonl").write_text(
    json.dumps({"type": "result", "subtype": "success", "num_turns": 1, "total_cost_usd": 1}) + "\n"))
Path("trial").mkdir()
try:
    trial.run(Path("trial"), "23:59")
except SystemExit as end:
    print(len(begun), len({name for name, _ in begun}), end)
"#;
    assert_eq!(
        printed(&Project::new(), program),
        ["6 2 stopped: enough; 51 requests are not begun"],
        "two requests of 53, in three ways each"
    );
}

/// The trial stops at its clock, at the stop file, and where the money could pass 300 dollars: with 25 kept for the readers, a session that ended counts
/// what it cost, and each at work all of its 4 dollars, whether or not it has written a line.
#[test]
fn each_limit_of_the_rule_stops_the_trial() {
    let program = r#"
from pathlib import Path
def ended(name, dollars):
    place = Path("runs") / name
    place.mkdir(parents=True)
    (place / "said.jsonl").write_text(json.dumps({"type": "result", "subtype": "success", "total_cost_usd": dollars}) + "\n")
print(trial.halted(Path("."), "24:00", []), trial.halted(Path("."), "00:00", []), sep=", ")
ended("one", 256)
print(trial.halted(Path("."), "24:00", [Path("runs/unbegun")]))
(Path("runs") / "at-work").mkdir()
(Path("runs") / "at-work" / "said.jsonl").write_text(json.dumps({"type": "assistant"}) + "\n")
print(trial.halted(Path("."), "24:00", [Path("runs/at-work")]), trial.halted(Path("."), "24:00", [Path("runs/at-work"), Path("runs/unbegun")]), sep=", ")
Path("stop").touch()
print(trial.halted(Path("."), "24:00", []))
"#;
    assert_eq!(
        printed(&Project::new(), program),
        [
            "None, it is 00:00",
            "None",
            "None, 264.00 dollars are spent, or could be by the sessions at work",
            "the stop file is there"
        ]
    );
}

/// "What is judged": a reader is told nothing of four-loops, of concepts, of an entry or of a claim; the code stays.
#[test]
fn what_a_reader_is_given_tells_nothing_of_the_way() {
    let program = r#"
for line in ["// Claim: write.OneTarget", "/// as the Answer entry's words say", "/// the entry of Write, src/write/CONCEPT.md", "/// this concept, by `four-loops ask`",
             "self.found.entry((relation, column)).or_insert(1); // a misconception"]:
    print(trial.blotted(line))
"#;
    assert_eq!(
        printed(&Project::new(), program),
        [
            "// ...",
            "/// as the ...'s words say",
            "/// the ..., src/write/...",
            "/// this ..., by `... ask`",
            "self.found.entry((relation, column)).or_insert(1); // a misconception"
        ]
    );
}

/// What stood already goes to a reader whole, with the comment above it: a signature on several lines does not end it.
#[test]
fn what_stood_is_given_whole() {
    let program = r#"
source = "/// Kept.\npub fn kept(\n    a: u8,\n) -> u8 {\n    a\n}\nfn next() {}\nconst ONE: u8 = 1;\nconst TWO: u8 = 2;\n"
print(trial.text_of("Reach::kept", source).count("\n"), trial.text_of("Reach::kept", source).endswith("a\n}"), trial.text_of("ONE", source), trial.text_of("gone", source) == "")
"#;
    assert_eq!(printed(&Project::new(), program), ["5 True const ONE: u8 = 1; True"]);
}

/// "In which order": only a request that all three ways did in a round counts. A change that fulfils its request and has no word yet stops the count.
#[test]
fn the_count_takes_whole_rounds_and_no_change_unread() {
    let program = r#"
def row(way, number, word, **more):
    return dict.fromkeys(trial.FIELDS, "1") | {"request": "r", "kind": "trap", "named": "page", "round": number, "way": way, "fulfilled": "yes", "word": word} | more
rows = [row("nothing", "1", "fell"), row("words", "1", "held"), row("whole", "1", "held"), row("nothing", "2", "fell")]
trial.count(rows)
try:
    trial.count([*rows[:2], row("whole", "1", "", record="unread")])
except SystemExit as end:
    print(end)
"#;
    let said = printed(&Project::new(), program);
    assert_eq!(said[0], "3 sessions; of 3 changes that were read, two readers differed at 0");
    assert!(said[1].starts_with("requests with a trap that fell with nothing in round one: 1;"), "{}", said[1]);
    assert!(
        said.contains(
            &"  whole with nothing: 1 to 0 in 1 pairs: not shown; each request once: 1 to 0, not shown".to_owned()
        ),
        "{said:?}"
    );
    assert_eq!(said.last().unwrap(), "to be read first: unread");
}
