//! Claude Code's protocol for hooks, and it alone: one JSON object on standard input, and one on standard
//! output, or nothing. `docs/reference/hook.md` gives each event and its answer.

use std::io::Read;

use serde_json::{Value, json};

use super::agent_edits_entry::{self, Answer};
use super::subagent_starts;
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
    let edits = |file: &str| agent_edits_entry::edits(&normalize(&folder.join(file)));
    let event = given("hook_event_name");
    let answer = match (event, given("tool_name")) {
        ("PreToolUse", "Edit" | "Write" | "MultiEdit") => edits(tool("file_path")),
        ("PreToolUse", "NotebookEdit") => edits(tool("notebook_path")),
        ("PreToolUse", "Bash") => agent_edits_entry::runs(tool("command"), &folder),
        ("SubagentStart", _) if ["Explore", "Plan"].contains(&given("agent_type")) => {
            subagent_starts::page(&folder).map_or(Answer::Silent, Answer::Told)
        }
        _ => Answer::Silent,
    };
    let output = match answer {
        Answer::Silent => return Ok(()),
        Answer::Refused(reason) => json!({
            "hookEventName": event,
            "permissionDecision": "deny",
            "permissionDecisionReason": format!("four-loops: {reason}"),
        }),
        Answer::Told(text) => json!({
            "hookEventName": event,
            "additionalContext": format!("four-loops: {text}"),
        }),
    };
    println!("{}", json!({ "hookSpecificOutput": output }));
    Ok(())
}
