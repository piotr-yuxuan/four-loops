//! The page of concepts, as `docs/reference/commands.md` and `docs/reference/hook.md` give it:
//! what `four-loops concepts` prints, and what the hook gives at the start of a session.

mod common;

use common::{Project, copy};
use serde_json::{Value, json};

const LOAN: &str = r#"+++
concept = "Loan"
tier = "kernel"
avoid = [
  "borrowing",
  "rental: for a loan that is paid",
  { word = "checkout", use = ["lend"] },
  { word = "issue", sense = "for the act of lending", use = ["lend", "hand over"] },
]
+++

# Loan

One book lent to one member.

A second paragraph, which the page leaves to the entry.
"#;

const CODE: &str = r#"[rust]
roots = ["src"]

[concept.Loan]
home = ["Loan"]
operations = ["Loan::open: lends a book to a member.", "overdue: the loans past their day."]
paths = ["src/loan.rs"]
"#;

/// A provisional entry: prose alone, which needs no Alloy.
fn entry(concept: &str, summary: &str) -> String {
    format!("+++\nconcept = \"{concept}\"\ntier = \"context\"\n+++\n\n# {concept}\n\n{summary}\n")
}

/// A project whose root store has `Loan`, with its operations, and `Member`.
fn project() -> Project {
    let project = Project::new();
    project.ok(&["init", "--locale", "en-US"]);
    project.write(".concepts/loan.en-US.md", LOAN);
    project.write(".concepts/member.en-US.md", &entry("Member", "Someone who may borrow books."));
    project.write(".concepts/code.toml", CODE);
    project.ok(&["adopt"]);
    project
}

/// What the hook answers to an event that starts in a folder: the context that it adds, under
/// the event's own name, or None for silence.
fn context(project: &Project, event: &str, folder: &str) -> Option<String> {
    let input = json!({"session_id": "page", "hook_event_name": event, "cwd": project.root().join(folder)});
    let run = project.run(&["hook", "claude"], &input.to_string());
    assert_eq!(run.code(), 0, "{}", run.stderr());
    (!run.stdout().is_empty()).then(|| {
        let answer: Value = serde_json::from_str(&run.stdout()).expect("one JSON object");
        let output = &answer["hookSpecificOutput"];
        assert_eq!(output["hookEventName"], event);
        assert!(output.get("permissionDecision").is_none(), "{output}");
        output["additionalContext"].as_str().expect("a context").to_owned()
    })
}

#[test]
fn a_concept_has_its_word_meaning_words_to_avoid_entry_and_operations() {
    let page = project().ok(&["concepts"]);
    let loan = "- **Loan**: One book lent to one member. Avoid: borrowing, rental (for a loan that is paid), \
                checkout (say lend), issue (for the act of lending; say lend or hand over). [loan.en-US.md]\n  \
                - Loan::open: lends a book to a member.\n  - overdue: the loans past their day.\n";
    assert!(page.contains(&format!("\n## .concepts/\n\n{loan}")), "{page}");
    assert!(page.contains("\n- **Member**: Someone who may borrow books. [member.en-US.md]\n"), "{page}");
    assert!(!page.contains("second paragraph") && !page.contains("Proposed"), "{page}");
}

#[test]
fn the_page_names_the_rulings_that_await_the_owner() {
    let project = project();
    project.ok(&["decision", "new", "--id", "R7", "--title", "A loan holds one book"]);
    project.ok(&["decision", "new", "--id", "Q7", "--title", "Who pays?", "--kind", "open-question"]);
    let page = project.ok(&["concepts"]);
    assert!(page.contains("\nProposed, and not accepted by the owner yet:\n\n- R7: A loan holds one book\n"), "{page}");
    assert!(!page.contains("Q7"), "{page}");
}

#[test]
fn the_page_says_that_the_store_is_frozen_and_which_names_are_retired() {
    let project = project();
    project.ok(&["decision", "new", "--id", "R7", "--title", "Lent", "--retire", "Holder=Loan", "--retire", "Desk"]);
    let retired = "\nRetired names, which no new name uses: Holder (say Loan), Desk.\n";
    let before = project.ok(&["concepts"]);
    assert!(!before.contains("Retired names") && !before.contains("frozen"), "{before}");
    project.accept("R7", "Yes.");
    project.ok(&["freeze"]);
    let page = project.ok(&["concepts"]);
    assert!(page.contains(retired), "{page}");
    assert!(page.contains("\nThe store is frozen: ") && page.contains("`four-loops decision new`"), "{page}");
}

#[test]
fn a_session_and_a_subagent_start_with_the_page() {
    let project = project();
    let page = project.ok(&["concepts"]);
    for event in ["SessionStart", "SubagentStart"] {
        let context = context(&project, event, "").expect("a page");
        assert!(context.starts_with("four-loops: ") && context.ends_with(&page), "{context}");
    }
}

#[test]
fn a_session_without_a_store_starts_in_silence() {
    assert_eq!(context(&Project::new(), "SessionStart", ""), None);
    assert_eq!(context(&project(), "SessionEnd", ""), None);
}

#[test]
fn a_session_is_told_that_the_store_does_not_read() {
    let project = project();
    project.write(".concepts/code.toml", "[concept.Loan\n");
    let context = context(&project, "SessionStart", "").expect("a warning");
    assert!(context.contains("code.toml") && context.contains("`four-loops check`"), "{context}");
    assert_eq!(project.run(&["concepts"], "").code(), 2);
}

#[test]
fn the_page_says_which_word_it_lacks() {
    let project = project();
    let entry = project.read(".concepts/member.en-US.md");
    project.write(".concepts/member.en-US.md", &entry.replace("tier = \"", "tier = \"un"));
    let page = project.ok(&["concepts"]);
    assert!(page.contains("- member.en-US.md does not read, and its word is missing here"), "{page}");
    assert!(page.contains("**Loan**"), "{page}");
}

/// Claude Code replaces a context of more than 10,000 characters by a preview
/// (`docs/reference/hook.md`): the page gives up what its functions do, then the functions, then
/// what its words mean, and never a word.
#[test]
fn a_long_page_gives_up_detail_and_never_a_word() {
    let project = project();
    let start = || {
        let page = context(&project, "SessionStart", "").expect("a page");
        assert!(page.chars().count() <= 10_000 && page.contains("**Member**"), "{page}");
        assert!(page.contains("Avoid: borrowing, rental (for a loan that is paid)"), "{page}");
        assert!(page.contains("shortened: `four-loops concepts` prints it whole"), "{page}");
        page
    };
    let operations = |count: usize, does: &str| {
        let listed: Vec<String> = (0..count).map(|n| format!("\"count_{n}: {does}\"")).collect();
        let code = CODE.replace("operations = [", &format!("operations = [{}, ", listed.join(", ")));
        project.write(".concepts/code.toml", &code);
    };
    operations(60, &"counts every book of the shelf, one by one, in the order of their names.".repeat(2));
    let functions = start();
    assert!(functions.contains("count_59, Loan::open, overdue\n") && !functions.contains("one by one"), "{functions}");
    operations(1_500, "counts a book.");
    let meanings = start();
    assert!(meanings.contains("One book lent to one member.") && !meanings.contains("count_"), "{meanings}");
    for n in 0..200 {
        let summary = "A member of the library, as the desk knows them on a busy day.";
        project.write(&format!(".concepts/reader-{n}.en-US.md"), &entry(&format!("Reader{n}"), summary));
    }
    let words = start();
    assert!(words.contains("- **Reader99**.\n") && !words.contains("One book lent"), "{words}");
    let whole = project.ok(&["concepts"]);
    assert!(whole.contains("A member of the library") && whole.contains("count_59: counts a book."), "{whole}");
    assert!(!whole.contains("shortened"), "{whole}");
}

/// The example of a real project, with its 32 concepts: every word and every function's name.
#[test]
fn the_example_store_fits_at_the_start_of_a_session() {
    let project = Project::new();
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/research/the-tool-at-0.1/examples/static-sql-lineage/concepts");
    copy(&example, &project.root().join(".concepts"));
    let files = std::fs::read_dir(&example).expect("the example").map(|file| file.expect("a file").file_name());
    let entries = files.filter(|name| name.to_string_lossy().ends_with(".en-US.md")).count();
    let page = context(&project, "SessionStart", "").expect("a page");
    assert!(page.chars().count() <= 10_000, "{}", page.chars().count());
    assert_eq!(page.lines().filter(|line| line.starts_with("- **")).count(), entries, "{page}");
    let code: toml::Table = toml::from_str(&project.read(".concepts/code.toml")).expect("the homes");
    let homes = code["concept"].as_table().expect("concepts").values().filter_map(|home| home.get("operations"));
    let operations: Vec<&str> = homes.flat_map(|o| o.as_array().expect("a list")).filter_map(|o| o.as_str()).collect();
    assert!(operations.len() > 40, "{}", operations.len());
    let missing: Vec<&&str> =
        operations.iter().filter(|o| !page.contains(o.split(": ").next().expect("a name"))).collect();
    assert!(missing.is_empty(), "{missing:?}");
}

/// From a folder above a domain, the page names the domain; in the domain, it holds its words.
#[test]
fn a_domain_is_named_from_above_and_read_from_within() {
    let project = project();
    project.write("src/fines/.concepts/fine.en-US.md", &entry("Fine", "What a late loan costs."));
    project.ok(&["adopt"]);
    let above = project.ok(&["concepts"]);
    assert!(above.contains("- `four-loops concepts src/fines`\n") && !above.contains("**Fine**"), "{above}");
    let within = context(&project, "SessionStart", "src/fines").expect("a page");
    let fine = "\n## src/fines/.concepts/\n\n- **Fine**: What a late loan costs. [fine.en-US.md]\n";
    assert!(within.contains("**Loan**") && within.ends_with(fine), "{within}");
}
