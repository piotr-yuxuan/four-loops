# Install the hook in Claude Code

This guide makes Claude Code run four-loops at the start of every session in your project, and
before every edit and shell command of an agent. Each session, and each subagent, then begins with
the project's words, and has them again after a compaction. An edit that coins a homeless type,
uses a retired name or writes into the concept store hears it, with the reason and the repair.

You need `four-loops` built and a project with a store (`four-loops init`). The hook never
starts a JVM, so it needs neither Java nor the Alloy jar.

## Register the hook

Add this to the project's `.claude/settings.json` (shared with collaborators), or to
`.claude/settings.local.json` (yours alone):

```json
{
  "hooks": {
    "SessionStart": [
      { "hooks": [{ "type": "command", "command": "four-loops hook claude", "timeout": 10 }] }
    ],
    "SubagentStart": [
      { "hooks": [{ "type": "command", "command": "four-loops hook claude", "timeout": 10 }] }
    ],
    "PreToolUse": [
      {
        "matcher": "Edit|Write|MultiEdit",
        "hooks": [
          { "type": "command", "command": "four-loops hook claude", "timeout": 10, "onFailure": "block" }
        ]
      },
      {
        "matcher": "Bash",
        "hooks": [
          { "type": "command", "command": "four-loops hook claude", "timeout": 10 }
        ]
      }
    ]
  }
}
```

- `SessionStart` without a matcher covers a start, a resumption, a clearing and a compaction.
- `onFailure: "block"` makes an edit fail closed when the hook itself fails or times out:
  Claude Code then blocks the call. Without it, a hook that fails, such as one that exits
  with status 1 ([the hook's output](../reference/hook.md#output)), or that times out, is a
  non-blocking error, and the edit goes ahead. The field needs Claude Code 2.1.295 or later,
  as its [hooks reference](https://code.claude.com/docs/en/hooks#block-the-action-when-a-hook-fails)
  says. It is left off the shell matcher on purpose: if the hook were broken, the agent could
  still run `four-loops` commands to repair the store.
- If `four-loops` is not on the `PATH` that Claude Code gives its hooks, write its absolute
  path in `command`, such as `"/home/me/.cargo/bin/four-loops hook claude"`.

## Check that it answers

Ask for the page that a session begins with:

```console
$ echo "{\"hook_event_name\": \"SessionStart\", \"cwd\": \"$PWD\"}" | four-loops hook claude
```

Then feed it an edit by hand. In a project whose `src/` the store's `code.toml` covers:

```console
$ cat > edit.json <<EOF
{"hook_event_name": "PreToolUse", "tool_name": "Write", "cwd": "$PWD",
 "tool_input": {"file_path": "$PWD/src/untitled.rs", "content": "pub struct Untitled;\n"}}
EOF
$ four-loops hook claude < edit.json
```

Advice and steering print `additionalContext` only; a refusal prints one JSON object with
`"permissionDecision":"deny"` and the reason; an edit with nothing to say prints nothing.

## What the agent sees

- An edit that breaks a rule about names goes ahead, and the agent hears the rule, its reason and the
  legitimate repair, such as `four-loops home add <Concept> <Type>`. Once you trust a rule, have it
  refuse, with `[rules] refuse` in `.concepts/four-loops.toml`
  ([its settings](../reference/store.md#four-loopstoml)): the same message then comes back as the
  tool's error.
- An edit that adds an item to a file that a concept's paths claim lets the edit through and
  puts the concept's definition and its operations in front of the agent, so that it reuses
  them rather than writing another.
- An edit of `.concepts/` is refused: agents change the store through `four-loops write`.

See [the hook's reference](../reference/hook.md) for every rule, and
[why words and names matter](../explanation/words-and-names.md) for the reasons behind them.
