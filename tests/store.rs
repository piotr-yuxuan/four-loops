//! The store's policy, its integrity and the commands that settle records, through the binary
//! on scratch projects: every cell of the table of the plan's decision 7, tampering found by
//! `check`, `restore` from HEAD, `write` undone when refused, line endings, `ack`, `decision
//! settle` and `difference close`. The specification is one signature, which Alloy checks
//! once for the whole run, since the tests share a cache.

mod common;

use common::Project;

const RULING: &str =
    "id = \"R1\"\nkind = \"ruling\"\nstatus = \"accepted\"\ntitle = \"A relation has named columns\"\n";
/// A ruling that awaits the owner's acceptance.
const PROPOSAL: &str = "id = \"R2\"\nkind = \"ruling\"\nstatus = \"proposed\"\ntitle = \"A view is a relation\"\n";
/// An open question recorded while the store was frozen, which awaits the owner.
const QUESTION: &str =
    "id = \"Q1\"\nkind = \"open-question\"\nstatus = \"open\"\ntitle = \"Is a view a relation?\"\npending = true\n";
/// A difference recorded while the store was frozen, which awaits the owner.
const DIFFERENCE: &str = "id = \"D1\"\nconcepts = [\"Relation\"]\nclass = \"code-defect\"\n\
                          summary = \"Quoted columns are dropped\"\ndisposition = \"acknowledged\"\npending = true\n";
/// A provisional entry: English only, so that no specification is needed to approve it.
const ENTRY: &str = "+++\nconcept = \"Relation\"\ntier = \"kernel\"\n+++\n\n# Relation\n\nA named set of rows.\n";
const CODE: &str = "[concept.Relation]\nhome = [\"Relation\"]\n";
const BASELINE: &str =
    "[[accepted]]\nrule = \"homeless\"\nname = \"Old\"\n\n[[accepted]]\nrule = \"retired\"\nname = \"Holder\"\n";
/// The specification: one signature, which needs no entry, so that the store passes its check.
const SPEC: &str = "--@ four-loops/aux\nsig Relation {}\n";
const SHRINKS: &str = "the baseline only shrinks: four-loops sweep --write-baseline on an open store accepts \
                       current violations, for the owner to approve";
const LOCK: &str = ".concepts/concepts.lock";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Open,
    Frozen,
}

/// A project whose store holds a file of every kind, adopted and committed, in a state: HEAD
/// holds the texts against which the policy compares a change.
fn project(state: State) -> Project {
    common::alloy();
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    let files = [
        ("decisions/R1.toml", RULING),
        ("decisions/Q1.toml", QUESTION),
        ("differences/D1.toml", DIFFERENCE),
        ("relation.en-GB.md", ENTRY),
        ("code.toml", CODE),
        ("baseline.toml", BASELINE),
        ("kernel.als", SPEC),
    ];
    for (path, text) in files {
        project.write(&format!(".concepts/{path}"), text);
    }
    // Committed before it is adopted, the baseline gains nothing: HEAD holds its entries.
    project.commit("Write the store");
    project.ok(&["adopt", "--decision", "R1"]);
    if state == State::Frozen {
        project.ok(&["freeze"]);
    }
    project.commit("Adopt the store");
    project
}

/// Runs four-loops to attempt a change: Ok when the change is recorded, else the reason it is
/// refused, given with exit status 1 and the lock left as it was.
fn attempt(project: &Project, args: &[&str], input: &str) -> Result<(), String> {
    let lock = project.read(LOCK);
    let run = project.run(args, input);
    match run.code() {
        0 => Ok(()),
        1 => {
            assert_eq!(project.read(LOCK), lock, "four-loops {args:?} was refused, yet the lock changed");
            Err(run.stderr())
        }
        code => panic!("four-loops {args:?} exited with {code}:\n{}", run.stderr()),
    }
}

/// Deletes a file of the store by hand, then attempts to adopt the deletion.
fn delete(project: &Project, path: &str) -> Result<(), String> {
    std::fs::remove_file(project.root().join(".concepts").join(path)).unwrap();
    attempt(project, &["adopt", path], "")
}

/// A field of a file of the store, read as plain TOML.
fn field(project: &Project, path: &str, key: &str) -> Option<toml::Value> {
    let table: toml::Table = toml::from_str(&project.read(&format!(".concepts/{path}"))).unwrap();
    table.get(key).cloned()
}

/// Whether a record awaits the owner's acknowledgement: its field `pending`, false when absent.
fn pending(project: &Project, path: &str) -> bool {
    field(project, path, "pending").and_then(|value| value.as_bool()).unwrap_or(false)
}

/// Today's date in UTC.
fn today() -> String {
    let date = time::OffsetDateTime::now_utc().date();
    format!("{:04}-{:02}-{:02}", date.year(), u8::from(date.month()), date.day())
}

#[test]
fn the_specification_changes_only_while_open_citing_an_accepted_ruling() {
    let edited = SPEC.replace("{}", "{ columns: set Relation }");
    let open = project(State::Open);
    assert!(attempt(&open, &["write", "kernel.als"], &edited).is_err(), "no ruling cited");
    assert_eq!(attempt(&open, &["write", "kernel.als", "--decision", "R1"], &edited), Ok(()));
    let frozen = project(State::Frozen);
    assert!(attempt(&frozen, &["write", "kernel.als", "--decision", "R1"], &edited).is_err());
    assert!(attempt(&frozen, &["write", "view.als", "--decision", "R1"], SPEC).is_err());
    assert!(delete(&frozen, "kernel.als").is_err());
}

/// A shell's mistake, such as a pipe from a file that is not there, empties no file.
#[test]
fn a_write_of_nothing_is_refused() {
    let open = project(State::Open);
    for empty in ["", "\n"] {
        let refused = attempt(&open, &["write", "kernel.als", "--decision", "R1"], empty);
        assert!(refused.unwrap_err().contains("nothing to write to kernel.als"), "{empty:?}");
        assert_eq!(open.read(".concepts/kernel.als"), SPEC);
    }
}

/// The specification of a new concept comes before its entry, so that a home already given to it
/// refuses nothing; the store's check still says that the concept is missing.
#[test]
fn a_home_waits_for_its_concept_without_refusing_the_specification() {
    let open = project(State::Open);
    let code = open.read(".concepts/code.toml");
    let bound = format!("{code}\n[concept.View]\nhome = [\"View\"]\n");
    assert_eq!(attempt(&open, &["write", "code.toml"], &bound), Ok(()));
    let edited = SPEC.replace("{}", "{ columns: set Relation }");
    assert_eq!(attempt(&open, &["write", "kernel.als", "--decision", "R1"], &edited), Ok(()));
    assert!(open.run(&["check"], "").stdout().contains("binds View, which the store does not define"));
}

#[test]
fn translations_change_only_while_open() {
    let redrafted = ENTRY.replace("A named set of rows.", "A named set of rows with named columns.");
    let open = project(State::Open);
    assert_eq!(attempt(&open, &["write", "relation.en-GB.md"], &redrafted), Ok(()));
    let frozen = project(State::Frozen);
    assert!(attempt(&frozen, &["write", "relation.en-GB.md"], &redrafted).is_err());
    assert!(attempt(&frozen, &["write", "view.en-GB.md"], &ENTRY.replace("Relation", "View")).is_err());
    assert!(delete(&frozen, "relation.en-GB.md").is_err());
}

/// A store is frozen only when it passes its check (`docs/reference/commands.md`): a change not
/// adopted, or a `code.toml` that binds a concept the store does not define, keeps it open and
/// its lock as it was, until mended.
#[test]
fn a_frozen_store_takes_more_words_to_avoid_and_nothing_else_of_an_entry() {
    let avoiding =
        |words: &str| ENTRY.replace("tier = \"kernel\"\n", &format!("tier = \"kernel\"\navoid = [{words}]\n"));
    let frozen = project(State::Frozen);
    let write = |text: &str| attempt(&frozen, &["write", "relation.en-GB.md"], text);
    assert_eq!(write(&avoiding("\"object\"")), Ok(()));
    assert_eq!(write(&avoiding("\"object\", { word = \"node\", use = [\"relation\"] }")), Ok(()));
    let diff = frozen.ok(&["diff", "HEAD"]);
    assert!(
        diff.contains("## Words to avoid\n\n- added Relation: node (say relation)\n- added Relation: object\n"),
        "{diff}"
    );
    frozen.commit("Avoid two words");
    for text in [
        avoiding("\"object\""),
        avoiding("\"object\", \"vertex\""),
        avoiding("\"object\", { word = \"node\", use = [\"relation\"] }, \"vertex\"").replace("A named", "One named"),
        avoiding("\"object\", { word = \"node\", use = [\"relation\"] }, \"vertex\"").replace("kernel", "part"),
    ] {
        assert!(write(&text).unwrap_err().contains("frozen"), "{text}");
    }
}

#[test]
fn freeze_refuses_a_store_whose_check_fails() {
    let project = project(State::Open);
    project.write(".concepts/relation.en-GB.md", &ENTRY.replace("rows", "tuples"));
    let refused = attempt(&project, &["freeze"], "").unwrap_err();
    assert!(refused.contains("relation.en-GB.md was edited outside four-loops"), "{refused}");
    project.ok(&["restore", "relation.en-GB.md"]);
    assert_eq!(attempt(&project, &["write", "code.toml"], "[concept.Ghost]\nhome = [\"Ghost\"]\n"), Ok(()));
    let refused = attempt(&project, &["freeze"], "").unwrap_err();
    assert!(refused.contains("code.toml binds Ghost"), "{refused}");
    assert_eq!(field(&project, "concepts.lock", "state"), Some("open".into()));
    assert_eq!(attempt(&project, &["write", "code.toml"], CODE), Ok(()));
    assert_eq!(attempt(&project, &["freeze"], ""), Ok(()));
    assert_eq!(field(&project, "concepts.lock", "state"), Some("frozen".into()));
}

/// Naming an entry that has not changed approves it again: an edit, which a frozen store
/// refuses.
#[test]
fn an_entry_named_unchanged_is_an_edit_that_only_an_open_store_records() {
    let open = project(State::Open);
    assert_eq!(attempt(&open, &["adopt", "relation.en-GB.md"], ""), Ok(()));
    let frozen = project(State::Frozen);
    assert!(attempt(&frozen, &["adopt", "relation.en-GB.md"], "").is_err());
}

/// An entry is approved against the specification as it is, so the specification's changes
/// are recorded first, or adopted in the same call.
#[test]
fn an_entry_is_approved_only_against_a_recorded_specification() {
    let project = project(State::Open);
    project.write(".concepts/kernel.als", &SPEC.replace("{}", "{ columns: set Relation }"));
    // An entry that translates declarations is stamped from the specification.
    let translating = ENTRY.replace("tier = \"kernel\"\n", "tier = \"kernel\"\nalloy = [\"Relation\"]\n");
    project.write(".concepts/relation.en-GB.md", &translating);
    let refused = attempt(&project, &["adopt", "relation.en-GB.md"], "").unwrap_err();
    assert!(refused.contains("kernel.als"), "{refused}");
    // A provisional entry translates nothing, so no specification stamps it.
    project.ok(&["restore", "relation.en-GB.md"]);
    assert_eq!(attempt(&project, &["adopt", "relation.en-GB.md"], ""), Ok(()));
    let both = ["adopt", "kernel.als", "relation.en-GB.md", "--decision", "R1"];
    assert_eq!(attempt(&project, &both, ""), Ok(()));
}

/// A decision that the owner has not taken changes freely while the store is open.
#[test]
fn proposals_and_questions_change_in_any_way_while_open() {
    let open = project(State::Open);
    assert_eq!(attempt(&open, &["write", "decisions/R2.toml"], PROPOSAL), Ok(()));
    assert_eq!(attempt(&open, &["write", "decisions/R2.toml"], &PROPOSAL.replace("A view", "A table")), Ok(()));
    assert_eq!(delete(&open, "decisions/R2.toml"), Ok(()));
    assert_eq!(attempt(&open, &["write", "decisions/Q1.toml"], &QUESTION.replace("a view", "a table")), Ok(()));
    assert_eq!(delete(&open, "decisions/Q1.toml"), Ok(()));
}

#[test]
fn a_frozen_store_records_only_new_decisions_that_await_the_owner() {
    let frozen = project(State::Frozen);
    assert_eq!(attempt(&frozen, &["write", "decisions/R2.toml"], PROPOSAL), Ok(()));
    frozen.commit("Propose");
    assert!(attempt(&frozen, &["write", "decisions/R2.toml"], &PROPOSAL.replace("A view", "A table")).is_err());
    assert_eq!(attempt(&frozen, &["write", "decisions/Q2.toml"], &QUESTION.replace("Q1", "Q2")), Ok(()));
    let not_pending = QUESTION.replace("Q1", "Q3").replace("pending = true\n", "");
    assert!(attempt(&frozen, &["write", "decisions/Q3.toml"], &not_pending).is_err());
    let settled = QUESTION.replace("Q1", "Q4").replace("\"open\"", "\"settled\"");
    assert!(attempt(&frozen, &["write", "decisions/Q4.toml"], &settled).is_err());
    let ruling = format!("{}pending = true\n", RULING.replace("R1", "R3"));
    assert!(attempt(&frozen, &["write", "decisions/R3.toml"], &ruling).is_err());
    assert!(attempt(&frozen, &["write", "decisions/R1.toml"], &RULING.replace("named columns", "columns")).is_err());
    assert!(delete(&frozen, "decisions/R1.toml").is_err());
}

/// What is recorded but not committed cannot be acknowledged yet, and the refusal says what to do.
#[test]
fn a_frozen_store_acknowledges_a_record_once_it_is_committed() {
    let frozen = project(State::Frozen);
    let records =
        [("decisions/Q5.toml", QUESTION.replace("Q1", "Q5")), ("differences/D5.toml", DIFFERENCE.replace("D1", "D5"))];
    for (path, text) in &records {
        assert_eq!(attempt(&frozen, &["write", path], text), Ok(()));
    }
    for id in ["Q5", "D5"] {
        let refused = attempt(&frozen, &["ack", id], "").unwrap_err();
        assert!(refused.contains("acknowledged once it is committed"), "{refused}");
    }
    frozen.commit("Record");
    for id in ["Q5", "D5"] {
        assert_eq!(attempt(&frozen, &["ack", id], ""), Ok(()));
    }
}

#[test]
fn differences_change_in_any_way_while_open() {
    let open = project(State::Open);
    let acknowledged = DIFFERENCE.replace("D1", "D2").replace("pending = true\n", "");
    assert_eq!(attempt(&open, &["write", "differences/D2.toml"], &acknowledged), Ok(()));
    assert_eq!(attempt(&open, &["write", "differences/D1.toml"], &DIFFERENCE.replace("dropped", "lost")), Ok(()));
    assert_eq!(delete(&open, "differences/D1.toml"), Ok(()));
}

#[test]
fn a_frozen_store_records_only_new_differences_pending() {
    let frozen = project(State::Frozen);
    assert_eq!(attempt(&frozen, &["write", "differences/D2.toml"], &DIFFERENCE.replace("D1", "D2")), Ok(()));
    let not_pending = DIFFERENCE.replace("D1", "D3").replace("pending = true\n", "");
    assert!(attempt(&frozen, &["write", "differences/D3.toml"], &not_pending).is_err());
    assert!(attempt(&frozen, &["write", "differences/D1.toml"], &DIFFERENCE.replace("dropped", "lost")).is_err());
    assert!(delete(&frozen, "differences/D1.toml").is_err());
}

/// The two roles of a difference, in the words of the table of `docs/reference/store.md`, each
/// with its classes.
const ROLES: [(&str, &[&str]); 2] = [
    ("the code cannot or should not follow the concept yet", &["code-defect", "aspiration", "intended-gap"]),
    ("the concept itself is wrong", &["definition-defect"]),
];
const CLASSES: [&str; 4] = ["code-defect", "definition-defect", "aspiration", "intended-gap"];

/// A frozen store's refusals say how a need is recorded meanwhile: with `difference new`, in
/// one of the two roles, each on a line with its own classes, and for the second the open
/// question to record; all but its refusal of a change to a difference, whose author is
/// recording one already. `difference new --help` gives each class its role.
#[test]
fn a_frozen_store_names_the_two_roles_of_a_difference() {
    let frozen = project(State::Frozen);
    let refusals = [
        attempt(&frozen, &["write", "kernel.als", "--decision", "R1"], &SPEC.replace("{}", "{ c: set Relation }")),
        attempt(&frozen, &["write", "relation.en-GB.md"], &ENTRY.replace("rows", "tuples")),
        attempt(&frozen, &["write", "decisions/Q1.toml"], &QUESTION.replace("a view", "a table")),
        attempt(&frozen, &["write", "four-loops.toml"], "[spec]\nscope = 4\n"),
    ];
    for refusal in refusals {
        let refusal = refusal.unwrap_err();
        assert!(refusal.contains("`four-loops difference new`"), "{refusal}");
        for (role, classes) in ROLES {
            let line = refusal.lines().find(|line| line.contains(role));
            let named: Vec<&str> =
                CLASSES.into_iter().filter(|class| line.is_some_and(|l| l.contains(class))).collect();
            assert_eq!(named, classes, "{role}:\n{refusal}");
        }
        assert!(refusal.lines().any(|l| l.contains(ROLES[1].0) && l.contains("--kind open-question")), "{refusal}");
    }
    let refusal = attempt(&frozen, &["write", "differences/D1.toml"], &DIFFERENCE.replace("dropped", "lost"));
    let refusal = refusal.unwrap_err();
    assert!(ROLES.iter().all(|(role, _)| !refusal.contains(role)), "{refusal}");
    let help = frozen.ok(&["difference", "new", "--help"]);
    for (role, classes) in ROLES {
        for class in classes {
            let line = help.lines().find(|line| line.trim_start().starts_with(&format!("- {class}:")));
            assert!(line.is_some_and(|line| line.to_lowercase().contains(role)), "{class}:\n{help}");
        }
    }
}

/// The policy reads the change, whichever command makes it: the hook is what keeps `four-loops
/// ack` from agents.
#[test]
fn an_acknowledgement_is_accepted_in_either_state() {
    let records = [("decisions/Q1.toml", QUESTION, "Is a view"), ("differences/D1.toml", DIFFERENCE, "Quoted")];
    for state in [State::Open, State::Frozen] {
        let project = project(state);
        for (path, text, words) in records {
            let acknowledged = text.replace("pending = true\n", "");
            let more = acknowledged.replace(words, "Other");
            if state == State::Frozen {
                assert!(attempt(&project, &["write", path], &more).is_err(), "{path}: more than an acknowledgement");
            }
            assert_eq!(attempt(&project, &["write", path], &acknowledged), Ok(()), "{state:?}: {path}");
        }
    }
}

#[test]
fn the_code_binding_changes_in_either_state() {
    for state in [State::Open, State::Frozen] {
        let project = project(state);
        let operations = format!("{CODE}operations = [\"rows: the rows of a relation\"]\n");
        assert_eq!(attempt(&project, &["write", "code.toml"], &operations), Ok(()), "{state:?}");
        assert_eq!(delete(&project, "code.toml"), Ok(()), "{state:?}");
    }
}

#[test]
fn the_baseline_only_shrinks_in_either_state() {
    let grown = format!("{BASELINE}\n[[accepted]]\nrule = \"rejected\"\nname = \"NodeList\"\n");
    let shrunk = "[[accepted]]\nrule = \"homeless\"\nname = \"Old\"\n";
    for state in [State::Open, State::Frozen] {
        let project = project(state);
        let refused = attempt(&project, &["write", "baseline.toml"], &grown).unwrap_err();
        assert!(refused.contains(SHRINKS), "{state:?}: {refused}");
        project.write(".concepts/baseline.toml", &grown);
        let refused = attempt(&project, &["adopt", "baseline.toml"], "").unwrap_err();
        assert!(refused.contains(SHRINKS), "{state:?}: {refused}");
        assert_eq!(attempt(&project, &["write", "baseline.toml"], shrunk), Ok(()), "{state:?}");
        assert_eq!(delete(&project, "baseline.toml"), Ok(()), "{state:?}");
        project.commit("Remove the baseline");
        // Against a HEAD that holds no baseline, every entry is new.
        let refused = attempt(&project, &["write", "baseline.toml"], shrunk).unwrap_err();
        assert!(refused.contains(SHRINKS), "{state:?}: {refused}");
    }
}

#[test]
fn sweep_write_baseline_alone_adds_to_the_baseline_and_only_while_open() {
    let entries = |project: &Project| -> Vec<(String, String)> {
        let accepted = field(project, "baseline.toml", "accepted").unwrap();
        let entry = |value: &toml::Value, key: &str| value.get(key).and_then(toml::Value::as_str).unwrap().to_owned();
        accepted.as_array().unwrap().iter().map(|value| (entry(value, "rule"), entry(value, "name"))).collect()
    };
    let open = project(State::Open);
    open.write("src/lib.rs", "pub struct Fresh;\n");
    open.ok(&["sweep", "--write-baseline"]);
    // An entry that HEAD's baseline lacks; the sweep's other rules may add more.
    assert!(entries(&open).contains(&("homeless".to_owned(), "Fresh".to_owned())), "{:?}", entries(&open));
    assert_eq!(open.run(&["check"], "").code(), 0, "the lock records the new baseline");
    let frozen = project(State::Frozen);
    frozen.write("src/lib.rs", "pub struct Fresh;\n");
    let (lock, baseline) = (frozen.read(LOCK), frozen.read(".concepts/baseline.toml"));
    let run = frozen.run(&["sweep", "--write-baseline"], "");
    assert_ne!(run.code(), 0, "{}", run.stdout());
    assert_eq!((frozen.read(LOCK), frozen.read(".concepts/baseline.toml")), (lock, baseline));
}

#[test]
fn settings_and_boilerplate_change_only_while_open() {
    for (state, accepted) in [(State::Open, true), (State::Frozen, false)] {
        let project = project(state);
        let readme = format!("{}\nSee `four-loops --help`.\n", project.read(".concepts/README.md"));
        let ignored = format!("{}notes/\n", project.read(".concepts/.gitignore"));
        let settings = "locale = \"en-GB\"\n[spec]\nscope = 4\n";
        let changes = [("four-loops.toml", settings), ("README.md", &readme), (".gitignore", &ignored)];
        for (path, text) in changes {
            assert_eq!(attempt(&project, &["write", path], text).is_ok(), accepted, "{state:?}: {path}");
        }
    }
}

#[test]
fn settings_code_and_a_baseline_that_do_not_parse_are_refused() {
    let project = project(State::Open);
    // Each change passes the policy: the settings and the code may change while open, and
    // the baseline loses an entry. Only the unknown key is wrong.
    let unknown_keys = [
        ("four-loops.toml", "[spec]\nscoop = 4\n"),
        ("code.toml", "[concept.Relation]\nhomes = [\"Relation\"]\n"),
        ("baseline.toml", "[[accepted]]\nrule = \"homeless\"\nname = \"Old\"\nwhy = \"legacy\"\n"),
    ];
    for (path, text) in unknown_keys {
        assert!(attempt(&project, &["write", path], text).is_err(), "{path}");
        project.write(&format!(".concepts/{path}"), text);
        assert!(attempt(&project, &["adopt", path], "").is_err(), "{path}, edited by hand");
        project.ok(&["restore", path]);
    }
}

/// The settings' header opens every TOML file that four-loops writes: a record, the baseline,
/// and the lock, above the lock's own line.
#[test]
fn the_header_opens_every_toml_file_that_four_loops_writes() {
    let header = "# SPDX-License-Identifier: EUPL-1.2";
    let project = project(State::Open);
    let settings = format!("header = \"{header}\"\nlocale = \"en-GB\"\n");
    assert_eq!(attempt(&project, &["write", "four-loops.toml"], &settings), Ok(()));
    project.ok(&["decision", "new", "--id", "R2", "--title", "A relation's columns are named"]);
    project.write("src/lib.rs", "pub struct Fresh;\n");
    project.ok(&["sweep", "--write-baseline"]);
    for path in ["decisions/R2.toml", "baseline.toml", "concepts.lock"] {
        let text = project.read(&format!(".concepts/{path}"));
        assert!(text.starts_with(&format!("{header}\n")), "{path}:\n{text}");
    }
    let second = project.read(LOCK).lines().nth(1).map(str::to_owned);
    assert!(second.as_deref().is_some_and(|line| line.starts_with("# Managed by four-loops")), "{second:?}");
}

/// The lock is replaced whole, through a temporary file and a rename: the lock as it was is
/// never rewritten in place, so that an interruption cannot leave half of it.
#[test]
fn the_lock_is_replaced_whole() {
    let project = project(State::Open);
    let held = project.root().join("held.lock");
    std::fs::hard_link(project.root().join(LOCK), &held).unwrap();
    let before = std::fs::read_to_string(&held).unwrap();
    project.ok(&["freeze"]);
    assert_ne!(project.read(LOCK), before, "the lock records the new state");
    assert_eq!(std::fs::read_to_string(&held).unwrap(), before, "the lock as it was is left whole");
}

/// Settings that parse but would not serve are refused when adopted: a header with a line
/// that is not a comment, no locale or one that is no BCP 47 tag, a scope or a timeout below
/// 1, a confirming scope below the scope, a solver other than those the checks' reference
/// lists.
#[test]
fn settings_that_would_not_serve_are_refused() {
    let project = project(State::Open);
    let unfit = [
        "locale = \"en-GB\"\nheader = \"# SPDX-License-Identifier: EUPL-1.2\\nEUPL-1.2\"\n",
        "locale = \"en-GB\"\n[spec]\nscope = 0\n",
        "locale = \"en-GB\"\n[spec]\nscope = 4\nconfirm_scope = 3\n",
        "locale = \"en-GB\"\n[alloy]\ntimeout = 0\n",
        "locale = \"en-GB\"\n[alloy]\nsolver = \"lingeling\"\n",
        "locale = \"english\"\n",
        "[spec]\nscope = 1\n",
    ];
    for text in unfit {
        assert!(attempt(&project, &["write", "four-loops.toml"], text).is_err(), "{text}");
        project.write(".concepts/four-loops.toml", text);
        assert!(attempt(&project, &["adopt", "four-loops.toml"], "").is_err(), "{text}, edited by hand");
        project.ok(&["restore", "four-loops.toml"]);
    }
    let fit = "header = \"# SPDX-License-Identifier: EUPL-1.2\\n# Copyright\"\nlocale = \"en-GB\"\n\n\
               [spec]\nscope = 1\nconfirm_scope = 1\n\n[alloy]\nsolver = \"sat4j\"\ntimeout = 1\n";
    assert_eq!(attempt(&project, &["write", "four-loops.toml"], fit), Ok(()));
}

/// The lock opens with the header of the settings as they are, adopted or not: one that cannot
/// open it refuses an adoption before any entry is stamped, and the entry stays as it was.
#[test]
fn a_rule_that_cannot_refuse_is_refused_and_a_change_of_one_that_does_is_in_the_diff() {
    let open = project(State::Open);
    let refusing = |rules: &str| format!("locale = \"en-GB\"\n\n[rules]\nrefuse = [{rules}]\n");
    for rule in ["\"advised\"", "\"unknown-home\"", "\"retire\""] {
        assert!(attempt(&open, &["write", "four-loops.toml"], &refusing(rule)).is_err(), "{rule}");
    }
    assert_eq!(attempt(&open, &["write", "four-loops.toml"], &refusing("\"retired\"")), Ok(()));
    let diff = open.ok(&["diff", "HEAD"]);
    assert!(diff.contains("## Rules that refuse\n\n- added `retired`\n"), "{diff}");
    open.write(".concepts/four-loops.toml", &refusing("\"unknown-home\""));
    let run = open.run(&["check"], "");
    assert!(run.stdout().contains("error: settings: four-loops.toml: `[rules] refuse`"), "{}", run.stdout());
}

#[test]
fn a_header_that_cannot_open_the_lock_refuses_before_any_stamp() {
    let project = project(State::Open);
    let entry = ENTRY.replace("tier = \"kernel\"\n", "tier = \"kernel\"\ndigest = \"sha256:00\"\n");
    project.write(".concepts/relation.en-GB.md", &entry);
    project.write(".concepts/four-loops.toml", "header = \"EUPL-1.2\"\n");
    assert!(attempt(&project, &["adopt", "relation.en-GB.md"], "").is_err());
    assert_eq!(project.read(".concepts/relation.en-GB.md"), entry);
}

#[test]
fn only_the_tool_writes_the_lock() {
    for state in [State::Open, State::Frozen] {
        let project = project(state);
        let forged = "version = 1\nstate = \"open\"\n\n[files]\n";
        assert!(attempt(&project, &["write", "concepts.lock"], forged).is_err(), "{state:?}");
    }
}

/// A store written by hand has no lock yet, and adopting it records every file, open; a store
/// whose lock HEAD holds has lost it, and git brings it back, frozen as it was.
#[test]
fn adopt_starts_a_lock_only_where_head_holds_none() {
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    project.ok(&["freeze"]);
    project.commit("Freeze the store");
    std::fs::remove_file(project.root().join(LOCK)).unwrap();
    let run = project.run(&["adopt"], "");
    assert_eq!(run.code(), 1, "{}", run.stdout());
    assert!(run.stderr().contains("git restore"), "{}", run.stderr());
    assert!(!project.root().join(LOCK).exists(), "no lock is started anew");
    project.git(&["restore", LOCK]);
    assert_eq!(field(&project, "concepts.lock", "state"), Some("frozen".into()));
    let written = Project::new();
    written.write(".concepts/decisions/R1.toml", RULING);
    written.commit("Write a store by hand");
    written.ok(&["adopt"]);
    assert_eq!(field(&written, "concepts.lock", "state"), Some("open".into()));
}

#[test]
fn check_names_each_file_changed_by_hand() {
    let project = project(State::Frozen);
    assert_eq!(project.run(&["check"], "").code(), 0);
    project.write(".concepts/decisions/R1.toml", &RULING.replace("named columns", "columns"));
    project.write(".concepts/differences/D2.toml", &DIFFERENCE.replace("D1", "D2"));
    std::fs::remove_file(project.root().join(".concepts/differences/D1.toml")).unwrap();
    let run = project.run(&["check"], "");
    assert_eq!(run.code(), 1, "{}", run.stdout());
    for path in ["decisions/R1.toml", "differences/D2.toml", "differences/D1.toml"] {
        assert!(run.stdout().contains(path), "{path}:\n{}", run.stdout());
    }
}

#[test]
fn a_file_with_no_place_in_the_store_is_named_without_a_command_that_would_refuse_it() {
    let project = project(State::Open);
    project.write(".concepts/notes.txt", "Ideas.\n");
    let run = project.run(&["check"], "");
    assert_eq!(run.code(), 1, "{}", run.stdout());
    assert!(run.stdout().contains("notes.txt has no place in the store"), "{}", run.stdout());
    // `adopt` and `restore` take managed files only.
    assert!(!run.stdout().contains("adopt notes.txt"), "{}", run.stdout());
    assert!(!run.stdout().contains("restore notes.txt"), "{}", run.stdout());
}

#[test]
fn a_copy_with_crlf_line_endings_is_not_tampering() {
    let project = project(State::Frozen);
    let crlf = RULING.replace('\n', "\r\n");
    project.write(".concepts/decisions/R1.toml", &crlf);
    let run = project.run(&["check"], "");
    assert_eq!(run.code(), 0, "{}", run.stdout());
    // Committed with CRLF, HEAD still holds the recorded version, which restore returns.
    project.commit("Check out with CRLF");
    project.write(".concepts/decisions/R1.toml", "tampered\n");
    assert_eq!(attempt(&project, &["restore", "decisions/R1.toml"], ""), Ok(()));
    assert_eq!(project.read(".concepts/decisions/R1.toml"), crlf);
}

#[test]
fn restore_returns_a_file_to_its_version_in_head() {
    let project = project(State::Open);
    project.write(".concepts/decisions/R1.toml", "tampered\n");
    assert_eq!(attempt(&project, &["restore", "decisions/R1.toml"], ""), Ok(()));
    assert_eq!(project.read(".concepts/decisions/R1.toml"), project.git(&["show", "HEAD:.concepts/decisions/R1.toml"]));
    assert_eq!(project.run(&["check"], "").code(), 0);
}

#[test]
fn restore_changes_no_file_when_one_of_them_cannot_be_restored() {
    let project = project(State::Open);
    // Recorded and not committed: HEAD holds no version of it.
    assert_eq!(attempt(&project, &["write", "decisions/R2.toml"], PROPOSAL), Ok(()));
    project.write(".concepts/decisions/R1.toml", "tampered\n");
    assert!(attempt(&project, &["restore", "decisions/R1.toml", "decisions/R2.toml"], "").is_err());
    assert_eq!(project.read(".concepts/decisions/R1.toml"), "tampered\n");
    // Neither recorded nor present: there is nothing to restore, and nothing changes.
    assert!(attempt(&project, &["restore", "decisions/R1.toml", "absent.en-GB.md"], "").is_err());
    assert_eq!(project.read(".concepts/decisions/R1.toml"), "tampered\n");
}

#[test]
fn restore_refuses_when_head_does_not_hold_the_recorded_version() {
    let project = project(State::Open);
    assert_eq!(attempt(&project, &["write", "decisions/Q1.toml"], &QUESTION.replace("a view", "a table")), Ok(()));
    project.write(".concepts/decisions/Q1.toml", "tampered\n");
    assert!(attempt(&project, &["restore", "decisions/Q1.toml"], "").is_err());
    assert_eq!(project.read(".concepts/decisions/Q1.toml"), "tampered\n");
}

/// The lock, the cache and a stray file are no managed files: they have no recorded version.
#[test]
fn restore_refuses_a_file_that_is_not_managed() {
    let project = project(State::Frozen);
    project.write(".concepts/.cache/report.json", "{}\n");
    project.write(".concepts/notes.txt", "A note.\n");
    for path in ["concepts.lock", ".cache/report.json", "notes.txt"] {
        assert!(attempt(&project, &["restore", path], "").is_err(), "{path}");
        assert!(project.root().join(".concepts").join(path).exists(), "{path} is left as it was");
    }
    assert_eq!(field(&project, "concepts.lock", "state"), Some("frozen".into()));
}

#[test]
fn restore_reads_head_for_a_store_below_the_repository_root() {
    let project = Project::new();
    project.ok(&["--root", "service", "init", "--locale", "en-GB"]);
    project.write("service/.concepts/decisions/R2.toml", PROPOSAL);
    project.ok(&["--root", "service", "adopt"]);
    project.commit("Adopt the store");
    project.write("service/.concepts/decisions/R2.toml", "tampered\n");
    project.ok(&["--root", "service", "restore", "decisions/R2.toml"]);
    assert_eq!(project.read("service/.concepts/decisions/R2.toml"), PROPOSAL);
}

#[test]
fn write_puts_the_file_back_when_refused() {
    let project = project(State::Frozen);
    let entry = project.read(".concepts/relation.en-GB.md");
    assert!(attempt(&project, &["write", "relation.en-GB.md"], &ENTRY.replace("rows", "tuples")).is_err());
    assert_eq!(project.read(".concepts/relation.en-GB.md"), entry);
    assert!(attempt(&project, &["write", "view.als", "--decision", "R1"], SPEC).is_err());
    assert!(!project.root().join(".concepts/view.als").exists(), "a new file goes");
    assert_eq!(project.run(&["check"], "").code(), 0, "nothing is left changed");
}

#[test]
fn ack_acknowledges_what_was_recorded_while_frozen() {
    let project = project(State::Frozen);
    project.ok(&["decision", "new", "--id", "Q2", "--kind", "open-question", "--title", "Are columns ordered?"]);
    assert!(pending(&project, "decisions/Q2.toml"), "recorded while frozen, it awaits the owner");
    project.commit("Ask");
    assert_eq!(attempt(&project, &["ack", "Q2"], ""), Ok(()));
    assert!(!pending(&project, "decisions/Q2.toml"));
    assert_eq!(attempt(&project, &["ack", "D1"], ""), Ok(()));
    assert!(!pending(&project, "differences/D1.toml"));
    let lock = project.read(LOCK);
    assert_eq!(attempt(&project, &["ack", "Q2"], ""), Ok(()), "acknowledged already");
    assert_eq!(project.read(LOCK), lock, "acknowledged again, nothing changes");
    assert!(attempt(&project, &["ack", "Q9"], "").is_err(), "no record has that identifier");
    project.write(".concepts/differences/Q2.toml", &DIFFERENCE.replace("D1", "Q2"));
    project.ok(&["adopt", "differences/Q2.toml"]);
    assert!(attempt(&project, &["ack", "Q2"], "").is_err(), "a decision and a difference have that identifier");
}

/// A record's file is named after its identifier, which must be one for a decision and a
/// difference alike: a letter or a digit, then letters, digits, `.`, `_` or `-`.
#[test]
fn a_record_needs_an_identifier() {
    let project = project(State::Open);
    for id in ["_bad id", ""] {
        let decision = ["decision", "new", "--id", id, "--title", "A title"];
        let difference =
            ["difference", "new", "--id", id, "--concept", "Relation", "--class", "code-defect", "--summary", "A gap"];
        for (args, folder) in [(&decision[..], "decisions"), (&difference[..], "differences")] {
            assert!(attempt(&project, args, "").is_err(), "{args:?}");
            assert!(!project.root().join(format!(".concepts/{folder}/{id}.toml")).exists(), "{args:?}");
        }
    }
    project.write(".concepts/differences/_D2.toml", &DIFFERENCE.replace("D1", "_D2"));
    assert!(attempt(&project, &["adopt", "differences/_D2.toml"], "").is_err(), "written by hand");
}

#[test]
fn settle_settles_a_question_while_open() {
    let open = project(State::Open);
    open.ok(&["decision", "new", "--id", "R2", "--title", "A view is a relation"]);
    assert!(attempt(&open, &["decision", "settle", "Q1", "--by", "R2"], "").is_err(), "R2 is not accepted");
    assert_eq!(attempt(&open, &["decision", "settle", "Q1", "--by", "R1"], ""), Ok(()));
    assert_eq!(field(&open, "decisions/Q1.toml", "status"), Some("settled".into()));
    assert_eq!(field(&open, "decisions/Q1.toml", "by"), Some("R1".into()));
    assert!(attempt(&open, &["decision", "settle", "Q1"], "").is_err(), "settled already");
    let frozen = project(State::Frozen);
    assert!(attempt(&frozen, &["decision", "settle", "Q1"], "").is_err());
}

#[test]
fn settle_withdraws_a_proposal_and_leaves_what_the_owner_accepted() {
    let open = project(State::Open);
    open.ok(&["decision", "new", "--id", "R2", "--title", "A view is a relation"]);
    assert_eq!(attempt(&open, &["decision", "settle", "R2"], ""), Ok(()));
    assert_eq!(field(&open, "decisions/R2.toml", "status"), Some("withdrawn".into()));
    for by in [&["decision", "settle", "R1"][..], &["decision", "settle", "R1", "--by", "R2"]] {
        assert!(attempt(&open, by, "").is_err(), "the owner accepted R1");
    }
    assert_eq!(field(&open, "decisions/R1.toml", "status"), Some("accepted".into()));
}

#[test]
fn close_closes_a_difference_as_of_today_while_open() {
    let open = project(State::Open);
    let before = today();
    assert_eq!(attempt(&open, &["difference", "close", "D1", "--by", "plan-002"], ""), Ok(()));
    let closed =
        field(&open, "differences/D1.toml", "closed").and_then(|value| value.as_datetime().map(|d| d.to_string()));
    assert!(closed == Some(before) || closed == Some(today()), "{closed:?}");
    assert_eq!(field(&open, "differences/D1.toml", "closed_by"), Some("plan-002".into()));
    assert!(attempt(&open, &["difference", "close", "D1", "--by", "plan-003"], "").is_err(), "closed already");
    let frozen = project(State::Frozen);
    assert!(attempt(&frozen, &["difference", "close", "D1", "--by", "plan-002"], "").is_err());
}

/// Where an author writes an entry, four-loops advises citing the named facts and assertions of
/// its pair's file that the entry never names; `check` does not repeat it.
#[test]
fn writing_an_entry_advises_the_facts_it_never_names() {
    common::alloy();
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    project.write(".concepts/decisions/R2.toml", PROPOSAL);
    project.write(".concepts/book.als", "--@ four-loops/aux\nsig Book {}\n");
    let loan = "sig Loan { book: one Book }\n\nfact OneLoanPerBook { all b: Book | lone book.b }\n\n\
                assert LentOnce { all b: Loan.book | one book.b }\ncheck LentOnce for 3\n";
    project.write(".concepts/loan.als", loan);
    let entry = |body: &str| {
        format!("+++\nconcept = \"Loan\"\ntier = \"kernel\"\nalloy = [\"Loan\"]\n+++\n\n# Loan\n\n{body}\n")
    };
    project.write(".concepts/loan.en-GB.md", &entry("One book lent to one member."));
    let adopted = project.ok(&["adopt", "--decision", "R2"]);
    let advice = "advice: loan.en-GB.md does not name OneLoanPerBook, LentOnce, of loan.als: cite each where the entry \
                  restates it";
    assert!(adopted.lines().any(|line| line == advice), "{adopted}");
    let written = project.run(&["write", "loan.en-GB.md"], &entry("A book is lent once at a time (`OneLoanPerBook`)."));
    assert_eq!(written.code(), 0, "{}", written.stderr());
    let advice = written.stdout();
    assert!(advice.contains("does not name LentOnce, of loan.als") && !advice.contains("OneLoanPerBook,"), "{advice}");
    let check = project.run(&["check"], "").stdout();
    assert!(!check.contains("LentOnce"), "check does not repeat it:\n{check}");
}

/// A provisional entry of a domain's concept, Plan, which needs no specification.
const PLAN: &str = "+++\nconcept = \"Plan\"\ntier = \"kernel\"\n+++\n\n# Plan\n\nThe order in which writes run.\n";
const PLANNED: &str = "src/engine/.concepts/plan.en-GB.md";

/// The managed paths that the lock records, read as plain TOML.
fn recorded(project: &Project) -> Vec<String> {
    let files = field(project, "concepts.lock", "files").expect("the lock records files");
    files.as_table().expect("a table of files").keys().cloned().collect()
}

/// A project whose store is in a state, with a domain's folder, `src/engine`, that holds code
/// and an adopted store of its own: Plan's entry, committed.
fn domain(state: State) -> Project {
    let project = project(State::Open);
    project.write("src/engine/plan.rs", "pub struct Plan;\n");
    assert_eq!(attempt(&project, &["write", PLANNED], PLAN), Ok(()));
    if state == State::Frozen {
        project.ok(&["freeze"]);
    }
    project.commit("Add the engine's store");
    project
}

/// A domain's store comes into being with its first file, which the root's lock records by
/// its path from the project's root (`docs/reference/store.md`); the domain holds no lock.
#[test]
fn a_domain_store_is_born_with_its_first_file_and_recorded_in_the_root_lock() {
    let project = domain(State::Open);
    assert!(recorded(&project).contains(&PLANNED.to_owned()), "{:?}", recorded(&project));
    assert!(!project.root().join("src/engine/.concepts/concepts.lock").exists());
    assert_eq!(project.read(PLANNED), PLAN);
    let check = project.run(&["check"], "");
    assert_eq!(check.code(), 0, "{}", check.stdout());
    // A refused first file takes its new store with it.
    std::fs::create_dir_all(project.root().join("src/answer")).unwrap();
    assert!(attempt(&project, &["write", "src/answer/.concepts/answer.en-GB.md"], "not an entry\n").is_err());
    assert!(!project.root().join("src/answer/.concepts").exists(), "the store began by the refused write is gone");
}

/// A domain's file is named by its path from the project's root, from anywhere in it, or as
/// `.concepts/<file>` from the domain's folder; a bare name is the root store's wherever it is
/// typed (`docs/reference/commands.md`). `restore` reads a domain's file at its own path in HEAD.
#[test]
fn a_domain_file_is_named_from_the_root_or_from_its_folder_and_restored() {
    let project = domain(State::Open);
    let redrafted = PLAN.replace("writes run", "the writes of a script run");
    let from_folder = project
        .shell(&format!("cd src/engine && printf '%s' '{redrafted}' | four-loops write .concepts/plan.en-GB.md"));
    assert_eq!(from_folder.code(), 0, "{}", from_folder.stderr());
    assert_eq!(project.read(PLANNED), redrafted);
    let bare = project.shell(&format!("cd src/engine && printf '%s' '{ENTRY}' | four-loops write plan.en-GB.md"));
    assert_eq!(bare.code(), 0, "{}", bare.stderr());
    assert_eq!(project.read(".concepts/plan.en-GB.md"), ENTRY, "a bare name is the root store's");
    project.commit("Redraft Plan");
    project.write(PLANNED, "tampered\n");
    let check = project.run(&["check"], "").stdout();
    let told =
        format!("{PLANNED} was edited outside four-loops: `four-loops adopt {PLANNED}` validates and records it");
    assert!(check.contains(&told), "{check}");
    let from_elsewhere = project.shell(&format!("cd src && four-loops restore {PLANNED}"));
    assert_eq!(from_elsewhere.code(), 0, "{}", from_elsewhere.stderr());
    assert_eq!(project.read(PLANNED), redrafted, "the version in HEAD, which the lock records");
}

/// Settings, the lock, the baseline, the README and the records stand in the root store alone:
/// in a domain's they have no place, for `check`, `write` and `adopt` alike.
#[test]
fn records_and_settings_in_a_domain_have_no_place() {
    let project = domain(State::Open);
    let placeless = [
        ("src/engine/.concepts/four-loops.toml", "locale = \"en-GB\"\n"),
        ("src/engine/.concepts/decisions/R2.toml", &RULING.replace("R1", "R2")),
        ("src/engine/.concepts/differences/D2.toml", &DIFFERENCE.replace("D1", "D2")),
        ("src/engine/.concepts/baseline.toml", BASELINE),
        ("src/engine/.concepts/README.md", "# Concepts\n"),
    ];
    for (path, text) in placeless {
        let refused = attempt(&project, &["write", path], text).expect_err(path);
        assert!(refused.contains(&format!("{path} has no place in the store")), "{refused}");
        assert!(!project.root().join(path).exists(), "{path} is not left behind");
        project.write(path, text);
    }
    let run = project.run(&["check"], "");
    assert_eq!(run.code(), 1, "{}", run.stdout());
    for (path, _) in placeless {
        let told = format!("error: integrity: {path} has no place in the store");
        assert!(run.stdout().contains(&told), "{path}:\n{}", run.stdout());
    }
}

/// The root's lock governs every store: frozen, it refuses a domain's entry as the root's, and
/// lets a domain's `code.toml` change, as the root's.
#[test]
fn a_frozen_root_freezes_every_domain() {
    let project = domain(State::Frozen);
    let refused = attempt(&project, &["write", PLANNED], &PLAN.replace("writes", "the writes")).unwrap_err();
    assert!(refused.contains(&format!("the store is frozen: {PLANNED} cannot change")), "{refused}");
    let added = attempt(&project, &["write", "src/engine/.concepts/order.en-GB.md"], &PLAN.replace("Plan", "Order"));
    assert!(added.is_err(), "no new entry in a domain either");
    let code = "[concept.Plan]\nhome = [\"Plan\"]\n";
    assert_eq!(attempt(&project, &["write", "src/engine/.concepts/code.toml"], code), Ok(()));
    assert_eq!(field(&project, "concepts.lock", "state"), Some("frozen".into()));
}

/// `init` refuses where a store lies above its folder or below it, naming it: a project has
/// one root store, its topmost.
#[test]
fn init_with_a_store_above_or_below_refuses() {
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    std::fs::create_dir_all(project.root().join("src/engine")).unwrap();
    let above = project.run(&["--root", "src/engine", "init", "--locale", "en-GB"], "");
    assert_eq!(above.code(), 2, "{}", above.stdout());
    assert!(
        above.stderr().contains(&format!("{} lies above", project.root().join(".concepts").display())),
        "{}",
        above.stderr()
    );
    assert!(!project.root().join("src/engine/.concepts").exists());
    let below = Project::new();
    below.write("lib/.concepts/plan.en-GB.md", PLAN);
    let run = below.run(&["init", "--locale", "en-GB"], "");
    assert_eq!(run.code(), 2, "{}", run.stdout());
    assert!(run.stderr().contains("lib/.concepts lies below"), "{}", run.stderr());
    assert!(!below.root().join(".concepts").exists());
}

/// `--root` names the project's root: a folder whose store a store above makes a domain's is
/// refused, naming the root, so that no second lock begins there.
#[test]
fn root_naming_a_domain_refuses() {
    let project = domain(State::Open);
    for args in [&["--root", "src/engine", "check"][..], &["--root", "src/engine", "adopt"][..]] {
        let run = project.run(args, "");
        assert_eq!(run.code(), 2, "{args:?}: {}", run.stdout());
        let told = format!("holds a domain's store of the project at {}", project.root().display());
        assert!(run.stderr().contains(&told), "{args:?}: {}", run.stderr());
    }
    assert!(!project.root().join("src/engine/.concepts/concepts.lock").exists());
}

/// A domain's store that the lock does not record, written by hand, is reported by `check`,
/// which a walk of the tree finds, and `adopt` records it.
#[test]
fn a_store_not_yet_adopted_is_reported() {
    let project = project(State::Open);
    project.write(PLANNED, PLAN);
    let run = project.run(&["check"], "");
    assert_eq!(run.code(), 1, "{}", run.stdout());
    let warned = "warning: integrity: src/engine/.concepts/ is a store that the lock does not record yet";
    assert!(run.stdout().contains(warned), "{}", run.stdout());
    assert!(
        run.stdout().contains(&format!("error: integrity: {PLANNED} was added outside four-loops")),
        "{}",
        run.stdout()
    );
    project.ok(&["adopt"]);
    let run = project.run(&["check"], "");
    assert_eq!(run.code(), 0, "{}", run.stdout());
    assert!(!run.stdout().contains("does not record yet"), "{}", run.stdout());
}

/// `home add` finds the concept among the stores and writes the `code.toml` of the one that has
/// it, a domain's holding its concepts alone, opened by the root's header; when two have a
/// concept of that name, it asks for `--domain` (`docs/reference/commands.md`).
#[test]
fn home_add_finds_a_domain_concept_and_asks_when_two_have_it() {
    let project = domain(State::Open);
    let header = "# SPDX-License-Identifier: EUPL-1.2";
    let settings = format!("header = \"{header}\"\nlocale = \"en-GB\"\n");
    assert_eq!(attempt(&project, &["write", "four-loops.toml"], &settings), Ok(()));
    let added = project.ok(&["home", "add", "Plan", "PlanStep"]);
    assert!(added.contains("adopted src/engine/.concepts/code.toml"), "{added}");
    let code = project.read("src/engine/.concepts/code.toml");
    assert_eq!(code, format!("{header}\n[concept.Plan]\nhome = [\"PlanStep\"]\n"));
    assert!(!project.read(".concepts/code.toml").contains("PlanStep"), "the root's is left alone");
    std::fs::create_dir_all(project.root().join("src/answer")).unwrap();
    assert_eq!(attempt(&project, &["write", "src/answer/.concepts/plan.en-GB.md"], PLAN), Ok(()));
    let asked = attempt(&project, &["home", "add", "Plan", "Step"], "").unwrap_err();
    assert!(
        asked.contains("Plan is a concept of several stores, src/answer, src/engine: add `--domain <folder>`"),
        "{asked}"
    );
    assert_eq!(attempt(&project, &["home", "add", "Plan", "Step", "--domain", "src/answer"], ""), Ok(()));
    assert!(project.read("src/answer/.concepts/code.toml").ends_with("[concept.Plan]\nhome = [\"Step\"]\n"));
    // A domain's `code.toml` holds its concepts alone: `[rust]` is the root's.
    let rust = "[rust]\nroots = [\"src\"]\n";
    let refused = attempt(&project, &["write", "src/answer/.concepts/code.toml"], rust).unwrap_err();
    assert!(refused.contains("a domain's code.toml holds only `[concept.*]`, not `rust`"), "{refused}");
}

/// A difference names a concept of any store; a name that several stores define is written
/// `<folder>: <name>`, and the bare name is then an error asking for that form
/// (`docs/reference/store.md`).
#[test]
fn a_difference_names_a_domain_concept_and_a_shared_name_by_its_folder() {
    let project = domain(State::Open);
    let new = |id: &str, concept: &str| {
        let args = ["difference", "new", "--id", id, "--concept", concept, "--class", "code-defect", "--summary", "s"];
        attempt(&project, &args, "")
    };
    assert_eq!(new("D2", "Plan"), Ok(()), "a domain's concept");
    std::fs::create_dir_all(project.root().join("src/answer")).unwrap();
    assert_eq!(attempt(&project, &["write", "src/answer/.concepts/plan.en-GB.md"], PLAN), Ok(()));
    let shared = "names Plan, which several stores define, src/answer, src/engine: write `<folder>: Plan`";
    let check = project.run(&["check"], "");
    assert_eq!(check.code(), 1, "{}", check.stdout());
    assert!(check.stdout().contains(&format!("error: differences: D2: {shared}")), "{}", check.stdout());
    let qualified = project.read(".concepts/differences/D2.toml").replace("\"Plan\"", "\"src/engine: Plan\"");
    assert_eq!(attempt(&project, &["write", "differences/D2.toml"], &qualified), Ok(()));
    assert!(new("D3", "Plan").unwrap_err().contains(shared));
    assert_eq!(new("D3", "src/answer: Plan"), Ok(()));
    let elsewhere = new("D4", "src/engine: Relation").unwrap_err();
    assert!(elsewhere.contains("names Relation of src/engine, which that store does not define"), "{elsewhere}");
    assert!(new("D4", "src/engine: Ghost").unwrap_err().contains("names the concept src/engine: Ghost"));
}

/// `concepts` prints the page of the stores of a file or a folder, by default the current one, the
/// root's first, each under its folder; a sibling domain's are left out, and from above a domain is
/// only named (`docs/reference/commands.md`).
#[test]
fn concepts_prints_the_root_then_the_domain_of_a_path() {
    let project = domain(State::Open);
    std::fs::create_dir_all(project.root().join("src/answer")).unwrap();
    let answer = PLAN.replace("Plan", "Answer");
    assert_eq!(attempt(&project, &["write", "src/answer/.concepts/answer.en-GB.md"], &answer), Ok(()));
    let root = "\n## .concepts/\n\n- **Relation**: A named set of rows. [relation.en-GB.md]\n";
    let engine = "\n## src/engine/.concepts/\n\n- **Plan**: The order in which writes run. [plan.en-GB.md]\n";
    let status = project.git(&["status", "--porcelain", "--ignored"]);
    let page = project.ok(&["concepts", "src/engine/plan.rs"]);
    assert!(page.ends_with(&format!("{root}{engine}")), "{page}");
    let here = project.shell("cd src/engine && four-loops concepts");
    assert_eq!((here.code(), here.stdout()), (0, page), "{}", here.stderr());
    let above = project.ok(&["concepts"]);
    assert!(above.contains(root) && !above.contains("Plan"), "{above}");
    assert!(above.ends_with("\n- `four-loops concepts src/answer`\n- `four-loops concepts src/engine`\n"), "{above}");
    assert_eq!(project.git(&["status", "--porcelain", "--ignored"]), status, "it writes nothing");
}

/// `restore` brings back a recorded file of a domain whose store's folder is gone, as `write`
/// makes it for a first file.
#[test]
fn restore_makes_again_the_store_of_a_recorded_domain_file() {
    let project = domain(State::Open);
    std::fs::remove_dir_all(project.root().join("src/engine/.concepts")).unwrap();
    assert_eq!(attempt(&project, &["restore", PLANNED], ""), Ok(()));
    assert_eq!(project.read(PLANNED), PLAN);
    assert_eq!(project.run(&["check"], "").code(), 0);
}

/// `restore` of the last file of a domain, which the lock does not record, takes its emptied
/// store with it; and an empty `.concepts/` is no store, which `check` would warn of for good.
#[test]
fn restore_of_the_last_unrecorded_file_of_a_domain_removes_its_store() {
    let project = domain(State::Open);
    project.write("src/answer/.concepts/answer.en-GB.md", &PLAN.replace("Plan", "Answer"));
    assert_eq!(attempt(&project, &["restore", "src/answer/.concepts/answer.en-GB.md"], ""), Ok(()));
    assert!(!project.root().join("src/answer/.concepts").exists());
    std::fs::create_dir_all(project.root().join("src/answer/.concepts")).unwrap();
    let run = project.run(&["check"], "");
    assert_eq!(run.code(), 0, "{}", run.stdout());
    assert!(!run.stdout().contains("src/answer"), "{}", run.stdout());
}

/// A domain's file may be named by its absolute path, for `write`, `adopt` and `restore` alike,
/// which the lock records by its path from the project's root.
#[test]
fn a_domain_file_is_named_by_its_absolute_path() {
    let project = domain(State::Open);
    let file = project.root().join("src/engine/.concepts/order.en-GB.md");
    let absolute = file.to_string_lossy().into_owned();
    assert_eq!(attempt(&project, &["write", &absolute], &PLAN.replace("Plan", "Order")), Ok(()));
    assert!(recorded(&project).contains(&"src/engine/.concepts/order.en-GB.md".to_owned()));
    project.write("src/engine/.concepts/order.en-GB.md", &PLAN.replace("Plan", "Sequence"));
    assert_eq!(attempt(&project, &["adopt", &absolute], ""), Ok(()));
    project.commit("Add Order");
    project.write("src/engine/.concepts/order.en-GB.md", "tampered\n");
    assert_eq!(attempt(&project, &["restore", &absolute], ""), Ok(()));
    assert_eq!(project.read("src/engine/.concepts/order.en-GB.md"), PLAN.replace("Plan", "Sequence"));
}

/// A store's folder exists to be named: a mistyped domain folder makes up no domain, for any
/// command that takes a path.
#[test]
fn a_mistyped_domain_folder_makes_up_no_domain() {
    let project = domain(State::Open);
    let typo = "src/engin/.concepts/plan.en-GB.md";
    for args in [&["write", typo][..], &["adopt", typo][..], &["restore", typo][..]] {
        let run = project.run(args, PLAN);
        assert_eq!(run.code(), 2, "{args:?}: {}", run.stdout());
        assert!(run.stderr().contains(&format!("{typo} is not in the store")), "{args:?}: {}", run.stderr());
    }
    assert!(!project.root().join("src/engin").exists());
}
