//! Claude Code's protocol for hooks, and it alone: one JSON object on standard input, and one on standard
//! output, or nothing. `docs/reference/hook.md` gives each event and its answer.

use std::io::Read;

use serde_json::{Value, json};

use super::agent_edits_entry::{self, Answer};
use super::{agent_names_something, recorded, subagent_starts, terminal, turn_ends};
use crate::journal::{Event, What};
use crate::shared::path::normalize;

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
    let left = |before: Option<&str>| after(given("tool_name"), &input["tool_input"], before);
    let edits = |file: &str| {
        let file = normalize(&folder.join(file));
        match agent_edits_entry::edits(&file) {
            Answer::Silent => {
                agent_edits_entry::proposes(&file, &left(None).unwrap_or_default(), event_of(What::EntryProposed));
                let told = agent_names_something::edits(&file, left, &event_of(What::RemarkGiven));
                told.map_or(Answer::Silent, Answer::Told)
            }
            answer => answer,
        }
    };
    let ends = |agent: Option<&str>| {
        let session = known("session_id");
        let asked = session.and_then(|session| turn_ends::follow_up(&folder, &session, agent));
        asked.map_or(Answer::Silent, Answer::Held)
    };
    let event = given("hook_event_name");
    let answer = match (event, given("tool_name")) {
        ("PreToolUse", "Edit" | "Write" | "MultiEdit") => edits(tool("file_path")),
        ("PreToolUse", "NotebookEdit") => edits(tool("notebook_path")),
        ("PreToolUse", "Bash") => agent_edits_entry::runs(tool("command"), &folder),
        ("SubagentStart", _) if ["Explore", "Plan"].contains(&given("agent_type")) => {
            subagent_starts::page(&folder).map_or(Answer::Silent, Answer::Told)
        }
        ("Stop", _) => ends(None),
        ("SubagentStop", _) => known("agent_id").map_or(Answer::Silent, |agent| ends(Some(&agent))),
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
        Answer::Held(request) => json!({ "decision": "block", "reason": format!("four-loops: {request}") }),
    };
    terminal::print(&format!("{output}\n"));
    Ok(())
}

/// The text of a file once a tool has made its edit, from the text before, none for a file that does not exist;
/// none when the tool refuses the edit, or changes no text.
fn after(tool: &str, input: &Value, before: Option<&str>) -> Option<String> {
    let replaced = |text: Option<String>, edit: &Value| {
        let (old, new) = (edit["old_string"].as_str()?, edit["new_string"].as_str()?);
        if old.is_empty() {
            return text.is_none().then(|| new.to_owned());
        }
        let text = text?;
        let found = text.matches(old).count();
        (found == 1 || (found > 1 && edit["replace_all"] == true)).then(|| text.replace(old, new))
    };
    let before = before.map(str::to_owned);
    match tool {
        "Write" => input["content"].as_str().map(str::to_owned),
        "Edit" => replaced(before, input),
        "MultiEdit" => {
            let mut edits = input["edits"].as_array()?.iter();
            edits.try_fold(before, |text, edit| replaced(text, edit).map(Some)).flatten()
        }
        _ => None,
    }
}
