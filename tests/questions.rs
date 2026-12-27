// SPDX-License-Identifier: EUPL-1.2
//! Questions to the owner: asked from standard input, shown without their recommendation, answered at a
//! terminal of the tests' own or relayed by an agent, and what `check` says of them until something follows.
//! Expectations come from `docs/reference/questions.md`.

mod common;

use common::{Project, QUESTION, Run, ask, entry};
use serde_json::{Value, json};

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

/// A question of a call of Claude's dialog as an agent writes it, with a favorite of its own.
fn written(text: &str) -> Value {
    let options = json!([
        { "label": "Two copies (Recommended)", "description": "What the agent prefers." },
        { "label": "One", "description": "The other." },
    ]);
    json!({ "question": text, "header": "Shelves", "options": options, "multiSelect": false })
}

/// Claude Code's event before an agent opens its dialog on these questions.
fn dialog(project: &Project, questions: &[Value]) -> Value {
    project.call("AskUserQuestion", json!({ "questions": questions, "answers": { ID: "One" } }))
}

/// The question that the hook has Claude Code put to the owner, for a call that names one by its id.
#[track_caller]
fn put(project: &Project, id: &str) -> Value {
    let answer = project.hook(&dialog(project, &[written(id)])).expect("the hook answers");
    let output = &answer["hookSpecificOutput"];
    assert_eq!((&output["hookEventName"], &output["permissionDecision"]), (&json!("PreToolUse"), &json!("ask")));
    // Nothing else of what the agent sent is left, the answers that it wrote included.
    assert_eq!(output["updatedInput"], json!({ "questions": [output["updatedInput"]["questions"][0]] }));
    output["updatedInput"]["questions"][0].clone()
}

/// Claude Code's event once the owner replied to this question; none for a dialog submitted empty.
fn reply(project: &Project, question: &Value, reply: Option<&str>) -> Value {
    let answers = reply.map_or(json!({}), |reply| json!({ question["question"].as_str().unwrap(): reply }));
    let mut event = project.call("AskUserQuestion", json!({ "questions": [question], "answers": answers }));
    event["hook_event_name"] = json!("PostToolUse");
    event["tool_response"] = event["tool_input"].clone();
    event
}

/// What the owner is told and what the agent is told, once an answer given in a dialog is kept.
#[track_caller]
fn notice(answer: Option<Value>) -> [String; 2] {
    let answer = answer.expect("the hook answers");
    let output = &answer["hookSpecificOutput"];
    assert_eq!((&output["hookEventName"], output.get("permissionDecision")), (&json!("PostToolUse"), None));
    [&answer["systemMessage"], &output["additionalContext"]]
        .map(|text| text.as_str().unwrap().strip_prefix("four-loops: ").expect("it says who speaks").to_owned())
}

#[test]
fn a_question_named_in_a_dialog_is_put_in_its_own_words() {
    let project = project();
    let expected = json!({
        "question": "Ann puts a book on the shelf of the hall. Bob, who has not seen it, looks for it in the \
                     study.\n\nWhat then? If neither, type: neither, then what is.",
        "header": "Question",
        "options": [
            { "label": "Not now", "description": "Nothing changes." },
            { "label": "Bob does not find it.", "description": "" },
            { "label": "Bob finds a second copy.", "description": "" },
        ],
        "multiSelect": false,
    });
    assert_eq!(put(&project, ID), expected);
    // What a terminal would obey is written out, and the title of such an ending is still that ending.
    let hidden = QUESTION.replace("finds a", "finds \\u001b[8m a");
    assert_eq!(project.run(&["question", "ask", "hidden"], &hidden).code(), 0);
    let shown = put(&project, "hidden");
    let title = shown["options"][2]["label"].as_str().unwrap();
    assert_eq!(title, "Bob finds \\u{1b}[8m a second copy.");
    notice(project.hook(&reply(&project, &shown, Some(title))));
    assert!(project.read(".four-loops/questions/hidden.toml").contains("choice = \"2\""));
}

#[test]
fn a_question_beside_another_or_of_no_such_name_is_refused() {
    let project = project();
    project.write(".four-loops/questions/broken.toml", "<<<<<<< HEAD\n");
    let unknown = format!(
        "in {}: no question is named \"no-such\": `four-loops question show` lists those that wait for the owner. One \
         word alone names a question of four-loops: write one of your own as a sentence",
        project.root().display()
    );
    let own = "Which color?";
    for (texts, said) in [
        ([ID, own].as_slice(), ID),
        (&[own, ID], ID),
        (&[ID, "again"], ID),
        (&["no-such"], &unknown),
        (&["broken"], ".four-loops/questions/broken.toml does not read"),
    ] {
        let questions: Vec<Value> = texts.iter().map(|text| written(text)).collect();
        let answer = project.hook(&dialog(&project, &questions)).expect("the hook answers");
        let output = &answer["hookSpecificOutput"];
        assert_eq!((&output["permissionDecision"], output.get("updatedInput")), (&json!("deny"), None), "{texts:?}");
        let reason = output["permissionDecisionReason"].as_str().unwrap();
        assert!(reason.starts_with("four-loops: ") && reason.contains(said), "{texts:?}: {reason}");
    }
}

#[test]
fn a_question_of_the_agents_own_is_left_alone() {
    let (project, elsewhere) = (project(), Project::new());
    let own = [written("Which color?"), written("Which of the two readings of one-shelf?")];
    for (project, questions) in [(&project, own.as_slice()), (&elsewhere, &own), (&elsewhere, &[written(ID)])] {
        assert_eq!(project.hook(&dialog(project, questions)), None, "{questions:?}");
        assert_eq!(project.hook(&reply(project, &questions[0], Some("One"))), None, "{questions:?}");
    }
    assert_eq!(kept(&project), None);
}

#[test]
fn an_ending_picked_in_a_dialog_is_the_owners_answer() {
    let project = project();
    let [owner, agent] = notice(project.hook(&reply(&project, &put(&project, ID), Some("Bob finds a second copy."))));
    let told = format!(
        "Your answer is kept: Bob finds a second copy.\nThe recommendation was: Bob does not find it.\nIts reason: \
         {BECAUSE}\nTo change your answer, say so."
    );
    assert_eq!(owner, told);
    assert!(agent.contains(&told) && agent.contains("What follows: no entry changes."), "{agent}");
    let answer = kept(&project).unwrap();
    assert_eq!((answer["choice"].as_str(), answer.get("relayed"), answer.get("words")), (Some("2"), None, None));
    let event = project.journal().pop().unwrap();
    for (key, value) in [
        ("what", json!("question answered")),
        ("name", json!(ID)),
        ("choice", json!("2")),
        ("recommended", json!(false)),
        ("session", json!("5f0c")),
    ] {
        assert_eq!(event[key], value, "{event}");
    }
    assert_eq!(event.get("relayed"), None, "{event}");
    // It is theirs, which no agent replaces.
    let refused = relay(&project, "1", "One.");
    assert_eq!(refused.code(), 1);
    assert!(
        refused.stderr().contains("themself") && !refused.stderr().contains("at a terminal"),
        "{}",
        refused.stderr()
    );
}

/// An app may hand the call back otherwise than it was put, and file the reply under a text of its own.
#[test]
fn an_answer_is_known_by_its_words_whatever_an_app_made_of_the_call() {
    let project = project();
    let mut shown = put(&project, ID);
    let text = shown["question"].as_str().unwrap().split_whitespace().collect::<Vec<_>>().join(" ");
    shown["question"] = json!(text);
    shown["kind"] = json!("choice");
    shown["options"][2].as_object_mut().unwrap().remove("description");
    let mut event = reply(&project, &shown, None);
    event["tool_response"]["answers"] = json!({ "Where is the book": " Bob finds a second copy. " });
    notice(project.hook(&event));
    assert_eq!(choice(&project), Some(("2".into(), None)));
}

/// A dialog in the words of a question may be an agent's own, with a sign of what it would choose.
#[test]
fn a_dialog_that_shows_anything_else_keeps_nothing() {
    let project = project();
    let (file, shown) = (project.read(FILE), put(&project, ID));
    let picked = "Bob does not find it.";
    let changes: [fn(&mut Value); 8] = [
        |event| event["questions"][0]["options"][1]["preview"] = json!("The better one."),
        |event| event["questions"][0]["header"] = json!("Take the first"),
        |event| event["questions"][0]["multiSelect"] = json!(true),
        |event| event["questions"][0]["options"][2]["label"] = json!("Bob finds three."),
        |event| {
            event["questions"][0]["options"]
                .as_array_mut()
                .unwrap()
                .push(json!({ "label": "Ask Ann", "description": "" }))
        },
        |event| drop(event["questions"][0]["options"].as_array_mut().unwrap().pop()),
        |event| event["questions"].as_array_mut().unwrap().push(written("Which color?")),
        |event| event["answers"]["Another text"] = json!("Bob finds a second copy."),
    ];
    for (at, change) in changes.into_iter().enumerate() {
        let mut event = reply(&project, &shown, Some(picked));
        change(&mut event["tool_input"]);
        event["tool_response"] = event["tool_input"].clone();
        assert_eq!(project.hook(&event), None, "change {at}");
        assert_eq!(project.read(FILE), file, "change {at}");
    }
    notice(project.hook(&reply(&project, &shown, Some(picked))));
}

#[test]
fn an_answer_given_in_a_dialog_is_changed_in_another() {
    let project = project();
    notice(project.hook(&reply(&project, &put(&project, ID), Some("Bob finds a second copy."))));
    let again = put(&project, ID);
    let text = again["question"].as_str().unwrap();
    assert!(text.contains("The answer kept until now: Bob finds a second copy.") && !text.contains(BECAUSE), "{text}");
    let [_, agent] = notice(project.hook(&reply(&project, &again, Some("Bob does not find it."))));
    assert!(agent.contains("CONCEPT.proposed.md") && agent.contains(SENTENCE), "{agent}");
    assert_eq!(choice(&project), Some(("1".into(), None)));
    let [owner, _] = notice(project.hook(&reply(&project, &put(&project, ID), Some("neither, he asks Ann"))));
    assert!(owner.starts_with("Your answer is kept: neither. Your words: \"he asks Ann\"\n"), "{owner}");
    assert_eq!(choice(&project), Some(("neither".into(), Some("he asks Ann".into()))));
}

#[test]
fn a_relayed_answer_is_confirmed_in_a_dialog() {
    let project = project();
    relay(&project, "2", "Two copies.");
    let shown = put(&project, ID);
    let until_now =
        "The answer kept until now, as an agent wrote it down: Bob finds a second copy. Your words: \"Two copies.\"";
    assert!(shown["question"].as_str().unwrap().contains(until_now), "{shown}");
    notice(project.hook(&reply(&project, &shown, Some("Bob finds a second copy."))));
    assert!(!kept(&project).unwrap().contains_key("relayed"));
    assert_eq!(choice(&project), Some(("2".into(), Some("Two copies.".into()))), "the words that they confirm");
    assert_eq!(said(&project), Vec::<String>::new());
}

#[test]
fn a_reply_that_chooses_nothing_keeps_nothing() {
    let project = project();
    for relayed in [false, true] {
        if relayed {
            relay(&project, "2", "Two copies.");
        }
        let (file, events, shown) = (project.read(FILE), project.journal().len(), put(&project, ID));
        for nothing in [None, Some("Not now")] {
            assert_eq!(project.hook(&reply(&project, &shown, nothing)), None, "{nothing:?}");
        }
        for other in ["He should ask Ann first.", "1", "2, two copies", "not yet", "[No preference]"] {
            let answer = project.hook(&reply(&project, &shown, Some(other))).expect("the agent is told");
            assert_eq!(answer.get("systemMessage"), None, "{other}");
            let told = answer["hookSpecificOutput"]["additionalContext"].as_str().unwrap();
            // Which row they mean is told by its words: they saw neither `1` nor `2` beside an ending.
            let rows = "1 is \"Bob does not find it.\" and 2 is \"Bob finds a second copy.\"";
            let said = [&format!("question answer {ID} --choice"), "--words", rows];
            assert!(said.iter().all(|words| told.contains(words)), "{told}");
            assert!(!told.contains(BECAUSE) && !told.to_lowercase().contains("recommend"), "{told}");
        }
        assert_eq!((project.read(FILE), project.journal().len()), (file, events));
    }
}

/// What the owner read is no longer what their answer would be kept with.
#[test]
fn a_question_changed_behind_its_dialog_is_not_answered() {
    let project = project();
    let (file, shown) = (project.read(FILE), put(&project, ID));
    for (from, to) in [("the hall", "the attic"), ("finds a second copy", "finds a third copy")] {
        let changed = file.replace(from, to);
        assert_ne!(changed, file);
        project.write(FILE, &changed);
        assert_eq!(project.hook(&reply(&project, &shown, Some("Bob does not find it."))), None);
        assert_eq!(project.read(FILE), changed);
    }
    // The sentence of an ending is not shown: it hinders no answer, and the agent is told it as it stands now.
    project.write(FILE, &file.replace(SENTENCE, "A book may stand on two shelves."));
    let [_, agent] = notice(project.hook(&reply(&project, &shown, Some("Bob does not find it."))));
    assert!(agent.contains("A book may stand on two shelves.") && !agent.contains(SENTENCE), "{agent}");
}

#[test]
fn each_question_that_awaits_the_owner_is_shown() {
    let project = project();
    for id in ["answered", "relayed"] {
        ask(&project, id);
    }
    assert_eq!(project.at_terminal(&["question", "answer", "answered"], "", &["2"]).code(), 0);
    project.ok(&["question", "answer", "relayed", "--choice", "2"]);
    let shown = project.ok(&["question", "show"]);
    let ids: Vec<&str> = shown.lines().filter(|line| ["answered", ID, "relayed"].contains(line)).collect();
    assert_eq!(ids, [ID, "relayed"], "{shown}");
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

/// Two strangers who read an older screen took `not yet` for the way to leave an answer as it is while they think.
#[test]
fn an_answer_that_an_agent_wrote_down_is_shown_again_to_be_confirmed() {
    let project = project();
    relay(&project, "2", "Two copies.");
    let before = kept(&project);
    let screen = answer(&project, &[""]).stdout();
    let shown = [
        ", as an agent wrote it down: \"Two copies.\"\n",
        "if you like: the same one confirms that answer, another replaces it. `not yet` opens the question again, and \
         anything else changes nothing.\n",
    ];
    assert!(shown.iter().all(|line| screen.contains(line)), "{screen}");
    assert_eq!(kept(&project), before);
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
    let unknown = project.run(&["question", "answer", "no-such"], "");
    assert_eq!(unknown.code(), 2);
    assert!(unknown.stderr().contains("`four-loops question show` lists"), "{}", unknown.stderr());
    assert_eq!(choice(&project), None);
}

/// The case met on 24 December 2026: whoever read that `yes` was no answer was not told what one is.
#[test]
fn a_line_that_is_no_answer_is_told_what_one_is() {
    let project = project();
    for line in ["yes", "3", ""] {
        let screen = answer(&project, &[line]).stdout();
        let told = "That is none of `1`, `2`, `neither` and `not yet`: nothing changed. To answer, run the same command again.";
        assert!(screen.contains(told) && !screen.contains(BECAUSE), "{line:?}: {screen}");
        assert_eq!(kept(&project), None, "{line:?}");
    }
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

/// `docs/reference/questions.md` says which: whoever wrote another letter would think that they kept to the message.
#[test]
fn an_id_that_is_refused_is_told_that_its_letters_are_of_ascii() {
    let project = project();
    for id in ["été", "naïve"] {
        let run = project.run(&["question", "ask", id], QUESTION);
        assert_eq!(run.code(), 2, "{id}");
        assert!(run.stderr().contains(" of ASCII"), "{id}: {}", run.stderr());
    }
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

/// One that was asked wrong is asked anew under its own name, which the journal counts once.
#[test]
fn a_question_asked_wrong_is_withdrawn_and_asked_anew() {
    let project = project();
    let again = common::QUESTION.replace("two readers", "three readers");
    let refused = project.run(&["question", "ask", ID], &again);
    assert_eq!(refused.code(), 1, "{}", refused.stdout());
    let command = format!("four-loops question withdraw {ID}");
    assert!(refused.stderr().contains(&format!("`{command}`")), "{}", refused.stderr());
    project.shell(&command).lines(0);
    project.run(&["question", "ask", ID], &again).lines(0);
    assert!(project.read(FILE).contains("three readers"), "{}", project.read(FILE));
    let counted = project.ok(&["journal"]);
    assert!(counted.contains("questions: 1 asked, 0 answered, 0 withdrawn, 1 open"), "{counted}");
}

#[test]
fn a_relayed_answer_is_marked_and_shows_the_recommendation_then() {
    let project = project();
    let run = relay(&project, "neither", "It depends on the \"hall\".");
    assert_eq!(run.code(), 0, "{}", run.stderr());
    assert!(run.stdout().contains(BECAUSE), "{}", run.stdout());
    assert_eq!(kept(&project).unwrap()["relayed"].as_bool(), Some(true));
    // The agent took one of two rows for the one that the owner meant: they see which by its words, as after a dialog.
    let told = relay(&project, "2", "I am unsure, but C.").stdout();
    let first = "Your answer is kept: Bob finds a second copy. Your words: \"I am unsure, but C.\"";
    let second = format!("The recommendation was: Bob does not find it.\nIts reason: {BECAUSE}");
    let last = "To change your answer, say so.";
    assert!([first, &second, last].iter().all(|words| told.contains(words)), "{told}");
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
