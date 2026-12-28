// SPDX-License-Identifier: EUPL-1.2
//! What the journal keeps of each act, run through the binary, and what the owner reads and marks there.
//! Expectations come from `docs/reference/journal.md`; the form of the file and of its counts is held by the unit
//! tests of `src/journal/`.

mod common;

use common::{Project, entry};
use serde_json::{Value, json};

const PAGE: &str = include_str!("../docs/reference/journal.md");

/// What the entry of *Order* says of its words, and claims of *Shelf* that break or hold.
const WORDS: &str =
    "## Words to use\n\n- payment\n\n## Words to avoid\n\n- transaction: say payment\n\n## What it is not";
const BREAKS: &str = "sig Shelf {}\nsig Book { on: set Shelf }\nassert OneShelf { all b: Book | lone b.on }\n\
                      check OneShelf for 2\n";
const HOLDS: &str = "sig Shelf {}\nsig Book { on: lone Shelf }\nassert OneShelf { all b: Book | lone b.on }\n\
                     check OneShelf for 2\n";
const CROSSING: &str = "use crate::order::Payment;\n";

/// A project in Rust with the concepts *Order* and *Shelf*, whose code crosses no wall.
fn project() -> Project {
    let project = Project::new();
    project.configure("");
    project.concept("order", &entry("Order").replace("## What it is not", WORDS), None);
    project.concept("shelf", &entry("Shelf"), None);
    project.write("src/main.rs", "mod order;\nmod shelf;\n");
    project.write("src/order/mod.rs", "pub struct Payment;\n");
    project.write("src/shelf/mod.rs", "");
    project
}

/// The lines of the journal without `at` and `root`, once these are held to be a moment and the project's root.
#[track_caller]
fn lines(project: &Project) -> Vec<Value> {
    let mut lines = project.journal();
    for line in &mut lines {
        let line = line.as_object_mut().unwrap();
        let at = line.remove("at").unwrap();
        assert!(at.as_str().is_some_and(|at| at.len() == 20 && at.ends_with('Z')), "{at}");
        assert_eq!(line.remove("root"), Some(json!(project.root())));
    }
    lines
}

/// One act after another, each with the lines that it is to leave, none but these.
#[test]
fn each_act_run_through_the_binary_leaves_its_line() {
    common::alloy();
    let project = project();
    let owner = |arguments: &[&str], typed: &[&str]| project.at_terminal(arguments, "", typed).lines(0);

    project.write("src/shelf/import.rs", "");
    let told =
        project.hook(&project.edited("Write", "src/shelf/import.rs", "\npub struct TransactionManager;\n")).unwrap();
    let told = told["hookSpecificOutput"]["additionalContext"].as_str().unwrap();
    let remark = told.strip_prefix("four-loops: ").unwrap().lines().next();
    project.shell("CLAUDE_CODE_SESSION_ID=5f0c four-loops ask late night").lines(0);
    let mut expected = vec![
        json!({
            "what": "remark given", "session": "5f0c", "file": "src/shelf/import.rs", "line": 2,
            "name": "TransactionManager", "word": "transaction", "concept": "Order", "said": remark,
        }),
        json!({ "what": "word asked", "session": "5f0c", "word": "late night" }),
    ];

    project.write("src/shelf/CONCEPT.als", BREAKS);
    project.write("src/shelf/mod.rs", CROSSING);
    let checked = project.run(&["check"], "").lines(1);
    // The case follows the claim's line, and the command that asks the owner follows the case.
    let case = checked.iter().skip_while(|line| !line.contains("OneShelf breaks")).skip(1);
    let case: Vec<&str> = case.map_while(|line| line.strip_prefix("  ")).collect();
    let case = case.split_last().unwrap().1.join("\n");
    let import = |what: &str| {
        let name = "crate::order::Payment";
        json!({ "what": what, "file": "src/shelf/mod.rs", "line": 1, "name": name, "concept": "Shelf" })
    };
    expected.push(json!({ "what": "claim broken", "name": "OneShelf", "concept": "Shelf", "said": case }));
    expected.push(import("wall crossed"));

    let advised = "[recommendation]\nending = 1\nbecause = \"One is enough.\"\n";
    project.run(&["question", "ask", "one-shelf", "--claim", "shelf.OneShelf"], advised).lines(0);
    // An answer, then another once the recommendation is shown; then the question is opened again.
    owner(&["question", "answer", "one-shelf"], &["2, there are copies", "1"]);
    owner(&["question", "answer", "one-shelf"], &["not yet"]);
    project.ok(&["question", "answer", "one-shelf", "--choice", "neither", "--words", "It depends."]);
    owner(&["question", "withdraw", "one-shelf"], &[]);
    let question = |what: &str, more: Value| {
        let mut line = json!({ "what": what, "name": "one-shelf", "concept": "Shelf" });
        line.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        line
    };
    let first = json!({ "choice": "2", "recommended": false, "claim": "OneShelf", "said": "there are copies" });
    let second = json!({ "choice": "1", "recommended": true, "replaced": true, "claim": "OneShelf" });
    let relayed = json!({
        "choice": "neither", "recommended": false, "relayed": true, "claim": "OneShelf", "said": "It depends.",
    });
    expected.extend([
        question("question asked", json!({ "said": "claim OneShelf" })),
        question("question answered", first),
        question("question answered", second),
        question("question asked", json!({ "said": "claim OneShelf" })),
        question("question answered", relayed),
        question("question withdrawn", json!({})),
    ]);

    let (file, proposal) = ("src/shelf/CONCEPT.proposed.md", entry("Shelf").replace("A catalogue", "A list"));
    assert_eq!(project.hook(&project.edited("Write", file, &proposal)), None, "a proposal is no event");
    owner(&["accept", "shelf"], &["no, it is one"]);
    project.write(file, &proposal);
    owner(&["decline", "shelf"], &[]);
    owner(&["accept", "order"], &["yes, for now"]);
    expected.extend([
        json!({ "what": "entry declined", "concept": "Shelf", "said": "it is one" }),
        json!({ "what": "entry declined", "concept": "Shelf" }),
        json!({ "what": "entry accepted", "concept": "Order", "said": "for now" }),
    ]);

    project.write("src/shelf/CONCEPT.als", HOLDS);
    project.write("src/shelf/mod.rs", "");
    project.run(&["check"], "");
    expected.push(json!({ "what": "claim holds", "name": "OneShelf", "concept": "Shelf" }));
    expected.push(import("wall mended"));
    assert_eq!(lines(&project), expected);
}

#[test]
fn listing_every_name_is_not_a_word_asked() {
    let project = project();
    assert_ne!(project.ok(&["ask"]), "", "there are names to list");
    assert_eq!(project.whats(), [] as [&str; 0]);
    project.ok(&["ask", "payment"]);
    assert_eq!(project.whats(), ["word asked"]);
}

#[test]
fn a_second_check_of_the_same_claim_adds_no_line() {
    common::alloy();
    let project = project();
    let check = || drop(project.run(&["check"], ""));
    project.concept("shelf", &entry("Shelf"), Some(HOLDS));
    check();
    assert_eq!(project.whats(), [] as [&str; 0], "a claim that never broke");
    project.concept("shelf", &entry("Shelf"), Some(BREAKS));
    project.write("src/shelf/mod.rs", CROSSING);
    check();
    let once = ["claim broken", "wall crossed"];
    assert_eq!(project.whats(), once);
    check();
    assert_eq!(project.whats(), once);
    // Another line of the same file is no other crossing. Claims that do not read say nothing, nor do facts that
    // contradict each other, which are an error of the check and no claim that breaks.
    project.write("src/shelf/mod.rs", &format!("\n{CROSSING}"));
    for silent in ["sig {", "sig Shelf {}\nfact { some Shelf }\nfact { no Shelf }\n"] {
        project.concept("shelf", &entry("Shelf"), Some(silent));
        check();
        assert_eq!(project.whats(), once, "{silent}");
    }
    project.write("src/shelf/mod.rs", "");
    project.concept("shelf", &entry("Shelf"), Some(HOLDS));
    check();
    check();
    let mended = [&once[..], &["claim holds", "wall mended"]].concat();
    assert_eq!(project.whats(), mended);
    // One command of two that state the claim is enough to break it, whatever their order.
    let twice = format!("{BREAKS}check OneShelf for 0\n");
    project.concept("shelf", &entry("Shelf"), Some(&twice));
    check();
    check();
    assert_eq!(project.whats(), [&mended[..], &["claim broken"]].concat());
}

/// A claim that several concepts keep is of none of them, and not the claim of the same name of one.
#[test]
fn a_break_across_concepts_is_recorded_without_a_concept() {
    common::alloy();
    let project = project();
    project.write("src/shelf/CONCEPT.als", HOLDS);
    project.write("src/syncs/TIES.als", BREAKS);
    let checked = project.run(&["check"], "").lines(1);
    let case = checked.iter().skip_while(|line| !line.contains("OneShelf breaks")).skip(1);
    let case: Vec<&str> = case.map_while(|line| line.strip_prefix("  ")).collect();
    let broken = json!({ "what": "claim broken", "name": "OneShelf", "said": case.split_last().unwrap().1.join("\n") });
    assert_eq!(lines(&project), std::slice::from_ref(&broken));
    project.write("src/syncs/TIES.als", HOLDS);
    project.run(&["check"], "");
    assert_eq!(lines(&project), [broken, json!({ "what": "claim holds", "name": "OneShelf" })]);
}

/// The journal calls every check without a name the same: one that holds does not say that another holds again.
#[test]
fn a_check_without_a_name_that_breaks_is_recorded_beside_one_that_holds() {
    common::alloy();
    let project = project();
    let claims = "sig Shelf {}\ncheck { no Shelf }\ncheck { no Shelf or some Shelf }\n";
    project.concept("shelf", &entry("Shelf"), Some(claims));
    for _ in 0..2 {
        project.run(&["check"], "").lines(1);
    }
    assert_eq!(project.whats(), ["claim broken"]);
}

/// The shared folder is no concept's: what its code imports says whose wall it crosses, where that is a concept's.
#[test]
fn a_crossing_tells_the_concept_whose_wall_it_crosses() {
    let project = project();
    project.write("src/main.rs", "mod order;\nmod shared;\nmod shelf;\nmod syncs;\n");
    project.write("src/syncs/mod.rs", "pub struct Night;\n");
    project.write("src/shared/mod.rs", &format!("{CROSSING}use crate::syncs::Night;\n"));
    project.write("src/shelf/mod.rs", &format!("{CROSSING}use crate::order::Order;\n"));
    let said = project.run(&["check"], "").lines(1);
    let lines = said.iter().filter(|line| line.starts_with("error: wall: ")).count();
    assert_eq!(lines, 3, "one line for the two imports of the shelf, and an event for each: {said:#?}");
    let crossed = |event: &Value| (event["file"].clone(), event["name"].clone(), event["concept"].clone());
    let of = |file: &str, name: &str, concept: Value| (json!(file), json!(name), concept);
    let mut found: Vec<_> = project.journal().iter().map(crossed).collect();
    found.sort_by_key(|event| format!("{event:?}"));
    let expected = [
        of("src/shared/mod.rs", "crate::order::Payment", json!("Order")),
        of("src/shared/mod.rs", "crate::syncs::Night", json!(null)),
        of("src/shelf/mod.rs", "crate::order::Order", json!("Shelf")),
        of("src/shelf/mod.rs", "crate::order::Payment", json!("Shelf")),
    ];
    assert_eq!(found, expected);
}

/// The worktrees share the journal, and an import may cross in one of them and not in another.
#[test]
fn a_change_is_told_in_each_worktree_apart() {
    let project = project();
    project.commit("Write the project");
    project.git(&["worktree", "add", "-q", ".worktree/loan", "-b", "loan"]);
    let check = || drop(project.shell("four-loops check; cd .worktree/loan && four-loops check"));
    project.write("src/shelf/mod.rs", CROSSING);
    check();
    check();
    assert_eq!(project.whats(), ["wall crossed"]);
    project.write(".worktree/loan/src/shelf/mod.rs", CROSSING);
    project.write("src/shelf/mod.rs", "");
    check();
    assert_eq!(project.whats(), ["wall crossed", "wall mended", "wall crossed"]);
    let roots: Vec<Value> = project.journal().iter().map(|line| line["root"].clone()).collect();
    let (here, loan) = (json!(project.root()), json!(project.root().join(".worktree/loan")));
    assert_eq!(roots, [here.clone(), here, loan]);
}

#[test]
fn a_crossing_that_two_worktrees_find_counts_once() {
    let project = project();
    project.write("src/shelf/mod.rs", CROSSING);
    project.commit("Write the project");
    project.git(&["worktree", "add", "-q", ".worktree/loan", "-b", "loan"]);
    project.shell("four-loops check; cd .worktree/loan && four-loops check");
    assert_eq!(project.whats(), ["wall crossed", "wall crossed"]);
    assert!(project.ok(&["journal"]).contains("\nwalls: 1 crossed, 0 mended\n"));
    // Mended in the one, while the other still waits for the change.
    project.write(".worktree/loan/src/shelf/mod.rs", "");
    project.shell("cd .worktree/loan && four-loops check");
    assert!(project.ok(&["journal"]).contains("\nwalls: 1 crossed, 1 mended\n"));
}

#[test]
fn a_crossing_thrown_away_with_its_worktree_lasts_until_one_is_mended() {
    let project = project();
    project.commit("Write the project");
    let crossed_in = |worktree: &str| {
        project.git(&["worktree", "add", "-q", worktree, "-b", worktree]);
        project.write(&format!("{worktree}/src/shelf/mod.rs"), CROSSING);
        project.shell(&format!("cd {worktree} && four-loops check"));
    };
    crossed_in("loan");
    project.git(&["worktree", "remove", "--force", "loan"]);
    // Nothing ever crossed here: this check ends nothing.
    project.run(&["check"], "");
    assert_eq!(project.whats(), ["wall crossed"]);
    crossed_in("sale");
    assert_eq!(project.whats(), ["wall crossed", "wall crossed"]);
    assert!(project.ok(&["journal"]).contains("\nwalls: 1 crossed, 0 mended\n"));
    project.write("sale/src/shelf/mod.rs", "");
    project.shell("cd sale && four-loops check");
    assert!(project.ok(&["journal"]).contains("\nwalls: 1 crossed, 1 mended\n"));
}

#[test]
fn a_worktrees_removal_loses_no_line() {
    let project = project();
    project.commit("Write the project");
    project.git(&["worktree", "add", "-q", ".worktree/loan", "-b", "loan"]);
    let file = ".worktree/loan/src/shelf/import.rs";
    assert!(project.hook(&project.edited("Write", file, "pub struct TransactionManager;\n")).is_some());
    project.git(&["worktree", "remove", "--force", ".worktree/loan"]);
    let journal = project.journal();
    assert_eq!(project.whats(), ["remark given"]);
    assert_eq!(journal[0]["root"], json!(project.root().join(".worktree/loan")));
    assert_eq!(journal[0]["file"], json!("src/shelf/import.rs"));
}

#[test]
fn a_journal_that_cannot_be_written_costs_no_edit() {
    let project = project();
    let input = project.edited("Write", "src/shelf/import.rs", "pub struct TransactionManager;\n");
    let told = project.hook(&input);
    let before = [project.run(&["ask", "transaction"], "").stdout(), project.run(&["check"], "").stdout()];
    std::fs::remove_dir_all(project.root().join(".git/four-loops")).unwrap();
    project.write(".git/four-loops", "a file in the folder's place");
    assert!(told.is_some());
    assert_eq!(project.hook(&input), told);
    for (arguments, before) in [["ask", "transaction"].as_slice(), &["check"]].into_iter().zip(before) {
        let run = project.run(arguments, "");
        assert_eq!((run.code(), run.stdout(), run.stderr()), (0, before, String::new()), "{arguments:?}");
    }
    common::ask(&project, "one-shelf");
    project.ok(&["question", "answer", "one-shelf", "--choice", "1"]);
    let accepted = project.at_terminal(&["accept", "order"], "", &["yes"]);
    assert_eq!(accepted.code(), 0, "{}", accepted.stdout());
}

/// Linux tells whoever watches a file each time that somebody opens or closes it, and whether they could write.
#[cfg(target_os = "linux")]
#[test]
fn an_edit_never_reads_the_journal() {
    use rustix::fs::inotify;
    let project = project();
    project.ok(&["ask", "payment"]);
    let watch = inotify::init(inotify::CreateFlags::NONBLOCK).unwrap();
    // An event like the one before it is not told: the openings keep two lines in a row apart.
    let uses = inotify::WatchFlags::OPEN | inotify::WatchFlags::CLOSE_NOWRITE | inotify::WatchFlags::CLOSE_WRITE;
    inotify::add_watch(&watch, project.root().join(".git/four-loops/journal.jsonl"), uses).unwrap();
    // How the journal was closed since the last time, one after another.
    let closed = || {
        let mut buffer = [std::mem::MaybeUninit::uninit(); 4096];
        let mut events = inotify::Reader::new(&watch, &mut buffer);
        let told = std::iter::from_fn(|| Some(events.next().ok()?.events()));
        told.filter(|event| *event != inotify::ReadFlags::OPEN).collect::<Vec<_>>()
    };
    let edit = |file: &str, content: &str| project.hook(&project.edited("Write", file, content)).is_some();
    assert!(edit("src/shelf/import.rs", "pub struct TransactionManager;\npub struct ExportTransaction;\n"));
    assert_eq!(closed(), [inotify::ReadFlags::CLOSE_WRITE; 2], "a line for each remark, and nothing read");
    assert_eq!(project.whats(), ["word asked", "remark given", "remark given"]);
    closed();
    assert!(!edit("src/shelf/import.rs", "pub struct Import;\n"));
    assert_eq!(closed(), [], "an edit without a remark");
}

#[test]
fn outside_git_nothing_is_recorded() {
    let project = project();
    std::fs::remove_dir_all(project.root().join(".git")).unwrap();
    assert!(
        project.hook(&project.edited("Write", "src/shelf/import.rs", "pub struct TransactionManager;\n")).is_some()
    );
    project.ok(&["ask", "transaction"]);
    project.ok(&["check"]);
    assert!(!project.root().join(".git").exists());
}

/// The block of the journal's page in this language: its example, then what the example shows.
fn block(language: &str) -> &'static str {
    common::block(PAGE, language)
}

#[test]
fn a_mark_stands_beside_its_event_and_is_counted() {
    // A repository that is no project of four-loops, with the lines of the page but the mark.
    let project = Project::new();
    assert_eq!(project.ok(&["journal"]), "no event yet\n");
    let example = block("json").rsplit_once('\n').unwrap().0;
    project.write(".git/four-loops/journal.jsonl", &format!("\n{example}"));
    let marked = project.at_terminal(&["journal", "mark", "1", "wrong", "The word is", "the bank's."], "", &[]);
    let line = block("text").lines().find(|line| line.starts_with("1  ")).unwrap();
    assert_eq!(marked.lines(0), [line]);
    assert_eq!(project.ok(&["journal"]), format!("{}\n", block("text")));
    let mark = project.journal().pop().unwrap();
    assert_eq!((&mark["event"], &mark["mark"], mark.get("root")), (&json!(1), &json!("wrong"), None));

    // The last mark counts, with words or not.
    let line = line.split_once("  wrong").unwrap().0;
    let marked = project.at_terminal(&["journal", "mark", "1", "right"], "", &[]);
    assert_eq!(marked.lines(0), [format!("{line}  right")]);
    assert!(project.ok(&["journal"]).contains("; you marked 1: 1 right, 0 wrong\n"));
}

/// The guide lists the reasons for which names were kept, each with the number by which its event is marked.
#[test]
fn the_guide_shows_each_reason_with_the_number_of_its_event() {
    let guide = include_str!("../docs/how-to/find-out-whether-it-helps.md");
    let command = guide.lines().find_map(|line| line.strip_prefix("$ grep ")).unwrap();
    let project = Project::new();
    project.write(".git/four-loops/journal.jsonl", &format!("\n{}", block("json")));
    project.commit("Write the project");
    project.git(&["worktree", "add", "-q", ".worktree/loan", "-b", "loan"]);
    let kept = block("json").lines().nth(2).unwrap();
    for folder in [".", ".worktree/loan"] {
        assert_eq!(project.shell(&format!("cd {folder} && grep {command}")).lines(0), [format!("3:{kept}")]);
    }
}

#[test]
fn a_mark_on_no_event_is_refused() {
    let project = project();
    project.ok(&["ask", "transaction"]);
    project.at_terminal(&["journal", "mark", "1", "right"], "", &[]).lines(0);
    // The number 2 is that of the first mark.
    for number in ["2", "99", "0"] {
        let run = project.at_terminal(&["journal", "mark", number, "right"], "", &[]);
        let begins = format!("error: no event has the number {number}: ");
        assert_eq!((run.code(), run.stdout().starts_with(&begins)), (1, true), "{}", run.stdout());
    }
    assert_eq!(project.at_terminal(&["journal", "mark", "1", "perhaps"], "", &[]).code(), 2);
    assert_eq!(project.whats(), ["word asked", "mark"], "nothing more is recorded");
}

#[test]
fn an_agent_cannot_mark() {
    let project = project();
    project.ok(&["ask", "transaction"]);
    let run = project.run(&["journal", "mark", "1", "right"], "");
    assert_eq!((run.code(), run.stdout()), (1, String::new()));
    let reason = run.stderr();
    assert!(reason.starts_with("error: only the owner marks an event, at a terminal: "), "{reason}");
    assert!(reason.contains(&format!("cd '{}' && four-loops journal mark 1 ", project.root().display())), "{reason}");
    assert_eq!(project.whats(), ["word asked"]);
}

/// The owner reads and marks while an agent asks one word after another.
#[test]
fn a_mark_made_while_events_arrive_keeps_its_event_and_loses_none() {
    let project = project();
    project.ok(&["ask", "the first"]);
    std::thread::scope(|scope| {
        scope.spawn(|| project.shell("for i in $(seq 100); do four-loops ask result; done").lines(0));
        for mark in ["right", "wrong", "right", "wrong"] {
            let marked = project.at_terminal(&["journal", "mark", "1", mark], "", &[]).lines(0);
            assert!(marked[0].contains("word asked  the first"), "{marked:?}");
        }
    });
    let shown = project.run(&["journal"], "").lines(0);
    assert!(shown[0].ends_with(": 101 events"), "{}", shown[0]);
    assert!(shown.contains(&"words: 101 asked; you marked 1: 0 right, 1 wrong".to_owned()), "{shown:#?}");
    assert_eq!(project.journal().len(), 105);
}

#[test]
fn two_processes_that_write_at_once_lose_no_line() {
    const EACH: usize = 200;
    let project = project();
    // A line longer than a page of memory, which a write in two halves would mix with another.
    let ask = |word: &str| {
        let line = format!("for i in $(seq {EACH}); do four-loops ask {word}$(printf %06000d 0) > /dev/null; done");
        project.shell(&line).lines(0);
    };
    std::thread::scope(|scope| ["one", "other"].into_iter().for_each(|word| drop(scope.spawn(move || ask(word)))));
    let journal = project.journal();
    let asked = |word: &str| {
        let word = format!("{word}{}", "0".repeat(6000));
        journal.iter().filter(|event| event["word"] == word.as_str()).count()
    };
    assert_eq!((asked("one"), asked("other"), journal.len()), (EACH, EACH, 2 * EACH));
}

#[test]
fn outside_git_there_is_no_journal() {
    let project = Project::new();
    std::fs::remove_dir_all(project.root().join(".git")).unwrap();
    let none = "no journal: this folder is in no git repository";
    assert_eq!(project.run(&["journal"], "").lines(0), [none]);
    let run = project.at_terminal(&["journal", "mark", "1", "right"], "", &[]);
    assert_eq!((run.code(), run.stdout()), (1, format!("error: {none}\n")));
}
