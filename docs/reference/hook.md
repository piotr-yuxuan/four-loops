# The hook

`four-loops hook claude` answers Claude Code's hooks. Before an agent changes a file, it refuses the
change of an [entry](entry.md), of its [claims](claims.md) or of what four-loops keeps, since only the
owner [accepts](acceptance.md) a meaning. It gives the project's page of concepts to the subagents that start without
it. It reads one JSON object on standard input, and it reads the edit and `four-loops.toml` alone: it opens
no entry, walks no tree and never starts Java.

## The events

| `hook_event_name` | Fields read | Answer |
|---|---|---|
| `PreToolUse` | `tool_name`, `tool_input`, `cwd` | a refusal, or silence ([below](#what-an-editing-tool-is-refused)) |
| `SubagentStart` | `agent_type`, `cwd` | the page, for `Explore` and `Plan` ([below](#the-page-that-a-subagent-is-given)) |
| any other, `SessionStart` among them | none | silence |

The project is that of the edited file or, for a shell command and a subagent, that of `cwd`, the
process's own folder when it is absent ([where the project is](settings.md#where-the-project-is)).
In a folder that is in no project of four-loops, every answer is silence.

## What an editing tool is refused

| `tool_name` | The file is |
|---|---|
| `Edit`, `Write`, `MultiEdit` | `tool_input.file_path` |
| `NotebookEdit` | `tool_input.notebook_path` |

| File | Decision |
|---|---|
| a `CONCEPT.md` or a `CONCEPT.als` anywhere below the folder `concepts` of [the settings](settings.md) | refused: the reason names the proposal to write in its place, such as `src/run/CONCEPT.proposed.md`, and the command by which the owner accepts it |
| anything in a folder `.four-loops/` | refused: four-loops alone writes there |
| anything else: a proposal, a `CONCEPT.md` elsewhere, the code | silence |

The file's name and its place decide, whether the file exists or not. A link is not followed.

### Beside the deny rules

The settings that [`four-loops init`](template.md#claudesettingsjson) writes name the same files in Claude Code's own
deny rules, which hold even where `four-loops` is not installed. On `Edit` and `Write`, Claude Code applies such a rule
before it asks any hook. In such a project an agent therefore sees Claude Code's own words, and not the reason above:

```text
File is in a directory that is denied by your permission settings.
```

[The page](page.md) tells it what to do then: write the whole new text to `CONCEPT.proposed.md`, or
`CONCEPT.proposed.als`, in the same folder, and ask the owner to run `four-loops accept <concept>`. The hook's own reason
reaches an agent in a shell command, and in a project whose settings lack the rules.

Claude Code reads a project's `.claude/settings.json` only in a session that starts in the folder that holds it. In a
session that starts above or below that folder, neither the rules nor the hook refuse anything, and `four-loops check`
finds the edit.

## What a shell command is refused

The hook reads the `command` of the tool `Bash` as its simple commands, which `&&`, `||`, `;`, `|`, `&`,
parentheses and new lines part. Single and double quotes, and backslashes, are honoured; comments and the
bodies of heredocs are left out. A command is refused when it writes one of the owner's files:

| Command | Refused when one of the owner's files is |
|---|---|
| any, with `>`, `>>`, <code>>&#124;</code>, `&>`, `&>>` or `>&` | what the redirection writes |
| `tee`, `rm`, `touch`, `truncate` | an argument |
| `cp`, `mv`, `install`, `ln` | the last argument that is no option |
| `sed` with `-i` or `--in-place` | an argument |
| `git checkout`, `git restore` | an argument, or the folder that `-C` or `--work-tree` names |

A command names a file from a folder that the hook does not know, as in `cd src/run && echo x >
CONCEPT.md`. So its place does not count here: a word is one of the owner's files when its last part is
`CONCEPT.md` or `CONCEPT.als`, or when one of its parts is `.four-loops`.

`four-loops accept` and `four-loops decline` are refused too: they are the owner's. Every command that
only reads is silent.

The words of a command are evidence, not prevention. The hook does not read a command inside another,
such as the argument of `bash -c` or what stands in backticks, a folder that holds an entry, as in `rm -r
src/run`, nor a script. `four-loops check` finds what it misses: an entry changed in any way awaits the
owner.

## The page that a subagent is given

Claude Code starts `Explore` and `Plan` without the project's instructions. For these two, the answer is the text
of `AGENTS.md`, at the project's root, between the line that begins with `<!-- four-loops:page` and the line
`<!-- /four-loops:page -->`, as it stands. Claude Code cuts a context of more than 10,000 characters: where
the page is longer than 9,900, the answer says in which file to read it. Without the file or without both markers, the answer is
silence.

## The answer

Every answer exits with status 0.

| Answer | Standard output |
|---|---|
| refusal | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"four-loops: <reason>"}}` |
| context | `{"hookSpecificOutput":{"hookEventName":"<the event>","additionalContext":"four-loops: <text>"}}`, which decides nothing: Claude Code's own permissions apply |
| silence | nothing |

When `four-loops.toml` does not read, nothing is refused, so that it can be mended: each edit and each shell command goes through,
with one line of context that names the problem.

An input that is no JSON, or an argument that the command does not know, exits with status 1, the reason on standard error
and nothing on standard output: Claude Code goes on. The hook never exits with status 2, which Claude Code
takes for a refusal.
