//! Claude Code's protocol for hooks, and it alone: one JSON object on standard input, and one on standard
//! output, or nothing. `docs/reference/hook.md` gives each event and its answer.

use std::io::Read;

use serde_json::{Value, json};

use super::agent_edits_entry::{self, Answer};
use super::{agent_names_something, question_answered, recorded, subagent_starts, terminal, turn_ends};
use crate::journal::{Event, What};
use crate::question::Dialog;
use crate::shared::path::normalize;
use crate::shared::sentence::on_one_line;

/// Answers one event of Claude Code, or says why its input does not read.
pub fn claude() -> Result<(), String> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).map_err(|error| format!("the hook's input: {error}"))?;
    let input: Value = serde_json::from_str(&text).map_err(|error| format!("the hook's input: {error}"))?;
    let given = |key: &str| input[key].as_str().unwrap_or_default();
    let tool = |key: &str| input["tool_input"][key].as_str().unwrap_or_default();
    let here = std::env::current_dir().map_err(|error| format!("the current folder: {error}"))?;
    let folder = here.join(given("cwd"));
    let known = |key: &str| Some(given(key).to_owned()).filter(|text| !text.is_empty());
    // An event of the journal, by the session and the subagent that Claude Code names.
    let event_of = |what| Event { session: known("session_id"), agent: known("agent_id"), ..recorded::event(what) };
    let file = normalize(&folder.join(tool("file_path")));
    let edited = || {
        // What the file held before the edit, null or empty for one that the edit created.
        let before = input["tool_response"].get("originalFile")?.as_str().unwrap_or_default();
        agent_edits_entry::proposed(&file, before, event_of(What::EntryProposed));
        agent_names_something::edited(&file, before, &event_of(What::RemarkGiven))
    };
    let ends = |held: fn(String) -> Answer| {
        let agent = known("agent_id");
        let asked = known("session_id").and_then(|session| turn_ends::follow_up(&folder, &session, agent.as_deref()));
        asked.map_or(Answer::Silent, held)
    };
    let asked = &input["tool_input"]["questions"];
    let event = given("hook_event_name");
    let answer = match (event, given("tool_name")) {
        ("PreToolUse", "Edit" | "Write") => agent_edits_entry::edits(&file),
        ("PostToolUse", "Edit" | "Write") => edited().map_or(Answer::Silent, Answer::Told),
        ("PreToolUse", "Bash") => agent_edits_entry::runs(tool("command"), &folder),
        ("SubagentStart", _) if ["Explore", "Plan"].contains(&given("agent_type")) => {
            subagent_starts::page(&folder).map_or(Answer::Silent, Answer::Told)
        }
        ("Stop" | "SubagentStop", _) => ends(Answer::Held),
        ("PreToolUse", "AskUserQuestion") => {
            let asked = asked.as_array().into_iter().flatten();
            question_answered::put(&folder, &asked.filter_map(|one| one["question"].as_str()).collect::<Vec<_>>())
        }
        ("PostToolUse", "AskUserQuestion") => {
            // Such a call holds one question: its one reply is the answer, under whatever text an app files it.
            let replies = input["tool_response"]["answers"].as_object().into_iter().flatten();
            let reply = replies.filter_map(|(_, reply)| reply.as_str()).next().unwrap_or_default();
            question_answered::replied(&folder, |dialog| shows(asked, dialog), reply, known("session_id"))
        }
        // Once such a call is made the agent has given its answer, and nothing that holds its end changes it.
        ("PreToolUse", "StructuredOutput" | "SubagentHandback") => ends(Answer::Refused),
        _ => Answer::Silent,
    };
    let output = match answer {
        Answer::Silent => return Ok(()),
        Answer::Refused(reason) => json!({ "hookSpecificOutput": {
            "hookEventName": event,
            "permissionDecision": "deny",
            "permissionDecisionReason": format!("four-loops: {reason}"),
        } }),
        Answer::Told(text) => json!({ "hookSpecificOutput": {
            "hookEventName": event,
            "additionalContext": format!("four-loops: {text}"),
        } }),
        Answer::Put(Dialog { text, options }) => {
            let option = |(title, text): &(String, String)| json!({ "label": title, "description": text });
            let options: Vec<Value> = options.iter().map(option).collect();
            let question = json!({ "question": text, "header": "Question", "options": options, "multiSelect": false });
            json!({ "hookSpecificOutput": {
                "hookEventName": event, "permissionDecision": "ask", "updatedInput": { "questions": [question] },
            } })
        }
        Answer::Kept(owner, agent) => json!({
            "systemMessage": format!("four-loops: {owner}"),
            "hookSpecificOutput": { "hookEventName": event, "additionalContext": format!("four-loops: {agent}") },
        }),
        Answer::Held(request) => json!({ "decision": "block", "reason": format!("four-loops: {request}") }),
    };
    terminal::print(&format!("{output}\n"));
    Ok(())
}

/// Whether the questions of a call of `AskUserQuestion` are this dialog alone. Its words count, and not what an app
/// made of the spaces between them or of the other keys.
fn shows(questions: &Value, dialog: &Dialog) -> bool {
    let words = |text: &Value| on_one_line(text.as_str().unwrap_or_default());
    let option = |option: &Value| (words(&option["label"]), words(&option["description"]));
    let options = questions[0]["options"].as_array().into_iter().flatten().map(option);
    questions[1].is_null()
        && words(&questions[0]["question"]) == on_one_line(&dialog.text)
        && options.eq(dialog.options.iter().cloned())
}
