// SPDX-License-Identifier: EUPL-1.2
//! Claude Code's settings of a project, `.claude/settings.json`: what four-loops needs there, its hooks and its
//! permission rules, added to what the project has. `docs/reference/template.md` says what counts as there.

use serde_json::{Value, json};

/// The settings as they are written, with all that they lack of those wanted, in the order of the keys that
/// they have; the very same text when they lack nothing. Or why nothing can be added to them.
pub fn completed(written: &str, wanted: &str) -> Result<String, String> {
    let mut settings: Value = serde_json::from_str(written).map_err(|error| error.to_string())?;
    let wanted: Value = serde_json::from_str(wanted).map_err(|error| format!("what is to be added: {error}"))?;
    let before = settings.clone();
    for (list, rules) in wanted["permissions"].as_object().into_iter().flatten() {
        let there = list_at(&mut settings, "permissions", list)?;
        for rule in rules.as_array().into_iter().flatten() {
            if !there.contains(rule) {
                there.push(rule.clone());
            }
        }
    }
    for (event, entries) in wanted["hooks"].as_object().into_iter().flatten() {
        let there = list_at(&mut settings, "hooks", event)?;
        for entry in entries.as_array().into_iter().flatten() {
            if !covered(there, entry) {
                there.push(entry.clone());
            }
        }
    }
    if settings == before {
        return Ok(written.to_owned());
    }
    let end = if written.ends_with('\n') { "\n" } else { "" };
    Ok(format!("{settings:#}{end}"))
}

/// The list of this name in a group of the settings, each made when it is missing.
fn list_at<'a>(settings: &'a mut Value, group: &str, name: &str) -> Result<&'a mut Vec<Value>, String> {
    let groups = settings.as_object_mut().ok_or("the settings are no object")?;
    let group_there = groups.entry(group).or_insert_with(|| json!({}));
    let lists = group_there.as_object_mut().ok_or_else(|| format!("`{group}` is no object"))?;
    let list = lists.entry(name).or_insert_with(|| json!([]));
    list.as_array_mut().ok_or_else(|| format!("`{group}.{name}` is no list"))
}

/// Whether the entries of an event run the command of the one wanted for each name that its matcher lists.
fn covered(there: &[Value], wanted: &Value) -> bool {
    let command = &wanted["hooks"][0]["command"];
    let runs = |entry: &&Value| {
        entry["hooks"].as_array().is_some_and(|hooks| hooks.iter().any(|hook| hook["command"] == *command))
    };
    let matcher = |entry: &'_ Value| entry["matcher"].as_str().unwrap_or_default().to_owned();
    let matchers: Vec<String> = there.iter().filter(runs).map(matcher).collect();
    // Without a matcher, or with one of these, an entry is for every name.
    let all = matchers.iter().any(|matcher| ["", "*", ".*"].contains(&matcher.as_str()));
    let named = |name: &str| matchers.iter().any(|matcher| matcher.split('|').any(|one| one.trim() == name));
    all || matcher(wanted).split('|').all(named)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WANTED: &str = r#"{
  "permissions": { "allow": ["Bash(a*)"], "deny": ["Edit(x)", "Edit(y)"] },
  "hooks": { "PreToolUse": [{ "matcher": "Edit|Bash", "hooks": [{ "type": "command", "command": "ours" }] }] }
}"#;

    #[test]
    fn what_is_missing_is_added_after_what_is_there() {
        let written = r#"{"model": "opus", "permissions": {"deny": ["Edit(z)", "Edit(y)"], "ask": []}}"#;
        let expected = r#"{
  "model": "opus",
  "permissions": {
    "deny": [
      "Edit(z)",
      "Edit(y)",
      "Edit(x)"
    ],
    "ask": [],
    "allow": [
      "Bash(a*)"
    ]
  },
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Edit|Bash",
        "hooks": [
          {
            "type": "command",
            "command": "ours"
          }
        ]
      }
    ]
  }
}"#;
        assert_eq!(completed(written, WANTED).unwrap(), expected);
        assert_eq!(completed(&format!("{written}\n"), WANTED).unwrap(), format!("{expected}\n"));
        assert_eq!(completed(expected, WANTED).unwrap(), expected, "a second time changes nothing");
    }

    #[test]
    fn a_hook_is_there_when_its_matchers_together_name_every_tool() {
        let entry = |matcher: &str, command: &str| {
            format!(r#"{{ {matcher} "hooks": [{{ "type": "command", "command": "{command}" }}] }}"#)
        };
        for (entries, covered) in [
            (vec![entry("", "ours")], true),
            (vec![entry(r#""matcher": "*","#, "ours")], true),
            (vec![entry(r#""matcher": "Bash|Read|Edit","#, "ours")], true),
            (vec![entry(r#""matcher": "Edit","#, "ours"), entry(r#""matcher": "Bash","#, "ours")], true),
            (vec![entry(r#""matcher": "Edit|Write","#, "ours")], false),
            (vec![entry(r#""matcher": "Edit","#, "ours"), entry("", "theirs")], false),
            (vec![], false),
        ] {
            let there = format!(r#"{{ "hooks": {{ "PreToolUse": [{}] }} }}"#, entries.join(", "));
            let settings: Value = serde_json::from_str(&completed(&there, WANTED).unwrap()).unwrap();
            let after = settings["hooks"]["PreToolUse"].as_array().unwrap().len();
            assert_eq!(after, entries.len() + usize::from(!covered), "{there}");
        }
    }

    #[test]
    fn settings_of_another_form_are_refused_with_their_place() {
        for (written, reason) in [
            ("", "EOF"),
            ("// mine\n{}", "line 1"),
            ("[]", "no object"),
            (r#"{ "permissions": [] }"#, "`permissions` is no object"),
            (r#"{ "permissions": { "deny": "Edit(x)" } }"#, "`permissions.deny` is no list"),
            (r#"{ "hooks": { "PreToolUse": {} } }"#, "`hooks.PreToolUse` is no list"),
        ] {
            let refused = completed(written, WANTED).unwrap_err();
            assert!(refused.contains(reason), "{written}: {refused}");
        }
    }
}
