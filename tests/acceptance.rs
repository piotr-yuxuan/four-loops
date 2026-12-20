//! How a change of meaning waits for the owner, as `docs/reference/store.md` and
//! `docs/reference/commands.md` give it: an agent proposes a ruling and changes the specification
//! under it; the owner alone accepts both, at a terminal, shown what they accept.

mod common;

use common::Project;
use four_loops::change;
use four_loops::store::{Lock, Store};

/// The specification: one signature, which needs no entry, so that nothing else is missing.
const BOOKS: &str = "--@ four-loops/aux\nsig Book {}\n";
/// A change of it, which Alloy accepts.
const LOANS: &str = "--@ four-loops/aux\nsig Book {}\n--@ four-loops/aux\nsig Loan {}\n";
/// The exit status of a check that only the owner can bring to a pass.
const AWAITING: i32 = 4;

/// A project whose store has `BOOKS`, under the ruling R1, which the owner accepted, committed.
fn settled() -> Project {
    common::alloy();
    let project = Project::new();
    project.ok(&["init", "--locale", "en-US"]);
    propose(&project, "R1", "There are books");
    change(&project, BOOKS, "R1");
    accepted(&project, "R1");
    project.commit("Settle the books");
    project
}

fn propose(project: &Project, id: &str, title: &str) {
    project.ok(&["decision", "new", "--id", id, "--title", title]);
}

/// Changes the specification under a ruling.
#[track_caller]
fn change(project: &Project, text: &str, ruling: &str) {
    let run = project.run(&["write", "library.als", "--decision", ruling], text);
    assert_eq!(run.code(), 0, "{}", run.stderr());
}

#[track_caller]
fn accepted(project: &Project, id: &str) {
    let run = project.accept(id, "Yes, as drafted.");
    assert_eq!(run.code(), 0, "{}", run.stdout());
}

/// The status of `four-loops check`, with what it prints.
fn check(project: &Project) -> (i32, String) {
    let run = project.run(&["check"], "");
    (run.code(), run.stdout())
}

/// A record of a decision, as plain TOML.
fn decision(project: &Project, id: &str) -> toml::Table {
    toml::from_str(&project.read(&format!(".concepts/decisions/{id}.toml"))).expect("a record")
}

fn status(project: &Project, id: &str) -> String {
    decision(project, id)["status"].as_str().expect("a status").to_owned()
}

/// Replaces a text in a decision's record through `four-loops write`.
fn rewrite(project: &Project, id: &str, from: &str, to: &str) -> common::Run {
    let path = format!("decisions/{id}.toml");
    let text = project.read(&format!(".concepts/{path}"));
    assert!(text.contains(from), "{text}");
    project.run(&["write", &path], &text.replace(from, to))
}

#[test]
fn a_new_ruling_is_proposed_and_retires_no_name_yet() {
    let project = settled();
    project.ok(&["decision", "new", "--id", "R2", "--title", "Books are lent", "--retire", "Holder=Piece"]);
    assert_eq!(status(&project, "R2"), "proposed");
    assert!(decision(&project, "R2").get("acceptance").is_none());
    project.write("src/lib.rs", "pub fn holder_count() {}\n");
    assert!(!project.run(&["sweep"], "").stdout().contains("R2 retired"));
    let (code, output) = check(&project);
    assert_eq!(code, 0, "a proposal alone takes nothing from the store: {output}");
    assert!(output.contains("warning: records: R2 is proposed, and awaits the owner's acceptance"), "{output}");
    accepted(&project, "R2");
    assert!(project.run(&["sweep"], "").stdout().contains("R2 retired"));
}

#[test]
fn a_ruling_that_is_open_is_a_problem() {
    let project = settled();
    let open = "id = \"R2\"\nkind = \"ruling\"\nstatus = \"open\"\ntitle = \"Books are lent\"\n";
    assert_eq!(project.run(&["write", "decisions/R2.toml"], open).code(), 1);
}

#[test]
fn the_owners_words_accept_a_ruling_in_either_state() {
    for state in ["open", "frozen"] {
        let project = settled();
        if state == "frozen" {
            project.ok(&["freeze"]);
        }
        propose(&project, "R2", "Books are lent");
        let run = project.accept("R2", "Yes, one member at a time.");
        assert_eq!(run.code(), 0, "{state}: {}", run.stdout());
        let record = decision(&project, "R2");
        let [acceptance] = record["acceptance"].as_array().expect("acceptances").as_slice() else { panic!("{record}") };
        assert_eq!(acceptance["words"].as_str(), Some("Yes, one member at a time."));
        assert!(acceptance["on"].as_datetime().is_some());
        assert_eq!(status(&project, "R2"), "accepted");
        assert_eq!(check(&project).0, 0, "the lock records the acceptance");
        assert_eq!(project.accept("R2", "Again.").code(), 1, "it is accepted already");
    }
}

#[test]
fn a_ruling_is_not_accepted_without_words_nor_without_a_terminal() {
    let project = settled();
    propose(&project, "R2", "Books are lent");
    let without = project.run(&["decision", "accept", "R2"], "Yes.\n");
    assert_eq!(without.code(), 1, "{}", without.stdout());
    assert!(without.stderr().contains("at a terminal"), "{}", without.stderr());
    let empty = project.accept("R2", "  ");
    assert_eq!(empty.code(), 1, "{}", empty.stdout());
    assert_eq!(status(&project, "R2"), "proposed");
}

#[test]
fn a_ruling_takes_the_place_of_another_when_it_is_accepted() {
    let project = settled();
    let new = ["decision", "new", "--id", "R2", "--title", "Copies, not books", "--supersedes", "R1"];
    project.ok(&new);
    assert_eq!(status(&project, "R1"), "accepted", "a proposal takes no place");
    let run = project.accept("R2", "Yes.");
    assert!(run.stdout().contains("It takes the place of R1: There are books"), "{}", run.stdout());
    assert_eq!(decision(&project, "R1")["by"].as_str(), Some("R2"));
    assert_eq!((status(&project, "R1"), status(&project, "R2")), ("superseded".to_owned(), "accepted".to_owned()));
    let (code, output) = check(&project);
    assert_eq!(code, 0, "the specification stays as the owner accepted it: {output}");
    let unknown = ["decision", "new", "--id", "R3", "--title", "t", "--supersedes", "R9"];
    assert_eq!(project.run(&unknown, "").code(), 1);
}

#[test]
fn the_owner_is_shown_what_they_accept() {
    for committed in [false, true] {
        let project = settled();
        let text = "A loan holds one book.";
        let title = "Books are lent";
        project.ok(&["decision", "new", "--id", "R2", "--title", title, "--text", text, "--retire", "Holder=Loan"]);
        change(&project, LOANS, "R2");
        if committed {
            project.commit("Draft the loans");
            project.write("notes.txt", "Other work goes on.\n");
            project.commit("Go on");
        }
        let shown = project.accept("R2", "Yes.").stdout();
        for expected in [title, text, "`Holder`, for `Loan`", "- added sig `Loan`"] {
            assert!(shown.contains(expected), "{expected}:\n{shown}");
        }
        assert!(!shown.contains("sig `Book`"), "what the owner accepted before is no news:\n{shown}");
    }
}

/// Where no acceptance was ever kept, the owner still sees what the draft changed, and all of it: a
/// long declaration whole, as it is and as it was.
#[test]
fn the_owner_is_shown_a_change_of_a_store_that_they_never_accepted() {
    common::alloy();
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    let fields = |last: &str| {
        format!("one sig Catalogue {{ first_shelf, second_shelf, third_shelf, fourth_shelf: set Shelf, {last} }}\n")
    };
    let (was, is) = (fields("fifth_shelf: set Shelf"), fields("fifth_shelf: some Shelf"));
    let shelf = "--@ four-loops/aux\nsig Shelf {}\n--@ four-loops/aux\n";
    propose(&project, "R1", "There is a catalogue");
    change(&project, &format!("{shelf}{was}"), "R1");
    project.commit("Draft the catalogue");
    change(&project, &format!("{shelf}{is}"), "R1");
    let shown = project.accept("R1", "Yes.").stdout();
    let (was, is) = (was.trim_end(), is.trim_end());
    let expected = format!("- changed sig `Catalogue`: {is}\n  - it was: {was}\n");
    assert!(was.len() > 100 && shown.contains(&expected), "{shown}");
    // What earlier drafts hold is in no line of the change: they are told that they accept it too.
    let whole = "your word is for all of it, not for its last change alone. Read it whole in the store: `library.als`.";
    assert!(shown.contains(whole), "{shown}");
}

/// A ruling may be accepted before any specification follows it; that of another is then not
/// accepted with it, and the owner is told so.
#[test]
fn a_ruling_that_the_specification_does_not_follow_is_accepted_alone() {
    let project = settled();
    propose(&project, "R2", "Books are lent");
    propose(&project, "R3", "Members are people");
    change(&project, LOANS, "R2");
    let run = project.accept("R3", "Yes.");
    assert!(run.stdout().contains("follows another ruling, R2"), "{}", run.stdout());
    assert_eq!(status(&project, "R3"), "accepted");
    let (code, output) = check(&project);
    assert!(code == AWAITING && output.contains("`four-loops decision accept R2`"), "{output}");
}

#[test]
fn only_the_owner_makes_a_ruling_accepted() {
    let project = settled();
    propose(&project, "R2", "Books are lent");
    let run = rewrite(&project, "R2", "\"proposed\"", "\"accepted\"");
    assert_eq!(run.code(), 1);
    assert!(run.stderr().contains("`four-loops decision accept R2`"), "{}", run.stderr());
    let forged = project.read(".concepts/decisions/R2.toml").replace("\"proposed\"", "\"accepted\"");
    project.write(".concepts/decisions/R2.toml", &forged);
    assert_eq!(project.run(&["adopt"], "").code(), 1, "written by hand");
    project.write(".concepts/decisions/R2.toml", &forged.replace("\"accepted\"", "\"superseded\""));
    assert_eq!(project.run(&["adopt"], "").code(), 1, "as if it had been accepted");
}

/// An acceptance is the owner's act, whatever the status beside it: one written into a record that
/// awaits them is refused, and counts for nothing when it was forged all the same.
#[test]
fn an_acceptance_that_the_owner_did_not_give_is_refused_and_counts_for_nothing() {
    let project = settled();
    propose(&project, "R2", "Books are lent");
    change(&project, LOANS, "R2");
    let lock = project.read(".concepts/concepts.lock");
    let lock: Lock = toml::from_str(&lock).expect("the lock");
    let digest = lock.specification();
    let acceptance = format!("[[acceptance]]\non = 2026-12-20\nwords = \"Yes.\"\nspecification = \"{digest}\"\n");
    let proposed = project.read(".concepts/decisions/R2.toml");
    let forged = format!("{proposed}\n{acceptance}");
    for text in [forged.clone(), forged.replace("\"proposed\"", "\"withdrawn\"")] {
        assert_eq!(project.run(&["write", "decisions/R2.toml"], &text).code(), 1, "{text}");
        project.write(".concepts/decisions/R2.toml", &text);
        assert_eq!(project.run(&["adopt"], "").code(), 1, "{text}");
        project.write(".concepts/decisions/R2.toml", &proposed);
        assert_eq!(project.run(&["write", "decisions/R3.toml"], &text.replace("R2", "R3")).code(), 1, "a new record");
    }
    project.write(".concepts/decisions/R2.toml", &forged);
    project.commit("Forge an acceptance");
    project.ok(&["adopt"]);
    assert_ne!(check(&project).0, 0, "committed, and still no act of the owner");
}

#[test]
fn what_the_owner_accepted_is_not_rewritten() {
    let project = settled();
    let supersede = ["decision", "new", "--id", "R2", "--title", "Copies, not books", "--supersedes", "R1"];
    project.ok(&supersede);
    accepted(&project, "R2");
    // Neither committed as they are now, then both.
    for _ in 0..2 {
        for (from, to) in [("There are books", "There are no books"), ("\"superseded\"", "\"accepted\""), ("R2", "R1")]
        {
            assert_eq!(rewrite(&project, "R1", from, to).code(), 1, "{from}");
        }
        for (from, to) in [("Yes, as drafted.", "Yes, and more."), ("\"accepted\"", "\"withdrawn\"")] {
            let run = rewrite(&project, "R2", from, to);
            assert_eq!(run.code(), 1, "{from}");
            assert!(run.stderr().contains("--supersedes R2"), "{}", run.stderr());
        }
        assert_eq!(project.run(&["decision", "settle", "R2"], "").code(), 1);
        project.commit("Accept the copies");
    }
    std::fs::remove_file(project.root().join(".concepts/decisions/R2.toml")).expect("the record");
    assert_eq!(project.run(&["adopt"], "").code(), 1, "deleted");
}

/// The specification is the owner's to accept as it is: a change waits for them under a proposal,
/// and under a ruling that they accepted for something else.
#[test]
fn a_changed_specification_awaits_the_owner() {
    for ruling in ["R2", "R1"] {
        let project = settled();
        propose(&project, "R2", "Books are lent");
        change(&project, LOANS, ruling);
        let (code, output) = check(&project);
        assert_eq!(code, AWAITING, "{output}");
        assert!(output.contains(&format!("`four-loops decision accept {ruling}` at a terminal")), "{output}");
        assert!(output.contains("awaiting the owner: the store is open"), "{output}");
        assert_eq!(project.run(&["freeze"], "").code(), 1, "{ruling}");
        accepted(&project, ruling);
        let (code, output) = check(&project);
        assert_eq!(code, 0, "{output}");
        project.ok(&["freeze"]);
    }
}

/// An agent cannot settle the owner's answer for them: withdrawn, the ruling leaves its draft
/// following nothing, until another is cited.
#[test]
fn a_draft_whose_ruling_is_withdrawn_follows_nothing() {
    let project = settled();
    propose(&project, "R2", "Books are lent");
    change(&project, LOANS, "R2");
    assert_eq!(project.run(&["decision", "settle", "R2", "--by", "R1"], "").code(), 0);
    let (code, output) = check(&project);
    assert!(code == 1 && output.contains("error: authorised: the specification follows no ruling"), "{output}");
    propose(&project, "R3", "Books are lent, once");
    assert_eq!(project.run(&["adopt", "library.als", "--decision", "R2"], "").code(), 1);
    project.ok(&["adopt", "library.als", "--decision", "R3"]);
    assert_eq!(check(&project).0, AWAITING);
}

/// The owner declines by doing nothing: the former text is one that they accepted.
#[test]
fn the_former_specification_passes_with_no_act_of_the_owner() {
    let project = settled();
    propose(&project, "R2", "Books are lent");
    change(&project, LOANS, "R2");
    assert_eq!(check(&project).0, AWAITING);
    change(&project, BOOKS, "R2");
    project.ok(&["decision", "settle", "R2"]);
    let (code, output) = check(&project);
    assert_eq!((code, status(&project, "R2")), (0, "withdrawn".to_owned()), "{output}");
}

/// An empty specification is a change as any other: whoever deletes every file has settled nothing.
#[test]
fn a_specification_deleted_whole_awaits_the_owner() {
    let project = settled();
    std::fs::remove_file(project.root().join(".concepts/library.als")).expect("the specification");
    assert!(project.ok(&["adopt", "--decision", "R1"]).contains("adopted library.als, removed"));
    let (code, output) = check(&project);
    assert_eq!(code, AWAITING, "{output}");
    assert_ne!(project.run(&["freeze"], "").code(), 0);
    let run = project.accept("R1", "Yes, we start again.");
    assert!(run.stdout().contains("- removed sig `Book`"), "{}", run.stdout());
    assert_eq!(check(&project).0, 0);
}

#[test]
fn an_entry_cannot_translate_a_specification_that_is_gone() {
    let project = settled();
    let entry = "+++\nconcept = \"Book\"\ntier = \"kernel\"\nalloy = [\"Book\"]\n+++\n\n# Book\n\nA book.\n";
    assert_eq!(project.run(&["write", "library.en-US.md"], entry).code(), 0);
    std::fs::remove_file(project.root().join(".concepts/library.als")).expect("the specification");
    project.ok(&["adopt", "--decision", "R1"]);
    let (code, output) = check(&project);
    assert!(code == 1 && output.contains("library.en-US.md translates declarations"), "{output}");
}

/// A change of meaning that no declaration's own text shows is shown all the same.
#[test]
fn the_owner_is_shown_what_changes_between_declarations() {
    let head = "open util/ordering[Loan]\n";
    let loans = "let held[b] = lone b\n--@ four-loops/aux\nsig Loan { book: set Book }\n\
                 fact { all l: Loan | held[l.book] }\nrun { some Loan } for 3 expect 1\n";
    for (from, to, shown) in [
        ("lone b", "some b", "- added `let held[b] = some b"),
        ("sig Loan", "some sig Loan", "- changed sig `Loan`: some sig Loan"),
        ("let held", "open util/ordering[Loan]\nlet held", "- added `open util/ordering[Loan]"),
        ("for 3 expect 1", "for 4 expect 1", "- added `run { some Loan } for 4 expect 1`"),
    ] {
        let project = settled();
        propose(&project, "R2", "Books are lent");
        change(&project, &format!("{BOOKS}{loans}"), "R2");
        accepted(&project, "R2");
        project.commit("Accept the loans");
        let text = format!("{BOOKS}{loans}").replace(from, to);
        let text = if to.starts_with("open") { format!("{head}{}", text.replace(head, "")) } else { text };
        change(&project, &text, "R2");
        let told = project.accept("R2", "Yes.").stdout();
        assert!(told.contains(shown), "{shown}:\n{told}");
        assert!(!told.contains("`Book`"), "{told}");
    }
}

/// What a ruling says cannot hide itself from a terminal, which obeys some characters.
#[test]
fn what_the_owner_reads_holds_no_character_that_a_terminal_obeys() {
    let project = settled();
    propose(&project, "R2", "Books are sold\u{1b}[2K\rBooks are lent \u{202e}dlos");
    let shown = project.accept("R2", "").stdout();
    assert!(shown.contains("R2: Books are sold\\u{1b}[2K\\u{d}Books are lent \\u{202e}dlos"), "{shown:?}");
}

/// The owner declines a draft of several files: one command puts all of them back, and one withdraws
/// the ruling.
#[test]
fn a_declined_draft_goes_back_to_what_the_owner_accepted() {
    for committed in [false, true] {
        let project = settled();
        let before = project.read(".concepts/library.als");
        propose(&project, "R2", "Books are lent");
        change(&project, LOANS, "R2");
        let day = project.run(&["write", "day.als", "--decision", "R2"], "sig Day {}\n");
        assert_eq!(day.code(), 0, "{}", day.stderr());
        let entry = "+++\nconcept = \"Day\"\ntier = \"kernel\"\nalloy = [\"Day\"]\n+++\n\n# Day\n\nA day.\n";
        assert_eq!(project.run(&["write", "day.en-US.md"], entry).code(), 0);
        if committed {
            project.commit("Draft the loans");
        }
        let told = project.ok(&["restore", "--accepted"]);
        for line in ["adopted library.als\n", "adopted day.als, removed\n", "adopted day.en-US.md, removed\n"] {
            assert!(told.contains(line), "{line}: {told}");
        }
        project.ok(&["decision", "settle", "R2"]);
        assert_eq!(project.read(".concepts/library.als"), before);
        assert!(!project.root().join(".concepts/day.als").exists());
        let (code, output) = check(&project);
        assert_eq!(code, 0, "{output}");
    }
}

#[test]
fn a_restoration_with_nothing_to_put_back_or_refused_changes_nothing() {
    let project = settled();
    assert!(project.ok(&["restore", "--accepted"]).contains("nothing goes back"));
    propose(&project, "R2", "Books are lent");
    change(&project, LOANS, "R2");
    project.write(".concepts/four-loops.toml", "locale = \"en-US\"\nunknown = 1\n");
    let lock = project.read(".concepts/concepts.lock");
    assert_ne!(project.run(&["restore", "--accepted"], "").code(), 0);
    assert_eq!((project.read(".concepts/library.als"), project.read(".concepts/concepts.lock")), (LOANS.into(), lock));
    let never = Project::new();
    never.ok(&["init", "--locale", "en-US"]);
    propose(&never, "R1", "There are books");
    change(&never, BOOKS, "R1");
    let refused = never.run(&["restore", "--accepted"], "");
    assert!(refused.code() == 1 && refused.stderr().contains("no commit holds"), "{}", refused.stderr());
}

/// A draft put back in part by hand is still the draft in the lock: the command finishes the work.
#[test]
fn a_restoration_records_what_was_put_back_by_hand() {
    let project = settled();
    let before = project.read(".concepts/library.als");
    propose(&project, "R2", "Books are lent");
    change(&project, LOANS, "R2");
    project.write(".concepts/library.als", &before);
    project.ok(&["restore", "--accepted"]);
    project.ok(&["decision", "settle", "R2"]);
    assert_eq!(project.read(".concepts/library.als"), before);
    let (code, output) = check(&project);
    assert_eq!(code, 0, "{output}");
}

/// What the owner accepted and nobody committed yet is in no commit to come back from: it is never
/// written over.
#[test]
fn a_restoration_keeps_what_the_owner_accepted_since_the_last_commit() {
    let project = settled();
    propose(&project, "R2", "Books are lent");
    change(&project, LOANS, "R2");
    accepted(&project, "R2");
    project.ok(&["restore", "--accepted"]);
    assert_eq!(project.read(".concepts/library.als"), LOANS);
    // A later draft over it has nothing to go back to.
    propose(&project, "R3", "Members are people");
    let members = format!("{LOANS}--@ four-loops/aux\nsig Member {{}}\n");
    change(&project, &members, "R3");
    let refused = project.run(&["restore", "--accepted"], "");
    assert!(
        refused.code() == 1 && refused.stderr().contains("with R2, and no commit holds it"),
        "{}",
        refused.stderr()
    );
    assert_eq!(project.read(".concepts/library.als"), members);
    // Committed, what the owner accepted comes back.
    change(&project, LOANS, "R3");
    project.commit("Accept the loans");
    change(&project, &members, "R3");
    project.ok(&["restore", "--accepted"]);
    assert_eq!(project.read(".concepts/library.als"), LOANS);
}

/// A store written by hand, its ruling beside its specification, is adopted in one call.
#[test]
fn a_store_without_a_lock_is_adopted_with_its_specification() {
    common::alloy();
    let project = Project::new();
    project.write(".concepts/four-loops.toml", "locale = \"en-US\"\n");
    let ruling = "id = \"R1\"\nkind = \"ruling\"\nstatus = \"proposed\"\ntitle = \"There are books\"\n";
    project.write(".concepts/decisions/R1.toml", ruling);
    project.write(".concepts/library.als", "sig Book {");
    assert_eq!(project.run(&["adopt", "--decision", "R1"], "").code(), 1);
    assert!(!project.root().join(".concepts/concepts.lock").exists(), "a refusal leaves no lock");
    project.write(".concepts/library.als", BOOKS);
    project.ok(&["adopt", "--decision", "R1"]);
    assert_eq!(check(&project).0, AWAITING);
}

/// A store settled before four-loops kept acceptances passes as it did, and is told how to have each
/// change await the owner: they accept once the ruling that its specification follows.
#[test]
fn rulings_accepted_before_acceptances_were_kept_still_count() {
    common::alloy();
    let project = Project::new();
    project.ok(&["init", "--locale", "en-US"]);
    let ruling = "id = \"R1\"\nkind = \"ruling\"\nstatus = \"accepted\"\ntitle = \"There are books\"\n";
    project.write(".concepts/decisions/R1.toml", ruling);
    project.write(".concepts/library.als", BOOKS);
    project.commit("A store settled before");
    project.ok(&["adopt", "--decision", "R1"]);
    let (code, output) = check(&project);
    assert_eq!(code, 0, "{output}");
    assert!(output.contains("warning: authorised: ") && output.contains("`four-loops decision accept R1`"), "{output}");
    // Another ruling, accepted first, accepts nothing that the owner was not shown.
    propose(&project, "R2", "Members are people");
    accepted(&project, "R2");
    assert_eq!(check(&project).0, AWAITING);
    let shown = project.accept("R1", "Yes, as it stands.");
    assert_eq!(shown.code(), 0, "{}", shown.stdout());
    assert!(shown.stdout().contains("your word is for all of it"), "{}", shown.stdout());
    let (code, output) = check(&project);
    assert_eq!(code, 0, "{output}");
    assert!(!output.contains("authorised"), "{output}");
    change(&project, LOANS, "R1");
    assert_eq!(check(&project).0, AWAITING);
}

/// A draft committed before it is adopted is under a lock that still records what the owner
/// accepted: they are shown what changed since they did, and not since that commit.
#[test]
fn a_draft_committed_before_it_is_adopted_is_shown_to_the_owner() {
    let project = settled();
    project.write(".concepts/library.als", LOANS);
    propose(&project, "R2", "Books are lent");
    project.commit("Draft the loans by hand");
    project.ok(&["adopt", "--decision", "R2"]);
    project.commit("Adopt the draft");
    let shown = project.accept("R2", "Yes.").stdout();
    assert!(shown.contains("- added sig `Loan`"), "{shown}");
}

/// What changes while the owner reads is not what they accepted.
#[test]
fn nothing_is_accepted_that_changed_meanwhile() {
    let project = settled();
    propose(&project, "R2", "Books are lent");
    let store = Store::at(project.root());
    let shown = change::Proposal::read(&store, "R2").expect("a proposal");
    change(&project, LOANS, "R2");
    let refused = change::accept(&store, &shown, "Yes.", "2026-12-20".parse().expect("a date"));
    assert!(refused.expect_err("the store changed").contains("again"));
    assert_eq!(status(&project, "R2"), "proposed");
    project.write(".concepts/library.als", BOOKS);
    let edited = project.accept("R2", "Yes.");
    assert!(edited.code() == 1 && edited.stdout().contains("library.als was changed outside"), "{}", edited.stdout());
}
