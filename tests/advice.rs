// SPDX-License-Identifier: EUPL-1.2
//! What an agent is told of the names that it adds, by the hook, and of a word that it asks. What is expected is
//! that of `docs/reference/advice.md`, whose examples are held word for word, and of `docs/reference/hook.md`.

mod common;

use common::Project;
use serde_json::json;

const PAGE: &str = include_str!("../docs/reference/advice.md");

/// The line above the names of the code that hold a word.
const HOLD: &str = "names that hold it (methods and constants are not read):";

/// The file of the page's examples.
const SESSION: &str = "src/basket/checkout.py";
const BEFORE: &str = "def check_out(items):\n    return items\n";
/// The type that the design's example adds, in both languages.
const PYTHON: &str = "class TransactionManager:\n    ended: str\n    status: str\n    errors: list\n";
const RUST: &str =
    "pub struct TransactionManager {\n    ended: bool,\n    status: String,\n    errors: Vec<String>,\n}\n";

fn project() -> Project {
    common::order_and_basket(BEFORE)
}

/// What the hook tells an agent of its edit of a file, which now holds this text; none when it says nothing. Whatever it
/// says decides nothing.
#[track_caller]
fn told(project: &Project, tool: &str, file: &str, content: &str) -> Option<String> {
    let answer = project.hook(&project.edited(tool, file, content))?;
    let text = answer["hookSpecificOutput"]["additionalContext"].as_str().expect("a context");
    let context = json!({ "hookEventName": "PostToolUse", "additionalContext": text });
    assert_eq!(answer, json!({ "hookSpecificOutput": context }), "nothing but a context");
    Some(text.strip_prefix("four-loops: ").expect("the context says who speaks").to_owned())
}

/// What is told of a file that `Write` gives this text.
#[track_caller]
fn written(project: &Project, file: &str, text: &str) -> Option<String> {
    told(project, "Write", file, text)
}

/// The two lines that the page gives on `TransactionManager`.
fn example() -> String {
    let mut lines: Vec<&str> = PAGE.lines().filter(|line| line.starts_with("`TransactionManager` ")).collect();
    // The page gives the remark again where the turn ends.
    assert_eq!((lines.len(), lines.remove(1)), (3, lines[0]));
    lines.join("\n")
}

#[test]
fn an_edit_that_adds_a_type_is_told_what_its_words_mean() {
    let project = project();
    assert_eq!(told(&project, "Edit", SESSION, &format!("{PYTHON}\n\n{BEFORE}")), Some(example()));
    project.write(SESSION, BEFORE);
    assert_eq!(told(&project, "Write", SESSION, PYTHON), Some(example()));
    // In Rust, where the words of the file's name stay as they are.
    let rust = SESSION.replace(".py", ".rs");
    project.write(&rust, "pub fn bring() {}\n");
    let given = told(&project, "Edit", &rust, &format!("{RUST}\npub fn bring() {{}}\n")).unwrap();
    assert_eq!(given, example().replace(SESSION, &rust));
}

/// Its file beside a concept's folder lies in that folder, for the hook as for `ask`.
#[test]
fn an_edit_in_clojure_is_told_as_any_other() {
    let project = project();
    let record = "(ns basket.checkout)\n(defrecord TransactionManager [ended status errors])\n";
    let file = SESSION.replace(".py", ".clj");
    assert_eq!(written(&project, &file, record), Some(example().replace(SESSION, &file)));
    let payment = "(defrecord CheckoutPayment [at])\n(defn payment [order] order)\n";
    for file in ["src/order.clj", "src/order/ending.cljc", "src/syncs.clj", "src/basket/checkout_test.clj"] {
        assert_eq!(written(&project, file, payment), None, "{file}");
    }
    assert!(written(&project, "src/basket/order.clj", payment).is_some());
    let asked = project.ok(&["ask", "payment"]);
    for line in [
        "src/order.clj:1: CheckoutPayment (record, in Order)",
        "src/order.clj:2: payment (function, in Order)",
        "src/basket/order.clj:1: CheckoutPayment (record, in Basket)",
    ] {
        assert!(asked.contains(line), "{line} in {asked}");
    }
    assert!(!asked.contains("checkout_test.clj"), "{asked}");
}

#[test]
fn a_file_that_an_edit_creates_is_told_its_own_name() {
    let project = project();
    let starts = "`purchase` (src/basket/purchase.py): *Order* avoids *purchase* and says *order*: ";
    for (tool, content) in [("Write", ""), ("Edit", "import sys\n"), ("Write", "import sys\n")] {
        let given = told(&project, tool, "src/basket/purchase.py", content).unwrap_or_default();
        assert!(given.starts_with(starts) && given.lines().count() == 1, "{tool}: {given}");
        std::fs::remove_file(project.root().join("src/basket/purchase.py")).unwrap();
    }
    // One that was there and held nothing is as new: for `Write`, Claude Code gives the same event.
    project.write("src/basket/purchase.py", "");
    assert!(written(&project, "src/basket/purchase.py", "import sys\n").is_some());
    // Once it holds something, its name is no longer added.
    assert_eq!(written(&project, "src/basket/purchase.py", "import os\n"), None);
}

#[test]
fn an_owned_word_is_told_where_its_folder_is_not() {
    let project = project();
    let payment = "class CheckoutPayment: pass\n";
    let given = written(&project, SESSION, payment).unwrap();
    assert!(PAGE.contains(&format!("```text\n{given}\n```")), "{given}");
    let silent =
        ["src/order/ending.py", "src/order/deep/ending.py", "src/order.py", "src/order.rs", "src/syncs/ending.py"];
    for file in silent {
        assert_eq!(written(&project, file, if file.ends_with(".rs") { "struct Payment;" } else { payment }), None);
    }
    // An identity lies in the folder of the shared values, and bears its concept's name there.
    assert_eq!(written(&project, "src/shared/run_id.rs", "pub struct OrderId(u64);\n"), None);
    let given = written(&project, "src/shared/ids.rs", "pub struct PurchaseId(u64);\n").unwrap();
    assert!(given.starts_with("`PurchaseId` (src/shared/ids.rs): *Order* avoids *purchase*"), "{given}");
    // Beside a folder that is a package, Python never loads the file, which is then not in the concept's place.
    project.write("src/order/__init__.py", "");
    project.write("src/order.py", "");
    assert!(written(&project, "src/order.py", payment).is_some());
}

/// The nearest folder of a concept is where a file lies, whether its entry reads or not.
#[test]
fn a_folder_whose_entry_does_not_read_is_not_that_of_the_concept_above_it() {
    let project = project();
    project.write("src/order/deep/CONCEPT.md", "# Deep\n");
    let given = written(&project, "src/order/deep/ending.py", "class CheckoutPayment: pass\n").unwrap_or_default();
    let given = given.replace("src/order/deep/ending.py", SESSION);
    assert!(PAGE.contains(&format!("```text\n{given}\n```")), "{given}");
}

/// It bears the name of that folder, whether the entry there reads or not.
#[test]
fn a_file_that_stands_for_a_declared_folder_is_told_nothing_of_its_name() {
    let project = project();
    project.write("four-loops.toml", "concepts = \"src\"\nsyncs = \"src/purchase\"\nshared = \"src/transaction\"\n");
    project.write("src/order/payment/CONCEPT.md", "# Payment\n");
    project.concept("status", &common::entry("Status"), None);
    // Each is a word of *Order*, or one that it avoids.
    for folder in ["src/order/payment", "src/status", "src/purchase", "src/transaction"] {
        for file in [".rs", "/mod.rs", ".py", "/__init__.py", ".clj"].map(|end| format!("{folder}{end}")) {
            assert_eq!(written(&project, &file, ""), None, "{file}");
        }
    }
    assert!(written(&project, "src/basket/status.py", "").is_some(), "it only shares the name of one");
}

/// Nobody can tell which names an edit added without the text before it, or the one after.
#[test]
fn an_edit_whose_texts_are_not_known_is_silent() {
    use std::os::unix::fs::PermissionsExt;
    let project = project();
    let edited = project.edited("Write", SESSION, PYTHON);
    for response in [json!(null), json!("The file was written."), json!({ "filePath": SESSION })] {
        let mut unknown = edited.clone();
        unknown["tool_response"] = response;
        assert_eq!(project.hook(&unknown), None, "{unknown}");
    }
    let file = project.root().join(SESSION);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    assert_eq!(project.hook(&edited), None, "a file that cannot be read");
    std::fs::remove_file(&file).unwrap();
    assert_eq!(project.hook(&edited), None, "a file that is gone");
}

#[test]
fn what_is_no_source_of_the_project_is_silent() {
    let project = project();
    for file in ["scripts/a.py", "src/basket/notes.md", "src/basket/tests/a.py", "src/basket/test_a.py"] {
        assert_eq!(written(&project, file, PYTHON), None, "{file}");
    }
    // The hook does not ask git, which would see no source here.
    project.write(".gitignore", "built/\n");
    assert!(written(&project, "src/built/a.py", PYTHON).is_some());
    let added = format!("def result():\n    class Status: pass\n\n\n{BEFORE}");
    assert_eq!(written(&project, SESSION, &added), None, "a function and a local");
    project.write(SESSION, &format!("{PYTHON}\n\n{BEFORE}"));
    assert_eq!(written(&project, SESSION, &format!("{BEFORE}\n\n{PYTHON}")), None, "moved");
}

/// Such as `src/syncs.py` where the concepts lie in `src/ideas/`: the walls read it, and so does the hook.
#[test]
fn code_beside_a_folder_of_the_settings_is_told_wherever_that_lies() {
    let project = project();
    project.write("four-loops.toml", "concepts = \"src\"\nsyncs = \"syncs\"\nshared = \"shared\"\n");
    let remark = example().lines().next().unwrap().to_owned();
    for file in ["syncs.py", "shared.py"] {
        let given = written(&project, file, PYTHON).unwrap_or_default();
        assert!(given.starts_with(&remark.replace(SESSION, file)), "{file}: {given}");
    }
}

#[test]
fn a_project_without_settings_is_told_nothing_of_its_names() {
    let project = project();
    std::fs::remove_file(project.root().join("four-loops.toml")).unwrap();
    assert_eq!(written(&project, "src/basket/a.py", PYTHON), None);
}

#[test]
fn an_entry_that_does_not_read_keeps_no_other_silent() {
    let project = project();
    project.write("src/basket/CONCEPT.md", "# Basket\n");
    let given = written(&project, "src/basket/a.py", PYTHON).unwrap();
    assert!(given.starts_with("`TransactionManager` (src/basket/a.py): *Order* avoids *transaction*"), "{given}");
    // Nor does a proposal speak before the owner accepts it.
    project.write("src/loan/CONCEPT.proposed.md", &common::entry("Session"));
    assert_eq!(written(&project, "src/basket/checkout.rs", ""), None);
}

/// The refusal of an entry stands alone, and no advice ever holds a decision.
#[test]
fn advice_holds_no_decision() {
    let project = project();
    // `told` holds that a context is all that is answered, for each tool.
    for tool in ["Write", "Edit"] {
        assert!(told(&project, tool, &format!("src/basket/{tool}.py"), PYTHON).is_some(), "{tool}");
    }
}

#[test]
fn asking_reads_the_projects_sources() {
    let project = project();
    project.write("src/order/mod.rs", &format!("{}pub struct Payment;\n", "\n".repeat(11)));
    project.write("src/report.py", "\n\ndef payment_of(): pass\n");
    project.write("src/tests/payment.py", "class Payment: pass\n");
    let meaning = PAGE.lines().find(|line| line.starts_with("*Order* (src/order/) owns *payment*")).unwrap();
    let holders = ["src/order/mod.rs:12: Payment (struct, in Order)", "src/report.py:3: payment_of (function)"];
    let expected = [&[meaning, HOLD], &holders[..]].concat();
    assert_eq!(project.run(&["ask", "payment"], "").lines(0), expected);
    // A file has a name too, and a phrase needs no quotes.
    project.write("src/basket/late_night.py", "");
    let night = [HOLD, "src/basket/late_night.py:1: late_night (file, in Basket)"];
    assert_eq!(project.run(&["ask", "late", "night"], "").lines(0), night);
    assert_eq!(project.run(&["ask", "late night"], "").lines(0), night);
}

/// In a project whose code has not moved yet, `check` and the hook know whose a file is that lies beside a concept's
/// folder. So does the answer to an agent.
#[test]
fn asking_knows_the_code_that_lies_beside_its_folder() {
    let project = project();
    project.write("src/order.rs", "pub struct Payment;\n");
    let held = project.run(&["ask", "payment"], "").lines(0);
    assert_eq!(held[1..], [HOLD, "src/order.rs:1: Payment (struct, in Order)"]);
    let listed = project.run(&["ask"], "").lines(0);
    assert!(listed.contains(&"src/order.rs:1 struct Payment Order".to_owned()), "{listed:?}");
}

/// The agent that asks a word learns that a proposal holds it, and that this is not the owner's word yet.
#[test]
fn asking_tells_of_a_concept_that_is_only_proposed() {
    let project = project();
    let pantry = common::entry("Pantry")
        .replace("Keep books where a reader finds them.", "Know what is at home, so that nothing is bought twice.")
        .replace("\n## What it is not", "\n## Words to avoid\n\n- stock: say pantry\n\n## What it is not");
    project.write("src/pantry/CONCEPT.proposed.md", &pantry);
    let proposed = PAGE.lines().filter(|line| line.starts_with("only proposed: ")).collect::<Vec<_>>();
    assert_eq!(proposed.len(), 2, "the page gives one line for a word, and one for a concept that is near");
    assert_eq!(project.run(&["ask", "stock"], "").lines(0), proposed[..1]);
    let near = project.run(&["ask", "book", "keeper"], "").lines(0);
    assert!(near.contains(&proposed[1].to_owned()), "{near:?}");
    // A proposal over an entry that stands says nothing more than the entry.
    let run = project.read("src/order/CONCEPT.md").replace("- purchase: say order\n", "- task: say order\n");
    project.write("src/order/CONCEPT.proposed.md", &run);
    assert_eq!(
        project.run(&["ask", "task"], "").lines(0),
        ["no concept and no name holds *task* (methods and constants are not read)"]
    );
    let purchase = project.run(&["ask", "purchase"], "").lines(0);
    assert!(
        purchase.len() == 1 && purchase[0].starts_with("*Order* (src/order/) avoids *purchase*, says *order*: "),
        "{purchase:?}"
    );
    // One that does not read is named, and the hook speaks for none.
    assert_eq!(written(&project, "src/basket/stock.py", "class Stock: pass\n"), None);
    std::fs::remove_file(project.root().join("src/basket/stock.py")).unwrap();
    project.write("src/pantry/CONCEPT.proposed.md", "# Pantry\n");
    let unread = PAGE.lines().find(|line| line.starts_with("src/pantry/CONCEPT.proposed.md does not read")).unwrap();
    // An entry that does not read is the one named, and not the proposal that mends it.
    let entry = project.read("src/order/CONCEPT.md");
    project.write("src/order/CONCEPT.md", "<<<<<<< HEAD\n");
    let broken = "src/order/CONCEPT.md does not read, and nothing of it is said here".to_owned();
    let said = project.run(&["ask", "stock"], "").lines(0);
    assert!(
        said.contains(&broken) && !said.iter().any(|line| line.contains("src/order/CONCEPT.proposed.md")),
        "{said:?}"
    );
    project.write("src/order/CONCEPT.md", &entry);
    let none = "no concept and no name holds *stock* (methods and constants are not read)";
    assert_eq!(project.run(&["ask", "stock"], "").lines(0), [none, unread]);
}

/// A project cut into layers keeps its concepts in one of them, and names of theirs lie in the others.
#[test]
fn asking_reads_every_source_that_git_sees() {
    let project = project();
    let layers = "concepts = \"src/groceries/domain\"\nsyncs = \"src/groceries/use_cases\"\nshared = \"src/groceries/domain/values\"\n";
    project.write("four-loops.toml", layers);
    project.write("src/groceries/domain/album/CONCEPT.md", &common::entry("Album"));
    project.write("src/groceries/domain/album/__init__.py", "class Album: pass\n");
    project.write(".gitignore", "built/\n");
    let walls = |project: &Project| {
        project.run(&["check"], "").stdout().lines().find(|line| line.starts_with("walls: ")).map(str::to_owned)
    };
    let before = walls(&project);
    for file in ["src/groceries/infrastructure/disk.py", "scripts/move.py", "tests/test_move.py", "built/a.py"] {
        project.write(file, "class AlbumRow: pass\n");
    }
    project.write("scripts/tool.rs", "struct AlbumTool;\n");
    let held = project.run(&["ask", "album"], "").lines(0);
    let expected = [
        HOLD,
        "scripts/move.py:1: AlbumRow (class)",
        "scripts/tool.rs:1: AlbumTool (struct)",
        "src/groceries/domain/album/__init__.py:1: album (file, in Album)",
        "src/groceries/domain/album/__init__.py:1: Album (class, in Album)",
        "src/groceries/infrastructure/disk.py:1: AlbumRow (class)",
    ];
    assert_eq!(held[1..], expected);
    // The walls and the hook read what they did.
    assert!(before.is_some());
    assert_eq!(walls(&project), before);
    assert_eq!(written(&project, "scripts/shelf.py", "class Album: pass\n"), None);
}

/// The entries of a project without walls lie beside no code: its names are read wherever they are.
#[test]
fn asking_reads_the_sources_of_a_project_without_walls() {
    let project = Project::new();
    project.configure_words("");
    project.write("docs/words/album/CONCEPT.md", &common::entry("Album"));
    project.write("src/billing/__init__.py", "class AlbumRow: pass\n");
    let held = project.run(&["ask", "album"], "").lines(0);
    assert!(held[0].starts_with("*Album* (docs/words/album/) "), "{held:?}");
    assert_eq!(held[1..], [HOLD, "src/billing/__init__.py:1: AlbumRow (class)"]);
}

#[test]
fn asking_without_a_word_lists_every_name() {
    let project = Project::new();
    project.configure("");
    assert_eq!(project.run(&["ask"], "").lines(0), [""; 0], "a project without sources");
    project.concept("basket", &common::entry("Basket"), None);
    project.write(SESSION, BEFORE);
    project.write("src/report.py", "\n\ndef payment_of(): pass\n");
    project.write("src/tests/payment.py", "class Payment: pass\n");
    project.write("scripts/nightly.py", "def order_all(): pass\n");
    let listed = project.run(&["ask"], "").lines(0).join("\n");
    assert!(PAGE.contains(&format!("```text\n{listed}\n```")), "{listed}");
    // An answer stops at twenty names; the list does not.
    let many: String = (0..32).map(|at| format!("struct Payment{at};\n")).collect();
    project.write("src/many.rs", &many);
    let listed = project.run(&["ask"], "").lines(0);
    assert_eq!(listed.len(), 6 + 1 + 32);
    assert_eq!(listed[36], "src/many.rs:32 struct Payment31 -");
}

#[test]
fn asking_gives_status_0_whatever_it_finds_and_2_without_a_project() {
    let project = project();
    assert_eq!(
        project.run(&["ask", "zebra"], "").lines(0),
        ["no concept and no name holds *zebra* (methods and constants are not read)"]
    );
    project.run(&["ask", ""], "").lines(0);
    project.write("four-loops.toml", "concepts = \"src\n");
    let run = project.run(&["ask", "payment"], "");
    assert_eq!((run.code(), run.stdout()), (2, String::new()));
    std::fs::remove_file(project.root().join("four-loops.toml")).unwrap();
    let run = project.run(&["ask", "payment"], "");
    assert_eq!((run.code(), run.stdout()), (2, String::new()));
}
