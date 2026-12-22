//! Questions to the owner: asked from standard input, shown without their recommendation, answered at a
//! terminal of the tests' own or relayed by an agent, and what `check` says of them until something follows.
//! Expectations come from `docs/reference/questions.md`.

mod common;

use common::{Project, QUESTION, Run, ask, entry};

const ID: &str = "one-shelf";
const FILE: &str = ".four-loops/questions/one-shelf.toml";
const BECAUSE: &str = "A reader who is sent to two shelves trusts neither.";
const SENTENCE: &str = "A book stands on one shelf at a time.";

/// A project with one concept, *Shelf*, which the owner accepted, and one question about it, committed.
fn project() -> Project {
    let project = Project::new();
    project.configure("");
    project.concept("shelf", &entry("Shelf"), None);
    assert_eq!(project.at_terminal(&["accept"], "", &["yes"]).code(), 0);
    ask(&project, ID);
    project.commit("Ask");
    project
}

/// Answers the question at a terminal, with these lines.
fn answer(project: &Project, lines: &[&str]) -> Run {
    let run = project.at_terminal(&["question", "answer", ID], "", lines);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    run
}

/// Records an answer, as an agent does.
fn relay(project: &Project, choice: &str, words: &str) -> Run {
    project.run(&["question", "answer", ID, "--choice", choice, "--words", words], "")
}

/// The answer that the file of the question keeps.
fn kept(project: &Project) -> Option<toml::Table> {
    let question: toml::Table = project.read(FILE).parse().unwrap();
    question.get("answer").map(|answer| answer.as_table().unwrap().clone())
}

/// The choice and the words that the file of the question keeps.
fn choice(project: &Project) -> Option<(String, Option<String>)> {
    let text = |answer: &toml::Table, key: &str| answer.get(key).map(|value| value.as_str().unwrap().to_owned());
    kept(project).map(|answer| (text(&answer, "choice").unwrap(), text(&answer, "words")))
}

/// The lines of a check that speak of questions, which passes.
fn said(project: &Project) -> Vec<String> {
    let lines = project.run(&["check"], "").lines(0).into_iter();
    lines.filter(|line| line.contains(": question: ")).collect()
}

/// The entry of *Shelf* with this sentence at the end of its operational principle.
fn saying(sentence: &str) -> String {
    entry("Shelf").replace("a reader finds it there.", &format!("a reader finds it there.\n{sentence}"))
}

/// Proposes an entry of *Shelf*, which the owner accepts.
fn accepted(project: &Project, entry: &str) {
    project.write("src/shelf/CONCEPT.proposed.md", entry);
    assert_eq!(project.at_terminal(&["accept"], "", &["yes"]).code(), 0);
}

#[test]
fn a_question_is_shown_without_its_recommendation() {
    let project = project();
    ask(&project, "again");
    for arguments in [["question", "show", ID].as_slice(), &["question", "show"]] {
        let shown = project.ok(arguments);
        for text in
            [ID, "Ann puts a book on the shelf", "1. Bob does not find it.", SENTENCE, "2. Bob finds a second copy."]
        {
            assert!(shown.contains(text), "{text}: {shown}");
        }
        assert!(!shown.contains(BECAUSE) && !shown.to_lowercase().contains("recommend"), "{shown}");
        assert_eq!(shown.contains("again"), arguments.len() == 2, "{shown}");
    }
    // The question put to the owner says no more, up to their answer.
    let screen = answer(&project, &[]).stdout();
    assert!(screen.contains("2. Bob finds a second copy.") && !screen.contains(BECAUSE), "{screen}");
    answer(&project, &["2"]);
    assert!(project.ok(&["question", "show", ID]).contains(BECAUSE), "once it is answered");
    assert!(!project.ok(&["question", "show"]).contains(ID), "it is no longer open");
}

#[test]
fn a_question_is_shown_with_the_command_that_answers_it() {
    let project = project();
    let command = |id: &str| {
        let root = project.root().display();
        format!("\nThe owner answers with `cd '{root}' && four-loops question answer {id}`\n")
    };
    let shown = project.ok(&["question", "show", ID]);
    assert!(shown.trim_end().ends_with(command(ID).trim_end()), "{shown}");
    ask(&project, "again");
    let shown = project.ok(&["question", "show"]);
    assert!(shown.contains(&command(ID)) && shown.contains(&command("again")), "{shown}");
    // One that they answered through an agent, and that nothing else shows them, is theirs to confirm.
    relay(&project, "2", "Two copies.");
    assert!(project.ok(&["question", "show", ID]).contains(&command(ID)));
    answer(&project, &["2"]);
    assert!(!project.ok(&["question", "show", ID]).contains("The owner answers with"), "nothing is left to answer");
}

#[test]
fn the_recommendation_appears_after_the_answer() {
    for lines in [["2, Bob buys his own", ""].as_slice(), &["2, Bob buys his own"], &["2, Bob buys his own", "I see"]] {
        let project = project();
        let screen = answer(&project, lines).stdout();
        let (typed, because) = (screen.find("Bob buys his own").unwrap(), screen.find(BECAUSE).expect("it is shown"));
        assert!(typed < because, "{screen}");
        assert_eq!(choice(&project), Some(("2".into(), Some("Bob buys his own".into()))), "{lines:?}");
        assert!(!kept(&project).unwrap().contains_key("relayed"));
    }
}

#[test]
fn an_interruption_after_the_recommendation_leaves_the_answer() {
    let project = project();
    let interrupted = project.at_terminal(&["question", "answer", ID], "", &["neither, there is no hall", "\u{3}"]);
    assert_ne!(interrupted.code(), 0, "Ctrl-C ends it: {}", interrupted.stdout());
    assert_eq!(choice(&project), Some(("neither".into(), Some("there is no hall".into()))));
}

#[test]
fn another_choice_replaces_the_answer_after_the_recommendation() {
    let project = project();
    answer(&project, &["2, Bob buys his own", "1"]);
    assert_eq!(choice(&project), Some(("1".into(), None)), "the choice and its words together");
    answer(&project, &["2", "not yet"]);
    assert_eq!(choice(&project), None, "open again");
}

#[test]
fn the_same_choice_after_the_recommendation_keeps_the_words() {
    let project = project();
    answer(&project, &["1, I never keep two copies", "1"]);
    assert_eq!(choice(&project), Some(("1".into(), Some("I never keep two copies".into()))));
    answer(&project, &["1, I never keep two copies", "1, nor three"]);
    assert_eq!(choice(&project), Some(("1".into(), Some("nor three".into()))), "new words replace them");
}

#[test]
fn a_line_typed_before_the_recommendation_is_shown_replaces_nothing() {
    let project = project();
    let screen = answer(&project, &["2, Bob buys his own\n1"]).stdout();
    assert!(screen.contains(BECAUSE), "{screen}");
    assert_eq!(choice(&project), Some(("2".into(), Some("Bob buys his own".into()))));
}

#[test]
fn not_yet_leaves_the_question_open() {
    let project = project();
    for line in ["not yet", "Not yet, on Monday", "", "3", "I do not understand"] {
        let screen = answer(&project, &[line]).stdout();
        assert!(!screen.contains(BECAUSE), "{line:?}: {screen}");
        assert_eq!(project.git(&["status", "--porcelain"]), "", "{line:?}");
    }
    assert_eq!(said(&project), ["awaiting the owner: question: one-shelf, about Shelf, is open"]);
}

#[test]
fn a_question_that_git_ignores_still_awaits_the_owner() {
    let project = project();
    project.write(".git/info/exclude", "one-shelf.toml\n");
    assert_eq!(said(&project), ["awaiting the owner: question: one-shelf, about Shelf, is open"]);
    assert!(project.ok(&["question", "show"]).contains(ID));
}

#[test]
fn an_answer_without_a_terminal_or_a_choice_is_refused() {
    let project = project();
    let run = project.run(&["question", "answer", ID], "1\n");
    assert_eq!((run.code(), run.stdout().as_str(), choice(&project)), (1, "", None));
    for choice in ["3", "1, or 2", "yes"] {
        assert_eq!(relay(&project, choice, "words").code(), 2, "{choice}");
    }
    assert_eq!(project.run(&["question", "answer", "no-such"], "").code(), 2);
    assert_eq!(choice(&project), None);
}

#[test]
fn a_question_changed_while_the_owner_reads_is_not_answered() {
    let project = project();
    for before in [format!("sed -i 's/second copy/third copy/' {FILE}"), format!("rm {FILE}")] {
        let run = project.at_terminal(&["question", "answer", ID], &before, &["2"]);
        assert_eq!(run.code(), 1, "{}", run.stdout());
        assert!(!project.root().join(FILE).exists() || choice(&project).is_none());
    }
}

#[test]
fn an_id_that_leaves_the_folder_is_refused() {
    let project = project();
    let accepted = project.read(".four-loops/accepted/shelf.toml");
    for id in ["../accepted/shelf", "a/b", "..", ".hidden", "", "-x", "/etc/passwd"] {
        for (verb, input) in [("ask", QUESTION), ("withdraw", ""), ("show", ""), ("answer", "")] {
            let run = project.run(&["question", verb, "--", id], input);
            assert_eq!(run.code(), 2, "{verb} {id:?}: {}", run.stderr());
        }
    }
    assert_eq!(project.read(".four-loops/accepted/shelf.toml"), accepted);
    assert_eq!(project.git(&["status", "--porcelain", "-uall"]), "");
}

#[test]
fn a_name_already_in_use_is_refused() {
    let project = project();
    let run = project.run(&["question", "ask", ID], &QUESTION.replace("Bob", "Eve"));
    assert_eq!(run.code(), 1);
    assert!(run.stderr().contains(FILE), "{}", run.stderr());
    assert_eq!(project.git(&["status", "--porcelain"]), "");
}

/// Another asker takes the name, and is answered, while the first one still writes the question.
#[test]
fn a_name_taken_while_the_question_is_written_is_refused() {
    let project = project();
    project.write("late.toml", &QUESTION.replace("Bob", "Eve"));
    project.write("asked.toml", QUESTION);
    let meanwhile =
        "four-loops question ask two < asked.toml && four-loops question answer two --choice 1 --words One.";
    let run = project
        .shell(&format!("{{ sleep 0.5; {{ {meanwhile}; }} >&2; cat late.toml; }} | four-loops question ask two"));
    assert_eq!(run.code(), 1, "{}\n{}", run.stdout(), run.stderr());
    let kept = project.read(".four-loops/questions/two.toml");
    assert!(kept.contains("words = \"One.\"") && !kept.contains("Eve"), "{kept}");
}

/// What standard input gives is refused with a reason that holds this text, and nothing is written.
fn refused(input: &str, reason: &str) {
    let project = project();
    let run = project.run(&["question", "ask", "other"], input);
    assert_eq!((run.code(), run.stdout().as_str()), (1, ""), "{input}");
    assert!(run.stderr().contains(reason), "{reason}: {}", run.stderr());
    assert_eq!(project.git(&["status", "--porcelain", "-uall"]), "");
}

#[test]
fn a_question_without_two_endings_is_refused() {
    let (head, _) = QUESTION.split_once("[[ending]]").unwrap();
    let ending = "[[ending]]\nhappens = \"Bob asks Ann.\"\n";
    for (count, said) in [(0, "has 0"), (1, "has 1"), (3, "has 3")] {
        refused(&format!("{head}{}", ending.repeat(count)), said);
    }
    refused(&QUESTION.replace("ending = 1", "ending = 3"), "ending 3");
}

#[test]
fn an_answer_among_what_is_asked_is_refused() {
    refused(&format!("{QUESTION}\n[answer]\non = 2026-12-22\nchoice = \"1\"\n"), "answer");
    refused(&format!("asked = 2026-12-22\n{QUESTION}"), "asked");
    refused(&format!("urgent = true\n{QUESTION}"), "urgent");
}

#[test]
fn an_answer_of_the_owner_is_not_replaced_or_withdrawn_without_a_terminal() {
    let project = project();
    answer(&project, &["1, one is enough"]);
    let file = project.read(FILE);
    for arguments in
        [["answer", ID, "--choice", "2"].as_slice(), &["answer", ID, "--choice", "not yet"], &["withdraw", ID]]
    {
        let run = project.run(&[&["question"], arguments].concat(), "");
        assert_eq!(run.code(), 1, "{arguments:?}");
        assert!(run.stderr().contains("owner"), "{}", run.stderr());
        assert_eq!(project.read(FILE), file);
    }
    assert_eq!(project.at_terminal(&["question", "withdraw", ID], "", &[]).code(), 0);
    assert!(!project.root().join(FILE).exists());
}

#[test]
fn an_open_question_is_withdrawn_by_anyone() {
    let project = project();
    project.ok(&["question", "withdraw", ID]);
    assert_eq!(said(&project), Vec::<String>::new());
    assert_eq!(project.run(&["question", "withdraw", ID], "").code(), 2);
}

#[test]
fn a_relayed_answer_is_marked_and_shows_the_recommendation_then() {
    let project = project();
    let run = relay(&project, "neither", "It depends on the \"hall\".");
    assert_eq!(run.code(), 0, "{}", run.stderr());
    assert!(run.stdout().contains(BECAUSE), "{}", run.stdout());
    assert_eq!(kept(&project).unwrap()["relayed"].as_bool(), Some(true));
    assert_eq!(relay(&project, "2", "Two then.").code(), 0, "an agent may record that they changed their mind");
    assert_eq!(choice(&project), Some(("2".into(), Some("Two then.".into()))));
    assert!(!relay(&project, "not yet", "Later.").stdout().contains(BECAUSE));
    assert_eq!(kept(&project), None);
}

#[test]
fn the_owner_confirms_a_relayed_answer() {
    let project = project();
    relay(&project, "2", "Two copies.");
    assert_eq!(said(&project), ["awaiting the owner: question: one-shelf was answered through an agent"]);
    let screen = answer(&project, &["2"]).stdout();
    assert!(screen.contains("Two copies."), "they see what was recorded in their name: {screen}");
    assert_eq!((kept(&project).unwrap().contains_key("relayed"), said(&project)), (false, vec![]));
    assert_eq!(choice(&project), Some(("2".into(), Some("Two copies.".into()))), "the words that they confirm");
    // Their other choice is another answer, to which these words do not belong, even once they come back to the first.
    answer(&project, &["1", "2"]);
    assert_eq!(choice(&project), Some(("2".into(), None)));
}

#[test]
fn an_answer_is_noted_until_its_sentence_stands_in_the_entry() {
    let project = project();
    let screen = answer(&project, &["1"]).stdout();
    assert!(screen.contains(SENTENCE) && screen.contains("CONCEPT.proposed.md"), "what follows: {screen}");
    let notes = said(&project);
    assert!(matches!(notes.as_slice(), [note] if note.starts_with("note: ") && note.contains(SENTENCE)), "{notes:#?}");
    project.write("src/shelf/CONCEPT.proposed.md", &saying(SENTENCE));
    assert_eq!(said(&project), Vec::<String>::new(), "it stands in the proposal");
    project.write("src/shelf/CONCEPT.proposed.md", &saying("A shelf may be empty."));
    assert_eq!(said(&project), notes, "another proposal does not hold it");
    accepted(&project, &saying(SENTENCE));
    assert_eq!(said(&project), Vec::<String>::new());
}

#[test]
fn an_ending_without_a_sentence_leaves_no_note() {
    let project = project();
    let screen = answer(&project, &["2"]).stdout();
    assert!(screen.contains("The code is to"), "what follows is printed once: {screen}");
    assert_eq!(said(&project), Vec::<String>::new());
}

/// Where a question comes from is free text, which may begin as that of a claim that breaks does.
#[test]
fn a_question_from_no_claim_that_breaks_asks_for_no_claim_to_be_mended() {
    let project = project();
    let asked = QUESTION.replace("two readers", "claim in the README that a book is never lost");
    assert_eq!(project.run(&["question", "ask", "readme"], &asked).code(), 0);
    let follows = project.ok(&["question", "answer", "readme", "--choice", "2"]);
    assert!(follows.contains("no entry changes. The code is to"), "{follows}");
    let answered = project.journal().pop().unwrap();
    assert_eq!((answered["what"].as_str(), answered.get("claim")), (Some("question answered"), None), "{answered}");
}

#[test]
fn a_later_revision_brings_no_note_back() {
    // Answered, then accepted; and answered when the accepted entry says so already.
    for answered_first in [true, false] {
        let project = project();
        if answered_first {
            answer(&project, &["1"]);
        }
        accepted(&project, &saying(SENTENCE));
        if !answered_first {
            let screen = answer(&project, &["1"]).stdout();
            assert!(!screen.contains("CONCEPT.proposed"), "nothing is left to propose: {screen}");
        }
        assert!(kept(&project).unwrap().contains_key("followed"), "{answered_first}");
        accepted(&project, &saying("A book may stand on two shelves."));
        assert_eq!(said(&project), Vec::<String>::new());
    }
}

/// The line that keeps an acceptance in git keeps the answer that it follows too.
#[test]
fn an_answer_that_is_followed_is_kept_with_the_acceptance() {
    let project = project();
    answer(&project, &["1"]);
    project.write("src/shelf/CONCEPT.proposed.md", &saying(SENTENCE));
    let line = project.at_terminal(&["accept"], "", &["yes"]).lines(0).pop().unwrap();
    assert_eq!(project.shell(&line).code(), 0, "{line}");
    assert_eq!(project.git(&["status", "--porcelain", "-uall"]), "");
    assert!(project.git(&["show", "--name-only", "--format=", "HEAD"]).contains(FILE));
}

/// While the owner reads the entry that holds the sentence, they answer at another terminal, or withdraw the question.
#[test]
fn an_answer_given_while_the_owner_accepts_is_kept() {
    let anew = format!("sed -i 's/^choice = \"1\"/choice = \"2\"/; /^relayed/d; s/One/Two, says the owner/' {FILE}");
    for meanwhile in [anew, format!("rm {FILE}")] {
        let project = project();
        relay(&project, "1", "One.");
        project.write("src/shelf/CONCEPT.proposed.md", &saying(SENTENCE));
        let run = project.at_terminal(&["accept"], &meanwhile, &["yes"]);
        assert!(run.code() == 0 && run.stdout().contains("Accepted: Shelf"), "{}", run.stdout());
        if meanwhile.starts_with("rm") {
            assert!(!project.root().join(FILE).exists(), "it stays withdrawn");
        } else {
            assert_eq!(choice(&project), Some(("2".into(), Some("Two, says the owner.".into()))));
            assert!(!kept(&project).unwrap().contains_key("followed"));
        }
    }
}

#[test]
fn a_relayed_answer_that_proposes_nothing_awaits_the_owner() {
    let through = ["awaiting the owner: question: one-shelf was answered through an agent"];
    // It says no sentence.
    let project_a = project();
    relay(&project_a, "2", "");
    assert_eq!(said(&project_a), through);
    // It says one, which the owner will see when they accept: a note, then nothing.
    let project_b = project();
    relay(&project_b, "1", "One.");
    assert!(matches!(said(&project_b).as_slice(), [note] if note.starts_with("note: ")));
    accepted(&project_b, &saying(SENTENCE));
    assert_eq!(said(&project_b), Vec::<String>::new());
    // It says one that they accepted before it: no acceptance to come shows it, not even one of another change.
    let project_c = project();
    accepted(&project_c, &saying(SENTENCE));
    relay(&project_c, "1", "One.");
    assert_eq!(said(&project_c), through);
    accepted(&project_c, &saying(SENTENCE).replace("A catalogue.", "A room."));
    assert_eq!(said(&project_c), through);
    answer(&project_c, &["1"]);
    assert_eq!(said(&project_c), Vec::<String>::new());
}

/// Dropbox leaves such a file where two machines wrote one question.
#[test]
fn a_copy_of_a_question_is_an_error_that_the_owner_removes() {
    let project = project();
    let copy = "one-shelf (conflicted copy 2026-12-22)";
    let file = format!(".four-loops/questions/{copy}.toml");
    project.write(&file, &project.read(FILE));
    let lines = project.run(&["check"], "").lines(1);
    assert!(lines[1].starts_with(&format!("error: question: {file} does not read: ")), "{lines:#?}");
    assert!(lines[1].contains(&format!("`four-loops question withdraw '{copy}'`")), "{lines:#?}");
    assert!(lines.last().unwrap().ends_with("&& four-loops question answer one-shelf`"), "{lines:#?}");
    assert_eq!(project.at_terminal(&["question", "withdraw", copy], "", &[]).code(), 0);
    assert_eq!(project.git(&["status", "--porcelain", "-uall"]), "");
}

#[test]
fn a_question_that_does_not_read_is_an_error() {
    let project = project();
    project.write(FILE, &format!("<<<<<<< HEAD\n{}", project.read(FILE)));
    let lines = project.run(&["check"], "").lines(1);
    assert!(
        lines.iter().any(|line| line.starts_with(&format!("error: question: {FILE} does not read: "))),
        "{lines:#?}"
    );
    assert_eq!(project.run(&["question", "withdraw", ID], "").code(), 1, "it may hold the owner's answer");
    assert_eq!(project.run(&["question", "show", ID], "").code(), 1);
}
