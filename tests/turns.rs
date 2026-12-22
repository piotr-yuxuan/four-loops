//! The end of an agent's turn: the remarks that still stand are asked about once, then mended, kept or left
//! unanswered. Expectations come from `docs/reference/advice.md`, whose request is held word for word, from
//! `docs/reference/hook.md` and from `docs/reference/journal.md`.

mod common;

use common::Project;
use serde_json::{Value, json};

const PAGE: &str = include_str!("../docs/reference/advice.md");
const SESSION: &str = "src/importing/session.py";
const RESULT: &str = "class ImportResult: pass\n";

fn project() -> Project {
    common::run_and_importing("")
}

/// The input of an event in the session `5f0c`, from the project's root, with more keys.
fn event(project: &Project, name: &str, more: Value) -> Value {
    let mut input = json!({ "session_id": "5f0c", "cwd": project.root(), "hook_event_name": name });
    input.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    input
}

/// An agent writes a file, and is told a remark on it; more keys say which agent.
#[track_caller]
fn writes(project: &Project, file: &str, content: &str, more: &Value) {
    let mut input = project.edited("Write", file, content);
    input.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    assert!(project.hook(&input).is_some(), "{content}");
}

/// What the agent is asked as its turn ends; none when it ends.
#[track_caller]
fn asked(project: &Project, input: &Value) -> Option<String> {
    let answer = project.hook(input)?;
    let reason = answer["reason"].as_str().expect("a reason").to_owned();
    assert_eq!(answer, json!({ "decision": "block", "reason": reason }), "the only shape that holds a turn");
    Some(reason.strip_prefix("four-loops: ").expect("the reason says who speaks").to_owned())
}

#[track_caller]
fn stops(project: &Project) -> Option<String> {
    asked(project, &event(project, "Stop", json!({ "stop_hook_active": false })))
}

/// The request that the page gives for `ImportResult`.
fn request() -> &'static str {
    let (_, section) = PAGE.split_once("### At the end of a turn").unwrap();
    common::block(section, "text")
}

fn none() -> Value {
    json!({})
}

#[test]
fn a_turn_that_leaves_a_remark_standing_is_held_once() {
    let project = project();
    writes(&project, SESSION, RESULT, &none());
    assert_eq!(stops(&project).as_deref(), Some(request()));
    assert_eq!(project.whats(), ["remark given", "remark asked"]);
    let journal = project.journal();
    for key in ["session", "root", "file", "line", "name", "word", "concept"] {
        assert!(!journal[0][key].is_null(), "{key}");
        assert_eq!(journal[1][key], journal[0][key], "{key}");
    }
    assert_eq!(stops(&project), None);
    assert_eq!(stops(&project), None);
    assert_eq!(project.whats(), ["remark given", "remark asked", "remark unanswered"]);
}

#[test]
fn a_second_end_is_let_through() {
    let project = project();
    writes(&project, SESSION, RESULT, &none());
    assert!(stops(&project).is_some());
    // The agent adds another name while it is held, and is asked about that one alone.
    let more = format!("{RESULT}\n\nclass ExportResult: pass\n");
    writes(&project, SESSION, &more, &none());
    let request = stops(&project).unwrap();
    assert!(request.starts_with("1 remark still stands.") && request.contains("keep ExportResult '"), "{request}");
    assert!(!request.contains("ImportResult"), "{request}");
    assert_eq!(stops(&project), None);
    let ends = ["remark unanswered", "remark asked", "remark unanswered"];
    assert_eq!(project.whats()[3..], ends);
}

/// Another hook that keeps the agent at work makes `stop_hook_active` true: four-loops has asked nothing yet.
#[test]
fn another_hooks_hold_does_not_count_as_asked() {
    let project = project();
    writes(&project, SESSION, RESULT, &none());
    let stop = event(&project, "Stop", json!({ "stop_hook_active": true }));
    assert_eq!(asked(&project, &stop).as_deref(), Some(request()));
    assert_eq!(asked(&project, &stop), None);
}

#[test]
fn a_name_committed_within_the_turn_is_held() {
    let project = project();
    writes(&project, SESSION, RESULT, &none());
    project.commit("Bring the pictures");
    assert_eq!(stops(&project).as_deref(), Some(request()));
}

#[test]
fn a_name_in_another_worktree_is_held() {
    let project = project();
    project.commit("Write the project");
    project.git(&["worktree", "add", "-q", ".worktree/loan", "-b", "loan"]);
    let within = format!(".worktree/loan/{SESSION}");
    writes(&project, &within, RESULT, &none());
    assert_eq!(stops(&project).as_deref(), Some(request()), "from the primary checkout");
    // The reason given there ends it, and holds in the other worktree too, once the first is gone as well.
    project.ok(&["keep", "ImportResult", "The server calls it so."]);
    project.git(&["worktree", "remove", "--force", ".worktree/loan"]);
    writes(&project, SESSION, RESULT, &none());
    assert_eq!(stops(&project), None);
    assert_eq!(project.whats(), ["remark given", "remark asked", "remark kept", "remark given", "remark kept"]);
    assert_eq!(project.journal()[4]["said"], json!("The server calls it so."));
}

#[test]
fn a_subagents_name_is_held_at_its_own_end() {
    let project = project();
    let subagent = json!({ "agent_id": "a1", "agent_type": "general-purpose" });
    writes(&project, SESSION, RESULT, &subagent);
    assert_eq!(stops(&project), None, "nobody asks the session about it");
    let other = event(&project, "SubagentStop", json!({ "agent_id": "a2" }));
    assert_eq!(asked(&project, &other), None);
    let end = event(&project, "SubagentStop", subagent);
    let expected = format!("{}\nThen give your whole report again, in the form that you were asked for.", request());
    assert_eq!(asked(&project, &end), Some(expected));
    assert_eq!(asked(&project, &end), None);
    assert_eq!(project.whats(), ["remark given", "remark asked", "remark unanswered"]);
    assert!(project.journal().iter().all(|line| line["agent"] == "a1"));
}

/// Claude Code ends such an agent once the call of its report or of its form is made, whatever a hook answers to its end.
#[test]
fn an_agent_that_ends_by_a_call_is_asked_before_it_is_made() {
    for tool in ["StructuredOutput", "SubagentHandback"] {
        let project = project();
        let subagent = json!({ "agent_id": "a1", "agent_type": "workflow-subagent" });
        writes(&project, SESSION, RESULT, &subagent);
        let mut ends = project.call(tool, json!({ "message": "The import is written." }));
        assert_eq!(project.hook(&ends), None, "nobody asks the session about it");
        ends.as_object_mut().unwrap().extend(subagent.as_object().unwrap().clone());
        let output = project.hook(&ends).unwrap()["hookSpecificOutput"].clone();
        let again = "Then give your whole report again, in the form that you were asked for.";
        let reason = format!("four-loops: {}\n{again}", request());
        let refusal = json!({
            "hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": reason,
        });
        assert_eq!(output, refusal, "{tool}");
        // Its second call goes through, and so does its end.
        assert_eq!(project.hook(&ends), None, "{tool}");
        assert_eq!(asked(&project, &event(&project, "SubagentStop", subagent)), None, "{tool}");
        assert_eq!(project.whats(), ["remark given", "remark asked", "remark unanswered"], "{tool}");
    }
}

#[test]
fn another_sessions_remark_is_not_asked_about() {
    let project = project();
    writes(&project, SESSION, RESULT, &json!({ "session_id": "a-first-one" }));
    assert_eq!(stops(&project), None);
    assert_eq!(project.whats(), ["remark given"]);
}

#[test]
fn a_renamed_type_ends_the_matter() {
    let project = project();
    writes(&project, SESSION, RESULT, &none());
    assert!(stops(&project).is_some());
    project.write(SESSION, "class ImportOutcomes: pass\n");
    assert_eq!(stops(&project), None);
    assert_eq!(stops(&project), None);
    assert_eq!(project.whats(), ["remark given", "remark asked", "remark mended"]);
    // The name of a file is mended by a move, and without a question when that is done before the end.
    writes(&project, "src/importing/job.py", "", &none());
    std::fs::rename(project.root().join("src/importing/job.py"), project.root().join("src/importing/night.py"))
        .unwrap();
    assert_eq!(stops(&project), None);
    assert_eq!(project.whats()[3..], ["remark given", "remark mended"]);
}

#[test]
fn a_name_kept_with_a_reason_ends_the_matter() {
    let project = project();
    writes(&project, SESSION, RESULT, &none());
    assert!(stops(&project).is_some());
    let kept = project.shell("CLAUDE_CODE_SESSION_ID=5f0c four-loops keep ImportResult 'The server calls it so.'");
    assert!(PAGE.contains(&format!("$ four-loops keep ImportResult 'The server calls it so.'\n{}", kept.stdout())));
    assert_eq!((kept.code(), kept.stderr()), (0, String::new()));
    assert_eq!(stops(&project), None);
    assert_eq!(project.whats(), ["remark given", "remark asked", "remark kept"]);
    let journal = project.journal();
    let reason = json!("The server calls it so.");
    assert_eq!((&journal[2]["said"], &journal[2]["session"]), (&reason, &json!("5f0c")));
    // Kept for good: the name goes and comes back, and nothing is asked.
    project.write(SESSION, "");
    writes(&project, SESSION, RESULT, &none());
    assert_eq!(stops(&project), None);
    let journal = project.journal();
    assert_eq!((&journal[4]["what"], &journal[4]["said"]), (&json!("remark kept"), &reason));
}

#[test]
fn keep_ends_every_open_remark_on_the_name_and_no_other() {
    let project = project();
    let refused = |arguments: &[&str], reason: &str| {
        let run = project.run(arguments, "");
        assert_eq!((run.code(), run.stdout(), run.stderr()), (1, String::new(), format!("error: {reason}\n")));
    };
    refused(&["keep", "ImportResult", "It is so."], "no remark stands on `ImportResult`");
    writes(&project, SESSION, RESULT, &none());
    writes(&project, "src/importing/again.py", RESULT, &json!({ "session_id": "another" }));
    writes(&project, "src/importing/job.py", "", &none());
    refused(&["keep", "ImportResult", " "], "say why `ImportResult` stays");
    refused(&["keep", "Import", "It is so."], "no remark stands on `Import`");
    let files = [SESSION, "src/importing/again.py"].map(|file| format!("kept: `ImportResult` ({file})"));
    assert_eq!(project.run(&["keep", "ImportResult", "It is so."], "").lines(0), files);
    refused(&["keep", "ImportResult", "It is so."], "no remark stands on `ImportResult`");
    let request = stops(&project).unwrap();
    assert!(request.starts_with("1 remark still stands.") && request.contains("four-loops keep job '"), "{request}");
    std::fs::remove_dir_all(project.root().join(".git")).unwrap();
    refused(&["keep", "job", "It is so."], "no remark stands on `job`");
}

/// Nobody can tell what became of a name in a file that cannot be read.
#[test]
fn a_file_that_cannot_be_read_mends_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let project = project();
    writes(&project, SESSION, RESULT, &none());
    let allow = |mode| {
        let file = project.root().join(SESSION);
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    allow(0o000);
    assert_eq!(stops(&project), None);
    assert_eq!(project.whats(), ["remark given"]);
    allow(0o600);
    assert_eq!(stops(&project).as_deref(), Some(request()));
}

/// Two projects may lie in one repository, whose journal is one.
#[test]
fn a_reason_ends_nothing_in_another_project_of_the_repository() {
    let project = project();
    for file in ["four-loops.toml", "src/run/CONCEPT.md"] {
        project.write(&format!("part/{file}"), &project.read(file));
    }
    writes(&project, SESSION, RESULT, &none());
    writes(&project, &format!("part/{SESSION}"), RESULT, &none());
    let kept = project.shell("cd part && four-loops keep ImportResult 'It is so.'");
    assert_eq!(kept.lines(0).len(), 1);
    assert_eq!(project.journal()[2]["root"], json!(project.root().join("part")));
    assert_eq!(stops(&project).as_deref(), Some(request()), "the other one still stands");
}

#[test]
fn a_reason_is_recorded_when_and_by_whom_it_is_given() {
    let project = project();
    writes(&project, SESSION, RESULT, &none());
    let given = project.journal()[0]["at"].as_str().unwrap().to_owned();
    let earlier = project.read(".git/four-loops/journal.jsonl").replace(&given, "2026-12-01T00:00:00Z");
    project.write(".git/four-loops/journal.jsonl", &earlier);
    project.shell("CLAUDE_CODE_SESSION_ID=another four-loops keep ImportResult 'It is so.'").lines(0);
    let kept = &project.journal()[1];
    assert_eq!(kept["session"], json!("another"));
    assert!(kept["at"].as_str() >= Some(&given), "{kept}");
}

/// Given twice before the turn ends, as when a name is taken out and written again, a remark is one, but one in each
/// worktree.
#[test]
fn a_remark_given_again_is_asked_about_once() {
    let project = project();
    project.commit("Write the project");
    project.git(&["worktree", "add", "-q", ".worktree/loan", "-b", "loan"]);
    writes(&project, SESSION, RESULT, &none());
    project.write(SESSION, "");
    writes(&project, SESSION, RESULT, &none());
    assert_eq!(stops(&project).as_deref(), Some(request()));
    // Once more while the turn is held, it was asked about already.
    project.write(SESSION, "");
    writes(&project, SESSION, RESULT, &none());
    assert_eq!(stops(&project), None);
    let twice = ["remark given", "remark given", "remark asked", "remark given", "remark unanswered"];
    assert_eq!(project.whats(), twice);
    assert!(project.ok(&["journal"]).contains("\nremarks: 1 given, 0 mended, 0 kept, 1 unanswered, 0 open\n"));
    for place in ["", ".worktree/loan/"] {
        project.write(&format!("{place}{SESSION}"), "");
        writes(&project, &format!("{place}{SESSION}"), RESULT, &none());
    }
    assert!(stops(&project).unwrap().starts_with("2 remarks still stand."));
}

#[test]
fn a_reason_that_cannot_be_recorded_is_refused() {
    let project = project();
    project.write(".git/four-loops", "a file in the folder's place");
    let run = project.run(&["keep", "ImportResult", "It is so."], "");
    assert_eq!(run.code(), 1);
    assert!(run.stderr().starts_with("error: the journal cannot be read: "), "{}", run.stderr());
}

/// A disk that fills up takes part of a line, as does a limit on the size of a file.
#[test]
fn a_reason_whose_line_is_cut_short_is_refused() {
    let project = project();
    writes(&project, SESSION, RESULT, &none());
    let room = project.read(".git/four-loops/journal.jsonl").len() + 20;
    let limited = format!(
        "python3 -c 'import os, resource, sys\nresource.setrlimit(resource.RLIMIT_FSIZE, ({room}, {room}))\n\
         os.execvp(sys.argv[1], sys.argv[1:])' four-loops"
    );
    let run = project.shell(&format!("{limited} keep ImportResult 'It is so.'"));
    assert_eq!((run.code(), run.stdout()), (1, String::new()), "{}", run.stderr());
    assert!(run.stderr().starts_with("error: the journal cannot be written: "), "{}", run.stderr());
    // The line stays alone, and the next one is not joined to it.
    assert_eq!(stops(&project).as_deref(), Some(request()));
    assert!(project.ok(&["journal"]).contains("not read: 1 line\n"));
    assert_eq!(stops(&project), None);
}

/// Somebody may refuse an edit after the hook let it through, and another agent then write the same name there.
#[test]
fn an_edit_that_is_not_made_is_told_nothing() {
    let project = project();
    let input = json!({ "file_path": project.root().join(SESSION), "content": RESULT });
    assert_eq!(project.hook(&project.call("Write", input)), None);
    writes(&project, SESSION, RESULT, &json!({ "session_id": "another" }));
    assert_eq!(stops(&project), None);
    assert_eq!(project.whats(), ["remark given"], "that of the edit that was made");
}

#[test]
fn ten_remarks_are_asked_at_once_and_the_others_at_the_next_end() {
    let project = project();
    let name = |at: usize| format!("Result{}", char::from(b'A' + at as u8));
    for at in 0..12 {
        writes(&project, &format!("src/importing/a{at}.py"), &format!("class {}: pass\n", name(at)), &none());
    }
    let request = stops(&project).unwrap();
    let lines: Vec<&str> = request.lines().collect();
    assert_eq!(lines[0], "12 remarks still stand. For each, rename it, or say why it stays:");
    assert_eq!((lines.len(), lines[21]), (22, "and 2 more"));
    for (at, pair) in lines[1..21].chunks(2).enumerate() {
        assert!(pair[0].starts_with(&format!("`{}` (src/importing/a{at}.py): ", name(at))), "{pair:?}");
        assert_eq!(pair[1], format!("four-loops keep {} '<why it stays>'", name(at)));
    }
    let request = stops(&project).unwrap();
    assert!(request.starts_with("2 remarks still stand.") && request.contains(&name(11)), "{request}");
    assert_eq!(stops(&project), None);
    let count = |what: &str| project.whats().iter().filter(|line| *line == what).count();
    assert_eq!((count("remark asked"), count("remark unanswered")), (12, 12));
}

/// A session may start above the project, whose commands are then run in its own folder.
#[test]
fn a_session_above_the_project_is_given_the_whole_command() {
    let project = project();
    for file in ["four-loops.toml", "src/run/CONCEPT.md"] {
        project.write(&format!("part/{file}"), &project.read(file));
    }
    std::fs::remove_file(project.root().join("four-loops.toml")).unwrap();
    writes(&project, "part/src/a job.py", "", &none());
    let request = stops(&project).unwrap();
    assert!(request.ends_with("/part' && four-loops keep 'a job' '<why it stays>'"), "{request}");
    writes(&project, "part/src/a.py", RESULT, &none());
    let request = stops(&project).unwrap();
    let command =
        format!("cd '{}' && four-loops keep ImportResult '<why it stays>'", project.root().join("part").display());
    assert_eq!(request.lines().last(), Some(command.as_str()));
}

#[test]
fn a_turn_that_changed_no_name_is_free() {
    let project = project();
    assert_eq!(stops(&project), None);
    assert_eq!(project.hook(&project.edited("Write", SESSION, "a = 1\n")), None);
    assert_eq!(stops(&project), None);
    assert_eq!(asked(&project, &event(&project, "SubagentStop", json!({ "agent_id": "a1" }))), None);
    assert!(!project.root().join(".git/four-loops").exists(), "nothing is recorded");
}

#[test]
fn outside_git_and_without_settings_nothing_is_said() {
    let project = project();
    writes(&project, SESSION, RESULT, &none());
    let settings = project.read("four-loops.toml");
    std::fs::remove_file(project.root().join("four-loops.toml")).unwrap();
    assert_eq!(stops(&project), None, "no settings");
    project.write("four-loops.toml", "concepts = \"src\n");
    assert_eq!(stops(&project), None, "settings that do not read");
    assert_eq!(project.whats(), ["remark given"], "nobody can tell what became of it");
    project.write("four-loops.toml", &settings);
    std::fs::remove_dir_all(project.root().join(".git")).unwrap();
    writes(&project, "src/importing/other.py", RESULT, &none());
    assert_eq!(stops(&project), None, "outside git");
}

#[test]
fn a_file_written_through_the_shell_is_told_nothing() {
    let project = project();
    project.write(SESSION, RESULT);
    let command = format!("echo 'class ImportResult: pass' > {SESSION}");
    assert_eq!(project.hook(&project.call("Bash", json!({ "command": command }))), None);
    assert_eq!(stops(&project), None);
    assert!(project.journal().is_empty());
}

/// Nobody is held by a request that the journal could not say was made: it would be made at each end.
#[test]
fn a_turn_ends_when_the_journal_cannot_be_written() {
    use std::os::unix::fs::PermissionsExt;
    let project = project();
    writes(&project, SESSION, RESULT, &none());
    let journal = project.root().join(".git/four-loops/journal.jsonl");
    std::fs::set_permissions(&journal, std::fs::Permissions::from_mode(0o400)).unwrap();
    assert_eq!(stops(&project), None);
    let run = project.run(&["keep", "ImportResult", "It is so."], "");
    assert_eq!(run.code(), 1);
    assert!(run.stderr().starts_with("error: the journal cannot be written: "), "{}", run.stderr());
}
