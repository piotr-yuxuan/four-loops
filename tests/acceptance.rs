// SPDX-License-Identifier: EUPL-1.2
//! What the owner accepts, at a terminal of the tests' own: `four-loops accept` and `decline`, and what
//! `check` says of what awaits them. Expectations come from `docs/reference/acceptance.md` and, for the last
//! line of a check, from `docs/reference/commands.md`.

mod common;

use common::{Project, Run, entry};

const ENTRY: &str = "src/shelf/CONCEPT.md";
const PROPOSAL: &str = "src/shelf/CONCEPT.proposed.md";
const RECORD: &str = ".four-loops/accepted/shelf.toml";

/// The last line of a check that found no error, where nothing waits.
const PASSED: &str = "passed; nothing awaits the owner";

/// A project with one concept, *Shelf*, which nobody accepted yet, committed.
fn project() -> Project {
    let project = Project::new();
    project.configure("");
    project.concept("shelf", &entry("Shelf"), None);
    project.commit("Define a shelf");
    project
}

/// The same project, once the owner accepted the concept and committed it.
fn accepted() -> Project {
    let project = project();
    accept(&project, &[], "yes");
    project.commit("Accept");
    project
}

/// Accepts at a terminal, with this one line, and expects no refusal.
fn accept(project: &Project, named: &[&str], line: &str) -> Run {
    let run = project.at_terminal(&[&["accept"], named].concat(), "", &[line]);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    run
}

/// The lines of a check that await the owner.
fn awaiting(project: &Project) -> Vec<String> {
    let lines = project.check(0).into_iter();
    lines.filter_map(|line| line.strip_prefix("awaiting the owner: ").map(str::to_owned)).collect()
}

/// The files of the project that git sees changed, new ones included, and how.
fn changes(project: &Project) -> String {
    project.git(&["status", "--porcelain", "-uall"])
}

/// The last commit: the lines of its message, then its files.
fn commit(project: &Project) -> Vec<String> {
    let shown = project.git(&["show", "--format=%B", "--name-only", "HEAD"]);
    shown.lines().filter(|line| !line.is_empty()).map(str::to_owned).collect()
}

fn exists(project: &Project, file: &str) -> bool {
    project.root().join(file).exists()
}

/// Today, as `date` gives it.
fn today(project: &Project) -> String {
    project.shell("date -u +%F").stdout().trim().to_owned()
}

/// The last line of a check of this project, when only this much passed and awaits. A second command follows the
/// first as in "accept`, then `four-loops question answer one-shelf".
fn passed(project: &Project, awaiting: &str, command: &str) -> String {
    format!("passed; {awaiting} the owner: `cd '{}' && four-loops {command}`", project.root().display())
}

#[test]
fn an_entry_never_accepted_awaits_the_owner_and_passes() {
    let project = project();
    let lines = project.check(0);
    let verdict = passed(&project, "1 awaits", "accept");
    assert_eq!(lines, ["awaiting the owner: acceptance: Shelf was never accepted", "claims: none", &verdict]);
}

#[test]
fn an_entry_changed_since_awaits_the_owner_and_passes() {
    let project = accepted();
    assert_eq!(project.check(0), ["claims: none", PASSED]);
    project.write(ENTRY, &entry("Shelf").replace("A catalogue.", "A catalogue, nor a room."));
    let changed = format!("acceptance: Shelf changed since {}: {ENTRY}", today(&project));
    assert_eq!(awaiting(&project), [changed]);
    project.write(ENTRY, &entry("Shelf"));
    assert_eq!(awaiting(&project), Vec::<String>::new(), "it counts again as last accepted");
    project.git(&["mv", "src/shelf", "src/furniture"]);
    project.ok(&["page"]);
    assert_eq!(awaiting(&project), Vec::<String>::new(), "a folder that moves asks nothing");
}

#[test]
fn a_first_proposal_awaits_the_owner_who_makes_it_the_entry() {
    let project = Project::new();
    project.configure("");
    project.write(PROPOSAL, "# Shelf\n");
    assert_eq!(project.check(1).len(), 6 + 2, "each of the six sections required is missing");
    project.write(PROPOSAL, &entry("Shelf"));
    assert_eq!(awaiting(&project), [format!("acceptance: Shelf has a proposal: {PROPOSAL}")]);
    accept(&project, &["src/shelf"], "yes");
    assert_eq!(project.read(ENTRY), entry("Shelf"));
    assert!(!exists(&project, PROPOSAL));
    assert_eq!(awaiting(&project), Vec::<String>::new());
}

#[test]
fn yes_accepts_a_new_entry_with_or_without_words() {
    for (line, words) in [("yes", None), ("Yes, a shelf \"holds\" books.", Some("a shelf \"holds\" books."))] {
        let project = project();
        accept(&project, &[], line);
        let record: toml::Table = project.read(RECORD).parse().unwrap();
        assert_eq!(record["concept"].as_str(), Some("Shelf"));
        assert_eq!(record["on"].as_datetime().unwrap().to_string(), today(&project));
        assert_eq!(record.get("words").and_then(|words| words.as_str()), words);
        let sum = project.shell(&format!("sha256sum {ENTRY}")).stdout();
        let digest = format!("sha256:{}", sum.split(' ').next().unwrap());
        assert_eq!(
            record["files"].as_table().unwrap().iter().collect::<Vec<_>>(),
            [(&"CONCEPT.md".into(), &digest.into())]
        );
        assert_eq!(awaiting(&project), Vec::<String>::new());
    }
}

#[test]
fn a_proposal_takes_the_place_of_its_entry() {
    let project = accepted();
    let proposed = entry("Shelf").replace("A catalogue.", "A catalogue, nor a room.");
    project.write(PROPOSAL, &proposed);
    assert_eq!(awaiting(&project), [format!("acceptance: Shelf has a proposal: {PROPOSAL}")]);
    accept(&project, &["SHELF"], "yes");
    assert_eq!((project.read(ENTRY), exists(&project, PROPOSAL)), (proposed, false));
    assert_eq!(awaiting(&project), Vec::<String>::new());
}

#[test]
fn a_line_that_is_neither_yes_nor_no_changes_nothing() {
    let project = project();
    project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "A room."));
    let before = changes(&project);
    for line in ["", "not yet", "yesterday's was better", "yes?", "yes/no", "no?"] {
        let run = accept(&project, &[], line);
        assert!(run.stdout().contains("nothing changed"), "{}", run.stdout());
        assert_eq!(changes(&project), before, "{line:?}");
    }
    let ended = project.at_terminal(&["accept"], "", &[]);
    assert_eq!((ended.code(), changes(&project)), (0, before), "the end of the input");
    assert!(ended.stdout().ends_with('\n'), "the owner's next prompt begins a line: {:?}", ended.stdout());
}

#[test]
fn no_declines_a_proposal() {
    let project = accepted();
    project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "A room."));
    let run = accept(&project, &[], "no, a room holds shelves");
    assert!(run.stdout().contains("a room holds shelves\n"), "the reason is printed back: {}", run.stdout());
    assert_eq!(changes(&project), "", "the proposal is gone and all else stands");
    assert_eq!(awaiting(&project), Vec::<String>::new());
}

/// Never accepted, edited in place, and gone.
#[test]
fn no_without_a_proposal_changes_nothing() {
    let project = accepted();
    project.concept("loan", &entry("Loan"), None);
    for edit in [entry("Shelf"), entry("Shelf").replace("A catalogue.", "A room."), String::new()] {
        project.write(ENTRY, &edit);
        if edit.is_empty() {
            std::fs::remove_file(project.root().join(ENTRY)).unwrap();
        }
        let before = (changes(&project), awaiting(&project));
        let run = project.at_terminal(&["accept"], "", &["no, it says too much", "no"]);
        assert_eq!(run.code(), 0, "{}", run.stdout());
        assert!(run.stdout().contains("still awaits you"), "{}", run.stdout());
        assert!(!run.stdout().contains("declines the proposal"), "none is offered: {}", run.stdout());
        assert_eq!((changes(&project), awaiting(&project)), before);
    }
}

/// The whole screen of the example that `docs/reference/acceptance.md` gives.
#[test]
fn accept_shows_what_the_reference_shows() {
    let page = include_str!("../docs/reference/acceptance.md");
    let example = page.split_once("```console\n$ four-loops accept\n").unwrap().1.split_once("```").unwrap().0;
    let project = Project::new();
    project.configure("");
    let order = |using: &str, avoiding: &str| {
        format!("{}\n## Words to use\n\n- order\n{using}\n## Words to avoid\n\n- purchase\n{avoiding}", entry("Order"))
    };
    project.concept("order", &order("- status\n", ""), None);
    accept(&project, &[], "yes");
    project.write("src/order/CONCEPT.proposed.md", &order("", "- status: say payment\n"));
    project.commit("Propose");
    let screen = accept(&project, &[], "yes, a status is what the van has").stdout();
    assert_eq!(screen, example.replace("/home/me/groceries", &project.root().display().to_string()));
}

#[test]
fn a_proposal_that_renames_a_concept_takes_one_yes() {
    let project = accepted();
    project.write(PROPOSAL, &entry("Book case"));
    assert_eq!(awaiting(&project), [format!("acceptance: Shelf has a proposal: {PROPOSAL}")]);
    let run = accept(&project, &["shelf"], "yes");
    assert!(run.stdout().contains("- # Shelf\n+ # Book case\n"), "{}", run.stdout());
    assert!(!run.stdout().contains("## Purpose"), "a title heads no section: {}", run.stdout());
    assert_eq!((exists(&project, RECORD), exists(&project, ".four-loops/accepted/book-case.toml")), (false, true));
    assert_eq!(project.check(0), ["claims: none", PASSED]);
}

/// A second concept under a name in use would share its record.
#[test]
fn a_proposal_that_takes_the_name_of_another_concept_is_refused() {
    let project = accepted();
    project.write("src/loan/CONCEPT.proposed.md", &entry("shelf"));
    let before = changes(&project);
    let run = project.at_terminal(&["accept"], "", &["yes"]);
    assert_eq!((run.code(), changes(&project)), (1, before), "{}", run.stdout());
    assert!(run.stdout().contains("src/shelf/"), "{}", run.stdout());
}

/// The record of a concept that is gone is the owner's to end: no proposal takes it from under them.
#[test]
fn a_proposal_takes_the_name_of_a_gone_concept_once_the_owner_ended_it() {
    let project = accepted();
    project.concept("loan", &entry("Loan"), None);
    accept(&project, &["loan"], "yes");
    std::fs::remove_file(project.root().join("src/loan/CONCEPT.md")).unwrap();
    project.write(PROPOSAL, &entry("Loan"));
    let before = changes(&project);
    let refused = project.at_terminal(&["accept", "shelf"], "", &["yes"]);
    assert_eq!((refused.code(), changes(&project)), (1, before), "{}", refused.stdout());
    assert!(refused.stdout().contains("`four-loops accept loan`"), "{}", refused.stdout());
    let run = project.at_terminal(&["accept"], "", &["yes", "yes"]);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    assert!(run.stdout().contains("Ended: the acceptance of Loan."), "{}", run.stdout());
    assert!(run.stdout().contains("Accepted: Loan."), "{}", run.stdout());
    assert_eq!(project.check(0), ["claims: none", PASSED]);
}

/// The first of two proposals of one name takes it, and the second is then refused, in the same round.
#[test]
fn two_proposals_of_one_name_lose_no_acceptance() {
    let project = accepted();
    project.concept("loan", &entry("Loan"), None);
    accept(&project, &["loan"], "yes");
    for folder in ["loan", "shelf"] {
        project.write(&format!("src/{folder}/CONCEPT.proposed.md"), &entry("Box"));
    }
    let run = project.at_terminal(&["accept"], "", &["yes, a loan", "yes"]);
    assert_eq!(run.code(), 1, "{}", run.stdout());
    assert!(run.stdout().contains("Box is already the name of the concept in src/loan/"), "{}", run.stdout());
    assert!(project.read(".four-loops/accepted/box.toml").contains("words = \"a loan\""));
    assert_eq!((exists(&project, RECORD), exists(&project, PROPOSAL)), (true, true), "Shelf is as it was");
    assert_eq!(project.read(ENTRY), entry("Shelf"));
}

/// The same of two concepts that are only proposed, such as by two agents on two branches: neither has the name yet.
#[test]
fn the_first_of_two_new_concepts_of_one_name_takes_it() {
    let project = accepted();
    for folder in ["box", "chest"] {
        project.write(&format!("src/{folder}/CONCEPT.proposed.md"), &entry("Box"));
    }
    let run = project.at_terminal(&["accept"], "", &["yes", "yes"]);
    assert_eq!(run.code(), 1, "{}", run.stdout());
    assert!(run.stdout().contains("Accepted: Box."), "{}", run.stdout());
    assert!(run.stdout().contains("Box is already the name of the concept in src/box/"), "{}", run.stdout());
    assert!(exists(&project, "src/box/CONCEPT.md") && exists(&project, "src/chest/CONCEPT.proposed.md"));
}

/// An acceptance is told by its name alone: once `CONCEPT.md` is gone, nobody knows whose it is, and a new concept of
/// that name would write its own over it.
#[test]
fn a_new_concept_does_not_take_an_acceptance_whose_entry_is_gone() {
    let project = accepted();
    project.write("src/rack/CONCEPT.proposed.md", &entry("Shelf"));
    let changed = entry("Shelf").replace("## Actions\n", "## Actions\n\n- dust.\n");
    project.write(PROPOSAL, &changed);
    accept(&project, &["src/shelf"], "yes");
    assert_eq!(project.read(ENTRY), changed, "the name is its own, whatever else is proposed");
    project.shell("mv src/shelf/CONCEPT.md src/shelf/CONCEPT.proposed.md");
    let before = project.read(RECORD);
    let run = project.at_terminal(&["accept", "src/rack"], "", &["yes"]);
    assert_eq!((run.code(), project.read(RECORD)), (1, before), "{}", run.stdout());
    assert!(run.stdout().contains("Shelf is already the name of the concept in src/shelf/"), "{}", run.stdout());
}

/// Shelf takes the name that Loan leaves, in the same round.
#[test]
fn a_name_that_a_concept_leaves_is_free_for_the_next() {
    let project = accepted();
    project.concept("loan", &entry("Loan"), None);
    accept(&project, &["loan"], "yes");
    project.commit("Accept Loan");
    project.write("src/loan/CONCEPT.proposed.md", &entry("Lending"));
    project.write(PROPOSAL, &entry("Loan"));
    let run = project.at_terminal(&["accept"], "", &["yes", "yes"]);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    assert_eq!(project.check(0), ["claims: none", PASSED]);
    assert_eq!(project.shell(run.stdout().lines().last().unwrap()).code(), 0, "{}", run.stdout());
    assert_eq!(changes(&project), "");
}

#[test]
fn accept_refuses_a_proposal_that_does_not_read() {
    let project = accepted();
    project.write(PROPOSAL, &entry("Shelf").replace("## Purpose", "## Porpoise"));
    let before = changes(&project);
    let run = project.at_terminal(&["accept"], "", &["yes"]);
    assert_eq!((run.code(), changes(&project)), (1, before), "{}", run.stdout());
    assert!(run.stdout().contains(&format!("{PROPOSAL}:1: no section \"Purpose\"")), "{}", run.stdout());
    assert!(!run.stdout().contains("\n> "), "the owner is asked nothing: {}", run.stdout());
}

/// Broken text is no claim that the solver breaks: it would take the place of claims that read.
#[test]
fn accept_refuses_claims_that_do_not_read() {
    common::alloy();
    let project = project();
    project.write("src/shelf/CONCEPT.als", "sig Shelf {}\n");
    accept(&project, &[], "yes");
    project.write("src/shelf/CONCEPT.proposed.als", "sig Shelf {\n");
    let before = changes(&project);
    let run = project.at_terminal(&["accept"], "", &["yes"]);
    assert_eq!((run.code(), changes(&project)), (1, before), "{}", run.stdout());
    assert!(run.stdout().contains("error: claim: src/shelf/CONCEPT.proposed.als:"), "{}", run.stdout());
    assert!(!run.stdout().contains("\n> "), "the owner is asked nothing: {}", run.stdout());
    assert_eq!(project.at_terminal(&["decline", "shelf"], "", &[]).code(), 0);
    assert!(!exists(&project, "src/shelf/CONCEPT.proposed.als"));
}

/// Alloy ends a line, and so a comment, at a carriage return alone, where the owner sees one line go on: they would
/// take for a comment what Alloy obeys. No Alloy is needed to know it.
#[test]
fn accept_refuses_claims_that_hold_a_carriage_return_alone() {
    let mut project = project();
    project.without_alloy = true;
    let hiding = "sig Shelf {}\n// a note\rfact Cheat { no Shelf }\n";
    let refused = |file: &str| {
        let before = changes(&project);
        let run = project.at_terminal(&["accept"], "", &["yes"]);
        assert_eq!((run.code(), changes(&project)), (1, before), "{}", run.stdout());
        assert!(run.stdout().contains(&format!("error: claim: src/shelf/{file}:2:10: ")), "{}", run.stdout());
        assert!(!run.stdout().contains("\n> "), "the owner is asked nothing: {}", run.stdout());
    };
    project.write("src/shelf/CONCEPT.als", hiding);
    refused("CONCEPT.als");
    project.write("src/shelf/CONCEPT.als", "sig Shelf {}\r\n// a note\r\n");
    accept(&project, &[], "yes");
    assert!(project.read(RECORD).contains("CONCEPT.als"), "the ends of lines of Windows are accepted");
    project.write("src/shelf/CONCEPT.proposed.als", hiding);
    refused("CONCEPT.proposed.als");
}

/// Where no Alloy can be asked, nobody knows whether they read, and the owner still has the last word.
#[test]
fn claims_that_nobody_can_check_do_not_prevent_accepting() {
    let mut project = project();
    project.without_alloy = true;
    project.write("src/shelf/CONCEPT.als", "sig Shelf {}\n");
    let run = accept(&project, &[], "yes");
    assert!(run.stdout().contains("nobody knows whether its sentences hold together"), "{}", run.stdout());
    assert!(project.read(RECORD).contains("CONCEPT.als"));
}

#[test]
fn decline_removes_a_proposal_at_a_terminal() {
    let project = accepted();
    project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "A room."));
    project.write("src/shelf/CONCEPT.proposed.als", "sig Shelf {}\n");
    let run = project.at_terminal(&["decline", "shelf"], "", &[]);
    assert_eq!((run.code(), changes(&project)), (0, String::new()), "{}\n{}", run.stdout(), run.stderr());
    let again = project.at_terminal(&["decline", "src/shelf/"], "", &[]);
    assert_eq!((again.code(), changes(&project)), (0, String::new()), "{}\n{}", again.stdout(), again.stderr());
    assert!(again.stdout().contains("no proposal"), "{}", again.stdout());
}

#[test]
fn accept_says_first_whether_the_claims_hold() {
    common::alloy();
    let project = project();
    let claims = "sig Shelf { beside: lone Shelf }\nassert Placed { no beside }\ncheck Placed for 3\n";
    project.write("src/shelf/CONCEPT.als", claims);
    // Two checks quote a part each of one sentence, and a third one that the proposal takes out. A story alone quotes
    // another: only a check can find a case.
    let proposed = "sig Shelf { beside: lone Shelf }\n\
                    -- \"After a book is put on a shelf\"\nassert Itself { all s: Shelf | s = s }\ncheck Itself for 3\n\
                    -- \"a reader finds it there\"\nassert Found { all s: Shelf | s in Shelf }\ncheck Found for 3\n\
                    -- \"A catalogue.\"\nassert Gone { all s: Shelf | some s }\ncheck Gone for 3\n\
                    -- \"For each shelf: its books.\"\nrun Story { some Shelf } for 3\n";
    project.write("src/shelf/CONCEPT.proposed.als", proposed);
    project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "A room."));
    let broken = "As it stands, its sentences may not all hold together (Placed)";
    let holds = "With the proposal, its claims hold: no case was found against them. They quote 1 of its sentences.\n";
    for (line, said) in [("no", holds), ("yes", &format!("{broken}: "))] {
        let screen = accept(&project, &[], line).stdout();
        let (claims, text) = (screen.find(said), screen.find("## Purpose"));
        assert!(claims.is_some() && claims < text, "{said}\n{screen}");
        assert_eq!(screen.contains(": Placed breaks"), line == "yes", "{screen}");
        // The text may fill several screens: what speaks against a `yes` stands again above the line that they type.
        let last = screen.rsplit_once("## What it is not").expect("the whole entry").1;
        let again = format!("\n{broken}. The lines above the text say more.\n`yes` accepts it");
        assert_eq!(last.contains(&again), line == "yes", "{screen}");
        assert!(!last.contains("its claims hold"), "{screen}");
    }
    assert_eq!(project.read("src/shelf/CONCEPT.als"), claims, "accepted, though a claim breaks");
    assert!(project.read(RECORD).contains("\"CONCEPT.als\" = \"sha256:"));
}

/// Several commands may state one claim, as `docs/reference/claims.md` says: it is one claim that breaks.
#[test]
fn accept_names_once_a_claim_that_two_commands_break() {
    common::alloy();
    let project = project();
    let claims = "sig Shelf {}\nassert Few { lone Shelf }\ncheck Few for 3\ncheck Few for 4\n";
    project.write("src/shelf/CONCEPT.als", claims);
    let screen = accept(&project, &[], "no").stdout();
    assert!(screen.contains("\nAs it stands, its sentences may not all hold together (Few). The lines "), "{screen}");
}

#[test]
fn an_open_question_awaits_the_owner_and_passes() {
    let project = accepted();
    common::ask(&project, "one-shelf");
    let verdict = passed(&project, "1 awaits", "question answer one-shelf");
    let open = "awaiting the owner: question: one-shelf, about Shelf, is open";
    assert_eq!(project.check(0), [open, "claims: none", &verdict]);
}

/// The case met on 22 December 2026: the owner was sent to accept a text that their answer was about to change.
#[test]
fn a_question_about_a_concept_comes_before_its_acceptance() {
    let project = accepted();
    let last = || project.check(0).pop().unwrap();
    // The question is about *Shelf*, and another concept awaits the owner.
    common::ask(&project, "one-shelf");
    project.write("src/loan/CONCEPT.proposed.md", &entry("Loan"));
    assert_eq!(last(), passed(&project, "2 await", "accept`, then `four-loops question answer one-shelf"));
    project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "A room."));
    assert_eq!(last(), passed(&project, "3 await", "question answer one-shelf`, then `four-loops accept"));
    // The first of those whose subject awaits, named by its folder as a command names it.
    for (id, about) in [("a-library", "Library"), ("b-loan", "src/loan"), ("z-loan", "Loan")] {
        let asked = common::QUESTION.replace("about = \"Shelf\"", &format!("about = \"{about}\""));
        assert_eq!(project.run(&["question", "ask", id], &asked).code(), 0);
    }
    assert_eq!(last(), passed(&project, "6 await", "question answer b-loan`, then `four-loops accept"));
    // One that is answered holds nothing back.
    for id in ["b-loan", "z-loan", "one-shelf"] {
        project.ok(&["question", "answer", id, "--choice", "2"]);
    }
    let last = last();
    assert!(last.ends_with(" && four-loops accept`, then `four-loops question answer a-library`"), "{last}");
}

#[test]
fn a_question_about_an_entry_that_does_not_read_comes_in_its_turn() {
    let project = accepted();
    for (id, about) in [("a-library", "Library"), ("b-loan", "src/loan")] {
        let asked = common::QUESTION.replace("about = \"Shelf\"", &format!("about = \"{about}\""));
        assert_eq!(project.run(&["question", "ask", id], &asked).code(), 0);
    }
    let last = |status| project.check(status).pop().unwrap();
    project.write("src/loan/CONCEPT.md", "# Loan\n");
    assert!(last(1).ends_with(" && four-loops question answer a-library`"), "{}", last(1));
}

/// The case met on 22 December 2026: a question left open for good, which would hide that a text awaits.
#[test]
fn the_last_line_gives_the_question_then_the_acceptance() {
    let project = project();
    common::ask(&project, "one-shelf");
    let both = passed(&project, "2 await", "question answer one-shelf`, then `four-loops accept");
    assert_eq!(project.check(0).pop().unwrap(), both);
    let screen = project.at_terminal(&["question", "answer", "one-shelf"], "", &["not yet"]);
    assert_eq!((screen.code(), project.check(0).pop().unwrap()), (0, both), "{}", screen.stdout());
    accept(&project, &[], "yes");
    let question = passed(&project, "1 awaits", "question answer one-shelf");
    assert_eq!(project.check(0).pop().unwrap(), question, "nothing is left to accept");
}

#[test]
fn accept_says_that_a_question_about_the_concept_is_open() {
    let project = accepted();
    common::ask(&project, "one-shelf");
    project.write("src/loan/CONCEPT.proposed.md", &entry("Loan"));
    project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "A room."));
    let run = project.at_terminal(&["accept"], "", &["", ""]);
    let screen = run.stdout();
    let open = "A question about it is open, one-shelf: answer it first, since your answer may change this text.\n";
    let (loan, shelf) = screen.split_once("Shelf, in src/shelf/").expect("Loan comes first");
    assert!(!loan.contains("A question about it"), "{screen}");
    let (before, text) = shelf.split_once("---- CONCEPT.md").expect("its lines");
    assert!(before.contains(open), "{screen}");
    assert!(text.contains(&format!("\n{open}`yes` accepts it, `no` declines the proposal")), "said again: {screen}");
    // While another concept waits, the owner reads how to stop.
    let stop = "Ctrl-D stops here, and keeps what you accepted.";
    assert!(loan.contains(stop) && !shelf.contains(stop), "{screen}");
    project.ok(&["question", "answer", "one-shelf", "--choice", "2"]);
    assert!(!accept(&project, &["shelf"], "yes").stdout().contains("A question about it"));
}

#[test]
fn the_last_line_of_check_gives_the_command_that_answers_what_awaits() {
    let project = project();
    for id in ["two-shelves", "one-shelf"] {
        common::ask(&project, id);
    }
    let last = |status: i32| project.check(status).pop().unwrap();
    assert_eq!(last(0), passed(&project, "3 await", "question answer one-shelf`, then `four-loops accept"));
    // The command answers from any folder, as the line gives it.
    let command = last(0).split('`').nth(1).unwrap().to_owned();
    let run = project.shell(&format!("cd / && {command}"));
    assert_eq!(run.code(), 1, "it runs, and refuses for want of a terminal: {}", run.stderr());
    accept(&project, &[], "yes");
    assert_eq!(last(0), passed(&project, "2 await", "question answer one-shelf"));
    project.write("src/loan/CONCEPT.md", "# Loan\n");
    assert!(last(1).starts_with("failed: 6 errors; 2 await the owner: `cd "), "{}", last(1));
}

#[test]
fn a_proposal_over_an_accepted_entry_shows_the_lines_that_change() {
    let project = Project::new();
    project.configure("");
    let words = |using: &str, avoiding: &str| {
        format!("{}\n## Words to use\n\n- shelf\n{using}\n## Words to avoid\n\n- rack\n{avoiding}", entry("Shelf"))
    };
    project.concept("shelf", &words("- board\n", ""), None);
    accept(&project, &[], "yes");
    project.write(PROPOSAL, &words("", "- board\n"));
    let screen = accept(&project, &[], "").stdout();
    let shown = "\n---- CONCEPT.md\n  ## Words to use\n- - board\n  ## Words to avoid\n+ - board\n\n";
    assert!(screen.contains(shown), "{screen}");
    assert!(!screen.contains("- rack") && !screen.contains("## Purpose"), "the changed lines alone: {screen}");
}

/// Neither a comment in a fenced block nor a line that only begins with `#` is a heading.
#[test]
fn a_changed_line_stands_under_the_heading_of_its_section() {
    let state = "- For each shelf: its books.\n";
    for above in ["```sh\n# list the books\nls shelf\n```\n\n", "#1 is the first shelf of the hall.\n\n"] {
        let project = Project::new();
        project.configure("");
        let text = entry("Shelf").replace(state, &format!("{above}{state}"));
        project.concept("shelf", &text, None);
        accept(&project, &[], "yes");
        project.write(PROPOSAL, &text.replace("its books.", "its books, in order."));
        let screen = accept(&project, &[], "").stdout();
        let shown = "\n---- CONCEPT.md\n  ## State\n- - For each shelf: its books.\n+ - For each shelf: its books, in order.\n\n";
        assert!(screen.contains(shown), "{screen}");
    }
}

/// A line that stays may come to belong elsewhere when a heading moves: the owner is shown it too.
#[test]
fn a_heading_that_moves_shows_the_whole_text_after_the_lines() {
    let bullets = "- burn (book): gone.\n- lend (book): out.\n- sell (book): gone.\n- take (book): back.\n";
    let avoiding = "\n## Words to avoid\n\n- rack\n";
    let accepted_text = entry("Shelf").replace("holds the book.\n", &format!("holds the book.\n{bullets}")) + avoiding;
    let heading = "\n## What it is not\n";
    let moved = accepted_text.replace(&format!("{bullets}{heading}"), &format!("{heading}{bullets}"));
    // A fence makes text of the heading that it holds.
    let fenced = accepted_text.replace(avoiding, &format!("\n```{avoiding}```\n"));
    for proposed in [moved, fenced] {
        let project = Project::new();
        project.configure("");
        project.concept("shelf", &accepted_text, None);
        accept(&project, &[], "yes");
        project.write(PROPOSAL, &proposed);
        let screen = accept(&project, &[], "").stdout();
        let (lines, whole) = (screen.find("\n---- CONCEPT.md\n"), screen.find(&proposed));
        assert!(lines.is_some() && lines < whole, "{screen}");
    }
}

/// The marks of a comment switch a claim off, and a brace that moves gives its lines to another claim.
#[test]
fn a_mark_of_the_claims_that_moves_shows_the_whole_text_after_the_lines() {
    let mut project = project();
    project.without_alloy = true;
    let claims = "sig Shelf {}\nassert Placed {\n  some Shelf\n}\ncheck Placed for 3\n";
    project.write("src/shelf/CONCEPT.als", claims);
    accept(&project, &[], "yes");
    let off = claims.replace("assert", "/*\nassert").replace("}\ncheck", "}\n*/\ncheck");
    let emptied = claims.replace("Placed {\n  some Shelf\n}", "Placed {\n}\nfact {\n  some Shelf\n}");
    for (proposed, whole) in [(off, true), (emptied, true), (claims.replace("for 3", "for 4"), false)] {
        project.write("src/shelf/CONCEPT.proposed.als", &proposed);
        let screen = accept(&project, &[], "").stdout();
        assert_eq!(screen.contains(&proposed), whole, "{screen}");
        assert!(screen.contains("\n---- CONCEPT.als\n"), "the claims alone are proposed, and to be read: {screen}");
    }
}

#[test]
fn a_changed_line_of_the_claims_stands_under_the_last_one_that_is_not_indented() {
    let mut project = project();
    project.without_alloy = true;
    let claims = "sig Shelf {}\nassert Placed {\n  some Shelf\n}\ncheck Placed for 3\n";
    project.write("src/shelf/CONCEPT.als", claims);
    // Nobody can check them here, which the owner reads again where they answer; the entry follows them.
    let screen = accept(&project, &[], "yes").stdout();
    assert!(screen.contains("\n---- CONCEPT.als, for the solver: you need not read it\n"), "{screen}");
    let unknown = "\nAs it stands, nobody knows whether its sentences hold together.\n`yes` accepts it";
    assert!(screen.contains(unknown), "{screen}");
    project.write("src/shelf/CONCEPT.proposed.als", &claims.replace("some Shelf", "one Shelf"));
    let screen = accept(&project, &[], "").stdout();
    let shown = "\n---- CONCEPT.als\n  assert Placed {\n-   some Shelf\n+   one Shelf\n\n";
    assert!(screen.contains(shown), "{screen}");
}

#[test]
fn a_proposal_over_an_entry_edited_in_place_shows_the_whole_text() {
    let project = accepted();
    project.write(ENTRY, &entry("Shelf").replace("Keep books", "Hide books"));
    let proposed = entry("Shelf").replace("Keep books", "Hide books").replace("A catalogue.", "A room.");
    project.write(PROPOSAL, &proposed);
    let screen = accept(&project, &[], "").stdout();
    assert!(screen.contains(&proposed), "{screen}");
}

#[test]
fn a_control_character_is_shown_escaped() {
    let project = project();
    let hidden = "A catalogue.\u{1b}[1A\u{1b}[2K\r A\tshelf\u{202e}\u{200b}\u{feff}\u{2066}.";
    project.write(ENTRY, &entry("Shelf").replace("A catalogue.", hidden));
    let screen = accept(&project, &[], "").stdout();
    let shown = r"A catalogue.\u{1b}[1A\u{1b}[2K\u{d} A	shelf\u{202e}\u{200b}\u{feff}\u{2066}.";
    assert!(screen.contains(shown), "{screen}");
}

/// A sentence in the characters that Unicode calls tags reaches whoever reads the text, and no screen.
#[test]
fn a_character_that_shows_nothing_is_shown_escaped() {
    let project = project();
    let tags: String = "yes".chars().map(|c| char::from_u32(0xe0000 + u32::from(c)).unwrap()).collect();
    let hidden = format!("A catalogue.{tags}\u{ad}\u{34f}\u{115f}\u{180e}\u{206a}\u{3164}\u{fe0f}\u{ffa0}\u{e0100}");
    project.write(ENTRY, &entry("Shelf").replace("A catalogue.", &hidden));
    let screen = accept(&project, &[], "").stdout();
    let shown = r"A catalogue.\u{e0079}\u{e0065}\u{e0073}\u{ad}\u{34f}\u{115f}\u{180e}\u{206a}\u{3164}\u{fe0f}\u{ffa0}\u{e0100}";
    assert!(screen.contains(shown), "{screen}");
}

/// A line ends at `\n` alone: whatever else a carriage return stands before, the owner sees it in its line.
#[test]
fn a_carriage_return_alone_is_shown_in_a_changed_line() {
    let project = Project::new();
    project.configure("");
    let using = |bullet: &str| format!("{}\n## Generic over\n\n- books\n{bullet}", entry("Shelf"));
    project.concept("shelf", &using("- board\n"), None);
    accept(&project, &[], "yes");
    let unended = "   (the text ends here, without an end of line)";
    let bullets = [
        ("- board\r## Words to avoid\r- plank\n", r"- board\u{d}## Words to avoid\u{d}- plank", ""),
        ("- board\r\r\n", r"- board\u{d}", ""),
        ("- board\r", r"- board\u{d}", unended),
    ];
    for (bullet, shown, end) in bullets {
        project.write(PROPOSAL, &using(bullet));
        let screen = accept(&project, &[], "").stdout();
        let lines = format!("\n---- CONCEPT.md\n  ## Generic over\n- - board\n+ {shown}{end}\n\n");
        assert!(screen.contains(&lines), "{bullet:?}\n{screen}");
    }
    std::fs::remove_file(project.root().join(RECORD)).unwrap();
    for (bullet, shown, _) in bullets {
        project.write(PROPOSAL, &using(bullet));
        let screen = accept(&project, &[], "").stdout();
        assert!(screen.contains(&format!("{}\n\n", using(shown))), "the whole text, {bullet:?}\n{screen}");
    }
}

#[test]
fn windows_line_endings_change_nothing() {
    let project = accepted();
    let windows = |text: &str| text.replace('\n', "\r\n");
    project.write(ENTRY, &windows(&entry("Shelf")));
    assert_eq!(awaiting(&project), Vec::<String>::new());
    project.write(ENTRY, &entry("Shelf"));
    project.write(PROPOSAL, &windows(&entry("Shelf")));
    let screen = accept(&project, &[], "").stdout();
    assert!(screen.contains("\n---- CONCEPT.md\n(no line changes)\n\n"), "{screen}");
}

/// A title is an agent's to write, and could draw another line over the one that holds it.
#[test]
fn a_title_reaches_no_terminal_unescaped() {
    let (title, shown) = ("Shelf\u{1b}[2K\u{1b}[1G", r"Shelf\u{1b}[2K\u{1b}[1G");
    let project = accepted();
    project.git(&["worktree", "add", "-q", ".worktree/busy"]);
    let other = project.root().join(".worktree/busy").join(ENTRY);
    std::fs::write(&other, entry(title)).unwrap();
    project.write(".four-loops/questions/one.toml", "\"\\u001b[2K\" = 1\n");
    let screens = [
        accept(&project, &[], "").stdout(),
        project.shell("cd .worktree/busy && four-loops check").stdout(),
        project.run(&["question", "show", "one"], "").stderr(),
    ];
    for (screen, shown) in screens.iter().zip([shown, shown, r"\u{1b}[2K"]) {
        assert!(screen.contains(shown) && !screen.contains('\u{1b}'), "{screen:?}");
    }
    project.write(ENTRY, &entry(title));
    let changed = project.at_terminal(&["accept", "src/shelf"], &format!("echo 'And more.' >> {ENTRY}"), &["yes"]);
    let changed = changed.stdout();
    assert!(changed.contains("changed while you read") && !changed.contains('\u{1b}'), "{changed:?}");
}

/// Two lines pasted at once: the second one was typed before the text that it would accept was shown.
#[test]
fn a_line_typed_before_the_text_is_shown_accepts_nothing() {
    let project = project();
    project.concept("loan", &entry("Loan"), None);
    let run = project.at_terminal(&["accept"], "", &["yes\nyes"]);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    assert_eq!(awaiting(&project), ["acceptance: Shelf was never accepted"], "{}", run.stdout());
}

#[test]
fn a_file_changed_while_the_owner_reads_is_not_accepted() {
    let project = accepted();
    let proposed = entry("Shelf").replace("A catalogue.", "A room.");
    let later = [
        format!("echo 'And more.' >> {PROPOSAL}"),
        format!("echo 'And more.' >> {ENTRY}"),
        "echo 'sig Shelf {}' > src/shelf/CONCEPT.als".into(),
        format!("rm {PROPOSAL}"),
    ];
    for before in later {
        for line in ["yes", "no"] {
            project.git(&["checkout", "-q", "--", "."]);
            project.git(&["clean", "-qfd"]);
            project.write(PROPOSAL, &proposed);
            let record = project.read(RECORD);
            let run = project.at_terminal(&["accept"], &before, &[line]);
            assert_eq!(run.code(), 1, "{before}: {}", run.stdout());
            assert!(run.stdout().contains("changed while you read"), "{}", run.stdout());
            assert_eq!(project.read(RECORD), record);
            assert!(!project.read(ENTRY).contains("A room."));
            assert_eq!(exists(&project, PROPOSAL), !before.starts_with("rm"), "{before}");
        }
    }
}

#[test]
fn only_a_terminal_accepts_or_declines() {
    let project = project();
    project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "A room."));
    let before = changes(&project);
    for arguments in [["accept"].as_slice(), &["accept", "shelf"], &["decline", "shelf"]] {
        let run = project.run(arguments, "yes\n");
        assert_eq!((run.code(), run.stdout().as_str()), (1, ""), "{arguments:?}");
        assert!(run.stderr().contains("only the owner") && run.stderr().contains("terminal"), "{}", run.stderr());
        assert_eq!(changes(&project), before);
    }
}

#[test]
fn a_concept_that_the_project_does_not_have_is_named() {
    let project = project();
    for arguments in [["accept", "loan"], ["decline", "src/loan"]] {
        let run = project.at_terminal(&arguments, "", &["yes"]);
        assert_eq!(run.code(), 2, "{}", run.stdout());
        assert!(run.stdout().contains("loan"), "{}", run.stdout());
    }
}

#[test]
fn an_accepted_concept_whose_entry_is_gone_awaits_the_owner() {
    let project = accepted();
    std::fs::remove_file(project.root().join(ENTRY)).unwrap();
    assert_eq!(awaiting(&project), [format!("acceptance: Shelf is gone, accepted on {}", today(&project))]);
    let screen = accept(&project, &["shelf"], "yes").stdout();
    assert!(screen.contains("\nEnded: the acceptance of Shelf.\n"), "{screen}");
    assert!(!exists(&project, RECORD));
    assert_eq!(awaiting(&project), Vec::<String>::new());
}

/// Another terminal accepts the concept anew, and its entry goes again, while the owner reads that it is gone.
#[test]
fn an_acceptance_changed_while_the_owner_reads_is_not_ended() {
    let project = accepted();
    std::fs::remove_file(project.root().join(ENTRY)).unwrap();
    let anew = format!("sed -i 's/^on = .*/on = 2026-01-02/' {RECORD}");
    let run = project.at_terminal(&["accept"], &anew, &["yes"]);
    assert_eq!(run.code(), 1, "{}", run.stdout());
    assert!(run.stdout().contains("changed while you read"), "{}", run.stdout());
    assert_eq!(awaiting(&project), ["acceptance: Shelf is gone, accepted on 2026-01-02"]);
}

/// The owner is told which file went, and the commit that keeps the acceptance holds that it went.
#[test]
fn claims_that_went_are_told_and_go_with_the_acceptance() {
    let mut project = project();
    project.without_alloy = true;
    project.write("src/shelf/CONCEPT.als", "sig Shelf {}\n");
    accept(&project, &[], "yes");
    project.commit("Accept");
    std::fs::remove_file(project.root().join("src/shelf/CONCEPT.als")).unwrap();
    project.write(ENTRY, &entry("Shelf").replace("A catalogue.", "A room."));
    let screen = accept(&project, &[], "yes").lines(0);
    let gone: Vec<&String> = screen.iter().filter(|line| line.contains("no longer there")).collect();
    assert!(matches!(gone.as_slice(), [line] if line.contains("CONCEPT.als")), "{screen:#?}");
    let line = screen.last().unwrap();
    assert_eq!(project.shell(line).code(), 0, "{line}");
    let kept = project.git(&["show", "--format=%s", "--name-status", "HEAD"]);
    let files = [format!("M\t{RECORD}"), "D\tsrc/shelf/CONCEPT.als".into(), format!("M\t{ENTRY}")];
    assert_eq!(
        kept.lines().collect::<Vec<_>>(),
        [&["Accept Shelf", ""], &files.each_ref().map(String::as_str)[..]].concat()
    );
    assert_eq!(changes(&project), "");
}

/// The entry and the claims went, and a proposal brings the entry alone back.
#[test]
fn claims_that_went_with_their_entry_are_told_and_go_with_the_acceptance() {
    let mut project = project();
    project.without_alloy = true;
    project.write("src/shelf/CONCEPT.als", "sig Shelf {}\n");
    accept(&project, &[], "yes");
    project.commit("Accept");
    std::fs::remove_dir_all(project.root().join("src/shelf")).unwrap();
    project.write(PROPOSAL, &entry("Shelf"));
    let screen = accept(&project, &[], "yes").lines(0);
    let changed = format!("It changed since you accepted it on {}: CONCEPT.als, CONCEPT.md.", today(&project));
    for told in [changed.as_str(), "CONCEPT.als is no longer there.", "CONCEPT.md is no longer there."] {
        assert!(screen.iter().any(|line| line == told), "{told}: {screen:#?}");
    }
    let line = screen.last().unwrap();
    assert_eq!(project.shell(line).code(), 0, "{line}");
    assert_eq!(changes(&project), "");
}

/// A line that makes git ignore a file, in a place that git shows nobody, hides nothing of what the owner accepted.
#[test]
fn a_record_that_git_ignores_still_tells_what_the_owner_accepted() {
    let project = accepted();
    project.write(ENTRY, &entry("Shelf").replace("Keep books", "Burn books"));
    project.write(".git/info/exclude", RECORD);
    assert_eq!(awaiting(&project), [format!("acceptance: Shelf changed since {}: {ENTRY}", today(&project))]);
    project.write(".git/info/exclude", &format!("{RECORD}\nsrc/shelf/\n"));
    assert_eq!(awaiting(&project), [format!("acceptance: Shelf is gone, accepted on {}", today(&project))]);
}

/// Emacs marks a file that it holds unsaved by a link beside it that leads nowhere.
#[test]
fn the_lock_of_an_editor_is_no_record_and_no_question() {
    let project = accepted();
    common::ask(&project, "one-shelf");
    for folder in ["accepted", "questions"] {
        std::os::unix::fs::symlink("nobody@host.1", project.root().join(format!(".four-loops/{folder}/.#a.toml")))
            .unwrap();
    }
    assert_eq!(awaiting(&project), ["question: one-shelf, about Shelf, is open"]);
}

/// Dropbox leaves such a file where two machines wrote one record.
#[test]
fn a_copy_of_a_record_is_an_error_that_the_owner_removes() {
    let project = accepted();
    // The second name is one that four-loops could give, to the record of another concept.
    for copy in ["shelf (conflicted copy 2026-12-22)", "shelf-1"] {
        let file = format!(".four-loops/accepted/{copy}.toml");
        project.write(&file, &project.read(RECORD));
        let lines = project.check(1);
        assert!(lines[0].starts_with(&format!("error: acceptance: {file} does not read: ")), "{lines:#?}");
        let named = if copy.contains(' ') { format!("'{copy}'") } else { copy.to_owned() };
        assert!(lines[0].contains(RECORD), "{lines:#?}");
        assert!(lines[0].ends_with(&format!(": `four-loops accept {named}` removes it")), "{lines:#?}");
        assert_eq!(lines[1..], ["claims: none", "failed: 1 error"]);
        let screen = accept(&project, &[copy], "yes").stdout();
        assert!(screen.contains(&format!("{file} does not read: ")), "{screen}");
        let said = "\nNo concept bears its name, and it accepts nothing.\n\n`yes` removes this file. Anything else \
                    changes nothing.\n> yes\n";
        assert!(screen.contains(&format!("{said}Removed: {file}.\n")), "{screen}");
        assert_eq!((changes(&project), project.check(0).pop().unwrap()), (String::new(), PASSED.into()));
    }
}

/// Copies are no concepts, whose number the title of the commit gives.
#[test]
fn the_commit_says_of_a_copy_that_a_record_is_removed() {
    let project = accepted();
    for copy in ["shelf-1", "shelf-2"] {
        project.write(&format!(".four-loops/accepted/{copy}.toml"), &project.read(RECORD));
    }
    project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "A room."));
    project.commit("Synchronize");
    let line = project.at_terminal(&["accept"], "", &["yes", "yes", "yes"]).lines(0).pop().unwrap();
    assert_eq!(project.shell(&line).code(), 0, "{line}");
    assert_eq!(commit(&project)[..2], ["Accept Shelf", "Remove 2 records that do not read"]);
    project.write(".four-loops/accepted/shelf-1.toml", &project.read(RECORD));
    project.commit("Synchronize again");
    let line = accept(&project, &[], "yes").lines(0).pop().unwrap();
    assert_eq!(project.shell(&line).code(), 0, "{line}");
    assert_eq!(commit(&project), ["Remove a record that does not read", ".four-loops/accepted/shelf-1.toml"]);
    assert_eq!(changes(&project), "");
}

/// Two branches that accept the same text on two days conflict on the day, and git leaves its marks.
#[test]
fn a_record_that_does_not_read_is_mended_by_accepting_again() {
    let project = accepted();
    let record = project.read(RECORD);
    project.write(RECORD, &format!("<<<<<<< HEAD\n{record}"));
    let lines = project.check(1);
    assert!(lines[0].starts_with(&format!("error: acceptance: {RECORD} does not read: ")), "{lines:#?}");
    assert!(lines[0].contains("`four-loops accept shelf`"), "{lines:#?}");
    let again = "awaiting the owner: acceptance: Shelf is to be accepted again: its record does not read";
    let verdict = passed(&project, "1 awaits", "accept").replace("passed;", "failed: 1 error;");
    assert_eq!(lines[1..], [again, "claims: none", &verdict]);
    let run = accept(&project, &["shelf"], "yes");
    assert!(run.stdout().contains("\nThe record of your acceptance does not read.\n"), "{}", run.stdout());
    assert!(run.stdout().contains(&entry("Shelf")), "the whole text: {}", run.stdout());
    assert_eq!((project.read(RECORD), changes(&project).as_str()), (record, ""));
}

#[test]
fn accept_says_of_one_concept_alone_that_nothing_of_it_awaits() {
    let project = accepted();
    project.concept("loan", &entry("Loan"), None);
    assert_eq!(accept(&project, &["src/shelf"], "yes").stdout(), "Nothing of Shelf awaits you here.\n");
}

#[test]
fn accept_names_the_worktree_where_something_awaits() {
    let project = accepted();
    let nothing = accept(&project, &[], "yes").stdout();
    assert_eq!(nothing, "Nothing awaits you here.\n", "a repository without another worktree");
    for branch in ["idle", "busy"] {
        project.git(&["worktree", "add", "-q", &format!(".worktree/{branch}")]);
    }
    project.write(&format!(".worktree/busy/{PROPOSAL}"), &entry("Shelf").replace("A catalogue.", "A room."));
    let screen = accept(&project, &[], "yes").stdout();
    let command = format!("`cd '{}/.worktree/busy' && four-loops accept`", project.root().display());
    assert!(screen.lines().any(|line| line.contains("Shelf") && line.contains(&command)), "{screen}");
    assert!(!screen.contains("idle"), "{screen}");
    // Without its link to the repository, a folder is no worktree any more, and git is to prune it.
    std::fs::remove_file(project.root().join(".worktree/busy/.git")).unwrap();
    assert_eq!(accept(&project, &[], "yes").stdout(), nothing);
}

#[test]
fn an_entry_that_does_not_read_awaits_nobody_in_another_worktree() {
    let mut project = accepted();
    project.git(&["worktree", "add", "-q", ".worktree/busy"]);
    project.write(".worktree/busy/src/loan/CONCEPT.md", "# Loan\n");
    assert_eq!(accept(&project, &[], "yes").stdout(), "Nothing awaits you here.\n");
    project.within.push(".worktree/busy");
    let there = project.at_terminal(&["accept"], "", &[]);
    assert_eq!(there.code(), 1, "{}", there.stdout());
    assert!(there.stdout().contains("\nsrc/loan/CONCEPT.md:1: no section \"Purpose\"\n"), "{}", there.stdout());
}

/// Such as where a later four-loops asks more of an entry than the one that the owner accepted it by.
#[test]
fn an_entry_that_stands_as_accepted_and_does_not_read_awaits_nobody() {
    let project = accepted();
    project.git(&["worktree", "add", "-q", ".worktree/busy"]);
    project.write(".worktree/busy/src/loan/CONCEPT.md", &entry("Loan"));
    let digest = || project.shell(&format!("sha256sum {ENTRY}")).stdout().split(' ').next().unwrap().to_owned();
    let former = digest();
    project.write(ENTRY, "# Shelf\n");
    project.write(RECORD, &project.read(RECORD).replace(&former, &digest()));
    let screen = accept(&project, &[], "yes").stdout();
    assert!(screen.starts_with("Nothing awaits you here.\nIn another worktree, Loan awaits you: "), "{screen}");
}

/// The line is run as the owner would, while another file is staged.
#[test]
fn accept_ends_with_the_commit_that_keeps_it() {
    for tracked in [true, false] {
        let project = accepted();
        project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "The owner's room."));
        if tracked {
            project.commit("Propose");
        }
        project.write("other.txt", "Staged before.\n");
        project.git(&["add", "other.txt"]);
        let line = accept(&project, &[], "yes").lines(0).pop().unwrap();
        let run = project.shell(&format!("cd / && {line}"));
        assert_eq!(run.code(), 0, "{line}\n{}", run.stderr());
        let mut kept = vec!["Accept Shelf", "", RECORD, ENTRY];
        kept.extend(tracked.then_some(PROPOSAL));
        assert_eq!(project.git(&["show", "--format=%s", "--name-only", "HEAD"]).lines().collect::<Vec<_>>(), kept);
        assert_eq!(changes(&project), "A  other.txt\n");
    }
}

/// The page that an acceptance writes names every concept, those that no commit holds yet included: the check passes
/// in a clone of what the line keeps, and the others await the owner there too.
#[test]
fn the_line_keeps_what_the_page_names() {
    common::alloy();
    for staged in [false, true] {
        let project = accepted();
        project.write("src/loan/CONCEPT.proposed.md", &entry("Loan"));
        project.write("src/queue/CONCEPT.proposed.md", &entry("Queue"));
        project.concept("reader", &entry("Reader"), Some("sig Reader {}\n"));
        // The page says nothing of a proposal that changes an entry.
        project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "A room."));
        if staged {
            project.git(&["add", "-A"]);
        }
        let line = accept(&project, &["loan"], "yes").lines(0).pop().unwrap();
        assert_eq!(project.shell(&line).code(), 0, "{line}");
        let kept = [
            "Accept Loan",
            "Add what the page names too: Queue, Reader",
            ".four-loops/accepted/loan.toml",
            "AGENTS.md",
            "src/loan/CLAUDE.md",
            "src/loan/CONCEPT.md",
            "src/queue/CONCEPT.proposed.md",
            "src/reader/CLAUDE.md",
            "src/reader/CONCEPT.als",
            "src/reader/CONCEPT.md",
        ];
        assert_eq!(commit(&project), kept, "staged: {staged}");
        assert!(changes(&project).ends_with(&format!(" {PROPOSAL}\n")), "{}", changes(&project));
        let clone = project.shell("git clone -q . .home/clone && cd .home/clone && four-loops check").lines(0);
        let awaits = |line: &&String| line.starts_with("awaiting the owner: acceptance: ");
        assert_eq!(clone.iter().filter(awaits).count(), 2, "{clone:#?}");
    }
}

/// Of two concepts that the page names, the owner accepts the second after the first: its proposal is there no more.
#[test]
fn the_line_keeps_a_concept_accepted_later_as_accepted() {
    for staged in [false, true] {
        let project = accepted();
        for name in ["loan", "queue"] {
            project.write(&format!("src/{name}/CONCEPT.proposed.md"), &entry(name));
        }
        if staged {
            project.git(&["add", "-A"]);
        }
        let line = project.at_terminal(&["accept"], "", &["yes", "yes"]).lines(0).pop().unwrap();
        assert_eq!(project.shell(&line).code(), 0, "{line}");
        let kept = project.git(&["show", "-s", "--format=%B", "HEAD"]);
        assert_eq!(kept.trim_end(), "Accept 2 concepts\n\nAccept loan, queue", "staged: {staged}");
        assert_eq!((changes(&project).as_str(), project.check(0).pop().unwrap()), ("", PASSED.into()));
    }
}

/// The page stays as it was once another entry stops reading, and still speaks of the second concept as proposed.
#[test]
fn the_line_leaves_out_a_proposal_that_went_since_the_page_was_written() {
    let project = accepted();
    for name in ["loan", "queue"] {
        project.write(&format!("src/{name}/CONCEPT.proposed.md"), &entry(name));
    }
    project.git(&["add", "-A"]);
    let spoil = format!("if [ $prompt = 2 ]; then echo '## Nothing' >> {ENTRY}; fi");
    let screen = project.at_terminal(&["accept"], &spoil, &["yes", "yes"]).lines(0);
    assert!(screen.iter().any(|line| line.starts_with("The page and the walls stay as they were")), "{screen:#?}");
    let line = screen.last().unwrap();
    assert_eq!(project.shell(line).code(), 0, "{line}");
    assert_eq!(commit(&project)[..2], ["Accept 2 concepts", "Accept loan, queue"]);
}

/// The project may lie below the root of its repository, from which git gives some paths.
#[test]
fn the_line_keeps_what_the_page_names_below_the_repository_s_root() {
    let mut project = Project::new();
    project.write("library/four-loops.toml", "concepts = \"src\"\nsyncs = \"src/syncs\"\nshared = \"src/shared\"\n");
    project.within = "library".into();
    for (folder, name) in [("loan", "Loan"), ("queue", "Queue"), ("reader", "Reader")] {
        project.write(&format!("library/src/{folder}/CONCEPT.proposed.md"), &entry(name));
    }
    project.git(&["add", "src/queue"]);
    let line = accept(&project, &["loan"], "yes").lines(0).pop().unwrap();
    assert_eq!(project.shell(&line).code(), 0, "{line}");
    let kept = commit(&project);
    assert_eq!(kept[..2], ["Accept Loan", "Add what the page names too: Queue, Reader"]);
    for folder in ["queue", "reader"] {
        assert!(kept.contains(&format!("library/src/{folder}/CONCEPT.proposed.md")), "{kept:#?}");
    }
}

/// The page that stands already is no part of an acceptance that leaves it as it is, nor what it names.
#[test]
fn the_line_leaves_out_what_waits_where_the_page_is_not_written() {
    let project = accepted();
    project.write("src/queue/CONCEPT.proposed.md", &entry("Queue"));
    project.ok(&["page"]);
    project.write(ENTRY, &entry("Shelf").replace("A catalogue.", "A room."));
    let line = accept(&project, &["shelf"], "yes").lines(0).pop().unwrap();
    assert_eq!(project.shell(&line).code(), 0, "{line}");
    assert_eq!(commit(&project), ["Accept Shelf", RECORD, ENTRY]);
}

/// A file that no longer reads stops the round, and what the owner accepted before it is still kept.
#[test]
fn a_round_that_an_error_ends_still_gives_its_commit() {
    let project = accepted();
    project.concept("loan", &entry("Loan"), None);
    project.concept("reader", &entry("Reader"), None);
    let spoil = "if [ $prompt = 2 ]; then printf '\\377' > src/reader/CONCEPT.md; fi";
    let run = project.at_terminal(&["accept"], spoil, &["yes", "yes"]);
    assert_eq!(run.code(), 2, "{}", run.stdout());
    let screen = run.stdout();
    assert!(screen.contains("src/reader/CONCEPT.md: "), "the error is said: {screen}");
    let line = screen.lines().find(|line| line.starts_with("git -C ")).expect("the line for git");
    assert_eq!(project.shell(line).code(), 0, "{line}");
    let kept = project.git(&["show", "--format=%s", "--name-only", "HEAD"]);
    assert_eq!(
        kept.lines().collect::<Vec<_>>(),
        [
            "Accept Loan",
            "",
            ".four-loops/accepted/loan.toml",
            "AGENTS.md",
            "src/loan/CLAUDE.md",
            "src/loan/CONCEPT.md",
            "src/reader/CLAUDE.md",
            "src/reader/CONCEPT.md",
        ]
    );
}

/// What could not be recorded was not accepted, and there is nothing to keep of it.
#[test]
fn an_acceptance_that_cannot_be_written_gives_no_commit() {
    let mut project = project();
    project.without_alloy = true;
    project.write("src/shelf/CONCEPT.als", "sig Shelf {}\n");
    accept(&project, &[], "yes");
    project.commit("Accept");
    std::fs::remove_file(project.root().join("src/shelf/CONCEPT.als")).unwrap();
    let run = project.at_terminal(&["accept"], "chmod a-w .four-loops/accepted", &["yes"]);
    project.shell("chmod u+w .four-loops/accepted");
    assert_eq!(run.code(), 2, "{}", run.stdout());
    assert!(run.stdout().contains(RECORD) && !run.stdout().contains("git -C"), "{}", run.stdout());
    assert_eq!(awaiting(&project).len(), 1, "it still awaits the owner");
}

/// The title keeps to the 50 characters that git shows whole, and the body names each concept.
#[test]
fn accept_keeps_several_concepts_under_a_short_title() {
    let project = accepted();
    for name in ["Loan", "Reader", "Catalogue", "Librarian", "Membership"] {
        project.concept(&name.to_lowercase(), &entry(name), None);
    }
    project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "A room."));
    project.commit("Propose");
    let line = project.at_terminal(&["accept"], "", &["yes", "yes", "yes", "yes", "yes", "no"]).lines(0).pop().unwrap();
    assert_eq!(project.shell(&line).code(), 0, "{line}");
    let kept = "Accept 5 and decline 1 of 6 concepts\n\n\
                Accept Catalogue, Librarian, Loan, Membership, Reader; decline Shelf\n";
    assert_eq!(project.git(&["show", "-s", "--format=%B", "HEAD"]).trim_end(), kept.trim_end());
    assert_eq!(changes(&project), "");
}

#[test]
fn decline_ends_with_the_commit_that_keeps_it() {
    let project = accepted();
    project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "A room."));
    let untracked = project.at_terminal(&["decline", "shelf"], "", &[]).stdout();
    assert!(!untracked.contains("git "), "git never had it: {untracked}");
    project.write(PROPOSAL, &entry("Shelf").replace("A catalogue.", "A room."));
    project.commit("Propose");
    let line = project.at_terminal(&["decline", "shelf"], "", &[]).lines(0).pop().unwrap();
    assert_eq!(project.shell(&format!("cd / && {line}")).code(), 0, "{line}");
    let kept = project.git(&["show", "--format=%s", "--name-status", "HEAD"]);
    assert_eq!(kept.lines().collect::<Vec<_>>(), ["Decline Shelf", "", &format!("D\t{PROPOSAL}")]);
    assert_eq!(changes(&project), "");
}

/// Two branches accept one concept in different words. What git was doing goes on once the record is mended, and the
/// commit that ends it is the one that it was making.
#[test]
fn accept_mends_a_record_in_a_merge_under_way() {
    for (joining, ending, title) in [
        ("merge", "commit --no-edit", "Merge branch 'one' into two"),
        ("cherry-pick", "cherry-pick --continue", "Accept in one"),
        ("rebase", "rebase --continue", "Accept in two"),
        ("rebase --apply", "rebase --continue", "Accept in two"),
    ] {
        let project = project();
        for (branch, line) in [("one", "yes, one"), ("two", "yes, two")] {
            project.git(&["checkout", "-q", "-b", branch, "main"]);
            accept(&project, &[], line);
            project.commit(&format!("Accept in {branch}"));
        }
        assert_ne!(project.shell(&format!("git {joining} one")).code(), 0, "the two records conflict");
        assert!(project.check(1)[0].contains("`four-loops accept shelf`"));
        let line = accept(&project, &["shelf"], "yes, three").lines(0).pop().unwrap();
        let run = project.shell(&format!("(cd / && {line}) && GIT_EDITOR=true git {ending}"));
        assert_eq!(run.code(), 0, "{line}\n{}", run.stderr());
        assert_eq!(changes(&project), "");
        assert_eq!(project.git(&["show", "-s", "--format=%s", "HEAD"]).trim_end(), title, "{line}");
        assert!(project.git(&["show", &format!("HEAD:{RECORD}")]).contains("words = \"three\""));
        assert_eq!(project.check(0), ["claims: none", PASSED]);
    }
}

/// A rebase that stops between two commits makes none itself, and refuses to go on over what was added.
#[test]
fn accept_says_who_commits_where_git_has_no_commit_to_make() {
    let project = project();
    project.commit("Leave the rest as it is");
    let stopped = project.shell("GIT_SEQUENCE_EDITOR='sed -i 1ibreak' git rebase -q -i HEAD~1");
    assert_eq!(stopped.code(), 0, "{}", stopped.stderr());
    let screen = accept(&project, &[], "yes").lines(0);
    let said = "Where git has none to make, as in a rebase stopped at `break`, you commit it yourself.";
    assert!(screen.iter().any(|line| line == said), "{screen:#?}");
    let line = screen.last().unwrap();
    let run =
        project.shell(&format!("{line} && git commit -q --no-gpg-sign -m 'Accept Shelf' && git rebase --continue"));
    assert_eq!(run.code(), 0, "{line}\n{}", run.stderr());
    assert_eq!(project.git(&["log", "-1", "--format=%s", "--", RECORD]).trim_end(), "Accept Shelf");
    assert_eq!((awaiting(&project), changes(&project).as_str()), (vec![], ""));
}

#[test]
fn two_branches_that_accept_different_concepts_merge() {
    let project = project();
    project.concept("loan", &entry("Loan"), None);
    project.commit("Define a loan");
    for name in ["shelf", "loan"] {
        project.git(&["checkout", "-q", "-b", name, "main"]);
        let line = accept(&project, &[name], "yes").lines(0).pop().unwrap();
        assert_eq!(project.shell(&line).code(), 0, "{line}");
    }
    project.git(&["merge", "-q", "--no-edit", "shelf"]);
    assert_eq!(project.check(0), ["claims: none", PASSED]);
}

/// Somebody tries the words alone in a repository that they share, and keeps all of it to themselves.
#[test]
fn words_that_git_ignores_stay_unseen() {
    let project = Project::new();
    project.write("src/billing.py", "class Bill: pass\n");
    project.commit("Years of code");
    project.write(".git/info/exclude", "/four-loops.toml\n/CLAUDE.local.md\n/docs/words/\n/.four-loops/\n");
    project.configure_words("page = \"CLAUDE.local.md\"\n");
    let mut said = String::new();
    project.write("docs/words/invoice/CONCEPT.proposed.md", &entry("Invoice"));
    said += &project.run(&["check"], "").stdout();
    said += &project.ok(&["page"]);
    said += &project.ok(&["check"]);
    let asked = common::QUESTION.replace("about = \"Shelf\"", "about = \"Invoice\"");
    said += &project.run(&["question", "ask", "sent-twice"], &asked).stdout();
    assert!(exists(&project, ".four-loops/questions/sent-twice.toml"));
    said += &accept(&project, &[], "yes").stdout();
    assert!(exists(&project, ".four-loops/accepted/invoice.toml"));
    project.write("docs/words/invoice/CONCEPT.md", &entry("Invoice").replace("Keep books", "Ask for money"));
    said += &project.run(&["check"], "").stdout();
    said += &accept(&project, &[], "yes").stdout();
    let page = project.read("CLAUDE.local.md");
    project.write("CLAUDE.local.md", &page.replace("ask for money", "ask for praise"));
    let stale = project.run(&["check"], "").stdout();
    assert!(stale.contains("CLAUDE.local.md is out of step with the entries: run `four-loops page`\n"), "{stale}");
    said += &stale;
    said += &project.ok(&["page"]);
    let held = project.ok(&["ask", "invoice"]);
    assert!(held.starts_with("*Invoice* (docs/words/invoice/)"), "{held}");
    assert_eq!(changes(&project), "");
    assert!(!said.contains("commit") && !said.contains("git -C"), "{said}");
    assert!(said.contains("\nGit ignores .four-loops/accepted/invoice.toml, "), "{said}");
}

/// What the line cannot keep is told, and the rest is kept as ever.
#[test]
fn the_line_leaves_out_what_git_ignores_and_says_so() {
    let project = project();
    project.write(".git/info/exclude", "/.four-loops/\n");
    let shown = accept(&project, &[], "yes");
    let told = format!("Git ignores {RECORD}: no other worktree and no clone will have it.");
    assert!(shown.stdout().contains(&told), "{}", shown.stdout());
    let line = shown.lines(0).pop().unwrap();
    assert_eq!(project.shell(&line).code(), 0, "{line}");
    assert_eq!(changes(&project), "");
}
